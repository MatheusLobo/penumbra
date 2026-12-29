//! Camada Win32: janelas, mensagens e DPI.

mod autostart;
mod effect;
mod monitors;
mod overlay;
mod panel;
mod selector;
mod theme;
mod tray;
mod vision_tab;

use std::sync::OnceLock;
use std::{io, mem, ptr};

use windows_sys::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::geometry::Rect;
use crate::texts::Texts;

/// Roda o programa e só retorna quando a pessoa sai dele.
pub fn run() -> io::Result<()> {
    // Duas cópias abertas somariam os filtros: mostra a que já existe.
    let in_tray = std::env::args().any(|argument| argument == autostart::TRAY_ARGUMENT);
    if panel::find_existing(!in_tray) {
        return Ok(());
    }
    overlay::register_class()?;
    selector::register_class()?;
    let panel = panel::open(!in_tray)?;

    unsafe {
        let mut msg: MSG = mem::zeroed();
        loop {
            match GetMessageW(&mut msg, ptr::null_mut(), 0, 0) {
                0 => return Ok(()),
                -1 => return Err(io::Error::last_os_error()),
                _ => {}
            }
            // IsDialogMessage dá ao painel a navegação por teclado (Tab e setas).
            if IsDialogMessageW(panel, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn module_instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(ptr::null()) }
}

fn register(class: &WNDCLASSW) -> io::Result<()> {
    if unsafe { RegisterClassW(class) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Converte o retorno de `CreateWindowExW` em `Result`.
fn created(hwnd: HWND) -> io::Result<HWND> {
    if hwnd.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(hwnd)
}

/// Texto em UTF-16 terminado em zero, como as funções `...W` esperam.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Textos no idioma em que o Windows está sendo usado.
fn texts() -> &'static Texts {
    static TEXTS: OnceLock<&Texts> = OnceLock::new();
    TEXTS.get_or_init(|| Texts::for_language(unsafe { GetUserDefaultUILanguage() }))
}

/// Lê um texto UTF-16 até o primeiro zero.
fn from_wide(text: &[u16]) -> String {
    let end = text
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}

/// Escreve uma instrução em branco, grande o bastante para ler sobre a tela.
unsafe fn draw_hint(hwnd: HWND, dc: HDC, text: &str, area: Rect) {
    let mut font: LOGFONTW = mem::zeroed();
    font.lfHeight = -(20 * GetDpiForWindow(hwnd) as i32 / 96);
    font.lfWeight = FW_SEMIBOLD as i32;
    font.lfQuality = CLEARTYPE_QUALITY;
    for (slot, unit) in font.lfFaceName.iter_mut().zip(wide("Segoe UI")) {
        *slot = unit;
    }
    let font = CreateFontIndirectW(&font);
    let previous = SelectObject(dc, font);
    SetTextColor(dc, 0x00ff_ffff);
    SetBkMode(dc, TRANSPARENT as i32);
    let text = wide(text);
    DrawTextW(
        dc,
        text.as_ptr(),
        -1,
        &mut area.into(),
        DT_CENTER | DT_WORDBREAK,
    );
    SelectObject(dc, previous);
    DeleteObject(font);
}

/// Coordenadas do mouse guardadas em um `LPARAM` (podem ser negativas).
fn point_from(lparam: isize) -> (i32, i32) {
    (i32::from(lparam as i16), i32::from((lparam >> 16) as i16))
}

impl From<RECT> for Rect {
    fn from(r: RECT) -> Self {
        Self {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
        }
    }
}

impl From<Rect> for RECT {
    fn from(r: Rect) -> Self {
        Self {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
        }
    }
}
