//! Painel de controle: uma linha por monitor e por área desenhada.
//! Fechar esta janela encerra o programa e remove todos os filtros.

use std::{io, mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::SystemServices::SS_CENTERIMAGE;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::monitors::{self, Monitor};
use super::overlay::{Overlay, WM_OVERLAY_DONE, WM_OVERLAY_MOVED};
use super::{created, module_instance, register, selector, wide};
use crate::geometry::Rect;
use crate::level::Level;

const CLASS_NAME: *const u16 = w!("Penumbra.Panel");
const STYLE: WINDOW_STYLE = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

/// Não existe no `windows-sys`; em `commctrl.h` é exatamente `WM_USER`.
const TBM_GETPOS: u32 = WM_USER;

/// Comando de um botão, adiado para depois que o clique termina: assim uma
/// linha pode destruir o próprio botão com segurança.
const WM_RUN_COMMAND: u32 = WM_APP + 10;

const MAX_AREAS: usize = 8;
const MONITOR_LEVEL: u8 = 40;
const AREA_LEVEL: u8 = 60;

// Medidas em pixels de 96 DPI; são escaladas para o DPI do monitor.
const MARGIN: i32 = 14;
const GAP: i32 = 8;
const ROW_HEIGHT: i32 = 36;
const NAME_WIDTH: i32 = 220;
const SLIDER_WIDTH: i32 = 190;
const PERCENT_WIDTH: i32 = 40;
const BUTTON_WIDTH: i32 = 76;
const BUTTON_HEIGHT: i32 = 26;
const WIDTH: i32 =
    2 * MARGIN + NAME_WIDTH + SLIDER_WIDTH + PERCENT_WIDTH + 2 * BUTTON_WIDTH + 4 * GAP;

const ID_NEW_AREA: usize = 10;
const FIRST_ROW_ID: usize = 100;
const IDS_PER_ROW: usize = 10;
const ID_ENABLED: usize = 0;
const ID_ADJUST: usize = 1;
const ID_REMOVE: usize = 2;

enum Target {
    Monitor { device: Vec<u16> },
    Area,
}

/// Um filtro e os controles que mandam nele.
struct Row {
    target: Target,
    overlay: Overlay,
    enabled: bool,
    level: Level,
    editing: bool,
    checkbox: HWND,
    slider: HWND,
    percent: HWND,
    /// Botões Ajustar e Remover, só nas áreas.
    buttons: Option<(HWND, HWND)>,
}

/// Dados da janela, guardados em `GWLP_USERDATA` até `WM_NCDESTROY`.
struct State {
    hwnd: HWND,
    /// Monitores primeiro, áreas depois. Em caso de sobreposição, vale a
    /// última linha ligada.
    rows: Vec<Row>,
    new_area: HWND,
    hint: HWND,
    font: HFONT,
    next_area_number: u32,
}

pub fn open() -> io::Result<HWND> {
    unsafe {
        let controls = INITCOMMONCONTROLSEX {
            dwSize: mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        };
        InitCommonControlsEx(&controls);

        let mut class: WNDCLASSW = mem::zeroed();
        class.lpfnWndProc = Some(window_proc);
        class.hInstance = module_instance();
        class.hCursor = LoadCursorW(ptr::null_mut(), IDC_ARROW);
        class.hbrBackground = (COLOR_BTNFACE + 1) as usize as HBRUSH;
        class.lpszClassName = CLASS_NAME;
        register(&class)?;

        let hwnd = created(CreateWindowExW(
            0,
            CLASS_NAME,
            w!("Penumbra"),
            STYLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            module_instance(),
            ptr::null(),
        ))?;
        let mut state = Box::new(State {
            hwnd,
            rows: Vec::new(),
            new_area: control(
                hwnd,
                w!("BUTTON"),
                "Nova área",
                WS_TABSTOP | BS_PUSHBUTTON as u32,
                ID_NEW_AREA,
            )?,
            hint: control(
                hwnd,
                w!("STATIC"),
                "Marque um monitor ou desenhe uma área na tela.",
                SS_CENTERIMAGE,
                0,
            )?,
            font: ptr::null_mut(),
            next_area_number: 1,
        });
        state.sync_monitors()?;
        state.set_font();
        state.layout();
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as _);
        ShowWindow(hwnd, SW_SHOWNORMAL);
        Ok(hwnd)
    }
}

