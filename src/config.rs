use crate::theme::{CustomTheme, ThemeId};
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
    Large,
}

impl PillSize {
    pub const ALL: [PillSize; 4] = [
        PillSize::Nano,
        PillSize::Mini,
        PillSize::Normal,
        PillSize::Large,
    ];

    pub const fn index(self) -> usize {
        match self {
            PillSize::Nano => 0,
            PillSize::Mini => 1,
            PillSize::Normal => 2,
            PillSize::Large => 3,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            PillSize::Nano => PillSize::Mini,
            PillSize::Mini => PillSize::Normal,
            PillSize::Normal => PillSize::Large,
            PillSize::Large => PillSize::Nano,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            PillSize::Nano => "Nano",
            PillSize::Mini => "Mini",
            PillSize::Normal => "Normal",
            PillSize::Large => "Grande",
        }
    }

    pub const fn chip_label(self) -> &'static str {
        match self {
            PillSize::Nano => "Pill: Nano",
            PillSize::Mini => "Pill: Mini",
            PillSize::Normal => "Pill: Normal",
            PillSize::Large => "Pill: Grande",
        }
    }

    pub const fn config_key(self) -> &'static str {
        match self {
            PillSize::Nano => "nano",
            PillSize::Mini => "mini",
            PillSize::Normal => "normal",
            PillSize::Large => "large",
        }
    }

    pub fn from_config_key(key: &str) -> Option<Self> {
        match key {
            "nano" => Some(PillSize::Nano),
            "mini" => Some(PillSize::Mini),
            "normal" => Some(PillSize::Normal),
            "large" => Some(PillSize::Large),
            _ => None,
        }
    }

    pub const fn logical_size(self) -> (f32, f32) {
        match self {
            PillSize::Nano => (190.0, 38.0),
            PillSize::Mini => (224.0, 44.0),
            PillSize::Normal => (256.0, 52.0),
            PillSize::Large => (316.0, 52.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TintLevel {
    Off,
    Subtle,
    #[default]
    Medium,
    Vivid,
}

impl TintLevel {
    pub const fn next(self) -> Self {
        match self {
            TintLevel::Off => TintLevel::Subtle,
            TintLevel::Subtle => TintLevel::Medium,
            TintLevel::Medium => TintLevel::Vivid,
            TintLevel::Vivid => TintLevel::Off,
        }
    }

    pub const fn is_enabled(self) -> bool {
        !matches!(self, TintLevel::Off)
    }

    pub const fn label(self) -> &'static str {
        match self {
            TintLevel::Off => "OFF",
            TintLevel::Subtle => "Sutil",
            TintLevel::Medium => "Medio",
            TintLevel::Vivid => "Vivo",
        }
    }

    pub const fn chip_label(self) -> &'static str {
        match self {
            TintLevel::Off => "Tinte: OFF",
            TintLevel::Subtle => "Tinte: Sutil",
            TintLevel::Medium => "Tinte: Medio",
            TintLevel::Vivid => "Tinte: Vivo",
        }
    }

    /// Blend factor between theme palette (0.0) and cover palette (1.0).
    pub const fn blend(self) -> f32 {
        match self {
            TintLevel::Off => 0.0,
            TintLevel::Subtle => 0.42,
            TintLevel::Medium => 0.78,
            TintLevel::Vivid => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlassLevel {
    Off,
    Low,
    #[default]
    Medium,
    High,
}

impl GlassLevel {
    pub const fn next(self) -> Self {
        match self {
            GlassLevel::Off => GlassLevel::Low,
            GlassLevel::Low => GlassLevel::Medium,
            GlassLevel::Medium => GlassLevel::High,
            GlassLevel::High => GlassLevel::Off,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            GlassLevel::Off => "OFF",
            GlassLevel::Low => "Bajo",
            GlassLevel::Medium => "Medio",
            GlassLevel::High => "Alto",
        }
    }

    pub const fn chip_label(self) -> &'static str {
        match self {
            GlassLevel::Off => "Cristal FX: OFF",
            GlassLevel::Low => "Cristal FX: Bajo",
            GlassLevel::Medium => "Cristal FX: Medio",
            GlassLevel::High => "Cristal FX: Alto",
        }
    }

    /// Numeric code sent to the Liquid Glass HLSL shader (0.0 = Bajo, 1.0 = Medio, 2.0 = Alto).
    pub const fn shader_code(self) -> f32 {
        match self {
            GlassLevel::Off | GlassLevel::Low => 0.0,
            GlassLevel::Medium => 1.0,
            GlassLevel::High => 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReactiveLevel {
    #[default]
    Off,
    Subtle,
    Medium,
    High,
}

impl ReactiveLevel {
    pub const ALL: [ReactiveLevel; 4] = [
        ReactiveLevel::Off,
        ReactiveLevel::Subtle,
        ReactiveLevel::Medium,
        ReactiveLevel::High,
    ];

    pub const fn next(self) -> Self {
        match self {
            ReactiveLevel::Off => ReactiveLevel::Subtle,
            ReactiveLevel::Subtle => ReactiveLevel::Medium,
            ReactiveLevel::Medium => ReactiveLevel::High,
            ReactiveLevel::High => ReactiveLevel::Off,
        }
    }

    pub const fn is_enabled(self) -> bool {
        !matches!(self, ReactiveLevel::Off)
    }

    pub const fn config_key(self) -> &'static str {
        match self {
            ReactiveLevel::Off => "off",
            ReactiveLevel::Subtle => "subtle",
            ReactiveLevel::Medium => "medium",
            ReactiveLevel::High => "high",
        }
    }

    pub fn from_config_key(key: &str) -> Option<Self> {
        match key {
            "off" => Some(ReactiveLevel::Off),
            "subtle" => Some(ReactiveLevel::Subtle),
            "medium" => Some(ReactiveLevel::Medium),
            "high" => Some(ReactiveLevel::High),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            ReactiveLevel::Off => "OFF",
            ReactiveLevel::Subtle => "Sutil",
            ReactiveLevel::Medium => "Medio",
            ReactiveLevel::High => "Alto",
        }
    }

    pub const fn chip_label(self) -> &'static str {
        match self {
            ReactiveLevel::Off => "Reactivo: OFF",
            ReactiveLevel::Subtle => "Reactivo: Sutil",
            ReactiveLevel::Medium => "Reactivo: Medio",
            ReactiveLevel::High => "Reactivo: Alto",
        }
    }

    /// Global intensity scalar applied to reactive visual effects (glow, pulse, rim, shader).
    pub const fn intensity(self) -> f32 {
        match self {
            ReactiveLevel::Off => 0.0,
            ReactiveLevel::Subtle => 0.55,
            ReactiveLevel::Medium => 0.88,
            ReactiveLevel::High => 1.18,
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
    pub tint_level: TintLevel,
    pub backdrop_blur: bool,
    pub light_glass: bool,
    pub theme: ThemeId,
    #[serde(default)]
    pub custom_themes: Vec<CustomTheme>,
    #[serde(default)]
    pub active_custom_theme: Option<usize>,
    pub pill_size: PillSize,
    pub pill_controls: bool,
    pub card_width: f32,
    pub card_height: f32,
    pub glass_level: GlassLevel,
    pub reactive_level: ReactiveLevel,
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
            tint_level: TintLevel::Medium,
            backdrop_blur: true,
            light_glass: false,
            theme: ThemeId::LiquidDark,
            custom_themes: Vec::new(),
            active_custom_theme: None,
            pill_size: PillSize::Normal,
            pill_controls: true,
            card_width: 344.0,
            card_height: 180.0,
            glass_level: GlassLevel::Medium,
            reactive_level: ReactiveLevel::Off,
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
    fn app_data_config(folder: &str) -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join(folder).join("config.json")
    }

    pub fn config_path() -> PathBuf {
        Self::app_data_config("GlassPlay")
    }

    pub fn legacy_config_path() -> PathBuf {
        Self::app_data_config("SpotifyGlass")
    }

    fn parse_config(content: &str) -> Option<Self> {
        let mut cfg = serde_json::from_str::<Self>(content).ok()?;
        cfg.opacity = cfg.opacity.clamp(0.10, 0.95);
        cfg.card_width = cfg.card_width.clamp(320.0, 520.0);
        cfg.card_height = cfg.card_height.clamp(164.0, 260.0);
        if !content.contains("\"theme\"") && cfg.light_glass {
            cfg.theme = ThemeId::LiquidLight;
        }
        if !content.contains("\"tint_level\"") {
            cfg.tint_level = if cfg.adaptive_tint {
                TintLevel::Medium
            } else {
                TintLevel::Off
            };
        }
        cfg.adaptive_tint = cfg.tint_level.is_enabled();
        if !content.contains("\"reactive_level\"") && cfg.audio_reactive {
            cfg.reactive_level = ReactiveLevel::Medium;
        }
        cfg.audio_reactive = cfg.reactive_level.is_enabled();
        if cfg
            .active_custom_theme
            .is_some_and(|i| i >= cfg.custom_themes.len())
        {
            cfg.active_custom_theme = None;
        }
        cfg.light_glass = cfg
            .active_custom_theme
            .and_then(|i| cfg.custom_themes.get(i))
            .map(|c| c.is_light())
            .unwrap_or_else(|| cfg.theme.is_light());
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
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, &json).is_ok() && fs::rename(&tmp, &path).is_err() {
                let _ = fs::write(&path, &json);
                let _ = fs::remove_file(&tmp);
            }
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
    let wide_val = if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
        let quoted = format!("\"{}\"", exe.display());
        Some(to_wide(&quoted))
    } else {
        None
    };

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

        let result = if let Some(wide_val) = wide_val {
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
