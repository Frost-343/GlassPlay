use crate::theme::ThemeId;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use windows::core::PCWSTR;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_VALUE_NAME: &str = "GlassPlay";
const LEGACY_AUTOSTART_VALUE_NAME: &str = "SpotifyGlass";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PillSize {
    Nano,
    Mini,
    #[default]
    Normal,
}

impl PillSize {
    pub const ALL: [PillSize; 3] = [PillSize::Nano, PillSize::Mini, PillSize::Normal];

    pub const fn index(self) -> usize {
        match self {
            PillSize::Nano => 0,
            PillSize::Mini => 1,
            PillSize::Normal => 2,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            PillSize::Nano => PillSize::Mini,
            PillSize::Mini => PillSize::Normal,
            PillSize::Normal => PillSize::Nano,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            PillSize::Nano => "Nano",
            PillSize::Mini => "Mini",
            PillSize::Normal => "Normal",
        }
    }

    pub const fn chip_label(self) -> &'static str {
        match self {
            PillSize::Nano => "Pill: Nano",
            PillSize::Mini => "Pill: Mini",
            PillSize::Normal => "Pill: Normal",
        }
    }

    pub const fn config_key(self) -> &'static str {
        match self {
            PillSize::Nano => "nano",
            PillSize::Mini => "mini",
            PillSize::Normal => "normal",
        }
    }

    pub fn from_config_key(key: &str) -> Option<Self> {
        match key {
            "nano" => Some(PillSize::Nano),
            "mini" => Some(PillSize::Mini),
            "normal" => Some(PillSize::Normal),
            _ => None,
        }
    }

    pub const fn logical_size(self) -> (f32, f32) {
        match self {
            PillSize::Nano => (190.0, 38.0),
            PillSize::Mini => (224.0, 44.0),
            PillSize::Normal => (256.0, 52.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub opacity: f32,
    pub adaptive_tint: bool,
    pub backdrop_blur: bool,
    pub light_glass: bool,
    pub theme: ThemeId,
    pub pill_size: PillSize,
    pub audio_reactive: bool,
    pub high_fps: bool,
    pub pinned_expanded: bool,
    pub lock_position: bool,
    pub auto_hide_idle: bool,
    pub always_on_top: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            opacity: 0.50,
            adaptive_tint: true,
            backdrop_blur: true,
            light_glass: false,
            theme: ThemeId::LiquidDark,
            pill_size: PillSize::Normal,
            audio_reactive: false,
            high_fps: true,
            pinned_expanded: false,
            lock_position: false,
            auto_hide_idle: false,
            always_on_top: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("GlassPlay").join("config.json")
    }

    pub fn legacy_config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("SpotifyGlass").join("config.json")
    }

    fn parse_config(content: &str) -> Option<Self> {
        let mut cfg = serde_json::from_str::<Self>(content).ok()?;
        cfg.opacity = cfg.opacity.clamp(0.10, 0.95);
        if !content.contains("\"theme\"") && cfg.light_glass {
            cfg.theme = ThemeId::LiquidLight;
        }
        cfg.light_glass = cfg.theme.is_light();
        Some(cfg)
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Some(cfg) = Self::parse_config(&content) {
                return cfg;
            }
        }
        let legacy = Self::legacy_config_path();
        if let Ok(content) = fs::read_to_string(&legacy) {
            if let Some(cfg) = Self::parse_config(&content) {
                cfg.save();
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, json);
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn is_autostart_enabled() -> bool {
    let subkey = to_wide(RUN_SUBKEY);
    let value_name = to_wide(AUTOSTART_VALUE_NAME);
    let legacy_name = to_wide(LEGACY_AUTOSTART_VALUE_NAME);
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let mut size: u32 = 0;
        let current_exists = RegQueryValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        )
        .is_ok()
            && size > 0;
        let mut legacy_size: u32 = 0;
        let legacy_exists = !current_exists
            && RegQueryValueExW(
                hkey,
                PCWSTR(legacy_name.as_ptr()),
                None,
                None,
                None,
                Some(&mut legacy_size),
            )
            .is_ok()
            && legacy_size > 0;
        let _ = RegCloseKey(hkey);
        current_exists || legacy_exists
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let subkey = to_wide(RUN_SUBKEY);
    let value_name = to_wide(AUTOSTART_VALUE_NAME);
    let legacy_name = to_wide(LEGACY_AUTOSTART_VALUE_NAME);

    unsafe {
        let mut hkey = Default::default();
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| format!("No se pudo abrir el registro de inicio: {e}"))?;

        let _ = RegDeleteValueW(hkey, PCWSTR(legacy_name.as_ptr()));

        let result = if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
            let quoted = format!("\"{}\"", exe.display());
            let wide_val = to_wide(&quoted);
            let bytes = std::slice::from_raw_parts(
                wide_val.as_ptr() as *const u8,
                wide_val.len() * std::mem::size_of::<u16>(),
            );
            RegSetValueExW(hkey, PCWSTR(value_name.as_ptr()), 0, REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| format!("No se pudo escribir la clave de inicio: {e}"))
        } else {
            // Ignore error if value does not exist.
            let _ = RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr()));
            Ok(())
        };

        let _ = RegCloseKey(hkey);
        result
    }
}
