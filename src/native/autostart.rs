//! Início junto com o Windows, pela chave `Run` do usuário atual.

use std::{env, io, mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::*;

use super::{from_wide, wide};

/// Argumento que abre o programa direto na bandeja, sem mostrar o painel.
pub const TRAY_ARGUMENT: &str = "--tray";

const KEY: *const u16 = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: *const u16 = w!("Penumbra");

/// Só conta como ligado se a entrada aponta para este executável: se ele foi
/// movido, a entrada antiga não funciona mais.
pub fn is_enabled() -> bool {
    let mut buffer = [0u16; 1024];
    let mut size = mem::size_of_val(&buffer) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            buffer.as_mut_ptr() as _,
            &mut size,
        )
    };
    status == ERROR_SUCCESS
        && command().is_ok_and(|command| command.eq_ignore_ascii_case(&from_wide(&buffer)))
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let status = unsafe {
        if enabled {
            let command = wide(&command()?);
            let size = mem::size_of_val(command.as_slice()) as u32;
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                NAME,
                REG_SZ,
                command.as_ptr() as _,
                size,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, NAME)
        }
    };
    match status {
        ERROR_SUCCESS => Ok(()),
        ERROR_FILE_NOT_FOUND if !enabled => Ok(()),
        error => Err(io::Error::from_raw_os_error(error as i32)),
    }
}

fn command() -> io::Result<String> {
    Ok(format!(
        "\"{}\" {TRAY_ARGUMENT}",
        env::current_exe()?.display()
    ))
}
