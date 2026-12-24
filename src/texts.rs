//! Textos da interface em português e em inglês.
//!
//! Para traduzir para outro idioma, crie mais uma constante [`Texts`] e
//! escolha-a em [`Texts::for_language`].

pub struct Texts {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub monitor: &'static str,
    pub primary: &'static str,
    pub area: &'static str,
    pub dimming: &'static str,
    pub new_area: &'static str,
    pub adjust: &'static str,
    pub done: &'static str,
    pub remove: &'static str,
    pub pause: &'static str,
    pub resume: &'static str,
    pub tip_running: &'static str,
    pub tip_paused: &'static str,
    pub tip_hotkey_taken: &'static str,
    pub tip_paused_no_hotkey: &'static str,
    pub autostart: &'static str,
    pub autostart_detail: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub paused: &'static str,
    pub open: &'static str,
    pub quit: &'static str,
    pub still_running: &'static str,
    pub still_running_detail: &'static str,
    pub adjust_hint: &'static str,
    pub select_hint: &'static str,
    pub error: &'static str,
}

const ENGLISH: Texts = Texts {
    title: "What do you want to dim?",
    subtitle: "Turn on a whole monitor, or create an area to dim just part of the screen.",
    monitor: "Monitor",
    primary: "primary",
    area: "Area",
    dimming: "Dimming",
    new_area: "New area",
    adjust: "Adjust",
    done: "Done",
    remove: "Remove",
    pause: "Pause filters",
    resume: "Resume filters",
    tip_running: "Ctrl + Alt + P pauses everything instantly.",
    tip_paused: "Filters paused. Ctrl + Alt + P resumes.",
    tip_hotkey_taken: "Ctrl + Alt + P is already used by another app.",
    tip_paused_no_hotkey: "Filters paused.",
    autostart: "Start with Windows",
    autostart_detail: "Opens in the tray, next to the clock, with filters paused.",
    on: "on",
    off: "off",
    paused: "paused",
    open: "Open Penumbra",
    quit: "Quit",
    still_running: "Penumbra is still running",
    still_running_detail: "Click the moon icon to open the panel, or right-click it to quit.",
    adjust_hint: "Drag to move. Pull the edges to resize. Press Enter when done.",
    select_hint: "Drag the mouse to mark the filter area. Esc or right-click cancels.",
    error: "Something went wrong",
};

const PORTUGUESE: Texts = Texts {
    title: "O que você quer escurecer?",
    subtitle: "Ligue um monitor inteiro ou crie uma área para escurecer só um pedaço da tela.",
    monitor: "Monitor",
    primary: "principal",
    area: "Área",
    dimming: "Escurecimento",
    new_area: "Nova área",
    adjust: "Ajustar",
    done: "Concluir",
    remove: "Remover",
    pause: "Pausar filtros",
    resume: "Retomar filtros",
    tip_running: "Ctrl + Alt + P pausa tudo na hora.",
    tip_paused: "Filtros pausados. Ctrl + Alt + P retoma.",
    tip_hotkey_taken: "Ctrl + Alt + P já é usado por outro programa.",
    tip_paused_no_hotkey: "Filtros pausados.",
    autostart: "Iniciar com o Windows",
    autostart_detail: "Abre na bandeja, ao lado do relógio, com os filtros pausados.",
    on: "ligado",
    off: "desligado",
    paused: "pausado",
    open: "Abrir o Penumbra",
    quit: "Sair",
    still_running: "O Penumbra continua ligado",
    still_running_detail:
        "Clique no ícone da lua para abrir o painel, ou com o botão direito para sair.",
    adjust_hint: "Arraste para mover. Puxe as bordas para mudar o tamanho. Enter conclui.",
    select_hint: "Arraste o mouse para marcar a área do filtro. Esc ou botão direito cancela.",
    error: "Não foi possível concluir",
};

impl Texts {
    /// Escolhe pelo `LANGID` do Windows, cujos 10 bits baixos são o idioma
    /// sem a região. Quem não usa português vê inglês.
    pub fn for_language(langid: u16) -> &'static Self {
        const LANG_PORTUGUESE: u16 = 0x16;
        if langid & 0x3ff == LANG_PORTUGUESE {
            &PORTUGUESE
        } else {
            &ENGLISH
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portugues_so_para_quem_usa_portugues() {
        for (langid, title) in [
            (0x0416, PORTUGUESE.title), // pt-BR
            (0x0816, PORTUGUESE.title), // pt-PT
            (0x0409, ENGLISH.title),    // en-US
            (0x0c0a, ENGLISH.title),    // es-ES
            (0x0411, ENGLISH.title),    // ja-JP
        ] {
            assert_eq!(Texts::for_language(langid).title, title, "{langid:#06x}");
        }
    }
}
