//! Painel de controle, com duas abas: escurecer (um cartão por monitor e por
//! área desenhada) e enxergar melhor (ajustes de cor da tela inteira).
//! Fechar esta janela só a esconde; o programa continua na bandeja.

use std::path::PathBuf;
use std::{io, mem, ptr};

use windows_sys::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::effect::ScreenEffect;
use super::monitors::{self, Monitor};
use super::overlay::{Overlay, MIN_SIZE, WM_OVERLAY_DONE, WM_OVERLAY_MOVED};
use super::theme::{self, Fonts, Look};
use super::tray::{self, Item, Tray, WM_TRAY};
use super::vision_tab::{self, VisionTab};
use super::{autostart, created, module_instance, register, selector, texts, wide};
use crate::geometry::Rect;
use crate::level::Level;
use crate::settings::{AreaFilter, MonitorFilter, Settings};
use crate::vision::{Tone, Vision};

const CLASS_NAME: *const u16 = w!("Penumbra.Panel");
const STYLE: WINDOW_STYLE =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;

/// Não existe no `windows-sys`; em `commctrl.h` é exatamente `WM_USER`.
const TBM_GETPOS: u32 = WM_USER;

/// Comando de um botão, adiado para depois que o clique termina: assim um
/// cartão pode destruir o próprio botão com segurança.
const WM_RUN_COMMAND: u32 = WM_APP + 10;
/// O painel perdeu o foco e deve voltar para trás da janela em uso.
const WM_STEP_BACK: u32 = WM_APP + 11;

const MAX_AREAS: usize = 8;
const MONITOR_LEVEL: u8 = 50;
const AREA_LEVEL: u8 = 70;

// Medidas em pixels de 96 DPI; são escaladas para o DPI do monitor.
pub const MARGIN: i32 = 20;
pub const GAP: i32 = 8;
const TAB_TOP: i32 = 12;
const TAB_WIDTH: i32 = 150;
const TAB_HEIGHT: i32 = 34;
const HEADER_HEIGHT: i32 = 82;
pub const CARD_HEIGHT: i32 = 48;
pub const CARD_GAP: i32 = 6;
pub const SWITCH_WIDTH: i32 = 42;
pub const SWITCH_HEIGHT: i32 = 24;
pub const NAME_LEFT: i32 = MARGIN + 14 + SWITCH_WIDTH + 14;
const NAME_WIDTH: i32 = 150;
const SLIDER_LEFT: i32 = NAME_LEFT + NAME_WIDTH + GAP;
const SLIDER_WIDTH: i32 = 200;
const PERCENT_LEFT: i32 = SLIDER_LEFT + SLIDER_WIDTH + GAP;
const PERCENT_WIDTH: i32 = 44;
const BUTTONS_LEFT: i32 = PERCENT_LEFT + PERCENT_WIDTH + GAP;
const BUTTON_WIDTH: i32 = 80;
const BUTTON_HEIGHT: i32 = 30;
pub const WIDTH: i32 = BUTTONS_LEFT + 2 * BUTTON_WIDTH + GAP + 14 + MARGIN;
const FOOTER_BUTTON_WIDTH: i32 = 150;
const FOOTER_BUTTON_HEIGHT: i32 = 36;

const HOTKEY_PAUSE: i32 = 1;

const ID_NEW_AREA: usize = 10;
const ID_PAUSE: usize = 11;
const ID_AUTOSTART: usize = 12;
const ID_OPEN: usize = 13;
const ID_QUIT: usize = 14;
const ID_DIM_TAB: usize = 15;
const ID_VISION_TAB: usize = 16;
const FIRST_ROW_ID: usize = 100;
const IDS_PER_ROW: usize = 10;
const ID_ENABLED: usize = 0;
const ID_ADJUST: usize = 1;
const ID_REMOVE: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dim,
    Vision,
}

enum Target {
    Monitor { device: String },
    Area { number: u32 },
}

/// Um filtro e os controles que mandam nele.
struct Row {
    target: Target,
    name: String,
    overlay: Overlay,
    enabled: bool,
    level: Level,
    editing: bool,
    switch: HWND,
    slider: HWND,
    /// Botões Ajustar e Remover, só nas áreas.
    buttons: Option<(HWND, HWND)>,
}