impl Row {
    fn new(
        panel: HWND,
        name: &str,
        target: Target,
        area: Rect,
        level: Level,
        enabled: bool,
    ) -> io::Result<Self> {
        let is_area = matches!(target, Target::Area);
        unsafe {
            let overlay = Overlay::new(area, panel)?;
            let checkbox = control(
                panel,
                w!("BUTTON"),
                name,
                WS_TABSTOP | BS_AUTOCHECKBOX as u32,
                0,
            )?;
            let slider = control(
                panel,
                TRACKBAR_CLASSW,
                &format!("Escurecimento de {name}"),
                WS_TABSTOP | TBS_NOTICKS,
                0,
            )?;
            SendMessageW(slider, TBM_SETRANGEMIN, 0, 0);
            SendMessageW(slider, TBM_SETRANGEMAX, 0, Level::MAX as LPARAM);
            SendMessageW(slider, TBM_SETPAGESIZE, 0, 10);
            SendMessageW(slider, TBM_SETPOS, 1, level.percent() as LPARAM);
            let percent = control(panel, w!("STATIC"), "", SS_CENTERIMAGE, 0)?;
            let buttons = if is_area {
                let style = WS_TABSTOP | BS_PUSHBUTTON as u32;
                Some((
                    control(panel, w!("BUTTON"), "Ajustar", style, 0)?,
                    control(panel, w!("BUTTON"), "Remover", style, 0)?,
                ))
            } else {
                None
            };
            Ok(Self {
                target,
                overlay,
                enabled,
                level,
                editing: false,
                checkbox,
                slider,
                percent,
                buttons,
            })
        }
    }

    fn controls(&self) -> impl Iterator<Item = HWND> {
        [self.checkbox, self.slider, self.percent]
            .into_iter()
            .chain(
                self.buttons
                    .into_iter()
                    .flat_map(|(adjust, remove)| [adjust, remove]),
            )
    }

    fn set_editing(&mut self, editing: bool) {
        self.editing = editing;
        self.overlay.set_editing(editing);
        if let Some((adjust, _)) = self.buttons {
            set_text(adjust, if editing { "Concluir" } else { "Ajustar" });
        }
    }

    /// Atualiza os controles e o filtro com o estado atual.
    fn refresh(&self) {
        set_text(self.percent, &format!("{}%", self.level.percent()));
        let check = if self.enabled {
            BST_CHECKED
        } else {
            BST_UNCHECKED
        };
        unsafe {
            SendMessageW(self.checkbox, BM_SETCHECK, check as WPARAM, 0);
        }
        self.overlay.apply(self.enabled.then_some(self.level));
    }
}

impl Drop for Row {
    fn drop(&mut self) {
        for control in self.controls() {
            unsafe {
                DestroyWindow(control);
            }
        }
    }
}

impl State {
    /// Refaz as linhas dos monitores, mantendo a escolha dos que continuam
    /// ligados, e traz de volta áreas que ficaram fora da tela.
    fn sync_monitors(&mut self) -> io::Result<()> {
        let connected = monitors::list();
        let mut areas = Vec::new();
        let mut previous = Vec::new();
        for row in self.rows.drain(..) {
            match row.target {
                Target::Area => areas.push(row),
                Target::Monitor { .. } => previous.push(row),
            }
        }
        for row in &areas {
            let area = row.overlay.area();
            if !connected.iter().any(|m| m.area.intersects(&area)) {
                row.overlay
                    .set_area(area.fitted_into(&monitors::nearest_area(area)));
            }
        }

        let mut failure = None;
        for (index, monitor) in connected.into_iter().enumerate() {
            let (enabled, level) = previous
                .iter()
                .find(|row| {
                    matches!(&row.target, Target::Monitor { device } if *device == monitor.device)
                })
                .map_or((false, Level::new(MONITOR_LEVEL)), |row| (row.enabled, row.level));
            let name = monitor_name(index + 1, &monitor);
            let target = Target::Monitor {
                device: monitor.device,
            };
            match Row::new(self.hwnd, &name, target, monitor.area, level, enabled) {
                Ok(row) => self.rows.push(row),
                Err(error) => failure = Some(error),
            }
        }
        self.rows.append(&mut areas);
        self.refresh();
        failure.map_or(Ok(()), Err)
    }

    fn add_area(&mut self, area: Rect) -> io::Result<()> {
        let name = format!("Área {}", self.next_area_number);
        let level = Level::new(AREA_LEVEL);
        self.rows
            .push(Row::new(self.hwnd, &name, Target::Area, area, level, true)?);
        self.next_area_number += 1;
        self.refresh();
        self.set_font();
        self.layout();
        Ok(())
    }

