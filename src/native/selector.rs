//! Tela de seleção: a pessoa arrasta o mouse para marcar uma área.

use std::{io, mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::overlay::MIN_SIZE;
use super::{created, draw_hint, module_instance, point_from, register};
use crate::geometry::Rect;

const CLASS_NAME: *const u16 = w!("Penumbra.Selector");
const ALPHA: u8 = 160;
const HINT_WIDTH: i32 = 1000;
const HINT_HEIGHT: i32 = 120;

/// Coordenadas relativas à janela de seleção.
#[derive(Default)]
struct Selection {
    start: Option<(i32, i32)>,
    area: Rect,
    hint: Rect,
    finished: bool,
    accepted: bool,
}

pub fn register_class() -> io::Result<()> {
    unsafe {
        let mut class: WNDCLASSW = mem::zeroed();
        class.lpfnWndProc = Some(window_proc);
        class.hInstance = module_instance();
        class.hCursor = LoadCursorW(ptr::null_mut(), IDC_CROSS);
        class.lpszClassName = CLASS_NAME;
        register(&class)
    }
}

/// Esconde o painel e espera a pessoa marcar uma área em qualquer monitor.
/// Devolve `None` se ela cancelar. Quem chama mostra o painel de novo.
pub fn pick_area(panel: HWND) -> io::Result<Option<Rect>> {
    unsafe {
        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let hint_left = (GetSystemMetrics(SM_CXSCREEN) - HINT_WIDTH) / 2 - left;
        let hint_top = 60 - top;
        // O ponteiro cru é a única via de acesso até a janela ser destruída.
        let selection = Box::into_raw(Box::new(Selection {
            hint: Rect {
                left: hint_left,
                top: hint_top,
                right: hint_left + HINT_WIDTH,
                bottom: hint_top + HINT_HEIGHT,
            },
            ..Selection::default()
        }));

        let hwnd = created(CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS_NAME,
            w!("Penumbra (seleção de área)"),
            WS_POPUP,
            left,
            top,
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
            ptr::null_mut(),
            ptr::null_mut(),
            module_instance(),
            ptr::null(),
        ));
        let hwnd = match hwnd {
            Ok(hwnd) => hwnd,
            Err(error) => {
                drop(Box::from_raw(selection));
                return Err(error);
            }
        };
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, selection as _);
        SetLayeredWindowAttributes(hwnd, 0, ALPHA, LWA_ALPHA);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        // Só agora, para o foco não passar por outro programa no caminho.
        ShowWindow(panel, SW_HIDE);

        let mut msg: MSG = mem::zeroed();
        loop {
            // `window_proc` muda este valor durante o DispatchMessage.
            if (*selection).finished {
                break;
            }
            if GetMessageW(&mut msg, ptr::null_mut(), 0, 0) <= 0 {
                // O programa está fechando: devolve o aviso ao laço principal.
                PostQuitMessage(msg.wParam as i32);
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        DestroyWindow(hwnd);
        let selection = Box::from_raw(selection);
        Ok(selection.accepted.then(|| selection.area.offset(left, top)))
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let selection = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Selection;
    if selection.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    match msg {
        WM_LBUTTONDOWN => {
            let point = point_from(lparam);
            (*selection).start = Some(point);
            (*selection).area = Rect::from_corners(point, point);
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            if let Some(start) = (*selection).start {
                let old: RECT = (*selection).area.into();
                let new = Rect::from_corners(start, point_from(lparam));
                (*selection).area = new;
                InvalidateRect(hwnd, &old, 0);
                InvalidateRect(hwnd, &new.into(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            if (*selection).start.take().is_some() {
                ReleaseCapture();
                let area = (*selection).area;
                if area.width() >= MIN_SIZE && area.height() >= MIN_SIZE {
                    (*selection).accepted = true;
                    (*selection).finished = true;
                } else {
                    // Clique sem arrastar: deixa tentar de novo.
                    (*selection).area = Rect::default();
                    InvalidateRect(hwnd, &area.into(), 0);
                }
            }
            0
        }
        WM_KEYDOWN if wparam == VK_ESCAPE as WPARAM => {
            (*selection).finished = true;
            0
        }
        WM_RBUTTONUP | WM_CLOSE => {
            (*selection).finished = true;
            0
        }
        WM_DISPLAYCHANGE => {
            (*selection).finished = true;
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            paint(hwnd, &*selection);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Pinta cada pixel uma vez só, para a seleção não piscar.
unsafe fn paint(hwnd: HWND, selection: &Selection) {
    let mut paint: PAINTSTRUCT = mem::zeroed();
    let dc = BeginPaint(hwnd, &mut paint);
    let area = selection.area;
    if area.width() > 0 && area.height() > 0 {
        FillRect(dc, &area.into(), GetStockObject(LTGRAY_BRUSH));
        ExcludeClipRect(dc, area.left, area.top, area.right, area.bottom);
    }
    FillRect(dc, &paint.rcPaint, GetStockObject(BLACK_BRUSH));

    draw_hint(
        hwnd,
        dc,
        "Arraste o mouse para marcar a área do filtro. Esc ou botão direito cancela.",
        selection.hint,
    );
    EndPaint(hwnd, &paint);
}
