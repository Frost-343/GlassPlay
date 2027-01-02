use crate::theme::ThemeId;
use crate::ui_layout::RectF;

pub(crate) const CLIENT_W: f32 = 836.0;
pub(crate) const CLIENT_H: f32 = 640.0;


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ThemeCategory {
    All,
    Dmc5,
    Vocaloid,
    Game,
    AppOs,
    Retro,
    Glass,
}

impl ThemeCategory {
    pub(crate) const ALL: [ThemeCategory; 7] = [
        Self::All,
        Self::Dmc5,
        Self::Vocaloid,
        Self::Game,
        Self::AppOs,
        Self::Retro,
        Self::Glass,
    ];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::All => "Todos",
            Self::Dmc5 => "DMC5",
            Self::Vocaloid => "Vocaloid",
            Self::Game => "Juego",
            Self::AppOs => "App/OS",
            Self::Retro => "Retro",
            Self::Glass => "Cristal",
        }
    }

    pub(crate) const fn of_theme(id: ThemeId) -> Self {
        match id {
            ThemeId::Vergil | ThemeId::Dante => Self::Dmc5,
            ThemeId::Miku | ThemeId::Teto | ThemeId::Neru => Self::Vocaloid,
            ThemeId::Zenless
            | ThemeId::StarRail
            | ThemeId::Minecraft
            | ThemeId::Warzone
            | ThemeId::Mythic => Self::Game,
            ThemeId::WhatsApp
            | ThemeId::YouTubeMusic
            | ThemeId::Discord
            | ThemeId::Xiaomi => Self::AppOs,
            ThemeId::Aero | ThemeId::Vintage | ThemeId::SilverPalace => Self::Retro,
            _ => Self::Glass,
        }
    }

    pub(crate) const fn matches(self, id: ThemeId) -> bool {
        matches!(self, Self::All) || Self::of_theme(id) as u8 == self as u8
    }
}

