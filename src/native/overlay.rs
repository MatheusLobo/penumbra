//! Janela preta translúcida que cobre um retângulo da tela.
//!
//! Normalmente o mouse passa direto por ela. Durante o ajuste ela recebe o
//! mouse, para poder ser movida e redimensionada.

use std::{io, mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{created, draw_hint, module_instance, point_from, register};
use crate::geometry::{Grip, Rect};
use crate::level::Level;

/// Enviada ao painel quando a área muda de posição ou tamanho.
pub const WM_OVERLAY_MOVED: u32 = WM_APP + 1;
/// Enviada ao painel quando a pessoa conclui o ajuste pelo teclado ou mouse.
pub const WM_OVERLAY_DONE: u32 = WM_APP + 2;

pub const MIN_SIZE: i32 = 40;

const CLASS_NAME: *const u16 = w!("Penumbra.Overlay");
const GRIP_SIZE: i32 = 10;
const EDIT_ALPHA: u8 = 170;
/// Estilos que deixam o mouse passar e impedem a janela de receber o foco.
const PASS_THROUGH: WINDOW_EX_STYLE = WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;

pub struct Overlay {
    hwnd: HWND,
}

pub fn register_class() -> io::Result<()> {
    unsafe {
        let mut class: WNDCLASSW = mem::zeroed();
        class.style = CS_HREDRAW | CS_VREDRAW;
        class.lpfnWndProc = Some(window_proc);
        class.hInstance = module_instance();
        class.hCursor = LoadCursorW(ptr::null_mut(), IDC_SIZEALL);
        class.hbrBackground = GetStockObject(BLACK_BRUSH);
        class.lpszClassName = CLASS_NAME;
        register(&class)
    }
}

impl Overlay {
    /// Cria o filtro escondido. `panel` recebe os avisos `WM_OVERLAY_*`.
    pub fn new(area: Rect, panel: HWND) -> io::Result<Self> {
        unsafe {
            let hwnd = created(CreateWindowExW(
                // LAYERED: translúcida. TOOLWINDOW: fora do Alt+Tab e da barra.
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | PASS_THROUGH,
                CLASS_NAME,
                w!("Penumbra (filtro)"),
                WS_POPUP,
                area.left,
                area.top,
                area.width(),
                area.height(),
                ptr::null_mut(),
                ptr::null_mut(),
                module_instance(),
                ptr::null(),
            ))?;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, panel as _);
            // Sem isto o Windows trata a janela como app em tela cheia e pode
            // jogar a barra de tarefas para trás das outras janelas.
            SetPropW(hwnd, w!("NonRudeHWND"), 1 as _);
            Ok(Self { hwnd })
        }
    }

    pub fn area(&self) -> Rect {
        unsafe {
            let mut area: RECT = mem::zeroed();
            GetWindowRect(self.hwnd, &mut area);
            area.into()
        }
    }

    pub fn set_area(&self, area: Rect) {
        unsafe {
            SetWindowPos(
                self.hwnd,
                ptr::null_mut(),
                area.left,
                area.top,
                area.width(),
                area.height(),
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    /// Aplica o nível, ou esconde o filtro quando `level` é `None` ou 0%.
    pub fn apply(&self, level: Option<Level>) {
        unsafe {
            let editing = is_editing(self.hwnd);
            let alpha = match level {
                _ if editing => EDIT_ALPHA,
                Some(level) => level.alpha(),
                None => 0,
            };
            SetLayeredWindowAttributes(self.hwnd, 0, alpha, LWA_ALPHA);
            ShowWindow(
                self.hwnd,
                if alpha == 0 {
                    SW_HIDE
                } else {
                    SW_SHOWNOACTIVATE
                },
            );
        }
    }

    /// Recorta do filtro os pedaços controlados por outras áreas, para que
    /// dois filtros nunca se somem.
    pub fn cut_out(&self, holes: &[Rect]) {
        let area = self.area();
        unsafe {
            if !holes.iter().any(|hole| hole.intersects(&area)) {
                // Só mexe na janela se havia um recorte: refazê-lo durante o
                // arraste atrapalharia o movimento.
                let current = CreateRectRgn(0, 0, 0, 0);
                if GetWindowRgn(self.hwnd, current) != RGN_ERROR {
                    SetWindowRgn(self.hwnd, ptr::null_mut(), 1);
                }
                DeleteObject(current);
                return;
            }
            let region = CreateRectRgn(0, 0, area.width(), area.height());
            for hole in holes {
                let hole = hole.offset(-area.left, -area.top);
                let part = CreateRectRgn(hole.left, hole.top, hole.right, hole.bottom);
                CombineRgn(region, region, part, RGN_DIFF);
                DeleteObject(part);
            }
            // A partir daqui a região pertence ao Windows.
            SetWindowRgn(self.hwnd, region, 1);
        }
    }

    /// Liga ou desliga o ajuste com o mouse. Chame `apply` em seguida.
    pub fn set_editing(&self, editing: bool) {
        unsafe {
            let style = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as WINDOW_EX_STYLE;
            let style = if editing {
                style & !PASS_THROUGH
            } else {
                style | PASS_THROUGH
            };
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, style as _);
            // O Windows só aplica os estilos novos por completo depois desta
            // chamada.
            SetWindowPos(
                self.hwnd,
                ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(self.hwnd, ptr::null(), 1);
        }
    }

    /// Traz para a frente e recebe o teclado, para Enter e Esc funcionarem.
    pub fn focus(&self) {
        unsafe {
            SetForegroundWindow(self.hwnd);
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

unsafe fn is_editing(hwnd: HWND) -> bool {
    GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as WINDOW_EX_STYLE & WS_EX_TRANSPARENT == 0
}

unsafe fn notify(hwnd: HWND, msg: u32) {
    let panel = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as HWND;
    if !panel.is_null() {
        PostMessageW(panel, msg, 0, 0);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST if is_editing(hwnd) => {
            let mut area: RECT = mem::zeroed();
            GetWindowRect(hwnd, &mut area);
            let (x, y) = point_from(lparam);
            let hit = match Rect::from(area).grip_at(x, y, GRIP_SIZE) {
                Grip::Inside => HTCAPTION,
                Grip::Left => HTLEFT,
                Grip::Right => HTRIGHT,
                Grip::Top => HTTOP,
                Grip::Bottom => HTBOTTOM,
                Grip::TopLeft => HTTOPLEFT,
                Grip::TopRight => HTTOPRIGHT,
                Grip::BottomLeft => HTBOTTOMLEFT,
                Grip::BottomRight => HTBOTTOMRIGHT,
            };
            hit as LRESULT
        }
        WM_GETMINMAXINFO => {
            let limits = &mut *(lparam as *mut MINMAXINFO);
            limits.ptMinTrackSize = POINT {
                x: MIN_SIZE,
                y: MIN_SIZE,
            };
            0
        }
        WM_MOVE | WM_SIZE => {
            if is_editing(hwnd) {
                notify(hwnd, WM_OVERLAY_MOVED);
            }
            0
        }
        WM_NCLBUTTONDBLCLK => {
            notify(hwnd, WM_OVERLAY_DONE);
            0
        }
        WM_KEYDOWN if wparam == VK_RETURN as WPARAM || wparam == VK_ESCAPE as WPARAM => {
            notify(hwnd, WM_OVERLAY_DONE);
            0
        }
        WM_PAINT if is_editing(hwnd) => {
            paint_editing(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Desenha a borda e a instrução mostradas só durante o ajuste.
unsafe fn paint_editing(hwnd: HWND) {
    let mut paint: PAINTSTRUCT = mem::zeroed();
    let dc = BeginPaint(hwnd, &mut paint);
    let mut area: RECT = mem::zeroed();
    GetClientRect(hwnd, &mut area);

    let mut frame = area;
    for _ in 0..3 {
        FrameRect(dc, &frame, GetStockObject(WHITE_BRUSH));
        InflateRect(&mut frame, -1, -1);
    }
    let mut text_area = Rect::from(area);
    text_area.left += GRIP_SIZE;
    text_area.right -= GRIP_SIZE;
    text_area.top += GRIP_SIZE;
    draw_hint(
        hwnd,
        dc,
        "Arraste para mover. Puxe as bordas para mudar o tamanho. Enter conclui.",
        text_area,
    );
    EndPaint(hwnd, &paint);
}