/// Dados da janela, guardados em `GWLP_USERDATA` até `WM_NCDESTROY`.
struct State {
    hwnd: HWND,
    tab: Tab,
    dim_tab: HWND,
    vision_tab: HWND,
    vision: Vision,
    vision_controls: VisionTab,
    effect: ScreenEffect,
    /// O Windows recusou a última mudança de cores.
    effect_failed: bool,
    /// O efeito em uso, que muda a opacidade de cada filtro.
    tone: Tone,
    /// Monitores primeiro, áreas depois. Em caso de sobreposição, vale a
    /// última linha ligada.
    rows: Vec<Row>,
    new_area: HWND,
    pause: HWND,
    autostart: HWND,
    starts_with_windows: bool,
    paused: bool,
    hotkey_works: bool,
    fonts: Fonts,
    /// Escolhas de monitores que não estão ligados agora.
    absent: Vec<MonitorFilter>,
    settings_path: Option<PathBuf>,
    tray: Tray,
    tray_hint_shown: bool,
    taskbar_created: u32,
}

/// Procura uma cópia já aberta do programa e, se pedido, mostra o painel dela.
pub fn find_existing(show: bool) -> bool {
    unsafe {
        let hwnd = FindWindowW(CLASS_NAME, ptr::null());
        if !hwnd.is_null() && show {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
        !hwnd.is_null()
    }
}

/// Cria o painel. Com `visible` falso, ele começa escondido na bandeja.
pub fn open(visible: bool) -> io::Result<HWND> {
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
        // O ícone 1 é embutido pelo build.rs.
        class.hIcon = LoadIconW(module_instance(), 1 as _);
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
        theme::use_dark_title_bar(hwnd);

        let settings_path = Settings::default_path();
        let settings = settings_path
            .as_deref()
            .map(Settings::load)
            .unwrap_or_default();
        let mut state = Box::new(State {
            hwnd,
            tab: Tab::Dim,
            dim_tab: button(hwnd, texts().dim_tab, ID_DIM_TAB, Look::TabSelected)?,
            vision_tab: button(hwnd, texts().vision_tab, ID_VISION_TAB, Look::Tab)?,
            vision_controls: VisionTab::new(hwnd, &settings.vision)?,
            vision: settings.vision,
            effect: ScreenEffect::default(),
            effect_failed: false,
            tone: Tone::NEUTRAL,
            rows: Vec::new(),
            new_area: button(hwnd, texts().new_area, ID_NEW_AREA, Look::Primary)?,
            pause: button(hwnd, texts().pause, ID_PAUSE, Look::Secondary)?,
            autostart: button(hwnd, texts().autostart, ID_AUTOSTART, Look::SwitchOff)?,
            starts_with_windows: autostart::is_enabled(),
            // Ao iniciar com o Windows, a tela só escurece quando a pessoa pedir.
            paused: !visible,
            hotkey_works: RegisterHotKey(
                hwnd,
                HOTKEY_PAUSE,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                u32::from(b'P'),
            ) != 0,
            fonts: Fonts::new(GetDpiForWindow(hwnd)),
            absent: settings.monitors,
            settings_path,
            tray: Tray::new(hwnd),
            tray_hint_shown: settings.tray_hint_shown,
            taskbar_created: tray::taskbar_created_message(),
        });
        for area in settings.areas.into_iter().take(MAX_AREAS) {
            state.rows.push(Row::area(hwnd, area)?);
        }
        state.sync_monitors()?;
        state.apply_fonts();
        state.layout();
        let tray_available = state.tray.is_available();
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as _);
        // Sem ícone na bandeja, começar escondido deixaria o painel inacessível.
        if visible || !tray_available {
            ShowWindow(hwnd, SW_SHOWNORMAL);
        }
        Ok(hwnd)
    }
}

impl Row {
    fn area(panel: HWND, saved: AreaFilter) -> io::Result<Self> {
        let mut rect = saved.rect;
        rect.right = rect.right.max(rect.left.saturating_add(MIN_SIZE));
        rect.bottom = rect.bottom.max(rect.top.saturating_add(MIN_SIZE));
        let name = format!("{} {}", texts().area, saved.number);
        let target = Target::Area {
            number: saved.number,
        };
        Self::new(panel, name, target, rect, saved.level, saved.enabled)
    }

    fn new(
        panel: HWND,
        name: String,
        target: Target,
        rect: Rect,
        level: Level,
        enabled: bool,
    ) -> io::Result<Self> {
        let is_area = matches!(target, Target::Area { .. });
        let overlay = Overlay::new(rect, panel)?;
        let switch = button(panel, &name, 0, Look::SwitchOff)?;
        let slider = slider(
            panel,
            &format!("{}: {name}", texts().dimming),
            Level::MAX,
            level.percent(),
        )?;
        let buttons = if is_area {
            Some((
                button(panel, texts().adjust, 0, Look::OnCard)?,
                button(panel, texts().remove, 0, Look::OnCard)?,
            ))
        } else {
            None
        };
        Ok(Self {
            target,
            name,
            overlay,
            enabled,
            level,
            editing: false,
            switch,
            slider,
            buttons,
        })
    }

