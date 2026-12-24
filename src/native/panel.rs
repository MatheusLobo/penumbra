//! Janela de controle com o slider. Fechar esta janela encerra o programa.

use std::{io, mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::overlay::Overlay;
use super::{module_instance, wide};
use crate::level::Level;

const CLASS_NAME: *const u16 = w!("ScreenDimmer.Panel");
const STYLE: WINDOW_STYLE = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

// Medidas em pixels de 96 DPI; são escaladas para o DPI do monitor.
const WIDTH: i32 = 340;
const HEIGHT: i32 = 92;
const MARGIN: i32 = 16;

/// Não existe no `windows-sys`; em `commctrl.h` é exatamente `WM_USER`.
const TBM_GETPOS: u32 = WM_USER;

pub struct Panel {
    hwnd: HWND,
}

/// Dados da janela, guardados em `GWLP_USERDATA` até `WM_NCDESTROY`.
struct State {
    overlay: Overlay,
    label: HWND,
    slider: HWND,
    font: HFONT,
}

impl Panel {
    pub fn new(overlay: Overlay, initial: Level) -> io::Result<Self> {
        unsafe {
            let controls = INITCOMMONCONTROLSEX {
                dwSize: mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_BAR_CLASSES,
            };
            InitCommonControlsEx(&controls);

            let mut class: WNDCLASSW = mem::zeroed();
            class.lpfnWndProc = Some(window_proc);
            class.hInstance = module_instance();
            class.hCursor = LoadCursorW(ptr::null_mut(), IDC_ARROW);
            class.hbrBackground = (COLOR_BTNFACE + 1) as usize as HBRUSH;
            class.lpszClassName = CLASS_NAME;
            if RegisterClassW(&class) == 0 {
                return Err(io::Error::last_os_error());
            }

            let hwnd = create_window(0, CLASS_NAME, w!("Screen Dimmer"), STYLE, ptr::null_mut())?;
            let label = create_window(0, w!("STATIC"), w!(""), WS_CHILD | WS_VISIBLE, hwnd)?;
            let slider = create_window(
                0,
                TRACKBAR_CLASSW,
                w!("Escurecimento"),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | TBS_NOTICKS,
                hwnd,
            )?;

            SendMessageW(slider, TBM_SETRANGEMIN, 0, 0);
            SendMessageW(slider, TBM_SETRANGEMAX, 0, Level::MAX as LPARAM);
            SendMessageW(slider, TBM_SETPAGESIZE, 0, 10);
            SendMessageW(slider, TBM_SETPOS, 1, initial.percent() as LPARAM);

            let mut state = Box::new(State {
                overlay,
                label,
                slider,
                font: ptr::null_mut(),
            });
            state.show_level(initial);
            state.layout(GetDpiForWindow(hwnd));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as _);

            resize_to_dpi(hwnd, GetDpiForWindow(hwnd));
            ShowWindow(hwnd, SW_SHOWNORMAL);
            SetFocus(slider);
            Ok(Self { hwnd })
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

impl State {
    fn show_level(&self, level: Level) {
        let text = wide(&format!("Escurecimento: {}%", level.percent()));
        unsafe {
            SetWindowTextW(self.label, text.as_ptr());
        }
    }

    fn slider_moved(&self) {
        let position = unsafe { SendMessageW(self.slider, TBM_GETPOS, 0, 0) };
        let level = Level::new(u8::try_from(position).unwrap_or(0));
        self.overlay.set_level(level);
        self.show_level(level);
    }

    /// Posiciona os controles e troca a fonte para o DPI indicado.
    fn layout(&mut self, dpi: u32) {
        unsafe {
            let px = |value: i32| scale(value, dpi);
            let inner = px(WIDTH - 2 * MARGIN);
            MoveWindow(self.label, px(MARGIN), px(14), inner, px(20), 1);
            MoveWindow(
                self.slider,
                px(MARGIN - 6),
                px(42),
                inner + px(12),
                px(32),
                1,
            );

            let mut metrics: NONCLIENTMETRICSW = mem::zeroed();
            metrics.cbSize = mem::size_of::<NONCLIENTMETRICSW>() as u32;
            let ok = SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS,
                metrics.cbSize,
                &mut metrics as *mut _ as _,
                0,
                dpi,
            );
            if ok != 0 {
                let font = CreateFontIndirectW(&metrics.lfMessageFont);
                SendMessageW(self.label, WM_SETFONT, font as WPARAM, 1);
                DeleteObject(self.font);
                self.font = font;
            }
        }
    }
}

impl Drop for State {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.font);
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
    match msg {
        WM_HSCROLL if !state.is_null() => {
            (*state).slider_moved();
            0
        }
        WM_DPICHANGED if !state.is_null() => {
            let area = &*(lparam as *const RECT);
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            (*state).layout((wparam & 0xffff) as u32);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            if !state.is_null() {
                // Libera a fonte e, junto, a janela do filtro.
                drop(Box::from_raw(state));
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn create_window(
    ex_style: WINDOW_EX_STYLE,
    class: *const u16,
    title: *const u16,
    style: WINDOW_STYLE,
    parent: HWND,
) -> io::Result<HWND> {
    let hwnd = CreateWindowExW(
        ex_style,
        class,
        title,
        style,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        0,
        0,
        parent,
        ptr::null_mut(),
        module_instance(),
        ptr::null(),
    );
    if hwnd.is_null() {
        Err(io::Error::last_os_error())
    } else {
        Ok(hwnd)
    }
}

unsafe fn resize_to_dpi(hwnd: HWND, dpi: u32) {
    let mut area = RECT {
        left: 0,
        top: 0,
        right: scale(WIDTH, dpi),
        bottom: scale(HEIGHT, dpi),
    };
    AdjustWindowRectExForDpi(&mut area, STYLE, 0, 0, dpi);
    SetWindowPos(
        hwnd,
        ptr::null_mut(),
        0,
        0,
        area.right - area.left,
        area.bottom - area.top,
        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
}

fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}
