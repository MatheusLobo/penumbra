//! Controles da aba "Enxergar melhor".

use std::io;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;

use super::panel::{
    button, card_top, scaled, set_choice, set_switch, slider, slider_position, CARD_GAP,
    CARD_HEIGHT, GAP, MARGIN, NAME_LEFT, SWITCH_HEIGHT, SWITCH_WIDTH, WIDTH,
};
use super::texts;
use super::theme::{self, Fonts, Look};
use crate::geometry::Rect;
use crate::vision::{Amount, Vision, WeakColor};

/// Os comandos desta aba vão de `FIRST_ID` a `LAST_ID`.
const FIRST_ID: usize = 20;
const LAST_ID: usize = FIRST_CHOICE_ID + WeakColor::ALL.len() - 1;
const FIRST_CHOICE_ID: usize = FIRST_ID + SWITCHES;

const VIVID: usize = 2;
const SLIDERS: usize = 4;
const COLOR_BLIND: usize = 4;
const INVERT: usize = 5;
const GRAY: usize = 6;
const SWITCHES: usize = 7;

/// Linhas de cartões; a última tem dois cartões lado a lado.
pub const CARD_ROWS: usize = 6;
const HALF_CARD: i32 = (WIDTH - 2 * MARGIN - CARD_GAP) / 2;

const RIGHT: i32 = WIDTH - MARGIN - 14;
const PERCENT_WIDTH: i32 = 48;
const SLIDER_WIDTH: i32 = 230;
const SLIDER_LEFT: i32 = RIGHT - PERCENT_WIDTH - GAP - SLIDER_WIDTH;
const CHOICE_WIDTH: i32 = 90;
const CHOICE_HEIGHT: i32 = 30;

pub struct VisionTab {
    switches: [HWND; SWITCHES],
    sliders: [HWND; SLIDERS],
    choices: [HWND; WeakColor::ALL.len()],
}

impl VisionTab {
    pub fn new(panel: HWND, vision: &Vision) -> io::Result<Self> {
        let null = std::ptr::null_mut();
        let mut tab = Self {
            switches: [null; SWITCHES],
            sliders: [null; SLIDERS],
            choices: [null; WeakColor::ALL.len()],
        };
        // A ordem de criação é a ordem da tecla Tab.
        for index in 0..SWITCHES {
            let (name, _) = labels(index);
            tab.switches[index] = button(panel, name, FIRST_ID + index, Look::SwitchOff)?;
            if index < SLIDERS {
                tab.sliders[index] = slider(panel, name, 100, amounts(vision)[index].percent)?;
            }
            if index == COLOR_BLIND {
                for (choice, control) in tab.choices.iter_mut().enumerate() {
                    let name = texts().weak_colors[choice];
                    *control = button(panel, name, FIRST_CHOICE_ID + choice, Look::OnCard)?;
                }
            }
        }
        Ok(tab)
    }

