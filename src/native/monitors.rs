//! Lista os monitores ligados.

use std::{mem, ptr};

use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

use super::from_wide;
use crate::geometry::Rect;

pub struct Monitor {
    /// Nome do dispositivo, como `\\.\DISPLAY1`.
    pub device: String,
    pub area: Rect,
    pub primary: bool,
}

/// Monitores da esquerda para a direita.
pub fn list() -> Vec<Monitor> {
    let mut monitors: Vec<Monitor> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            ptr::null_mut(),
            ptr::null(),
            Some(collect),
            &mut monitors as *mut _ as LPARAM,
        );
    }
    monitors.sort_by_key(|m| (m.area.left, m.area.top));
    monitors
}

/// Área do monitor mais próximo de `area`.
pub fn nearest_area(area: Rect) -> Rect {
    unsafe {
        let monitor = MonitorFromRect(&area.into(), MONITOR_DEFAULTTONEAREST);
        info(monitor).map_or(area, |i| i.monitorInfo.rcMonitor.into())
    }
}

/// Área livre (sem a barra de tarefas) do monitor onde está o ponto.
pub fn work_area_at(point: POINT) -> Rect {
    unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        info(monitor).map_or_else(Rect::default, |i| i.monitorInfo.rcWork.into())
    }
}

unsafe fn info(monitor: HMONITOR) -> Option<MONITORINFOEXW> {
    let mut info: MONITORINFOEXW = mem::zeroed();
    info.monitorInfo.cbSize = mem::size_of::<MONITORINFOEXW>() as u32;
    (GetMonitorInfoW(monitor, &mut info as *mut _ as *mut MONITORINFO) != 0).then_some(info)
}

unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, lparam: LPARAM) -> BOOL {
    let monitors = &mut *(lparam as *mut Vec<Monitor>);
    if let Some(info) = info(monitor) {
        monitors.push(Monitor {
            device: from_wide(&info.szDevice),
            area: info.monitorInfo.rcMonitor.into(),
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        });
    }
    1
}