    fn controls(&self) -> impl Iterator<Item = HWND> {
        [self.switch, self.slider].into_iter().chain(
            self.buttons
                .into_iter()
                .flat_map(|(adjust, remove)| [adjust, remove]),
        )
    }

    fn detail(&self) -> String {
        let rect = self.overlay.area();
        format!("{} × {}", rect.width(), rect.height())
    }

    fn set_editing(&mut self, editing: bool) {
        self.editing = editing;
        self.overlay.set_editing(editing);
        if let Some((adjust, _)) = self.buttons {
            set_text(
                adjust,
                if editing {
                    texts().done
                } else {
                    texts().adjust
                },
            );
        }
    }

    /// Atualiza os controles e o filtro com o estado atual.
    fn refresh(&self, paused: bool, tone: Tone) {
        let look = match (self.enabled, paused) {
            (false, _) => Look::SwitchOff,
            (true, false) => Look::SwitchOn,
            (true, true) => Look::SwitchPaused,
        };
        set_switch(self.switch, &self.name, look);
        self.overlay
            .apply((self.enabled && !paused).then_some(self.level), tone);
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
    /// Refaz os cartões dos monitores, mantendo a escolha de cada um, e traz
    /// de volta áreas que ficaram fora da tela.
    fn sync_monitors(&mut self) -> io::Result<()> {
        let connected = monitors::list();
        let mut areas = Vec::new();
        for row in self.rows.drain(..) {
            match &row.target {
                Target::Area { .. } => areas.push(row),
                Target::Monitor { device } => self.absent.push(MonitorFilter {
                    device: device.clone(),
                    enabled: row.enabled,
                    level: row.level,
                }),
            }
        }
        for row in &areas {
            let rect = row.overlay.area();
            if !connected.iter().any(|m| m.area.intersects(&rect)) {
                row.overlay
                    .set_area(rect.fitted_into(&monitors::nearest_area(rect)));
            }
        }

        let mut failure = None;
        for (index, monitor) in connected.into_iter().enumerate() {
            let known = self
                .absent
                .iter()
                .position(|known| known.device == monitor.device);
            let (enabled, level) = known.map_or((false, Level::new(MONITOR_LEVEL)), |position| {
                let known = self.absent.remove(position);
                (known.enabled, known.level)
            });
            let name = monitor_name(index + 1, &monitor);
            let target = Target::Monitor {
                device: monitor.device,
            };
            match Row::new(self.hwnd, name, target, monitor.area, level, enabled) {
                Ok(row) => self.rows.push(row),
                Err(error) => failure = Some(error),
            }
        }
        self.rows.append(&mut areas);
        self.refresh();
        failure.map_or(Ok(()), Err)
    }

    fn add_area(&mut self, rect: Rect) -> io::Result<()> {
        let used = |number| {
            self.rows
                .iter()
                .any(|row| matches!(row.target, Target::Area { number: n } if n == number))
        };
        let number = (1..).find(|&number| !used(number)).unwrap_or(1);
        let level = Level::new(AREA_LEVEL);
        self.rows.push(Row::area(
            self.hwnd,
            AreaFilter {
                number,
                rect,
                enabled: true,
                level,
            },
        )?);
        self.paused = false;
        self.tab = Tab::Dim;
        self.refresh();
        self.apply_fonts();
        self.layout();
        self.keep_on_screen();
        self.save();
        Ok(())
    }

    fn pause_label(&self) -> &'static str {
        if self.paused {
            texts().resume
        } else {
            texts().pause
        }
    }

    fn toggle_autostart(&mut self) -> io::Result<()> {
        let result = autostart::set_enabled(!self.starts_with_windows);
        self.starts_with_windows = autostart::is_enabled();
        self.refresh();
        result
    }

    fn menu_items(&self) -> Vec<Item> {
        let command = |id: usize, text: &str, checked: bool| Item::Command {
            id,
            text: text.to_owned(),
            checked,
            default: id == ID_OPEN,
        };
        let mut items = vec![command(ID_OPEN, texts().open, false), Item::Separator];
        for (index, row) in self.rows.iter().enumerate() {
            let id = FIRST_ROW_ID + index * IDS_PER_ROW + ID_ENABLED;
            let text = format!("{}: {}%", row.name, row.level.percent());
            items.push(command(id, &text, row.enabled && !self.paused));
        }
        let pause = format!("{}\tCtrl+Alt+P", self.pause_label());
        items.push(Item::Separator);
        if self.can_add_area() {
            items.push(command(ID_NEW_AREA, texts().new_area, false));
        }
        items.extend([
            command(ID_PAUSE, &pause, false),
            command(ID_AUTOSTART, texts().autostart, self.starts_with_windows),
            Item::Separator,
            command(ID_QUIT, texts().quit, false),
        ]);
        items
    }

