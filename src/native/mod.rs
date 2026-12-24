//! Camada Win32: janelas, mensagens e DPI.

mod overlay;
mod panel;

use std::{io, mem, ptr};

use windows_sys::Win32::Foundation::HINSTANCE;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::level::Level;
use overlay::Overlay;
use panel::Panel;

/// Mostra o filtro e o painel, e só retorna quando o painel é fechado.
pub fn run(initial: Level) -> io::Result<()> {
    let overlay = Overlay::on_primary_monitor()?;
    overlay.set_level(initial);
    let panel = Panel::new(overlay, initial)?;

    unsafe {
        let mut msg: MSG = mem::zeroed();
        loop {
            match GetMessageW(&mut msg, ptr::null_mut(), 0, 0) {
                0 => return Ok(()),
                -1 => return Err(io::Error::last_os_error()),
                _ => {}
            }
            // IsDialogMessage dá ao painel a navegação por teclado (Tab e setas).
            if IsDialogMessageW(panel.hwnd(), &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn module_instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(ptr::null()) }
}

/// Texto em UTF-16 terminado em zero, como as funções `...W` esperam.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