    pub fn controls(&self) -> impl Iterator<Item = HWND> + '_ {
        self.switches
            .iter()
            .chain(&self.sliders)
            .chain(&self.choices)
            .copied()
    }

    pub fn sliders(&self) -> impl Iterator<Item = HWND> + '_ {
        self.sliders.iter().copied()
    }

    pub fn layout(&self, place: &dyn Fn(HWND, i32, i32, i32, i32)) {
        for (index, &switch) in self.switches.iter().enumerate() {
            let (left, top) = corner(index);
            let y = top + (CARD_HEIGHT - SWITCH_HEIGHT) / 2;
            place(switch, left + 14, y, SWITCH_WIDTH, SWITCH_HEIGHT);
        }
        for (index, &slider) in self.sliders.iter().enumerate() {
            let y = card_top(index) + (CARD_HEIGHT - 30) / 2;
            place(slider, SLIDER_LEFT, y, SLIDER_WIDTH, 30);
        }
        for (index, &choice) in self.choices.iter().enumerate() {
            let from_right = (self.choices.len() - index) as i32;
            let x = RIGHT + GAP - from_right * (CHOICE_WIDTH + GAP);
            let y = card_top(COLOR_BLIND) + (CARD_HEIGHT - CHOICE_HEIGHT) / 2;
            place(choice, x, y, CHOICE_WIDTH, CHOICE_HEIGHT);
        }
    }

    pub fn refresh(&self, vision: &Vision, paused: bool) {
        for (index, &switch) in self.switches.iter().enumerate() {
            let look = match (is_on(vision, index), paused) {
                (false, _) => Look::SwitchOff,
                (true, false) => Look::SwitchOn,
                (true, true) => Look::SwitchPaused,
            };
            set_switch(switch, labels(index).0, look);
        }
        for (index, &choice) in self.choices.iter().enumerate() {
            let selected = WeakColor::ALL[index] == vision.weak_color;
            let look = match (selected, vision.color_blind && !paused) {
                (false, _) => Look::OnCard,
                (true, true) => Look::ChoiceOn,
                (true, false) => Look::ChoiceKept,
            };
            set_choice(choice, texts().weak_colors[index], selected, look);
        }
    }

    /// Muda `vision` conforme o botão. Devolve falso se ele não é desta aba.
    pub fn run_command(&self, id: usize, vision: &mut Vision, paused: bool) -> bool {
        if !(FIRST_ID..=LAST_ID).contains(&id) {
            return false;
        }
        if let Some(choice) = id.checked_sub(FIRST_CHOICE_ID) {
            vision.weak_color = WeakColor::ALL[choice];
            vision.color_blind = true;
            return true;
        }
        let index = id - FIRST_ID;
        // Como nos filtros: com tudo pausado, clicar retoma em vez de desligar.
        let on = paused || !is_on(vision, index);
        match index {
            COLOR_BLIND => vision.color_blind = on,
            INVERT => vision.invert = on,
            GRAY => vision.gray = on,
            _ => amounts_mut(vision)[index].enabled = on,
        }
        // Em tons de cinza não há cores para avivar: vale a última escolha.
        if on && index == GRAY {
            vision.vivid.enabled = false;
        } else if on && index == VIVID {
            vision.gray = false;
        }
        true
    }

    /// Muda `vision` conforme o slider. Devolve falso se ele não é desta aba.
    pub fn slider_moved(&self, slider: HWND, vision: &mut Vision) -> bool {
        let Some(index) = self.sliders.iter().position(|&known| known == slider) else {
            return false;
        };
        *amounts_mut(vision)[index] = Amount {
            enabled: true,
            percent: slider_position(slider),
        };
        if index == VIVID {
            vision.gray = false;
        }
        true
    }

    pub unsafe fn paint(&self, dc: HDC, dpi: i32, fonts: &Fonts, vision: &Vision, paused: bool) {
        for index in 0..SWITCHES {
            let (left, top) = corner(index);
            let (name, detail) = labels(index);
            let half = index >= INVERT;
            let width = if half { HALF_CARD } else { WIDTH - 2 * MARGIN };
            let card = scaled(dpi, left, top, width, CARD_HEIGHT);
            let text_left = left + NAME_LEFT - MARGIN;
            let text_right = if half {
                left + width - 8
            } else {
                SLIDER_LEFT - GAP
            };
            let text_width = text_right - text_left;
            theme::card(
                dc,
                fonts,
                dpi,
                card,
                (text_left, top, text_width),
                name,
                detail,
            );
            if index < SLIDERS {
                let amount = amounts(vision)[index];
                let color = if amount.enabled && !paused {
                    theme::TEXT
                } else {
                    theme::MUTED
                };
                let area: Rect =
                    scaled(dpi, RIGHT - PERCENT_WIDTH, top, PERCENT_WIDTH, CARD_HEIGHT);
                let value = format!("{}%", amount.percent);
                theme::text(dc, fonts.strong, color, &value, area, DT_RIGHT);
            }
        }
    }
}

/// Os ajustes com slider, na ordem em que aparecem.
fn amounts(vision: &Vision) -> [Amount; SLIDERS] {
    [
        vision.contrast,
        vision.brightness,
        vision.vivid,
        vision.warm,
    ]
}

fn amounts_mut(vision: &mut Vision) -> [&mut Amount; SLIDERS] {
    [
        &mut vision.contrast,
        &mut vision.brightness,
        &mut vision.vivid,
        &mut vision.warm,
    ]
}

fn is_on(vision: &Vision, index: usize) -> bool {
    match index {
        COLOR_BLIND => vision.color_blind,
        INVERT => vision.invert,
        GRAY => vision.gray,
        _ => amounts(vision)[index].enabled,
    }
}

/// Nome e explicação de cada cartão.
fn labels(index: usize) -> (&'static str, &'static str) {
    texts().vision[index]
}

/// Canto superior esquerdo do cartão.
fn corner(index: usize) -> (i32, i32) {
    if index == GRAY {
        (MARGIN + HALF_CARD + CARD_GAP, card_top(INVERT))
    } else {
        (MARGIN, card_top(index))
    }
}