pub(crate) const PART_META: [(&str, &str); 6] = [
    ("◆", "Colores"),
    ("▣", "Fondo"),
    ("◎", "Carátula"),
    ("●", "Botones"),
    ("▬", "Barra"),
    ("ılı", "Espectro"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ColorSlot {
    Base,
    Accent1,
    Accent2,
    Text,
}

impl ColorSlot {
    pub(crate) const ALL: [ColorSlot; 4] = [Self::Base, Self::Accent1, Self::Accent2, Self::Text];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Base => "Base",
            Self::Accent1 => "Acento 1",
            Self::Accent2 => "Acento 2",
            Self::Text => "Fuente",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AdvDrag {
    Wheel,
    ValSlider,
    SatSlider,
    RadSlider,
}

pub(crate) struct GradientPreset {
    pub(crate) name: &'static str,
    pub(crate) base: [u8; 3],
    pub(crate) accent1: [u8; 3],
    pub(crate) accent2: [u8; 3],
}

pub(crate) const GRADIENT_PRESETS: [GradientPreset; 12] = [
    GradientPreset { name: "Cyber Neon", base: [10, 14, 24],   accent1: [0, 229, 255],   accent2: [255, 42, 164] },
    GradientPreset { name: "Yamato",     base: [9, 13, 24],    accent1: [76, 201, 255],  accent2: [159, 114, 255] },
    GradientPreset { name: "Hellfire",   base: [22, 9, 11],    accent1: [236, 36, 58],   accent2: [255, 138, 34] },
    GradientPreset { name: "Aurora",     base: [10, 20, 22],   accent1: [46, 236, 178],  accent2: [86, 146, 255] },
    GradientPreset { name: "Atardecer",  base: [24, 13, 20],   accent1: [255, 102, 82],  accent2: [255, 204, 72] },
    GradientPreset { name: "Sakura",     base: [24, 13, 20],   accent1: [255, 118, 178], accent2: [255, 202, 224] },
    GradientPreset { name: "Oro Real",   base: [18, 15, 10],   accent1: [246, 200, 84],  accent2: [232, 126, 48] },
    GradientPreset { name: "Océano",     base: [8, 16, 28],    accent1: [36, 142, 255],  accent2: [38, 224, 212] },
    GradientPreset { name: "Esmeralda",  base: [9, 21, 16],    accent1: [30, 215, 96],   accent2: [164, 248, 92] },
    GradientPreset { name: "Amatista",   base: [16, 11, 26],   accent1: [174, 96, 255],  accent2: [242, 92, 198] },
    GradientPreset { name: "Glaciar",    base: [236, 242, 250],accent1: [42, 142, 246],  accent2: [120, 198, 255] },
    GradientPreset { name: "Vaporwave",  base: [19, 10, 28],   accent1: [255, 94, 184],  accent2: [64, 226, 255] },
];

/// Converts sRGB `[r, g, b]` (`0..=255`) to HSV `(h: 0..360, s: 0..1, v: 0..1)`.
pub(crate) fn rgb_to_hsv(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d < 1e-5 {
        0.0
    } else if (max - r).abs() < 1e-5 {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-5 {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max < 1e-5 { 0.0 } else { d / max };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
}

/// Converts HSV `(h: degrees, s: 0..1, v: 0..1)` to sRGB `[r, g, b]` (`0..=255`).
pub(crate) fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EditorHit {
    None,
    TabMixer,
    TabColors,
    PreviewSwatch(ColorSlot),
    HeaderRandom,
    HeaderPixelFont,
    HeaderLivePreview,
    PartCard(usize),
    PartPrev(usize),
    PartNext(usize),
    ApplyAllFromActive,
    CategoryTab(usize),
    ThemeCard(ThemeId),
    // Advanced Color Studio controls
    AdvSlot(ColorSlot),
    AdvWheel,
    AdvValSlider,
    AdvSatSlider,
    AdvRadSlider,
    AdvSwap,
    AdvComplement,
    AdvAnalogous,
    AdvAutoBase,
    AdvResetColors,
    AdvFlipLightDark,
    AdvTintBaseToggle,
    AdvGradient(usize),
    PresetRow(usize),
    PresetNew,
    PresetDup,
    PresetDel,
    BtnReset,
    BtnClose,
    BtnSave,
}

impl EditorHit {
    pub(crate) fn is_interactive(self) -> bool {
        !matches!(self, Self::None)
    }
}

// Shared logical DIP geometry helpers (used by both hit-testing and Direct2D rendering)
pub(crate) fn rect_header_random() -> RectF {
    RectF::new(472.0, 13.0, 102.0, 26.0)
}
pub(crate) fn rect_header_pixel() -> RectF {
    RectF::new(580.0, 13.0, 88.0, 26.0)
}
pub(crate) fn rect_header_live() -> RectF {
    RectF::new(674.0, 13.0, 146.0, 26.0)
}
// Primary Right-Column Mode Tabs (y: 62..94)
pub(crate) fn rect_tab_mixer() -> RectF {
    RectF::new(347.0, 65.0, 234.0, 26.0)
}
pub(crate) fn rect_tab_colors() -> RectF {
    RectF::new(583.0, 65.0, 234.0, 26.0)
}
// Clickable palette swatches inside the left live preview showcase
pub(crate) fn rect_preview_swatch(i: usize) -> RectF {
    RectF::new(26.0 + i as f32 * 74.0, 274.0, 70.0, 22.0)
}
// Advanced Color Studio geometry (right column x: 344..820, y: 102..576)
pub(crate) fn adv_wheel_center() -> (f32, f32, f32) {
    (438.0, 224.0, 72.0)
}
pub(crate) fn rect_adv_slot(slot: ColorSlot) -> RectF {
    let idx = match slot {
        ColorSlot::Base => 0,
        ColorSlot::Accent1 => 1,
        ColorSlot::Accent2 => 2,
        ColorSlot::Text => 3,
    };
    RectF::new(356.0 + idx as f32 * 114.5, 111.0, 108.5, 26.0)
}
pub(crate) fn rect_adv_val_slider() -> RectF {
    RectF::new(528.0, 202.0, 280.0, 10.0)
}
pub(crate) fn rect_adv_sat_slider() -> RectF {
    RectF::new(528.0, 240.0, 280.0, 10.0)
}
pub(crate) fn rect_adv_rad_slider() -> RectF {
    RectF::new(528.0, 278.0, 280.0, 10.0)
}
pub(crate) fn rect_adv_extra(i: usize) -> RectF {
    const X_W: [(f32, f32); 5] = [
        (356.0, 86.0), // Invertir
        (448.0, 88.0), // Opuesto
        (542.0, 92.0), // Armónico
        (640.0, 90.0), // Fondo Auto
        (736.0, 72.0), // Reset
    ];
    let (x, w) = X_W[i.min(4)];
    RectF::new(x, 320.0, w, 26.0)
}
pub(crate) fn rect_adv_flip_mode() -> RectF {
    RectF::new(560.0, 374.0, 114.0, 22.0)
}
pub(crate) fn rect_adv_tint_base() -> RectF {
    RectF::new(680.0, 374.0, 128.0, 22.0)
}
pub(crate) fn rect_adv_gradient(i: usize) -> RectF {
    let col = (i % 4) as f32;
    let row = (i / 4) as f32;
    RectF::new(356.0 + col * 114.0, 404.0 + row * 55.0, 108.0, 49.0)
}
pub(crate) fn rect_name_box() -> RectF {
    RectF::new(88.0, 325.0, 230.0, 30.0)
}
pub(crate) fn rect_preset_new() -> RectF {
    RectF::new(142.0, 379.0, 58.0, 24.0)
}
pub(crate) fn rect_preset_dup() -> RectF {
    RectF::new(204.0, 379.0, 60.0, 24.0)
}
pub(crate) fn rect_preset_del() -> RectF {
    RectF::new(268.0, 379.0, 50.0, 24.0)
}
pub(crate) fn rect_presets_viewport() -> RectF {
    RectF::new(24.0, 412.0, 296.0, 156.0)
}
pub(crate) fn rect_apply_all_btn() -> RectF {
    RectF::new(604.0, 107.0, 204.0, 22.0)
}
pub(crate) fn rect_part_card(i: usize) -> RectF {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    RectF::new(356.0 + col * 153.0, 136.0 + row * 56.0, 146.0, 49.0)
}
pub(crate) fn rect_part_prev(i: usize) -> RectF {
    let r = rect_part_card(i);
    RectF::new(r.right() - 42.0, r.y + 5.0, 18.0, 18.0)
}
pub(crate) fn rect_part_next(i: usize) -> RectF {
    let r = rect_part_card(i);
    RectF::new(r.right() - 22.0, r.y + 5.0, 18.0, 18.0)
}
pub(crate) fn rect_category_tab(i: usize) -> RectF {
    // 7 tabs cleanly spanning x = 356..808 (452px)
    const WIDTHS: [f32; 7] = [56.0, 56.0, 68.0, 56.0, 64.0, 54.0, 62.0];
    let mut x = 356.0f32;
    for w in WIDTHS.iter().take(i) {
        x += w + 6.0;
    }
    RectF::new(x, 292.0, WIDTHS[i], 23.0)
}
pub(crate) fn rect_grid_viewport() -> RectF {
    RectF::new(356.0, 323.0, 446.0, 244.0)
}
pub(crate) fn rect_btn_reset() -> RectF {
    RectF::new(446.0, 593.0, 114.0, 34.0)
}
pub(crate) fn rect_btn_close() -> RectF {
    RectF::new(568.0, 593.0, 80.0, 34.0)
}
pub(crate) fn rect_btn_save() -> RectF {
    RectF::new(656.0, 593.0, 164.0, 34.0)
}

#[cfg(test)]
mod tests {
    use super::{hsv_to_rgb, rgb_to_hsv};

    #[test]
    fn hsv_rgb_roundtrip_is_accurate() {
        let samples = [
            [0, 229, 255],
            [236, 36, 58],
            [246, 200, 84],
            [159, 114, 255],
            [18, 22, 34],
            [244, 246, 252],
            [30, 215, 96],
        ];
        for rgb in samples {
            let (h, s, v) = rgb_to_hsv(rgb);
            let back = hsv_to_rgb(h, s, v);
            for ch in 0..3 {
                assert!(
                    (rgb[ch] as i16 - back[ch] as i16).abs() <= 1,
                    "mismatch for {rgb:?} -> ({h:.1},{s:.2},{v:.2}) -> {back:?}"
                );
            }
        }
    }
}
