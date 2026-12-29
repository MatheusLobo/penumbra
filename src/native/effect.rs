//! Matriz de cores na tela inteira, pela API de Ampliação do Windows.
//!
//! O próprio Windows aplica as cores ao montar a imagem: nenhuma captura da
//! tela, e nenhum trabalho do Penumbra a cada quadro. O efeito some sozinho
//! quando o programa termina, mesmo se ele travar.

use std::{io, mem};

use windows_sys::core::BOOL;
use windows_sys::w;
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

use crate::vision::Matrix;

type Simple = unsafe extern "system" fn() -> BOOL;
type SetEffect = unsafe extern "system" fn(*const Matrix) -> BOOL;

/// A biblioteca só fica na memória enquanto algum ajuste está ligado.
struct Library {
    module: HMODULE,
    set_effect: SetEffect,
    uninitialize: Simple,
}

impl Library {
    fn load() -> io::Result<Self> {
        unsafe {
            let module = LoadLibraryExW(
                w!("magnification.dll"),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            );
            if module.is_null() {
                return Err(io::Error::last_os_error());
            }
            let functions = (
                GetProcAddress(module, c"MagInitialize".as_ptr() as _),
                GetProcAddress(module, c"MagSetFullscreenColorEffect".as_ptr() as _),
                GetProcAddress(module, c"MagUninitialize".as_ptr() as _),
            );
            let (Some(initialize), Some(set_effect), Some(uninitialize)) = functions else {
                let error = io::Error::last_os_error();
                FreeLibrary(module);
                return Err(error);
            };
            // As assinaturas são as de `magnification.h`.
            let initialize: Simple = mem::transmute(initialize);
            if initialize() == 0 {
                let error = io::Error::last_os_error();
                FreeLibrary(module);
                return Err(error);
            }
            Ok(Self {
                module,
                set_effect: mem::transmute::<unsafe extern "system" fn() -> isize, SetEffect>(
                    set_effect,
                ),
                uninitialize: mem::transmute::<unsafe extern "system" fn() -> isize, Simple>(
                    uninitialize,
                ),
            })
        }
    }

    fn set(&self, matrix: &Matrix) -> io::Result<()> {
        if unsafe { (self.set_effect)(matrix) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // Devolve as cores normais antes de soltar a biblioteca.
        let mut normal: Matrix = [0.0; 25];
        for i in 0..5 {
            normal[i * 6] = 1.0;
        }
        let _ = self.set(&normal);
        unsafe {
            (self.uninitialize)();
            FreeLibrary(self.module);
        }
    }
}

/// O efeito em uso. Ao ser liberado, a tela volta às cores normais.
#[derive(Default)]
pub struct ScreenEffect {
    library: Option<Library>,
    current: Option<Matrix>,
}

impl ScreenEffect {
    /// Aplica a matriz, ou devolve as cores normais com `None`.
    pub fn apply(&mut self, matrix: Option<Matrix>) -> io::Result<()> {
        if matrix == self.current {
            return Ok(());
        }
        self.current = None;
        let Some(matrix) = matrix else {
            self.library = None;
            return Ok(());
        };
        let library = match self.library.take() {
            Some(library) => library,
            None => Library::load()?,
        };
        library.set(&matrix)?;
        self.library = Some(library);
        self.current = Some(matrix);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vision::Vision;

    /// Usa a API de verdade: o Windows precisa aceitar e guardar a matriz.
    #[test]
    fn windows_aceita_a_matriz() {
        let vision = Vision {
            invert: true,
            ..Vision::default()
        };
        let matrix = vision.matrix().unwrap();
        let mut effect = ScreenEffect::default();
        effect.apply(Some(matrix)).unwrap();

        let mut stored: Matrix = [0.0; 25];
        unsafe {
            let module = effect.library.as_ref().unwrap().module;
            let get = GetProcAddress(module, c"MagGetFullscreenColorEffect".as_ptr() as _);
            let get: unsafe extern "system" fn(*mut Matrix) -> BOOL = mem::transmute(get.unwrap());
            assert_ne!(get(&mut stored), 0);
        }
        assert_eq!(stored, matrix);

        effect.apply(None).unwrap();
        assert!(effect.library.is_none());
    }
}
