//! Cores e desenho dos controles do painel.

use std::{mem, ptr};

use windows_sys::Win32::Foundation::{COLORREF, HWND, RECT};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::from_wide;
use crate::geometry::Rect;

pub const BACKGROUND: COLORREF = rgb(0x1e, 0x1e, 0x26);
pub const CARD: COLORREF = rgb(0x2b, 0x2b, 0x36);
pub const TEXT: COLORREF = rgb(0xf4, 0xf4, 0xf6);
pub const MUTED: COLORREF = rgb(0xb0, 0xb0, 0xbe);
const ACCENT: COLORREF = rgb(0xff, 0xc4, 0x5c);
const ACCENT_TEXT: COLORREF = rgb(0x22, 0x1c, 0x10);
const NEUTRAL: COLORREF = rgb(0x44, 0x44, 0x54);
const DISABLED_TEXT: COLORREF = rgb(0x80, 0x80, 0x8c);

/// Aparência de um botão, guardada no `GWLP_USERDATA` dele. Assim desenhar
/// não depende do estado do painel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Primary = 1,
    Secondary,
    /// Botão secundário em cima de um cartão.
    OnCard,
    SwitchOff,
    SwitchOn,
    /// Ligado, mas sem efeito enquanto os filtros estão pausados.
    SwitchPaused,
    Tab,
    TabSelected,
    /// Opção escolhida e em uso, em cima de um cartão.
    ChoiceOn,
    /// Opção escolhida, mas com o ajuste desligado ou pausado.
    ChoiceKept,
}

pub fn set_look(button: HWND, look: Look) {
    unsafe {
        if GetWindowLongPtrW(button, GWLP_USERDATA) != look as isize {
            SetWindowLongPtrW(button, GWLP_USERDATA, look as isize);
            InvalidateRect(button, ptr::null(), 0);
        }
    }
}

pub struct Fonts {
    pub strong: HFONT,
    pub normal: HFONT,
}

impl Fonts {
    /// Variações da fonte do sistema para o DPI indicado.
    pub fn new(dpi: u32) -> Self {
        unsafe {
            let mut metrics: NONCLIENTMETRICSW = mem::zeroed();
            metrics.cbSize = mem::size_of::<NONCLIENTMETRICSW>() as u32;
            SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS,
                metrics.cbSize,
                &mut metrics as *mut _ as _,
                0,
                dpi,
            );
            let make = |height: i32, weight: u32| {
                let mut font = metrics.lfMessageFont;
                font.lfHeight = -(height * dpi as i32 / 96);
                font.lfWeight = weight as i32;
                CreateFontIndirectW(&font)
            };
            Self {
                strong: make(14, FW_SEMIBOLD),
                normal: make(13, FW_NORMAL),
            }
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        for font in [self.strong, self.normal] {
            unsafe {
                DeleteObject(font);
            }
        }
    }
}

/// Barra de título escura. Versões antigas do Windows 10 ignoram o pedido.
pub fn use_dark_title_bar(hwnd: HWND) {
    let on: i32 = 1;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &on as *const _ as _,
            mem::size_of::<i32>() as u32,
        );
    }
}

pub unsafe fn fill(dc: HDC, area: Rect, color: COLORREF) {
    SetDCBrushColor(dc, color);
    FillRect(dc, &area.into(), GetStockObject(DC_BRUSH));
}

pub unsafe fn text(
    dc: HDC,
    font: HFONT,
    color: COLORREF,
    text: &str,
    area: Rect,
    format: DRAW_TEXT_FORMAT,
) {
    let previous = SelectObject(dc, font);
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT as i32);
    let text = super::wide(text);
    let format = format | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX;
    DrawTextW(dc, text.as_ptr(), -1, &mut area.into(), format);
    SelectObject(dc, previous);
}

/// Retângulo de cantos arredondados com borda suavizada. O GDI não suaviza
/// bordas, então os pixels dos cantos são misturados com `behind` aqui.
pub unsafe fn rounded(dc: HDC, area: Rect, radius: i32, color: COLORREF, behind: COLORREF) {
    let radius = radius.min(area.width() / 2).min(area.height() / 2).max(0);
    fill(
        dc,
        Rect {
            left: area.left + radius,
            right: area.right - radius,
            ..area
        },
        color,
    );
    fill(
        dc,
        Rect {
            top: area.top + radius,
            bottom: area.bottom - radius,
            ..area
        },
        color,
    );
    for y in 0..radius {
        for x in 0..radius {
            let pixel = blend(behind, color, corner_coverage(x, y, radius));
            for px in [area.left + x, area.right - 1 - x] {
                for py in [area.top + y, area.bottom - 1 - y] {
                    SetPixelV(dc, px, py, pixel);
                }
            }
        }
    }
}

/// Cartão com nome e explicação. `text_place` é a esquerda do texto, o topo do
/// cartão e a largura do texto, em pixels de 96 DPI.
pub unsafe fn card(
    dc: HDC,
    fonts: &Fonts,
    dpi: i32,
    area: Rect,
    text_place: (i32, i32, i32),
    name: &str,
    detail: &str,
) {
    rounded(dc, area, 10 * dpi / 96, CARD, BACKGROUND);
    let (left, top, width) = text_place;
    let line = |y, height| super::panel::scaled(dpi, left, top + y, width, height);
    text(dc, fonts.strong, TEXT, name, line(5, 20), DT_LEFT);
    text(dc, fonts.normal, MUTED, detail, line(25, 18), DT_LEFT);
}

