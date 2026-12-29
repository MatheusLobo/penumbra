//! Preferências salvas entre um uso e outro, em JSON.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use serde::{Deserialize, Serialize};

use crate::geometry::Rect;
use crate::level::Level;
use crate::vision::Vision;

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub monitors: Vec<MonitorFilter>,
    pub areas: Vec<AreaFilter>,
    pub vision: Vision,
    /// A pessoa já viu o aviso de que fechar só esconde o painel.
    pub tray_hint_shown: bool,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct MonitorFilter {
    pub device: String,
    pub enabled: bool,
    pub level: Level,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct AreaFilter {
    pub number: u32,
    pub rect: Rect,
    pub enabled: bool,
    pub level: Level,
}

impl Settings {
    /// `%APPDATA%\Penumbra\settings.json`.
    pub fn default_path() -> Option<PathBuf> {
        let folder = PathBuf::from(env::var_os("APPDATA")?);
        Some(folder.join("Penumbra").join("settings.json"))
    }

    /// Um arquivo ausente ou inválido vale como "nada salvo".
    pub fn load(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Grava em um arquivo temporário e troca, para uma queda de energia
    /// nunca deixar o arquivo pela metade.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        fs::rename(&temporary, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salva_e_le_de_volta() {
        let folder = env::temp_dir().join(format!("penumbra-{}", std::process::id()));
        let path = folder.join("sub").join("settings.json");
        let settings = Settings {
            monitors: vec![MonitorFilter {
                device: r"\\.\DISPLAY1".into(),
                enabled: true,
                level: Level::new(70),
            }],
            areas: vec![AreaFilter {
                number: 3,
                rect: Rect {
                    left: -10,
                    top: 0,
                    right: 90,
                    bottom: 50,
                },
                enabled: false,
                level: Level::new(0),
            }],
            vision: Vision {
                invert: true,
                ..Vision::default()
            },
            tray_hint_shown: true,
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), settings);
        fs::write(&path, b"{ quebrado").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn arquivo_de_versao_antiga_mantem_as_escolhas() {
        let json = r#"{"monitors":[],"areas":[],"tray_hint_shown":true}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert!(settings.tray_hint_shown);
        assert_eq!(settings.vision, Vision::default());
    }

    #[test]
    fn nivel_editado_a_mao_respeita_o_limite() {
        let json = r#"{"monitors":[{"device":"a","enabled":true,"level":100}]}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.monitors[0].level.percent(), Level::MAX);
    }
}