    fn run_command(&mut self, id: usize) {
        let Some(offset) = id.checked_sub(FIRST_ROW_ID) else {
            return;
        };
        let (index, action) = (offset / IDS_PER_ROW, offset % IDS_PER_ROW);
        if index >= self.rows.len() {
            return;
        }
        match action {
            ID_ENABLED => {
                let row = &mut self.rows[index];
                row.enabled = !row.enabled;
                if !row.enabled {
                    row.set_editing(false);
                }
            }
            ID_ADJUST => {
                let editing = !self.rows[index].editing;
                self.stop_editing();
                if editing {
                    self.rows[index].enabled = true;
                    self.rows[index].set_editing(true);
                }
            }
            ID_REMOVE if matches!(self.rows[index].target, Target::Area) => {
                self.rows.remove(index);
                self.layout();
            }
            _ => return,
        }
        self.refresh();
        if let Some(row) = self.rows.iter().find(|row| row.editing) {
            row.overlay.focus();
        }
    }

    fn slider_moved(&mut self, slider: HWND) {
        let Some(row) = self.rows.iter_mut().find(|row| row.slider == slider) else {
            return;
        };
        let position = unsafe { SendMessageW(slider, TBM_GETPOS, 0, 0) };
        row.level = Level::new(u8::try_from(position).unwrap_or(0));
        // Mexer no slider de um filtro desligado liga o filtro.
        let turned_on = !mem::replace(&mut row.enabled, true);
        row.refresh();
        if turned_on {
            self.cut_overlaps();
        }
    }

    fn stop_editing(&mut self) {
        for row in self.rows.iter_mut().filter(|row| row.editing) {
            row.set_editing(false);
        }
    }

    fn refresh(&self) {
        self.cut_overlaps();
        for row in &self.rows {
            row.refresh();
        }
    }

    /// Onde dois filtros se cruzam, só o de baixo na lista escurece.
    fn cut_overlaps(&self) {
        let mut holes = Vec::new();
        for row in self.rows.iter().rev() {
            row.overlay.cut_out(&holes);
            if row.enabled {
                holes.push(row.overlay.area());
            }
        }
    }

    fn dpi(&self) -> u32 {
        unsafe { GetDpiForWindow(self.hwnd) }
    }

