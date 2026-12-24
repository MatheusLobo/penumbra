//! Ícone na bandeja do sistema e o menu dele.

use std::{mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{module_instance, wide};

/// Aviso do ícone ao painel; o evento vem na parte baixa do `LPARAM`.
pub const WM_TRAY: u32 = WM_APP + 20;

const ICON_ID: u32 = 1;
/// Seleção pelo teclado; não existe no `windows-sys` (`shellapi.h`).
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

pub enum Event {
    Open,
    Menu(POINT),
}

/// Uma linha do menu.
pub enum Item {
    Separator,
    Command {
        id: usize,
        text: String,
        checked: bool,
        default: bool,
    },
}

pub struct Tray {
    panel: HWND,
    available: bool,
}

impl Tray {
    pub fn new(panel: HWND) -> Self {
        let mut tray = Self {
            panel,
            available: false,
        };
        tray.add();
        tray
    }

    /// Sem ícone na bandeja o painel não pode se esconder, porque não haveria
    /// como abri-lo de novo.
    pub fn is_available(&self) -> bool {
        self.available
    }

    /// Cria o ícone. Repetido quando o Explorer reinicia e perde os ícones.
    pub fn add(&mut self) {
        let mut data = self.data(NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP);
        data.uCallbackMessage = WM_TRAY;
        copy_text(&mut data.szTip, "Penumbra");
        unsafe {
            // O ícone 1 é embutido pelo build.rs.
            data.hIcon = LoadImageW(
                module_instance(),
                1 as _,
                IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
                LR_SHARED,
            );
            self.available = Shell_NotifyIconW(NIM_ADD, &data) != 0;
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
    }

    pub fn set_tip(&self, text: &str) {
        let mut data = self.data(NIF_TIP | NIF_SHOWTIP);
        copy_text(&mut data.szTip, text);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    pub fn notify(&self, title: &str, text: &str) {
        let mut data = self.data(NIF_INFO);
        copy_text(&mut data.szInfoTitle, title);
        copy_text(&mut data.szInfo, text);
        data.dwInfoFlags = NIIF_INFO;
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    fn data(&self, flags: NOTIFY_ICON_DATA_FLAGS) -> NOTIFYICONDATAW {
        let mut data: NOTIFYICONDATAW = unsafe { mem::zeroed() };
        data.cbSize = mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.panel;
        data.uID = ICON_ID;
        data.uFlags = flags;
        data
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data(0));
        }
    }
}

/// Interpreta a mensagem `WM_TRAY`.
pub fn event(wparam: usize, lparam: isize) -> Option<Event> {
    match (lparam & 0xffff) as u32 {
        NIN_SELECT | NIN_KEYSELECT => Some(Event::Open),
        WM_CONTEXTMENU => {
            let (x, y) = super::point_from(wparam as isize);
            Some(Event::Menu(POINT { x, y }))
        }
        _ => None,
    }
}

/// Mostra o menu e espera a escolha. Processa mensagens enquanto está aberto.
pub fn show_menu(owner: HWND, at: POINT, items: &[Item]) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu();
        for item in items {
            match item {
                Item::Separator => {
                    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
                }
                Item::Command {
                    id,
                    text,
                    checked,
                    default,
                } => {
                    let check = if *checked { MF_CHECKED } else { MF_UNCHECKED };
                    AppendMenuW(menu, MF_STRING | check, *id, wide(text).as_ptr());
                    if *default {
                        SetMenuDefaultItem(menu, *id as u32, 0);
                    }
                }
            }
        }
        // Sem o foco, o menu não fecharia ao clicar fora dele.
        SetForegroundWindow(owner);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN;
        let chosen = TrackPopupMenuEx(menu, flags, at.x, at.y, owner, ptr::null());
        DestroyMenu(menu);
        (chosen > 0).then_some(chosen as usize)
    }
}

/// Mensagem que o Explorer envia a todos quando (re)cria a barra de tarefas.
pub fn taskbar_created_message() -> u32 {
    unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }
}

/// Copia o texto para um campo de tamanho fixo, sempre terminado em zero.
fn copy_text(field: &mut [u16], text: &str) {
    let last = field.len() - 1;
    for (slot, unit) in field[..last].iter_mut().zip(text.encode_utf16()) {
        *slot = unit;
    }
}