/// Desenha um botão ou interruptor (`WM_DRAWITEM`).
pub unsafe fn draw_button(item: &DRAWITEMSTRUCT) {
    let dc = item.hDC;
    let area = Rect::from(item.rcItem);
    let look = GetWindowLongPtrW(item.hwndItem, GWLP_USERDATA);
    let is = |other: Look| look == other as isize;
    let switch = is(Look::SwitchOff) || is(Look::SwitchOn) || is(Look::SwitchPaused);
    let choice = is(Look::ChoiceOn) || is(Look::ChoiceKept);
    let tab = is(Look::Tab) || is(Look::TabSelected);
    let on_card = switch || choice || is(Look::OnCard);
    let behind = if on_card { CARD } else { BACKGROUND };
    let pressed = item.itemState & ODS_SELECTED != 0;
    let disabled = item.itemState & ODS_DISABLED != 0;
    let focused = item.itemState & ODS_FOCUS != 0 && item.itemState & ODS_NOFOCUSRECT == 0;

    fill(dc, area, behind);
    let round = |inset: i32| {
        if switch {
            area.height()
        } else {
            12 - inset
        }
    };
    let mut face = area;
    if focused {
        rounded(dc, area, round(0), TEXT, behind);
        face = inset(face, 2);
        rounded(dc, face, round(2), behind, TEXT);
        face = inset(face, 1);
    }
    let accent = (is(Look::Primary) || is(Look::SwitchOn) || is(Look::ChoiceOn)) && !disabled;
    let base = if accent {
        ACCENT
    } else if is(Look::Tab) {
        BACKGROUND
    } else {
        NEUTRAL
    };
    let color = if pressed {
        blend(base, behind, 64)
    } else {
        base
    };
    rounded(dc, face, round(3), color, behind);

    if switch {
        let size = face.height() - 6;
        let left = if !is(Look::SwitchOff) {
            face.right - 3 - size
        } else {
            face.left + 3
        };
        let top = face.top + 3;
        let knob = Rect {
            left,
            top,
            right: left + size,
            bottom: top + size,
        };
        rounded(
            dc,
            knob,
            size,
            if accent { ACCENT_TEXT } else { TEXT },
            color,
        );
        return;
    }
    if is(Look::TabSelected) {
        let line = Rect {
            left: face.left + face.width() / 4,
            right: face.right - face.width() / 4,
            top: face.bottom - (face.height() / 11).max(2),
            ..face
        };
        fill(dc, line, ACCENT);
    }
    let mut label = [0u16; 64];
    GetWindowTextW(item.hwndItem, label.as_mut_ptr(), label.len() as i32);
    let ink = match (accent, disabled) {
        (true, _) => ACCENT_TEXT,
        (_, true) => DISABLED_TEXT,
        _ if is(Look::ChoiceKept) => ACCENT,
        _ if is(Look::Tab) => MUTED,
        _ => TEXT,
    };
    let font = SendMessageW(item.hwndItem, WM_GETFONT, 0, 0) as HFONT;
    let label = from_wide(&label);
    // Depois dos dois-pontos vem o estado, só para leitores de tela.
    let shown = match label.split_once(": ") {
        Some((name, _)) if tab || choice || is(Look::OnCard) => name,
        _ => &label,
    };
    text(dc, font, ink, shown, area, DT_CENTER);
}

/// Desenha o trilho e o marcador do slider (`NM_CUSTOMDRAW`).
pub unsafe fn draw_slider(draw: &NMCUSTOMDRAW) -> u32 {
    if draw.dwDrawStage == CDDS_PREPAINT {
        return CDRF_NOTIFYITEMDRAW;
    }
    if draw.dwDrawStage != CDDS_ITEMPREPAINT {
        return CDRF_DODEFAULT;
    }
    let mut thumb: RECT = mem::zeroed();
    SendMessageW(
        draw.hdr.hwndFrom,
        TBM_GETTHUMBRECT,
        0,
        &mut thumb as *mut _ as _,
    );
    let thumb = Rect::from(thumb);
    match draw.dwItemSpec as u32 {
        TBCD_CHANNEL => {
            let mut track = Rect::from(draw.rc);
            let middle = (thumb.top + thumb.bottom) / 2;
            let half = (thumb.height() / 8).max(2);
            (track.top, track.bottom) = (middle - half, middle + half);
            rounded(draw.hdc, track, half, NEUTRAL, CARD);
            track.right = (thumb.left + thumb.right) / 2;
            rounded(draw.hdc, track, half, ACCENT, CARD);
        }
        TBCD_THUMB => rounded(draw.hdc, thumb, thumb.width(), TEXT, CARD),
        _ => return CDRF_DODEFAULT,
    }
    CDRF_SKIPDEFAULT
}

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

fn inset(area: Rect, by: i32) -> Rect {
    Rect {
        left: area.left + by,
        top: area.top + by,
        right: area.right - by,
        bottom: area.bottom - by,
    }
}

/// Mistura duas cores; `amount` vai de 0 (`from`) a 255 (`to`).
fn blend(from: COLORREF, to: COLORREF, amount: u32) -> COLORREF {
    [0, 8, 16].iter().fold(0, |color, &shift| {
        let (a, b) = (from >> shift & 0xff, to >> shift & 0xff);
        color | ((a * (255 - amount) + b * amount + 127) / 255) << shift
    })
}

/// Quanto do pixel (0 a 255) fica dentro do canto superior esquerdo.
fn corner_coverage(x: i32, y: i32, radius: i32) -> u32 {
    let dx = (radius - x) as f32 - 0.5;
    let dy = (radius - y) as f32 - 0.5;
    let inside = radius as f32 + 0.5 - (dx * dx + dy * dy).sqrt();
    (inside.clamp(0.0, 1.0) * 255.0) as u32
}
