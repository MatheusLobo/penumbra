//! Ajustes para enxergar melhor, aplicados à tela inteira por uma matriz de
//! cores. Lógica pura, sem dependência do Windows.

use serde::{Deserialize, Serialize};

use crate::level::Level;

/// Matriz 5×5 em linhas, como o Windows espera: a cor `[r, g, b, a, 1]`, de 0
/// a 1, é uma linha multiplicada pela esquerda.
pub type Matrix = [f32; 25];

/// Ganho do contraste e da claridade com o controle em 100%.
const MAX_CONTRAST: f32 = 2.5;
const MAX_BRIGHTNESS: f32 = 2.0;
const MAX_SATURATION: f32 = 2.5;
/// Quanto sobra do verde e do azul com a luz quente em 100%.
const WARMEST: [f32; 3] = [1.0, 0.72, 0.3];
/// Peso de cada cor na claridade percebida (Rec. 709).
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// Um ajuste com intensidade, de 0 a 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Amount {
    pub enabled: bool,
    pub percent: u8,
}

impl Amount {
    const fn off(percent: u8) -> Self {
        Self {
            enabled: false,
            percent,
        }
    }

    /// De 0 a 1; um ajuste desligado vale 0.
    fn strength(self) -> f32 {
        if self.enabled {
            f32::from(self.percent.min(100)) / 100.0
        } else {
            0.0
        }
    }
}

/// A cor que a pessoa enxerga menos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeakColor {
    /// Protanopia.
    Red,
    /// Deuteranopia, o tipo mais comum.
    #[default]
    Green,
    /// Tritanopia.
    Blue,
}

impl WeakColor {
    pub const ALL: [Self; 3] = [Self::Red, Self::Green, Self::Blue];

    /// Como a pessoa vê cada cor (Machado, Oliveira e Fernandes, 2009).
    /// Cada linha é uma cor de saída.
    fn simulation(self) -> [[f32; 3]; 3] {
        match self {
            Self::Red => [
                [0.152286, 1.052583, -0.204868],
                [0.114503, 0.786281, 0.099216],
                [-0.003882, -0.048116, 1.051998],
            ],
            Self::Green => [
                [0.367322, 0.860646, -0.227968],
                [0.280085, 0.672501, 0.047413],
                [-0.011820, 0.042940, 0.968881],
            ],
            Self::Blue => [
                [1.255528, -0.076749, -0.178779],
                [-0.078411, 0.930809, 0.147602],
                [0.004733, 0.691367, 0.303900],
            ],
        }
    }

    /// Leva a diferença que a pessoa não vê para as cores que ela vê.
    fn correction(self) -> [[f32; 3]; 3] {
        let shift = match self {
            Self::Red | Self::Green => [[0.0, 0.0, 0.0], [0.7, 1.0, 0.0], [0.7, 0.0, 1.0]],
            Self::Blue => [[1.0, 0.0, 0.7], [0.0, 1.0, 0.7], [0.0, 0.0, 0.0]],
        };
        let seen = self.simulation();
        let same = |row: usize, column: usize| f32::from(u8::from(row == column));
        std::array::from_fn(|row| {
            std::array::from_fn(|column| {
                let moved: f32 = (0..3)
                    .map(|k| shift[row][k] * (same(k, column) - seen[k][column]))
                    .sum();
                same(row, column) + moved
            })
        })
    }
}

/// Tudo o que a aba "Enxergar melhor" controla.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vision {
    pub contrast: Amount,
    pub brightness: Amount,
    pub vivid: Amount,
    pub warm: Amount,
    pub color_blind: bool,
    pub weak_color: WeakColor,
    pub invert: bool,
    pub gray: bool,
}

impl Default for Vision {
    fn default() -> Self {
        Self {
            contrast: Amount::off(30),
            brightness: Amount::off(30),
            vivid: Amount::off(40),
            warm: Amount::off(40),
            color_blind: false,
            weak_color: WeakColor::default(),
            invert: false,
            gray: false,
        }
    }
}

impl Vision {
    /// A matriz de todos os ajustes ligados, ou `None` se nada muda.
    pub fn matrix(&self) -> Option<Matrix> {
        let mut matrix = identity();
        if self.color_blind {
            matrix = then(matrix, from_rows(self.weak_color.correction()));
        }
        let saturation = if self.gray {
            0.0
        } else {
            1.0 + self.vivid.strength() * (MAX_SATURATION - 1.0)
        };
        matrix = then(matrix, saturate(saturation));
        // A inversão mantém os matizes (um link azul continua azul): troca só
        // o claro pelo escuro.
        let tone = Tone::before_inversion(self);
        matrix = then(matrix, scale([tone.gain; 3], tone.offset));
        if self.invert {
            matrix = then(matrix, invert_lightness());
        }
        let warm = self.warm.strength();
        matrix = then(matrix, scale(WARMEST.map(|w| 1.0 - warm * (1.0 - w)), 0.0));
        (matrix != identity()).then_some(matrix)
    }

