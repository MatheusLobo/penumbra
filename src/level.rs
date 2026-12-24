//! Nível de escurecimento. Lógica pura, sem dependência do Windows.

use serde::{Deserialize, Serialize};

/// Porcentagem de escurecimento, sempre entre 0 e [`Level::MAX`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "u8", into = "u8")]
pub struct Level(u8);

impl From<u8> for Level {
    fn from(percent: u8) -> Self {
        Self::new(percent)
    }
}

impl From<Level> for u8 {
    fn from(level: Level) -> Self {
        level.0
    }
}

impl Level {
    /// Limite de segurança: a tela nunca fica totalmente preta.
    pub const MAX: u8 = 95;

    pub fn new(percent: u8) -> Self {
        Self(percent.min(Self::MAX))
    }

    pub fn percent(self) -> u8 {
        self.0
    }

    /// Converte para a opacidade da janela (0 a 255), arredondando.
    pub fn alpha(self) -> u8 {
        ((u16::from(self.0) * 255 + 50) / 100) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limita_ao_maximo_seguro() {
        assert_eq!(Level::new(100).percent(), Level::MAX);
        assert_eq!(Level::new(255).alpha(), Level::new(Level::MAX).alpha());
    }

    #[test]
    fn converte_porcentagem_em_opacidade() {
        assert_eq!(Level::new(0).alpha(), 0);
        assert_eq!(Level::new(40).alpha(), 102);
        assert_eq!(Level::new(95).alpha(), 242);
    }
}
