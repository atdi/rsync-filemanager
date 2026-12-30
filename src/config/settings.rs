use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Default remote path on Hetzner Storage Box.
pub const DEFAULT_REMOTE_PATH: &str = "/home";

/// Connection settings for the Hetzner Storage Box.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionSettings {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub use_key_auth: bool,
    #[serde(default)]
    pub key_path: Option<String>,
}

impl Default for ConnectionSettings {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 22,
            username: String::new(),
            password: String::new(),
            use_key_auth: false,
            key_path: None,
        }
    }
}

/// Application settings persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub connection: ConnectionSettings,
    /// Local directory where downloaded files are saved.
    pub download_dir: PathBuf,
    /// Last browsed remote path.
    #[serde(default = "default_remote_path")]
    pub last_remote_path: String,
    /// Window width.
    #[serde(default = "default_window_width")]
    pub window_width: u32,
    /// Window height.
    #[serde(default = "default_window_height")]
    pub window_height: u32,
}

fn default_remote_path() -> String {
    DEFAULT_REMOTE_PATH.to_string()
}

fn default_window_width() -> u32 {
    1024
}

fn default_window_height() -> u32 {
    768
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            connection: ConnectionSettings::default(),
            download_dir: dirs::download_dir().unwrap_or_else(|| PathBuf::from(".")),
            last_remote_path: default_remote_path(),
            window_width: default_window_width(),
            window_height: default_window_height(),
        }
    }
}

impl AppSettings {
    /// Get the platform-specific config directory for this app.
    fn config_dir() -> Result<PathBuf> {
        let dir = dirs::config_dir()
            .context("Could not determine config directory")?
            .join("rsync-filemanager");
        Ok(dir)
    }

    /// Get the path to the settings file.
    fn settings_path() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("settings.json"))
    }

    /// Load settings from disk, or return defaults if not found.
    pub fn load() -> Result<Self> {
        let path = Self::settings_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read settings from {:?}", path))?;
        let settings: AppSettings = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse settings from {:?}", path))?;
        Ok(settings)
    }

    /// Save settings to disk.
    pub fn save(&self) -> Result<()> {
        let dir = Self::config_dir()?;
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create config directory: {:?}", dir))?;
        let path = Self::settings_path()?;
        let content = serde_json::to_string_pretty(self)
            .context("Failed to serialize settings")?;
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write settings to {:?}", path))?;
        Ok(())
    }
}