    pub fn tone(&self) -> Tone {
        let tone = Tone::before_inversion(self);
        if self.invert {
            Tone {
                gain: -tone.gain,
                offset: 1.0 - tone.offset,
            }
        } else {
            tone
        }
    }
}

/// O que os ajustes fazem com os cinzas: `saída = ganho × entrada + offset`.
///
/// O Windows aplica a matriz por cima dos filtros escuros. Sem compensar, o
/// contraste apagaria uma tela já escurecida, e a inversão a clarearia.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    gain: f32,
    offset: f32,
}

impl Tone {
    pub const NEUTRAL: Self = Self {
        gain: 1.0,
        offset: 0.0,
    };

    fn before_inversion(vision: &Vision) -> Self {
        let brightness = 1.0 + vision.brightness.strength() * (MAX_BRIGHTNESS - 1.0);
        let contrast = 1.0 + vision.contrast.strength() * (MAX_CONTRAST - 1.0);
        Self {
            gain: contrast * brightness,
            offset: (1.0 - contrast) / 2.0,
        }
    }

    pub fn is_inverted(self) -> bool {
        self.gain < 0.0
    }

    /// Opacidade do filtro para que o ponto mais claro da tela, depois da
    /// matriz, fique com o escurecimento pedido. O filtro é preto, ou branco
    /// quando as cores estão invertidas.
    pub fn overlay_alpha(self, level: Level) -> u8 {
        if level.percent() == 0 {
            return 0;
        }
        let wanted = 1.0 - f32::from(level.percent()) / 100.0;
        let input = (wanted - self.offset) / self.gain;
        let opacity = if self.is_inverted() {
            input
        } else {
            1.0 - input
        };
        (opacity * 255.0).round().clamp(1.0, 254.0) as u8
    }
}

fn identity() -> Matrix {
    scale([1.0; 3], 0.0)
}

/// Multiplica cada cor e soma o mesmo valor a todas.
fn scale(factors: [f32; 3], offset: f32) -> Matrix {
    let mut matrix = [0.0; 25];
    for (i, factor) in factors.into_iter().enumerate() {
        matrix[i * 6] = factor;
        matrix[20 + i] = offset;
    }
    matrix[18] = 1.0;
    matrix[24] = 1.0;
    matrix
}

/// Converte de "uma linha por cor de saída" para o formato do Windows.
fn from_rows(rows: [[f32; 3]; 3]) -> Matrix {
    let mut matrix = identity();
    for (output, row) in rows.iter().enumerate() {
        for (input, value) in row.iter().enumerate() {
            matrix[input * 5 + output] = *value;
        }
    }
    matrix
}

/// 0 deixa em tons de cinza, 1 não muda nada e mais que 1 realça as cores.
fn saturate(amount: f32) -> Matrix {
    let mut rows = [LUMA.map(|weight| weight * (1.0 - amount)); 3];
    for (i, row) in rows.iter_mut().enumerate() {
        row[i] += amount;
    }
    if amount == 1.0 {
        return identity();
    }
    from_rows(rows)
}

fn invert_lightness() -> Matrix {
    let (same, other) = (1.0 / 3.0, -2.0 / 3.0);
    let mut matrix = from_rows([
        [same, other, other],
        [other, same, other],
        [other, other, same],
    ]);
    matrix[20..23].fill(1.0);
    matrix
}

