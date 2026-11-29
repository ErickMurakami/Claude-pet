//! Configuração em %APPDATA%\ClaudePet\config.toml (Windows) ou ~/.config/ClaudePet/config.toml (Linux),
//! criada com padrões se não existir.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Modelo passado ao `claude --model` ("haiku", "sonnet", "opus" ou nome completo).
    pub model: String,
    /// Intervalo (min, max) em minutos entre os balões "clique em mim para uma dica".
    pub tip_interval_min: [f32; 2],
    /// Velocidade de caminhada em pixels lógicos por segundo.
    pub walk_speed: f32,
    /// Escala do sprite (sprite de 32 px * scale).
    pub scale: f32,
    /// Se o chat já abre com "Enviar print da tela" marcado.
    pub capture_default: bool,
    /// Caminho opcional do claude (senão: PATH, depois ~/.local/bin).
    pub claude_path: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model: "haiku".into(),
            tip_interval_min: [3.0, 8.0],
            walk_speed: 40.0,
            scale: 3.0,
            capture_default: true,
            claude_path: None,
        }
    }
}

/// Windows: %APPDATA%\ClaudePet — Linux: $XDG_CONFIG_HOME/ClaudePet (padrão ~/.config/ClaudePet).
pub fn app_dir() -> PathBuf {
    #[cfg(windows)]
    let base = PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into()));
    #[cfg(not(windows))]
    let base = xdg_dir("XDG_CONFIG_HOME", ".config");
    base.join("ClaudePet")
}

#[cfg(not(windows))]
fn xdg_dir(var: &str, fallback_in_home: &str) -> PathBuf {
    match std::env::var_os(var).filter(|v| !v.is_empty()) {
        Some(v) => PathBuf::from(v),
        None => std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from).join(fallback_in_home),
    }
}

/// Pasta de trabalho isolada onde o claude.exe roda (sem CLAUDE.md de projeto) e onde ficam os prints.
pub fn work_dir() -> PathBuf {
    #[cfg(windows)]
    let base = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into()));
    #[cfg(not(windows))]
    let base = xdg_dir("XDG_DATA_HOME", ".local/share");
    base.join("ClaudePet").join("work")
}

pub fn config_path() -> PathBuf {
    app_dir().join("config.toml")
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                eprintln!("config.toml inválido ({e}); usando padrões");
                Config::default()
            }),
            Err(_) => {
                let cfg = Config::default();
                let _ = std::fs::create_dir_all(app_dir());
                if let Ok(text) = toml::to_string_pretty(&cfg) {
                    let header = "# ClaudePet — edite e use \"Recarregar config\" no ícone da bandeja.\n\
                                  # model: haiku | sonnet | opus (usa sua assinatura via claude.exe)\n\
                                  # claude_path = \"C:\\\\caminho\\\\claude.exe\"  (opcional; no Linux: /caminho/para/claude)\n\n";
                    let _ = std::fs::write(&path, format!("{header}{text}"));
                }
                cfg
            }
        }
    }

    pub fn tip_interval_secs(&self) -> f64 {
        let [a, b] = self.tip_interval_min;
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let min = lo.max(0.1) as f64 * 60.0;
        let max = hi.max(0.1) as f64 * 60.0;
        min + fastrand::f64() * (max - min)
    }
}
