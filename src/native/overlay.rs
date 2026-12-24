//! Janela preta translúcida que cobre um monitor e deixa o mouse passar.

use std::{io, mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::module_instance;
use crate::level::Level;

const CLASS_NAME: *const u16 = w!("ScreenDimmer.Overlay");

pub struct Overlay {
    hwnd: HWND,
}

impl Overlay {
    pub fn on_primary_monitor() -> io::Result<Self> {
        unsafe {
            let mut class: WNDCLASSW = mem::zeroed();
            class.lpfnWndProc = Some(DefWindowProcW);
            class.hInstance = module_instance();
            class.hbrBackground = GetStockObject(BLACK_BRUSH);
            class.lpszClassName = CLASS_NAME;
            if RegisterClassW(&class) == 0 {
                return Err(io::Error::last_os_error());
            }

            // O monitor principal é sempre o que contém o ponto (0, 0).
            let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
            let mut info: MONITORINFO = mem::zeroed();
            info.cbSize = mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return Err(io::Error::last_os_error());
            }
            let area = info.rcMonitor;

            let hwnd = CreateWindowExW(
                // LAYERED + TRANSPARENT: translúcida e atravessada pelo mouse.
                // TOOLWINDOW: fora do Alt+Tab e da barra de tarefas.
                // NOACTIVATE: nunca rouba o foco.
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST,
                CLASS_NAME,
                w!("Screen Dimmer (filtro)"),
                WS_POPUP,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                ptr::null_mut(),
                ptr::null_mut(),
                module_instance(),
                ptr::null(),
            );
            if hwnd.is_null() {
                return Err(io::Error::last_os_error());
            }

            // Sem isto o Windows trata a janela como app em tela cheia e pode
            // jogar a barra de tarefas para trás das outras janelas.
            SetPropW(hwnd, w!("NonRudeHWND"), 1 as _);

            Ok(Self { hwnd })
        }
    }

    pub fn set_level(&self, level: Level) {
        unsafe {
            SetLayeredWindowAttributes(self.hwnd, 0, level.alpha(), LWA_ALPHA);
            // Em 0% a janela some de vez, sem custo de composição.
            let show = if level.percent() == 0 {
                SW_HIDE
            } else {
                SW_SHOWNOACTIVATE
            };
            ShowWindow(self.hwnd, show);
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