    /// Posiciona e numera os controles, e ajusta o tamanho da janela.
    fn layout(&self) {
        let dpi = self.dpi() as i32;
        let place = |control: HWND, x: i32, y: i32, width: i32, height: i32| unsafe {
            let px = |value: i32| value * dpi / 96;
            MoveWindow(control, px(x), px(y), px(width), px(height), 1);
        };
        let button_top = (ROW_HEIGHT - BUTTON_HEIGHT) / 2;
        let mut y = MARGIN;
        for (index, row) in self.rows.iter().enumerate() {
            let id = FIRST_ROW_ID + index * IDS_PER_ROW;
            let mut x = MARGIN;
            place(row.checkbox, x, y, NAME_WIDTH, ROW_HEIGHT);
            set_id(row.checkbox, id + ID_ENABLED);
            x += NAME_WIDTH + GAP;
            place(row.slider, x, y + button_top, SLIDER_WIDTH, BUTTON_HEIGHT);
            x += SLIDER_WIDTH + GAP;
            place(row.percent, x, y, PERCENT_WIDTH, ROW_HEIGHT);
            x += PERCENT_WIDTH + GAP;
            if let Some((adjust, remove)) = row.buttons {
                place(adjust, x, y + button_top, BUTTON_WIDTH, BUTTON_HEIGHT);
                set_id(adjust, id + ID_ADJUST);
                x += BUTTON_WIDTH + GAP;
                place(remove, x, y + button_top, BUTTON_WIDTH, BUTTON_HEIGHT);
                set_id(remove, id + ID_REMOVE);
            }
            y += ROW_HEIGHT;
        }
        y += GAP;
        let new_area_width = BUTTON_WIDTH + 24;
        place(self.new_area, MARGIN, y, new_area_width, BUTTON_HEIGHT);
        let hint_left = MARGIN + new_area_width + 2 * GAP;
        place(
            self.hint,
            hint_left,
            y,
            WIDTH - MARGIN - hint_left,
            BUTTON_HEIGHT,
        );
        y += BUTTON_HEIGHT + MARGIN;

        let areas = self
            .rows
            .iter()
            .filter(|row| matches!(row.target, Target::Area))
            .count();
        unsafe {
            EnableWindow(self.new_area, i32::from(areas < MAX_AREAS));
            let mut size = RECT {
                left: 0,
                top: 0,
                right: WIDTH * dpi / 96,
                bottom: y * dpi / 96,
            };
            AdjustWindowRectExForDpi(&mut size, STYLE, 0, 0, dpi as u32);
            SetWindowPos(
                self.hwnd,
                ptr::null_mut(),
                0,
                0,
                size.right - size.left,
                size.bottom - size.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    /// Usa a fonte de mensagens do Windows no DPI atual em todos os controles.
    fn set_font(&mut self) {
        unsafe {
            let mut metrics: NONCLIENTMETRICSW = mem::zeroed();
            metrics.cbSize = mem::size_of::<NONCLIENTMETRICSW>() as u32;
            let ok = SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS,
                metrics.cbSize,
                &mut metrics as *mut _ as _,
                0,
                self.dpi(),
            );
            if ok == 0 {
                return;
            }
            let font = CreateFontIndirectW(&metrics.lfMessageFont);
            for control in self
                .rows
                .iter()
                .flat_map(Row::controls)
                .chain([self.new_area, self.hint])
            {
                SendMessageW(control, WM_SETFONT, font as WPARAM, 1);
            }
            DeleteObject(self.font);
            self.font = font;
        }
    }
}

impl Drop for State {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.font);
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
    if state.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    match msg {
        WM_COMMAND => {
            if (wparam >> 16) as u32 == BN_CLICKED {
                PostMessageW(hwnd, WM_RUN_COMMAND, wparam & 0xffff, 0);
            }
            0
        }
        WM_RUN_COMMAND if wparam == ID_NEW_AREA => {
            (*state).stop_editing();
            (*state).refresh();
            // Nenhuma referência ao estado fica viva aqui: a seleção processa
            // mensagens do painel enquanto a pessoa desenha.
            let picked = selector::pick_area(hwnd);
            if IsWindow(hwnd) == 0 {
                return 0;
            }
            let result = picked.and_then(|area| match area {
                Some(area) => (*state).add_area(area),
                None => Ok(()),
            });
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            if let Err(error) = result {
                show_error(hwnd, &error);
            }
            0
        }
        WM_RUN_COMMAND => {
            (*state).run_command(wparam);
            0
        }
        WM_HSCROLL => {
            (*state).slider_moved(lparam as HWND);
            0
        }
        WM_OVERLAY_MOVED => {
            (*state).cut_overlaps();
            0
        }
        WM_OVERLAY_DONE => {
            (*state).stop_editing();
            (*state).refresh();
            SetForegroundWindow(hwnd);
            0
        }
        WM_DISPLAYCHANGE => {
            let result = (*state).sync_monitors();
            (*state).set_font();
            (*state).layout();
            if let Err(error) = result {
                show_error(hwnd, &error);
            }
            0
        }
        WM_DPICHANGED => {
            let area = &*(lparam as *const RECT);
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                area.left,
                area.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            (*state).set_font();
            (*state).layout();
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            // Libera a fonte e, junto, as janelas dos filtros.
            drop(Box::from_raw(state));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn monitor_name(number: usize, monitor: &Monitor) -> String {
    let size = format!("{}×{}", monitor.area.width(), monitor.area.height());
    let primary = if monitor.primary { ", principal" } else { "" };
    format!("Monitor {number} ({size}{primary})")
}

unsafe fn control(
    parent: HWND,
    class: *const u16,
    text: &str,
    style: WINDOW_STYLE,
    id: usize,
) -> io::Result<HWND> {
    let text = wide(text);
    created(CreateWindowExW(
        0,
        class,
        text.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        0,
        0,
        0,
        0,
        parent,
        id as HMENU,
        module_instance(),
        ptr::null(),
    ))
}

fn set_text(control: HWND, text: &str) {
    let text = wide(text);
    unsafe {
        SetWindowTextW(control, text.as_ptr());
    }
}

fn set_id(control: HWND, id: usize) {
    unsafe {
        SetWindowLongPtrW(control, GWLP_ID, id as _);
    }
}

fn show_error(owner: HWND, error: &io::Error) {
    let text = wide(&format!("Não foi possível concluir: {error}"));
    unsafe {
        MessageBoxW(owner, text.as_ptr(), w!("Penumbra"), MB_OK | MB_ICONERROR);
    }
}