    fn can_add_area(&self) -> bool {
        self.rows.iter().filter(|row| row.buttons.is_some()).count() < MAX_AREAS
    }

    /// Esconde o painel e, na primeira vez, avisa onde ele foi parar.
    fn hide(&mut self) {
        self.stop_editing();
        self.refresh();
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
        if !self.tray_hint_shown {
            self.tray_hint_shown = true;
            self.tray
                .notify(texts().still_running, texts().still_running_detail);
        }
        self.save();
    }

    fn toggle_pause(&mut self) {
        self.stop_editing();
        self.paused = !self.paused;
        self.refresh();
    }

    fn show_tab(&mut self, tab: Tab) {
        if self.tab != tab {
            self.tab = tab;
            self.stop_editing();
            self.refresh();
            self.layout();
            self.keep_on_screen();
        }
    }

    fn run_command(&mut self, id: usize) {
        match id {
            ID_DIM_TAB => return self.show_tab(Tab::Dim),
            ID_VISION_TAB => return self.show_tab(Tab::Vision),
            _ => {}
        }
        if self
            .vision_controls
            .run_command(id, &mut self.vision, self.paused)
        {
            self.paused = false;
            self.refresh();
            self.save();
            return;
        }
        if id == ID_PAUSE {
            self.toggle_pause();
            return;
        }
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
                // Com tudo pausado, clicar em um filtro ligado retoma os filtros.
                row.enabled = self.paused || !row.enabled;
                if row.enabled {
                    self.paused = false;
                } else if row.editing {
                    row.set_editing(false);
                }
            }
            ID_ADJUST => {
                let editing = !self.rows[index].editing;
                self.stop_editing();
                if editing {
                    self.paused = false;
                    self.rows[index].enabled = true;
                    self.rows[index].set_editing(true);
                }
            }
            ID_REMOVE if matches!(self.rows[index].target, Target::Area { .. }) => {
                self.rows.remove(index);
                self.layout();
            }
            _ => return,
        }
        self.refresh();
        self.save();
        if let Some(row) = self.rows.iter().find(|row| row.editing) {
            row.overlay.focus();
        }
    }

    fn slider_moved(&mut self, slider: HWND) {
        if self.vision_controls.slider_moved(slider, &mut self.vision) {
            if mem::replace(&mut self.paused, false) {
                self.refresh();
            } else {
                self.apply_vision();
                self.repaint();
            }
            return;
        }
        let Some(row) = self.rows.iter_mut().find(|row| row.slider == slider) else {
            return;
        };
        row.level = Level::new(slider_position(slider));
        // Mexer no slider de um filtro desligado liga o filtro.
        let was_on = mem::replace(&mut row.enabled, true) && !self.paused;
        self.paused = false;
        if was_on {
            row.refresh(false, self.tone);
            self.repaint();
        } else {
            self.refresh();
        }
    }

    fn stop_editing(&mut self) {
        for row in self.rows.iter_mut().filter(|row| row.editing) {
            row.set_editing(false);
        }
    }

    /// Aplica as cores e os filtros. Os filtros dependem das cores, porque o
    /// Windows aplica as cores por cima deles.
    fn apply_vision(&mut self) {
        let matrix = if self.paused {
            None
        } else {
            self.vision.matrix()
        };
        let changed = matrix.is_some();
        self.effect_failed = self.effect.apply(matrix).is_err();
        self.tone = if changed && !self.effect_failed {
            self.vision.tone()
        } else {
            Tone::NEUTRAL
        };
        self.vision_controls.refresh(&self.vision, self.paused);
        for row in &self.rows {
            row.refresh(self.paused, self.tone);
        }
    }

    fn refresh(&mut self) {
        self.cut_overlaps();
        self.apply_vision();
        for (control, name, tab) in [
            (self.dim_tab, texts().dim_tab, Tab::Dim),
            (self.vision_tab, texts().vision_tab, Tab::Vision),
        ] {
            let selected = self.tab == tab;
            let look = if selected {
                Look::TabSelected
            } else {
                Look::Tab
            };
            set_choice(control, name, selected, look);
        }
        set_text(self.pause, self.pause_label());
        let look = if self.starts_with_windows {
            Look::SwitchOn
        } else {
            Look::SwitchOff
        };
        set_switch(self.autostart, texts().autostart, look);
        let state = if self.paused {
            format!(" ({})", texts().paused)
        } else {
            String::new()
        };
        self.tray.set_tip(&format!("Penumbra{state}"));
        self.repaint();
    }

    fn repaint(&self) {
        unsafe {
            InvalidateRect(self.hwnd, ptr::null(), 0);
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

    /// Grava as escolhas. Uma falha (disco cheio, por exemplo) não impede o
    /// uso do programa, então ela é ignorada.
    fn save(&self) {
        let Some(path) = &self.settings_path else {
            return;
        };
        let mut settings = Settings {
            tray_hint_shown: self.tray_hint_shown,
            vision: self.vision.clone(),
            ..Settings::default()
        };
        for row in &self.rows {
            let (enabled, level) = (row.enabled, row.level);
            match &row.target {
                Target::Monitor { device } => {
                    settings.monitors.push(MonitorFilter {
                        device: device.clone(),
                        enabled,
                        level,
                    });
                }
                Target::Area { number } => settings.areas.push(AreaFilter {
                    number: *number,
                    rect: row.overlay.area(),
                    enabled,
                    level,
                }),
            }
        }
        settings
            .monitors
            .extend(self.absent.iter().map(|known| MonitorFilter {
                device: known.device.clone(),
                enabled: known.enabled,
                level: known.level,
            }));
        let _ = settings.save(path);
    }

    fn dpi(&self) -> i32 {
        unsafe { GetDpiForWindow(self.hwnd) as i32 }
    }

    fn footer_top(&self) -> i32 {
        let cards = match self.tab {
            Tab::Dim => self.rows.len(),
            Tab::Vision => vision_tab::CARD_ROWS,
        };
        card_top(cards) + 10
    }

    /// Na aba de visão, Pausar ocupa o lugar de Nova área.
    fn pause_left(&self) -> i32 {
        match self.tab {
            Tab::Dim => MARGIN + FOOTER_BUTTON_WIDTH + GAP,
            Tab::Vision => MARGIN,
        }
    }

    fn autostart_top(&self) -> i32 {
        self.footer_top() + FOOTER_BUTTON_HEIGHT + 14
    }

    /// Posiciona e numera os controles, e ajusta o tamanho da janela.
    fn layout(&self) {
        let dpi = self.dpi();
        let place = |control: HWND, x: i32, y: i32, width: i32, height: i32| unsafe {
            let area = scaled(dpi, x, y, width, height);
            MoveWindow(control, area.left, area.top, area.width(), area.height(), 1);
        };
        let dimming = self.tab == Tab::Dim;
        let show = |control: HWND, visible: bool| unsafe {
            ShowWindow(control, if visible { SW_SHOWNA } else { SW_HIDE });
        };
        let dim_controls = self.rows.iter().flat_map(Row::controls);
        for control in dim_controls.chain([self.new_area, self.autostart]) {
            show(control, dimming);
        }
        for control in self.vision_controls.controls() {
            show(control, !dimming);
        }
        place(self.dim_tab, MARGIN, TAB_TOP, TAB_WIDTH, TAB_HEIGHT);
        let second_tab = MARGIN + TAB_WIDTH + GAP;
        place(self.vision_tab, second_tab, TAB_TOP, TAB_WIDTH, TAB_HEIGHT);
        self.vision_controls.layout(&place);
        for slider in self.sliders() {
            unsafe {
                SendMessageW(slider, TBM_SETTHUMBLENGTH, (20 * dpi / 96) as WPARAM, 0);
            }
        }
        for (index, row) in self.rows.iter().enumerate() {
            let id = FIRST_ROW_ID + index * IDS_PER_ROW;
            let top = card_top(index);
            let centered = |height: i32| top + (CARD_HEIGHT - height) / 2;
            place(
                row.switch,
                MARGIN + 14,
                centered(SWITCH_HEIGHT),
                SWITCH_WIDTH,
                SWITCH_HEIGHT,
            );
            set_id(row.switch, id + ID_ENABLED);
            place(row.slider, SLIDER_LEFT, centered(30), SLIDER_WIDTH, 30);
            if let Some((adjust, remove)) = row.buttons {
                let y = centered(BUTTON_HEIGHT);
                place(adjust, BUTTONS_LEFT, y, BUTTON_WIDTH, BUTTON_HEIGHT);
                set_id(adjust, id + ID_ADJUST);
                place(
                    remove,
                    BUTTONS_LEFT + BUTTON_WIDTH + GAP,
                    y,
                    BUTTON_WIDTH,
                    BUTTON_HEIGHT,
                );
                set_id(remove, id + ID_REMOVE);
            }
        }
        let y = self.footer_top();
        place(
            self.new_area,
            MARGIN,
            y,
            FOOTER_BUTTON_WIDTH,
            FOOTER_BUTTON_HEIGHT,
        );
        place(
            self.pause,
            self.pause_left(),
            y,
            FOOTER_BUTTON_WIDTH,
            FOOTER_BUTTON_HEIGHT,
        );

        let card = self.autostart_top();
        let switch_top = card + (CARD_HEIGHT - SWITCH_HEIGHT) / 2;
        place(
            self.autostart,
            MARGIN + 14,
            switch_top,
            SWITCH_WIDTH,
            SWITCH_HEIGHT,
        );
        let height = if dimming {
            card + CARD_HEIGHT + MARGIN
        } else {
            y + FOOTER_BUTTON_HEIGHT + MARGIN
        };
        unsafe {
            EnableWindow(self.new_area, i32::from(self.can_add_area()));
            let mut size = RECT::from(scaled(dpi, 0, 0, WIDTH, height));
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
        self.repaint();
    }

    /// Um cartão a mais pode empurrar o painel para fora da tela.
    fn keep_on_screen(&self) {
        unsafe {
            let mut window: RECT = mem::zeroed();
            GetWindowRect(self.hwnd, &mut window);
            let window = Rect::from(window);
            let corner = POINT {
                x: window.left,
                y: window.top,
            };
            let place = window.fitted_into(&monitors::work_area_at(corner));
            let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(
                self.hwnd,
                ptr::null_mut(),
                place.left,
                place.top,
                0,
                0,
                flags,
            );
        }
    }

    fn sliders(&self) -> impl Iterator<Item = HWND> + '_ {
        let rows = self.rows.iter().map(|row| row.slider);
        rows.chain(self.vision_controls.sliders())
    }

    fn apply_fonts(&self) {
        for control in self
            .rows
            .iter()
            .flat_map(Row::controls)
            .chain(self.vision_controls.controls())
            .chain([
                self.dim_tab,
                self.vision_tab,
                self.new_area,
                self.pause,
                self.autostart,
            ])
        {
            unsafe {
                SendMessageW(control, WM_SETFONT, self.fonts.strong as WPARAM, 1);
            }
        }
    }

    /// Troca as fontes. As antigas só são liberadas depois da troca.
    fn change_dpi(&mut self) {
        let fonts = Fonts::new(self.dpi() as u32);
        let previous = mem::replace(&mut self.fonts, fonts);
        self.apply_fonts();
        drop(previous);
        self.layout();
    }

    /// Desenha tudo o que não é controle: títulos, cartões e textos.
    unsafe fn paint(&self) {
        let mut paint: PAINTSTRUCT = mem::zeroed();
        let screen = BeginPaint(self.hwnd, &mut paint);
        let mut client: RECT = mem::zeroed();
        GetClientRect(self.hwnd, &mut client);
        // Desenha fora da tela e copia de uma vez, para não piscar.
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, client.right, client.bottom);
        let previous = SelectObject(dc, bitmap);

        let dpi = self.dpi();
        let at = |x, y, width, height| scaled(dpi, x, y, width, height);
        let inner = WIDTH - 2 * MARGIN;
        let (muted, normal) = (theme::MUTED, self.fonts.normal);
        theme::fill(dc, client.into(), theme::BACKGROUND);
        let dimming = self.tab == Tab::Dim;
        let subtitle = if dimming {
            texts().dim_subtitle
        } else {
            texts().vision_subtitle
        };
        theme::text(
            dc,
            normal,
            muted,
            subtitle,
            at(MARGIN, 52, inner, 22),
            DT_LEFT,
        );

        if !dimming {
            self.vision_controls
                .paint(dc, dpi, &self.fonts, &self.vision, self.paused);
        }
        let rows = if dimming { &self.rows[..] } else { &[] };
        for (index, row) in rows.iter().enumerate() {
            let top = card_top(index);
            let card = at(MARGIN, top, inner, CARD_HEIGHT);
            let place = (NAME_LEFT, top, NAME_WIDTH);
            theme::card(dc, &self.fonts, dpi, card, place, &row.name, &row.detail());
            let active = row.enabled && !self.paused;
            let color = if active { theme::TEXT } else { muted };
            let percent = at(PERCENT_LEFT, top, PERCENT_WIDTH, CARD_HEIGHT);
            let value = format!("{}%", row.level.percent());
            theme::text(dc, self.fonts.strong, color, &value, percent, DT_RIGHT);
        }

        let tip = match (self.hotkey_works, self.paused) {
            _ if self.effect_failed => texts().vision_failed,
            (true, false) => texts().tip_running,
            (true, true) => texts().tip_paused,
            (false, false) => texts().tip_hotkey_taken,
            (false, true) => texts().tip_paused_no_hotkey,
        };
        let tip_left = self.pause_left() + FOOTER_BUTTON_WIDTH + 2 * GAP;
        let tip_area = at(
            tip_left,
            self.footer_top(),
            WIDTH - MARGIN - tip_left,
            FOOTER_BUTTON_HEIGHT,
        );
        theme::text(dc, normal, muted, tip, tip_area, DT_LEFT);

        if dimming {
            let top = self.autostart_top();
            let card = at(MARGIN, top, inner, CARD_HEIGHT);
            let place = (NAME_LEFT, top, WIDTH - MARGIN - 14 - NAME_LEFT);
            let (name, detail) = (texts().autostart, texts().autostart_detail);
            theme::card(dc, &self.fonts, dpi, card, place, name, detail);
        }

        BitBlt(screen, 0, 0, client.right, client.bottom, dc, 0, 0, SRCCOPY);
        SelectObject(dc, previous);
        DeleteObject(bitmap);
        DeleteDC(dc);
        EndPaint(self.hwnd, &paint);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Mensagens que chegam no meio de outras chamadas: não usam o estado.
    match msg {
        WM_DRAWITEM => {
            theme::draw_button(&*(lparam as *const DRAWITEMSTRUCT));
            return 1;
        }
        WM_NOTIFY => {
            let header = &*(lparam as *const NMHDR);
            if header.code == NM_CUSTOMDRAW {
                return theme::draw_slider(&*(lparam as *const NMCUSTOMDRAW)) as LRESULT;
            }
            return 0;
        }
        // Fundo dos sliders.
        WM_CTLCOLORSTATIC => {
            SetDCBrushColor(wparam as HDC, theme::CARD);
            return GetStockObject(DC_BRUSH) as LRESULT;
        }
        WM_ERASEBKGND => return 1,
        // Em uso, o painel fica acima dos filtros, para nunca escurecer.
        WM_ACTIVATE => {
            if (wparam & 0xffff) as u32 == WA_INACTIVE {
                PostMessageW(hwnd, WM_STEP_BACK, 0, 0);
            } else {
                place_after(hwnd, HWND_TOPMOST);
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        WM_STEP_BACK => {
            let front = GetForegroundWindow();
            if front != hwnd {
                place_after(hwnd, HWND_NOTOPMOST);
                let topmost = GetWindowLongPtrW(front, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0;
                if !front.is_null() && !topmost {
                    place_after(hwnd, front);
                }
            }
            return 0;
        }
        _ => {}
    }

    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
    if state.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    match msg {
        _ if msg == (*state).taskbar_created => {
            (*state).tray.add();
            0
        }
        WM_TRAY => {
            match tray::event(wparam, lparam) {
                Some(tray::Event::Open) => show_near_cursor(hwnd),
                Some(tray::Event::Menu(at)) => {
                    // O menu processa mensagens: nada do estado fica emprestado.
                    let items = (*state).menu_items();
                    if let Some(id) = tray::show_menu(hwnd, at, &items) {
                        PostMessageW(hwnd, WM_RUN_COMMAND, id, 0);
                    }
                }
                None => {}
            }
            0
        }
        WM_CLOSE if (*state).tray.is_available() => {
            (*state).hide();
            0
        }
        WM_RUN_COMMAND if wparam == ID_OPEN => {
            show_near_cursor(hwnd);
            0
        }
        WM_RUN_COMMAND if wparam == ID_QUIT => {
            DestroyWindow(hwnd);
            0
        }
        WM_RUN_COMMAND if wparam == ID_AUTOSTART => {
            if let Err(error) = (*state).toggle_autostart() {
                show_error(hwnd, &error);
            }
            0
        }
        WM_PAINT => {
            (*state).paint();
            0
        }
        WM_COMMAND => {
            // Cliques rápidos em botões desenhados chegam como duplo clique.
            let code = (wparam >> 16) as u32;
            if code == BN_CLICKED || code == BN_DOUBLECLICKED {
                PostMessageW(hwnd, WM_RUN_COMMAND, wparam & 0xffff, 0);
            }
            0
        }
        WM_HOTKEY => {
            (*state).toggle_pause();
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
            if (wparam & 0xffff) as u32 == TB_ENDTRACK {
                (*state).save();
            }
            0
        }
        WM_OVERLAY_MOVED => {
            (*state).cut_overlaps();
            (*state).repaint();
            0
        }
        WM_OVERLAY_DONE => {
            (*state).stop_editing();
            (*state).refresh();
            (*state).save();
            SetForegroundWindow(hwnd);
            0
        }
        WM_DISPLAYCHANGE => {
            let result = (*state).sync_monitors();
            (*state).apply_fonts();
            (*state).layout();
            (*state).keep_on_screen();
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
            (*state).change_dpi();
            0
        }
        WM_ENDSESSION if wparam != 0 => {
            (*state).save();
            0
        }
        WM_DESTROY => {
            (*state).save();
            PostQuitMessage(0);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            // Libera as fontes e, junto, as janelas dos filtros.
            drop(Box::from_raw(state));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Abre o painel ao lado do ícone da bandeja, em qualquer borda da tela.
unsafe fn show_near_cursor(hwnd: HWND) {
    if IsWindowVisible(hwnd) == 0 {
        let mut cursor: POINT = mem::zeroed();
        GetCursorPos(&mut cursor);
        // Mudar de monitor pode mudar o DPI e o tamanho: a segunda volta
        // corrige a posição com o tamanho final.
        for _ in 0..2 {
            let mut window: RECT = mem::zeroed();
            GetWindowRect(hwnd, &mut window);
            let size = Rect::from(window);
            let wanted = size.offset(
                cursor.x - size.width() / 2 - size.left,
                cursor.y - size.height() - size.top,
            );
            let place = wanted.fitted_into(&monitors::work_area_at(cursor));
            let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(hwnd, ptr::null_mut(), place.left, place.top, 0, 0, flags);
        }
    }
    ShowWindow(
        hwnd,
        if IsIconic(hwnd) != 0 {
            SW_RESTORE
        } else {
            SW_SHOW
        },
    );
    SetForegroundWindow(hwnd);
}

pub fn card_top(index: usize) -> i32 {
    HEADER_HEIGHT + index as i32 * (CARD_HEIGHT + CARD_GAP)
}

pub fn scaled(dpi: i32, x: i32, y: i32, width: i32, height: i32) -> Rect {
    let px = |value: i32| value * dpi / 96;
    Rect {
        left: px(x),
        top: px(y),
        right: px(x + width),
        bottom: px(y + height),
    }
}

fn monitor_name(number: usize, monitor: &Monitor) -> String {
    let texts = texts();
    let name = format!("{} {number}", texts.monitor);
    if monitor.primary {
        format!("{name} ({})", texts.primary)
    } else {
        name
    }
}

unsafe fn place_after(hwnd: HWND, other: HWND) {
    SetWindowPos(
        hwnd,
        other,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
    );
}

pub fn slider(parent: HWND, name: &str, max: u8, position: u8) -> io::Result<HWND> {
    unsafe {
        let style = WS_TABSTOP | TBS_NOTICKS | TBS_FIXEDLENGTH;
        let slider = control(parent, TRACKBAR_CLASSW, name, style, 0)?;
        SendMessageW(slider, TBM_SETRANGEMIN, 0, 0);
        SendMessageW(slider, TBM_SETRANGEMAX, 0, max as LPARAM);
        SendMessageW(slider, TBM_SETPAGESIZE, 0, 10);
        SendMessageW(slider, TBM_SETPOS, 1, position as LPARAM);
        Ok(slider)
    }
}

/// Posição atual de um slider que acabou de ser movido.
pub fn slider_position(slider: HWND) -> u8 {
    unsafe {
        // O Windows só redesenha em volta do marcador; o trilho colorido
        // precisa ser refeito inteiro.
        InvalidateRect(slider, ptr::null(), 0);
        u8::try_from(SendMessageW(slider, TBM_GETPOS, 0, 0)).unwrap_or(0)
    }
}

pub fn button(parent: HWND, text: &str, id: usize, look: Look) -> io::Result<HWND> {
    let style = WS_TABSTOP | BS_OWNERDRAW as u32;
    let hwnd = unsafe { control(parent, w!("BUTTON"), text, style, id)? };
    theme::set_look(hwnd, look);
    Ok(hwnd)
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

/// O texto da chave não aparece, mas é o que leitores de tela anunciam.
pub fn set_switch(switch: HWND, name: &str, look: Look) {
    let state = match look {
        Look::SwitchOn => texts().on,
        Look::SwitchPaused => texts().paused,
        _ => texts().off,
    };
    set_text(switch, &format!("{name}: {state}"));
    theme::set_look(switch, look);
}

/// Botão de uma escolha entre várias. O estado só é lido por leitores de tela.
pub fn set_choice(button: HWND, name: &str, selected: bool, look: Look) {
    if selected {
        set_text(button, &format!("{name}: {}", texts().selected));
    } else {
        set_text(button, name);
    }
    theme::set_look(button, look);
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
    let text = wide(&format!("{}: {error}", texts().error));
    unsafe {
        MessageBoxW(owner, text.as_ptr(), w!("Penumbra"), MB_OK | MB_ICONERROR);
    }
}