/// Aplica `first` e depois `second`.
fn then(first: Matrix, second: Matrix) -> Matrix {
    std::array::from_fn(|i| {
        (0..5)
            .map(|k| first[i / 5 * 5 + k] * second[k * 5 + i % 5])
            .sum()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [f32; 3] = [1.0; 3];
    const BLACK: [f32; 3] = [0.0; 3];

    fn on(percent: u8) -> Amount {
        Amount {
            enabled: true,
            percent,
        }
    }

    /// A cor que chega à tela, como o Windows a calcula.
    fn see(vision: &Vision, color: [f32; 3]) -> [f32; 3] {
        let matrix = vision.matrix().unwrap_or_else(identity);
        let input = [color[0], color[1], color[2], 1.0, 1.0];
        std::array::from_fn(|output| {
            let sum: f32 = (0..5).map(|i| input[i] * matrix[i * 5 + output]).sum();
            sum.clamp(0.0, 1.0)
        })
    }

    #[track_caller]
    fn assert_close(a: [f32; 3], b: [f32; 3]) {
        assert!(
            a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.005),
            "{a:?} != {b:?}"
        );
    }

    fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
        a.iter()
            .zip(b)
            .map(|(a, b)| (a - b) * (a - b))
            .sum::<f32>()
            .sqrt()
    }

    #[test]
    fn nada_ligado_nao_muda_a_tela() {
        assert_eq!(Vision::default().matrix(), None);
        let zero = Vision {
            contrast: on(0),
            brightness: on(0),
            vivid: on(0),
            warm: on(0),
            ..Vision::default()
        };
        assert_eq!(zero.matrix(), None);
        assert_eq!(zero.tone(), Tone::NEUTRAL);
    }

    #[test]
    fn contraste_afasta_claro_e_escuro() {
        let vision = Vision {
            contrast: on(50),
            ..Vision::default()
        };
        assert_close(see(&vision, WHITE), WHITE);
        assert_close(see(&vision, BLACK), BLACK);
        assert!(see(&vision, [0.4; 3])[0] < 0.4);
        assert!(see(&vision, [0.6; 3])[0] > 0.6);
    }

    #[test]
    fn inverter_troca_o_claro_e_mantem_o_matiz() {
        let vision = Vision {
            invert: true,
            ..Vision::default()
        };
        assert_close(see(&vision, WHITE), BLACK);
        assert_close(see(&vision, BLACK), WHITE);
        let [r, g, b] = see(&vision, [0.0, 0.2, 0.6]);
        assert!(b > g && g > r, "azul escuro deve virar azul claro");
    }

    #[test]
    fn cinza_iguala_as_cores_e_luz_quente_tira_azul() {
        let gray = Vision {
            gray: true,
            vivid: on(100),
            ..Vision::default()
        };
        let [r, g, b] = see(&gray, [0.9, 0.3, 0.1]);
        assert_close([r, g, b], [r; 3]);
        let warm = Vision {
            warm: on(100),
            ..Vision::default()
        };
        assert_close(see(&warm, WHITE), WARMEST);
    }

    #[test]
    fn daltonismo_separa_cores_que_se_confundem() {
        // Pares que quase não se distinguem com cada tipo.
        for (weak_color, a, b) in [
            (WeakColor::Red, [0.7, 0.3, 0.3], [0.3, 0.36, 0.3]),
            (WeakColor::Green, [0.7, 0.3, 0.3], [0.45, 0.4, 0.3]),
            (WeakColor::Blue, [0.4, 0.5, 0.7], [0.4, 0.6, 0.45]),
        ] {
            let vision = Vision {
                color_blind: true,
                weak_color,
                ..Vision::default()
            };
            let seen = |color: [f32; 3]| {
                weak_color
                    .simulation()
                    .map(|row| row.iter().zip(color).map(|(m, c)| m * c).sum())
            };
            let before = distance(seen(a), seen(b));
            let after = distance(seen(see(&vision, a)), seen(see(&vision, b)));
            assert!(after > before * 1.2, "{weak_color:?}: {before} -> {after}");
            assert_close(see(&vision, [0.5; 3]), [0.5; 3]);
        }
    }

    #[test]
    fn sem_ajustes_o_escurecimento_e_o_de_sempre() {
        for percent in 0..=Level::MAX {
            let level = Level::new(percent);
            assert_eq!(Tone::NEUTRAL.overlay_alpha(level), level.alpha());
        }
    }

    /// O branco escurecido em `d`% precisa chegar à tela com `100 - d`%, com
    /// qualquer combinação: a tela nunca fica preta.
    #[test]
    fn escurecimento_combina_com_os_ajustes() {
        for contrast in [0, 30, 100] {
            for brightness in [0, 30, 100] {
                for invert in [false, true] {
                    for percent in [5, 30, 70, 95] {
                        let vision = Vision {
                            contrast: on(contrast),
                            brightness: on(brightness),
                            invert,
                            ..Vision::default()
                        };
                        let tone = vision.tone();
                        let alpha = f32::from(tone.overlay_alpha(Level::new(percent))) / 255.0;
                        // O fundo mais claro da pessoa, visto através do filtro.
                        let through = if invert { alpha } else { 1.0 - alpha };
                        let out = see(&vision, [through; 3])[0];
                        let wanted = 1.0 - f32::from(percent) / 100.0;
                        assert!(
                            (out - wanted).abs() < 0.02,
                            "{vision:?} {percent}%: {out} != {wanted}"
                        );
                    }
                }
            }
        }
    }
}
