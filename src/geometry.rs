//! Retângulos em pixels físicos da área de trabalho. Lógica pura, sem Windows.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Parte de uma área que o mouse está tocando durante o ajuste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Inside,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Rect {
    /// Retângulo entre dois cantos opostos, em qualquer ordem.
    pub fn from_corners(a: (i32, i32), b: (i32, i32)) -> Self {
        Self {
            left: a.0.min(b.0),
            top: a.1.min(b.1),
            right: a.0.max(b.0),
            bottom: a.1.max(b.1),
        }
    }

    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    pub fn offset(&self, dx: i32, dy: i32) -> Self {
        Self {
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
        }
    }

    /// Move (e, se preciso, encolhe) para caber dentro de `bounds`.
    pub fn fitted_into(&self, bounds: &Rect) -> Self {
        let width = self.width().min(bounds.width());
        let height = self.height().min(bounds.height());
        let left = self.left.clamp(bounds.left, bounds.right - width);
        let top = self.top.clamp(bounds.top, bounds.bottom - height);
        Self {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    /// Descobre se o ponto está em uma borda (com `border` pixels) ou no meio.
    pub fn grip_at(&self, x: i32, y: i32, border: i32) -> Grip {
        let left = x < self.left + border;
        let right = x >= self.right - border;
        let top = y < self.top + border;
        let bottom = y >= self.bottom - border;
        match (left, right, top, bottom) {
            (true, _, true, _) => Grip::TopLeft,
            (_, true, true, _) => Grip::TopRight,
            (true, _, _, true) => Grip::BottomLeft,
            (_, true, _, true) => Grip::BottomRight,
            (true, ..) => Grip::Left,
            (_, true, ..) => Grip::Right,
            (_, _, true, _) => Grip::Top,
            (_, _, _, true) => Grip::Bottom,
            _ => Grip::Inside,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        left: -100,
        top: 50,
        right: 100,
        bottom: 150,
    };

    #[test]
    fn aceita_arraste_em_qualquer_direcao() {
        assert_eq!(Rect::from_corners((100, 150), (-100, 50)), AREA);
        assert_eq!(Rect::from_corners((-100, 150), (100, 50)), AREA);
        assert_eq!((AREA.width(), AREA.height()), (200, 100));
    }

    #[test]
    fn encostar_nao_e_sobrepor() {
        assert!(AREA.intersects(&AREA.offset(199, 0)));
        assert!(!AREA.intersects(&AREA.offset(200, 0)));
    }

    #[test]
    fn traz_area_perdida_de_volta() {
        let screen = Rect {
            left: 0,
            top: 0,
            right: 150,
            bottom: 1000,
        };
        let fitted = AREA.offset(5000, 5000).fitted_into(&screen);
        assert_eq!(
            fitted,
            Rect {
                left: 0,
                top: 900,
                right: 150,
                bottom: 1000
            }
        );
    }

    #[test]
    fn reconhece_bordas_e_cantos() {
        assert_eq!(AREA.grip_at(0, 100, 8), Grip::Inside);
        assert_eq!(AREA.grip_at(-100, 100, 8), Grip::Left);
        assert_eq!(AREA.grip_at(99, 149, 8), Grip::BottomRight);
        assert_eq!(AREA.grip_at(0, 50, 8), Grip::Top);
    }
}
