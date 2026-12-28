use crate::audio::AudioState;
use crate::config::{AppConfig, PillSize};
use crate::smtc::MediaState;
use crate::theme::ThemeId;
use std::time::Instant;

pub const CARD_W: f32 = 344.0;
pub const CARD_H: f32 = 180.0;
pub const SETTINGS_W: f32 = 344.0;
pub const SETTINGS_H: f32 = 406.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Themes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiMode {
    Pill,
    Card,
    Settings,
}

impl UiMode {
    pub fn logical_size(self, pill_size: PillSize) -> (f32, f32) {
        match self {
            UiMode::Pill => pill_size.logical_size(),
            UiMode::Card => (CARD_W, CARD_H),
            UiMode::Settings => (SETTINGS_W, SETTINGS_H),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    #[inline]
    pub fn right(self) -> f32 {
        self.x + self.w
    }

    #[inline]
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    #[inline]
    pub fn center(self) -> (f32, f32) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    #[inline]
    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Rgb {
    pub const fn from_u8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }

    pub fn lerp(self, target: Self, t: f32) -> Self {
        Self {
            r: self.r + (target.r - self.r) * t,
            g: self.g + (target.g - self.g) * t,
            b: self.b + (target.b - self.b) * t,
        }
    }

    pub fn dist(self, other: Self) -> f32 {
        (self.r - other.r).abs() + (self.g - other.g).abs() + (self.b - other.b).abs()
    }
}

pub const DEFAULT_ACCENT1: Rgb = Rgb::from_u8(30, 215, 96);
pub const DEFAULT_ACCENT2: Rgb = Rgb::from_u8(64, 165, 255);

/// 12-hue HSL bucket clustering extracted from premultiplied BGRA pixels.
pub fn extract_dual_palette_from_bgra(bgra: &[u8], width: u32, height: u32) -> (Rgb, Rgb) {
    if width == 0 || height == 0 || bgra.len() < (width as usize * height as usize * 4) {
        return (DEFAULT_ACCENT1, DEFAULT_ACCENT2);
    }

    #[derive(Clone, Copy, Default)]
    struct Bucket {
        r: f32,
        g: f32,
        b: f32,
        w: f32,
    }

    let mut buckets = [Bucket::default(); 12];
    let mut fallback_r = 0.0f32;
    let mut fallback_g = 0.0f32;
    let mut fallback_b = 0.0f32;
    let mut fallback_n = 0.0f32;

    let step_x = (width / 24).max(1);
    let step_y = (height / 24).max(1);

    let mut y = 0u32;
    while y < height {
        let mut x = 0u32;
        while x < width {
            let idx = ((y * width + x) as usize) * 4;
            let a = bgra[idx + 3] as f32 / 255.0;
            if a > 0.2 {
                // Unpremultiply safely
                let b = (bgra[idx] as f32 / a).clamp(0.0, 255.0);
                let g = (bgra[idx + 1] as f32 / a).clamp(0.0, 255.0);
                let r = (bgra[idx + 2] as f32 / a).clamp(0.0, 255.0);

                fallback_r += r;
                fallback_g += g;
                fallback_b += b;
                fallback_n += 1.0;

                let rn = r / 255.0;
                let gn = g / 255.0;
                let bn = b / 255.0;
                let max = rn.max(gn).max(bn);
                let min = rn.min(gn).min(bn);
                let d = max - min;
                let l = (max + min) * 0.5;
                let s = if d == 0.0 {
                    0.0
                } else {
                    d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-4)
                };

                if s >= 0.14 && l >= 0.08 && l <= 0.94 {
                    let mut h = 0.0f32;
                    if d > 0.0 {
                        if (max - rn).abs() < 1e-5 {
                            h = ((gn - bn) / d).rem_euclid(6.0);
                        } else if (max - gn).abs() < 1e-5 {
                            h = (bn - rn) / d + 2.0;
                        } else {
                            h = (rn - gn) / d + 4.0;
                        }
                        h = (h * 60.0 + 360.0).rem_euclid(360.0);
                    }
                    let bi = ((h / 30.0).floor() as usize).min(11);
                    let weight = s.powf(1.8) * (1.0 - (l - 0.52).abs() * 1.15);
                    if weight > 0.0 {
                        buckets[bi].r += r * weight;
                        buckets[bi].g += g * weight;
                        buckets[bi].b += b * weight;
                        buckets[bi].w += weight;
                    }
                }
            }
            x += step_x;
        }
        y += step_y;
    }

    let normalize_color = |r: f32, g: f32, b: f32| -> Rgb {
        let max_c = r.max(g).max(b).max(1.0);
        let min_c = r.min(g).min(b);
        let avg = (r + g + b) / 3.0;
        let sat_boost = 1.25;
        let nr = avg + (r - avg) * sat_boost;
        let ng = avg + (g - avg) * sat_boost;
        let nb = avg + (b - avg) * sat_boost;
        let max_n = nr.max(ng).max(nb).max(1.0);
        let lift = (185.0 / max_n).max(1.0);

        if max_c - min_c < 12.0 {
            let l_gray = (185.0 / max_c).max(1.0);
            Rgb {
                r: (r * l_gray / 255.0).clamp(0.0, 1.0),
                g: (g * l_gray / 255.0).clamp(0.0, 1.0),
                b: (b * l_gray / 255.0).clamp(0.0, 1.0),
            }
        } else {
            Rgb {
                r: (nr * lift / 255.0).clamp(0.0, 1.0),
                g: (ng * lift / 255.0).clamp(0.0, 1.0),
                b: (nb * lift / 255.0).clamp(0.0, 1.0),
            }
        }
    };

    let mut ranked: Vec<(usize, Bucket)> = buckets
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, bk)| bk.w > 0.05)
        .collect();
    ranked.sort_by(|a, b| b.1.w.partial_cmp(&a.1.w).unwrap_or(std::cmp::Ordering::Equal));

    if let Some(&(idx1, b1)) = ranked.first() {
        let c1 = normalize_color(b1.r / b1.w, b1.g / b1.w, b1.b / b1.w);
        let b2 = ranked
            .iter()
            .find(|(idx, _)| {
                let d = idx.abs_diff(idx1);
                d.min(12 - d) >= 2
            })
            .map(|(_, b)| *b)
            .or_else(|| ranked.get(1).map(|(_, b)| *b))
            .unwrap_or(b1);
        let c2 = normalize_color(b2.r / b2.w, b2.g / b2.w, b2.b / b2.w);
        (c1, c2)
    } else if fallback_n > 0.0 {
        let c = normalize_color(
            fallback_r / fallback_n,
            fallback_g / fallback_n,
            fallback_b / fallback_n,
        );
        (c, c)
    } else {
        (DEFAULT_ACCENT1, DEFAULT_ACCENT2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipId {
    Blur,
    Tint,
    LightGlass,
    AudioReactive,
    LockPos,
    AutoHide,
    GameMode,
    HighFps,
    Autostart,
    PillSize,
    Center,
    Hide,
}

impl ChipId {
    pub fn label(self) -> &'static str {
        match self {
            ChipId::Blur => "Blur fondo",
            ChipId::Tint => "Tinte carátula",
            ChipId::LightGlass => "Cristal claro",
            ChipId::AudioReactive => "Reactivo",
            ChipId::LockPos => "Fijar pos.",
            ChipId::AutoHide => "Auto-ocultar",
            ChipId::GameMode => "Modo Juego",
            ChipId::HighFps => "Alto FPS",
            ChipId::Autostart => "Inicio Windows",
            ChipId::PillSize => "Pill: Normal",
            ChipId::Center => "Centrar",
            ChipId::Hide => "Ocultar",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    None,
    DragArea,
    CardArt,
    CopyBtn,
    PinBtn,
    SettingsBtn,
    ProgressSlider,
    OpenSpotifyBtn,
    PrevBtn,
    PlayPauseBtn,
    NextBtn,
    MuteBtn,
    VolumeSlider,
    OpacitySlider,
    SettingsTab(SettingsTab),
    Chip(ChipId),
    Theme(ThemeId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragSlider {
    Progress,
    Volume,
    Opacity,
}

#[derive(Debug, Clone)]
pub struct ChipRect {
    pub id: ChipId,
    pub rect: RectF,
}

#[derive(Debug, Clone)]
pub struct ThemeChipRect {
    pub id: ThemeId,
    pub rect: RectF,
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub mode: UiMode,
    pub width: f32,
    pub height: f32,
    // Pill
    pub pill_art: RectF,
    pub pill_title: RectF,
    pub pill_artist: RectF,
    pub pill_ct_dot: RectF,
    pub pill_eq: RectF,
    // Card
    pub card_art: RectF,
    pub card_title: RectF,
    pub card_artist: RectF,
    pub copy_btn: RectF,
    pub pin_btn: RectF,
    pub settings_btn: RectF,
    pub progress_hit: RectF,
    pub progress_rail: RectF,
    pub time_elapsed: RectF,
    pub time_total: RectF,
    pub open_spotify_btn: RectF,
    pub prev_btn: RectF,
    pub play_pause_btn: RectF,
    pub next_btn: RectF,
    pub vol_capsule: RectF,
    pub mute_btn: RectF,
    pub vol_slider_hit: RectF,
    pub vol_pct: RectF,
    // Settings
    pub divider_y: f32,
    pub tab_bar: RectF,
    pub tab_general: RectF,
    pub tab_themes: RectF,
    pub opacity_label: RectF,
    pub opacity_slider_hit: RectF,
    pub opacity_val: RectF,
    pub chips: Vec<ChipRect>,
    pub theme_chips: Vec<ThemeChipRect>,
    pub wm_left: RectF,
    pub wm_right: RectF,
}

pub fn compute_layout(mode: UiMode, pill_size: PillSize) -> Layout {
    let (width, height) = mode.logical_size(pill_size);

    let chips = vec![
        // Row 1 (y=248) — 72 + 6 + 86 + 6 + 78 + 6 + 60 = 314.0
        ChipRect {
            id: ChipId::Blur,
            rect: RectF::new(15.0, 248.0, 72.0, 23.0),
        },
        ChipRect {
            id: ChipId::Tint,
            rect: RectF::new(93.0, 248.0, 86.0, 23.0),
        },
        ChipRect {
            id: ChipId::LightGlass,
            rect: RectF::new(185.0, 248.0, 78.0, 23.0),
        },
        ChipRect {
            id: ChipId::AudioReactive,
            rect: RectF::new(269.0, 248.0, 60.0, 23.0),
        },
        // Row 2 (y=277) — 68 + 6 + 84 + 6 + 80 + 6 + 64 = 314.0
        ChipRect {
            id: ChipId::LockPos,
            rect: RectF::new(15.0, 277.0, 68.0, 23.0),
        },
        ChipRect {
            id: ChipId::AutoHide,
            rect: RectF::new(89.0, 277.0, 84.0, 23.0),
        },
        ChipRect {
            id: ChipId::GameMode,
            rect: RectF::new(179.0, 277.0, 80.0, 23.0),
        },
        ChipRect {
            id: ChipId::HighFps,
            rect: RectF::new(265.0, 277.0, 64.0, 23.0),
        },
        // Row 3 (y=306) — 96 + 6 + 78 + 6 + 60 + 6 + 62 = 314.0
        ChipRect {
            id: ChipId::Autostart,
            rect: RectF::new(15.0, 306.0, 96.0, 23.0),
        },
        ChipRect {
            id: ChipId::PillSize,
            rect: RectF::new(117.0, 306.0, 78.0, 23.0),
        },
        ChipRect {
            id: ChipId::Center,
            rect: RectF::new(201.0, 306.0, 60.0, 23.0),
        },
        ChipRect {
            id: ChipId::Hide,
            rect: RectF::new(267.0, 306.0, 62.0, 23.0),
        },
    ];

    let mut theme_chips = Vec::with_capacity(ThemeId::ALL.len());
    let tw = 74.0;
    let th = 22.0;
    let tgap = 6.0;
    for (idx, theme_id) in ThemeId::ALL.iter().copied().enumerate() {
        let col = (idx % 4) as f32;
        let row = (idx / 4) as f32;
        theme_chips.push(ThemeChipRect {
            id: theme_id,
            rect: RectF::new(15.0 + col * (tw + tgap), 218.0 + row * (th + 5.0), tw, th),
        });
    }

    let (pill_art, pill_title, pill_artist, pill_ct_dot, pill_eq) = match pill_size {
        PillSize::Nano => (
            RectF::new(7.0, 7.0, 24.0, 24.0),
            RectF::new(38.0, 10.0, 118.0, 18.0),
            RectF::new(0.0, 0.0, 0.0, 0.0),
            RectF::new(158.0, 16.0, 6.0, 6.0),
            RectF::new(167.0, 12.0, 16.0, 14.0),
        ),
        PillSize::Mini => (
            RectF::new(8.0, 8.0, 28.0, 28.0),
            RectF::new(44.0, 7.0, 142.0, 17.0),
            RectF::new(44.0, 23.0, 142.0, 14.0),
            RectF::new(188.0, 19.0, 6.0, 6.0),
            RectF::new(198.0, 15.0, 16.0, 14.0),
        ),
        PillSize::Normal => (
            RectF::new(10.0, 9.5, 33.0, 33.0),
            RectF::new(53.0, 10.0, 160.0, 18.0),
            RectF::new(53.0, 27.5, 160.0, 15.0),
            RectF::new(217.0, 23.0, 6.0, 6.0),
            RectF::new(227.0, 19.0, 16.0, 14.0),
        ),
    };

    Layout {
        mode,
        width,
        height,
        // Pill (Nano / Mini / Normal)
        pill_art,
        pill_title,
        pill_artist,
        pill_ct_dot,
        pill_eq,
        // Card (344x180)
        card_art: RectF::new(15.0, 14.0, 54.0, 54.0),
        card_title: RectF::new(81.0, 18.0, 184.0, 22.0),
        card_artist: RectF::new(81.0, 42.0, 184.0, 18.0),
        copy_btn: RectF::new(272.0, 14.0, 26.0, 26.0),
        pin_btn: RectF::new(303.0, 14.0, 26.0, 26.0),
        settings_btn: RectF::new(303.0, 45.0, 26.0, 26.0),
        progress_hit: RectF::new(15.0, 78.0, 314.0, 16.0),
        progress_rail: RectF::new(15.0, 84.0, 314.0, 4.5),
        time_elapsed: RectF::new(15.0, 95.0, 60.0, 15.0),
        time_total: RectF::new(269.0, 95.0, 60.0, 15.0),
        open_spotify_btn: RectF::new(15.0, 125.0, 118.0, 30.0),
        prev_btn: RectF::new(15.0, 124.0, 32.0, 32.0),
        play_pause_btn: RectF::new(54.0, 120.5, 39.0, 39.0),
        next_btn: RectF::new(100.0, 124.0, 32.0, 32.0),
        vol_capsule: RectF::new(147.0, 124.0, 182.0, 32.0),
        mute_btn: RectF::new(153.0, 129.0, 22.0, 22.0),
        vol_slider_hit: RectF::new(178.0, 127.0, 112.0, 26.0),
        vol_pct: RectF::new(293.0, 132.0, 30.0, 16.0),
        // Settings (344x380, tabbed: Ajustes | Temas)
        divider_y: 176.0,
        tab_bar: RectF::new(15.0, 184.0, 314.0, 26.0),
        tab_general: RectF::new(18.0, 187.0, 152.0, 20.0),
        tab_themes: RectF::new(174.0, 187.0, 152.0, 20.0),
        opacity_label: RectF::new(15.0, 218.0, 46.0, 20.0),
        opacity_slider_hit: RectF::new(62.0, 217.0, 224.0, 22.0),
        opacity_val: RectF::new(292.0, 218.0, 37.0, 20.0),
        chips,
        theme_chips,
        wm_left: RectF::new(15.0, 356.0, 130.0, 16.0),
        wm_right: RectF::new(180.0, 356.0, 149.0, 16.0),
    }
}

pub fn hit_test(
    layout: &Layout,
    connected: bool,
    tab: SettingsTab,
    px: f32,
    py: f32,
) -> HitTarget {
    if px < 0.0 || py < 0.0 || px > layout.width || py > layout.height {
        return HitTarget::None;
    }

    if layout.mode == UiMode::Pill {
        return HitTarget::DragArea;
    }

    if connected && layout.copy_btn.contains(px, py) {
        return HitTarget::CopyBtn;
    }
    if layout.pin_btn.contains(px, py) {
        return HitTarget::PinBtn;
    }
    if layout.settings_btn.contains(px, py) {
        return HitTarget::SettingsBtn;
    }
    if layout.card_art.contains(px, py) {
        return HitTarget::CardArt;
    }
    if connected && layout.progress_hit.contains(px, py) {
        return HitTarget::ProgressSlider;
    }

    if connected {
        if layout.prev_btn.contains(px, py) {
            return HitTarget::PrevBtn;
        }
        if layout.play_pause_btn.contains(px, py) {
            return HitTarget::PlayPauseBtn;
        }
        if layout.next_btn.contains(px, py) {
            return HitTarget::NextBtn;
        }
    } else if layout.open_spotify_btn.contains(px, py) {
        return HitTarget::OpenSpotifyBtn;
    }

    if layout.mute_btn.contains(px, py) {
        return HitTarget::MuteBtn;
    }
    if layout.vol_slider_hit.contains(px, py) {
        return HitTarget::VolumeSlider;
    }

    if layout.mode == UiMode::Settings {
        if layout.tab_general.contains(px, py) {
            return HitTarget::SettingsTab(SettingsTab::General);
        }
        if layout.tab_themes.contains(px, py) {
            return HitTarget::SettingsTab(SettingsTab::Themes);
        }
        match tab {
            SettingsTab::General => {
                if layout.opacity_slider_hit.contains(px, py) {
                    return HitTarget::OpacitySlider;
                }
                for chip in &layout.chips {
                    if chip.rect.contains(px, py) {
                        return HitTarget::Chip(chip.id);
                    }
                }
            }
            SettingsTab::Themes => {
                for tchip in &layout.theme_chips {
                    if tchip.rect.contains(px, py) {
                        return HitTarget::Theme(tchip.id);
                    }
                }
            }
        }
    }

    HitTarget::DragArea
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn approach(cur: &mut f32, target: f32, speed: f32, dt: f32) {
    let k = 1.0 - (-speed * dt).exp();
    *cur += (target - *cur) * k;
    if (*cur - target).abs() < 0.003 {
        *cur = target;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub val: f32,
    pub vel: f32,
}

impl Spring {
    #[inline]
    pub const fn new(val: f32) -> Self {
        Self { val, vel: 0.0 }
    }

    #[inline]
    pub fn snap(&mut self, val: f32) {
        self.val = val;
        self.vel = 0.0;
    }

    /// Semi-implicit Euler sub-stepped in <= 8ms chunks for unconditional stability even at 15 FPS Eco mode.
    pub fn step(&mut self, target: f32, stiffness: f32, damping: f32, dt: f32) {
        let mut remaining = dt.clamp(0.0, 0.05);
        while remaining > 0.0 {
            let h = remaining.min(0.008);
            let force = (target - self.val) * stiffness - self.vel * damping;
            self.vel += force * h;
            self.val += self.vel * h;
            remaining -= h;
        }
        if (self.val - target).abs() < 0.002 && self.vel.abs() < 0.01 {
            self.val = target;
            self.vel = 0.0;
        }
    }

    #[inline]
    pub fn is_settled(&self, target: f32) -> bool {
        (self.val - target).abs() <= 0.002 && self.vel.abs() <= 0.01
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Ripple {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub max_r: f32,
    pub age: f32,
    pub duration: f32,
    pub color: Rgb,
}

impl Ripple {
    pub const EMPTY: Self = Self {
        active: false,
        x: 0.0,
        y: 0.0,
        max_r: 0.0,
        age: 0.0,
        duration: 0.45,
        color: DEFAULT_ACCENT1,
    };
}

pub fn format_time(ms: u64) -> String {
    let total_sec = ms / 1000;
    let m = total_sec / 60;
    let s = total_sec % 60;
    format!("{m}:{s:02}")
}

pub struct UiState {
    pub mode: UiMode,
    pub settings_tab: SettingsTab,
    pub cfg: AppConfig,
    pub autostart: bool,
    pub click_through: bool,
    pub media: MediaState,
    pub media_sync: Instant,
    pub audio: AudioState,
    pub cur_accent1: Rgb,
    pub cur_accent2: Rgb,
    pub target_accent1: Rgb,
    pub target_accent2: Rgb,
    pub hovered: bool,
    pub pre_hover: bool,
    pub hover_target: HitTarget,
    pub active_drag: Option<DragSlider>,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub smooth_mouse_x: f32,
    pub smooth_mouse_y: f32,
    pub sheen_start: Option<Instant>,
    pub toast: Option<(String, Instant)>,
    pub anim_epoch: Instant,
    pub marquee_start: Instant,
    pub marquee_needed: bool,
    // Continuous 60/120+ FPS morph & micro-spring states
    pub surface_w: f32,
    pub surface_h: f32,
    pub cur_w: f32,
    pub cur_h: f32,
    pub expand_t: f32,
    pub settings_t: f32,
    pub expand_w_spring: Spring,
    pub expand_h_spring: Spring,
    pub settings_spring: Spring,
    pub tab_slide_spring: Spring,
    pub pill_w_spring: Spring,
    pub pill_h_spring: Spring,
    pub toast_spring: Spring,
    pub glint_alpha: f32,
    pub pre_hover_t: f32,
    pub prog_hover_t: f32,
    pub vol_hover_t: f32,
    pub op_hover_t: f32,
    pub btn_hover_target: HitTarget,
    pub btn_hover_t: f32,
    pub play_morph_t: f32,
    pub pin_t: f32,
    pub press_target: HitTarget,
    pub press_t: f32,
    pub prev_kick_t: f32,
    pub next_kick_t: f32,
    pub copy_confirm_t: f32,
    pub track_change_t: f32,
    pub track_slide_dir: f32,
    pub theme_pulse_t: f32,
    pub beat_pulse: f32,
    pub ripples: [Ripple; 6],
    pub ripple_cursor: usize,
    pub anchor_cx: Option<f32>,
    pub anchor_y: Option<i32>,
    pub art_angle_deg: f32,
    pub last_step: Instant,
    // Real-time WASAPI audio-reactive equalizer & VU ballistics
    pub raw_peak_l: f32,
    pub raw_peak_r: f32,
    pub has_audio_meter: bool,
    pub env_fast: f32,
    pub env_slow: f32,
    pub audio_peak: f32,
    pub eq_levels: [f32; 5],
}

impl UiState {
    pub fn new(cfg: AppConfig, autostart: bool) -> Self {
        let mode = if cfg.pinned_expanded {
            UiMode::Card
        } else {
            UiMode::Pill
        };
        let (init_w, init_h) = mode.logical_size(cfg.pill_size);
        let (pill_w, pill_h) = cfg.pill_size.logical_size();
        let pin_t = if cfg.pinned_expanded { 1.0 } else { 0.0 };
        let surf_w = if cfg.backdrop_blur { init_w } else { CARD_W };
        let expand_t = if mode == UiMode::Pill { 0.0 } else { 1.0 };
        let pal = cfg.theme.palette();
        let now = Instant::now();
        Self {
            mode,
            settings_tab: SettingsTab::default(),
            cfg,
            autostart,
            click_through: false,
            media: MediaState::default(),
            media_sync: now,
            audio: AudioState::default(),
            cur_accent1: pal.accent1,
            cur_accent2: pal.accent2,
            target_accent1: pal.accent1,
            target_accent2: pal.accent2,
            hovered: false,
            pre_hover: false,
            hover_target: HitTarget::None,
            active_drag: None,
            mouse_x: surf_w * 0.5,
            mouse_y: init_h * 0.2,
            smooth_mouse_x: surf_w * 0.5,
            smooth_mouse_y: init_h * 0.2,
            sheen_start: None,
            toast: None,
            anim_epoch: now,
            marquee_start: now,
            marquee_needed: false,
            surface_w: surf_w,
            surface_h: init_h,
            cur_w: init_w,
            cur_h: init_h,
            expand_t,
            settings_t: 0.0,
            expand_w_spring: Spring::new(expand_t),
            expand_h_spring: Spring::new(expand_t),
            settings_spring: Spring::new(0.0),
            tab_slide_spring: Spring::new(0.0),
            pill_w_spring: Spring::new(pill_w),
            pill_h_spring: Spring::new(pill_h),
            toast_spring: Spring::new(1.0),
            glint_alpha: 0.0,
            pre_hover_t: 0.0,
            prog_hover_t: 0.0,
            vol_hover_t: 0.0,
            op_hover_t: 0.0,
            btn_hover_target: HitTarget::None,
            btn_hover_t: 0.0,
            play_morph_t: 0.0,
            pin_t,
            press_target: HitTarget::None,
            press_t: 0.0,
            prev_kick_t: 0.0,
            next_kick_t: 0.0,
            copy_confirm_t: 0.0,
            track_change_t: 1.0,
            track_slide_dir: 0.0,
            theme_pulse_t: 0.0,
            beat_pulse: 0.0,
            ripples: [Ripple::EMPTY; 6],
            ripple_cursor: 0,
            anchor_cx: None,
            anchor_y: None,
            art_angle_deg: 0.0,
            last_step: now,
            raw_peak_l: 0.0,
            raw_peak_r: 0.0,
            has_audio_meter: false,
            env_fast: 0.0,
            env_slow: 0.0,
            audio_peak: 0.0,
            eq_levels: [0.0; 5],
        }
    }

    #[inline]
    pub fn desired_surface_size(&self, mode: UiMode) -> (f32, f32) {
        let (lw, lh) = mode.logical_size(self.cfg.pill_size);
        if self.cfg.backdrop_blur {
            (lw, lh)
        } else {
            (CARD_W, lh)
        }
    }

    #[inline]
    pub fn set_audio_peaks(&mut self, l: f32, r: f32, has_meter: bool) {
        self.raw_peak_l = l;
        self.raw_peak_r = r;
        self.has_audio_meter = has_meter;
    }

    /// Animated glass rect horizontally centered inside the current swapchain surface.
    #[inline]
    pub fn glass_rect(&self) -> RectF {
        RectF::new((self.surface_w - self.cur_w) * 0.5, 0.0, self.cur_w, self.cur_h)
    }

    pub fn hover_amount(&self, target: HitTarget) -> f32 {
        if self.btn_hover_target == target {
            self.btn_hover_t
        } else {
            0.0
        }
    }

    pub fn button_scale(&self, target: HitTarget) -> f32 {
        let hov = self.hover_amount(target);
        let press = if self.press_target == target && self.press_t > 0.001 {
            // Quick inward squish followed by subtle release overshoot
            let p = 1.0 - self.press_t;
            if p < 0.45 {
                -0.10 * (p / 0.45 * std::f32::consts::FRAC_PI_2).sin()
            } else {
                let u = (p - 0.45) / 0.55;
                (-0.10 * (1.0 - u) + 0.045 * (u * std::f32::consts::PI).sin()) * (1.0 - u * 0.6)
            }
        } else {
            0.0
        };
        (1.0 + 0.07 * hov + press).clamp(0.84, 1.14)
    }

    pub fn spawn_ripple(&mut self, x: f32, y: f32, max_r: f32, color: Rgb) {
        let idx = self.ripple_cursor;
        self.ripples[idx] = Ripple {
            active: true,
            x,
            y,
            max_r: max_r.max(18.0),
            age: 0.0,
            duration: 0.46,
            color,
        };
        self.ripple_cursor = (idx + 1) % self.ripples.len();
    }

    pub fn trigger_track_change(&mut self, dir: f32) {
        self.track_change_t = 0.0;
        self.track_slide_dir = if dir.abs() > 0.1 { dir.signum() } else { 1.0 };
    }

    pub fn trigger_artwork_fade(&mut self) {
        if self.track_change_t > 0.35 {
            self.track_change_t = 0.0;
            self.track_slide_dir = 0.0;
        }
    }

    pub fn trigger_theme_pulse(&mut self) {
        self.theme_pulse_t = 1.0;
        self.sheen_start = Some(Instant::now());
    }

    pub fn trigger_press(&mut self, target: HitTarget) {
        self.press_target = target;
        self.press_t = 1.0;
    }

    pub fn trigger_kick(&mut self, next: bool) {
        if next {
            self.next_kick_t = 1.0;
        } else {
            self.prev_kick_t = 1.0;
        }
    }

    pub fn trigger_copy_confirm(&mut self) {
        self.copy_confirm_t = 1.0;
    }

    pub fn set_target_palette(&mut self, c1: Rgb, c2: Rgb) {
        self.target_accent1 = c1;
        self.target_accent2 = c2;
    }

    #[inline]
    pub fn effective_palette(&self) -> (Rgb, Rgb) {
        if self.cfg.adaptive_tint {
            (self.cur_accent1, self.cur_accent2)
        } else {
            let p = self.cfg.theme.palette();
            (p.accent1, p.accent2)
        }
    }

    #[inline]
    pub fn effective_accent(&self) -> Rgb {
        self.effective_palette().0
    }

    pub fn show_toast(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
        self.toast_spring = Spring { val: 0.0, vel: 4.5 };
    }

    pub fn extrapolated_position_ms(&self) -> u64 {
        let mut pos = self.media.position_ms;
        if self.media.connected && self.media.playing {
            pos = pos.saturating_add(self.media_sync.elapsed().as_millis() as u64);
        }
        if self.media.duration_ms > 0 {
            pos.min(self.media.duration_ms)
        } else {
            pos
        }
    }

    /// Advances all continuous animations using clamped frame delta `dt`.
    /// Returns `true` ONLY when a shrink transition has settled and the swapchain/HWND
    /// should shrink once to match `self.mode.logical_size()`.
    pub fn step_animations(&mut self) -> bool {
        let dt = self.last_step.elapsed().as_secs_f32().clamp(0.001, 0.05);
        self.last_step = Instant::now();

        let (target_w, target_h) = self.mode.logical_size(self.cfg.pill_size);
        let (pill_w, pill_h) = self.cfg.pill_size.logical_size();
        self.pill_w_spring.step(pill_w, 300.0, 24.0, dt);
        self.pill_h_spring.step(pill_h, 300.0, 24.0, dt);

        let target_expand = if self.mode == UiMode::Pill { 0.0 } else { 1.0 };
        if target_expand > 0.5 {
            // Asymmetric Dynamic Island expand: width leads, height blooms with gentle overshoot.
            self.expand_w_spring.step(1.0, 350.0, 22.5, dt);
            self.expand_h_spring.step(1.0, 275.0, 20.5, dt);
        } else {
            // Asymmetric collapse: height tucks ahead, width springs softly back to exact pill_w.
            self.expand_h_spring.step(0.0, 360.0, 25.0, dt);
            self.expand_w_spring.step(0.0, 310.0, 23.0, dt);
        }
        self.expand_t = self.expand_h_spring.val.clamp(0.0, 1.0);

        let target_settings = if self.mode == UiMode::Settings {
            1.0
        } else {
            0.0
        };
        self.settings_spring.step(target_settings, 290.0, 23.5, dt);
        self.settings_t = self.settings_spring.val.clamp(0.0, 1.0);

        let target_tab = if self.settings_tab == SettingsTab::Themes {
            1.0
        } else {
            0.0
        };
        self.tab_slide_spring.step(target_tab, 340.0, 25.0, dt);

        if self.cfg.backdrop_blur {
            // Keep outer bounds matched to mode while Acrylic is active so DWM blur
            // never leaves an empty frosted margin around a smaller pill.
            self.cur_w = target_w;
            self.cur_h = target_h;
        } else {
            let raw_w = lerp(self.pill_w_spring.val, CARD_W, self.expand_w_spring.val);
            let raw_h = lerp(self.pill_h_spring.val, CARD_H, self.expand_h_spring.val)
                + (SETTINGS_H - CARD_H) * self.settings_spring.val;
            // Express overshoot above swapchain bounds as volume-preserving squash-stretch
            // so DirectComposition never clips the glass perimeter.
            let over_w = (self.expand_w_spring.val - 1.0).clamp(0.0, 0.05);
            let over_h = (self.expand_h_spring.val - 1.0).clamp(0.0, 0.05);
            self.cur_w = (raw_w - over_h * 10.0).clamp(pill_w * 0.92, self.surface_w);
            self.cur_h = (raw_h - over_w * 8.0).clamp(pill_h * 0.90, self.surface_h);
        }

        // Smooth continuous cover rotation without whip-spinning on collapse/expand
        let is_circle_always = self.cfg.theme.design().art == crate::theme::ArtStyle::Circle;
        if self.media.connected
            && self.media.playing
            && (self.expand_t < 0.25 || is_circle_always)
        {
            self.art_angle_deg = (self.art_angle_deg + 20.0 * dt) % 360.0;
        } else if self.art_angle_deg > 0.2 && self.art_angle_deg < 359.8 {
            let k = 1.0 - (-12.0 * dt).exp();
            if self.art_angle_deg > 180.0 {
                self.art_angle_deg += (360.0 - self.art_angle_deg) * k;
                if self.art_angle_deg >= 359.6 {
                    self.art_angle_deg = 0.0;
                }
            } else {
                self.art_angle_deg *= 1.0 - k;
                if self.art_angle_deg <= 0.4 {
                    self.art_angle_deg = 0.0;
                }
            }
        } else {
            self.art_angle_deg = 0.0;
        }

        // Smooth cursor rim glint position & fade
        let glint_k = 1.0 - (-18.0 * dt).exp();
        self.smooth_mouse_x += (self.mouse_x - self.smooth_mouse_x) * glint_k;
        self.smooth_mouse_y += (self.mouse_y - self.smooth_mouse_y) * glint_k;
        let target_glint = if self.hovered || self.pre_hover {
            1.0
        } else {
            0.0
        };
        approach(&mut self.glint_alpha, target_glint, 14.0, dt);

        // Tactile hover-intent pulse on pill
        let target_pre = if self.pre_hover { 1.0 } else { 0.0 };
        approach(&mut self.pre_hover_t, target_pre, 20.0, dt);

        // Smooth slider hover expansions
        let target_prog = if self.hover_target == HitTarget::ProgressSlider
            || self.active_drag == Some(DragSlider::Progress)
        {
            1.0
        } else {
            0.0
        };
        approach(&mut self.prog_hover_t, target_prog, 18.0, dt);

        let target_vol = if self.hover_target == HitTarget::VolumeSlider
            || self.active_drag == Some(DragSlider::Volume)
        {
            1.0
        } else {
            0.0
        };
        approach(&mut self.vol_hover_t, target_vol, 18.0, dt);

        let target_op = if self.hover_target == HitTarget::OpacitySlider
            || self.active_drag == Some(DragSlider::Opacity)
        {
            1.0
        } else {
            0.0
        };
        approach(&mut self.op_hover_t, target_op, 18.0, dt);

        // Play/Pause geometric morph & Pin toggle rotation
        let target_play = if self.media.connected && self.media.playing {
            1.0
        } else {
            0.0
        };
        approach(&mut self.play_morph_t, target_play, 20.0, dt);

        let target_pin = if self.cfg.pinned_expanded { 1.0 } else { 0.0 };
        approach(&mut self.pin_t, target_pin, 16.0, dt);

        // Impulses, track crossfade & ripples
        if self.press_t > 0.0 {
            self.press_t = (self.press_t - dt / 0.24).max(0.0);
            if self.press_t == 0.0 {
                self.press_target = HitTarget::None;
            }
        }
        if self.prev_kick_t > 0.0 {
            self.prev_kick_t = (self.prev_kick_t - dt / 0.22).max(0.0);
        }
        if self.next_kick_t > 0.0 {
            self.next_kick_t = (self.next_kick_t - dt / 0.22).max(0.0);
        }
        if self.copy_confirm_t > 0.0 {
            self.copy_confirm_t = (self.copy_confirm_t - dt / 0.90).max(0.0);
        }
        if self.track_change_t < 1.0 {
            self.track_change_t = (self.track_change_t + dt / 0.42).min(1.0);
            if self.track_change_t >= 1.0 {
                self.track_slide_dir = 0.0;
            }
        }
        if self.theme_pulse_t > 0.0 {
            self.theme_pulse_t = (self.theme_pulse_t - dt / 0.55).max(0.0);
        }
        for r in &mut self.ripples {
            if r.active {
                r.age += dt;
                if r.age >= r.duration {
                    r.active = false;
                }
            }
        }

        // Smooth button / chip / art hover spring
        let is_btn = matches!(
            self.hover_target,
            HitTarget::CardArt
                | HitTarget::CopyBtn
                | HitTarget::PinBtn
                | HitTarget::SettingsBtn
                | HitTarget::OpenSpotifyBtn
                | HitTarget::PrevBtn
                | HitTarget::PlayPauseBtn
                | HitTarget::NextBtn
                | HitTarget::MuteBtn
                | HitTarget::SettingsTab(_)
                | HitTarget::Chip(_)
                | HitTarget::Theme(_)
        );
        if is_btn {
            if self.btn_hover_target != self.hover_target {
                self.btn_hover_target = self.hover_target;
                self.btn_hover_t = 0.0;
            }
            approach(&mut self.btn_hover_t, 1.0, 20.0, dt);
        } else if self.btn_hover_target != HitTarget::None {
            approach(&mut self.btn_hover_t, 0.0, 18.0, dt);
            if self.btn_hover_t < 0.01 {
                self.btn_hover_t = 0.0;
                self.btn_hover_target = HitTarget::None;
            }
        }

        // Smooth cover palette interpolation
        let col_k = 1.0 - (-8.0 * dt).exp();
        if self.cur_accent1.dist(self.target_accent1) > 0.004 {
            self.cur_accent1 = self.cur_accent1.lerp(self.target_accent1, col_k);
        } else {
            self.cur_accent1 = self.target_accent1;
        }
        if self.cur_accent2.dist(self.target_accent2) > 0.004 {
            self.cur_accent2 = self.cur_accent2.lerp(self.target_accent2, col_k);
        } else {
            self.cur_accent2 = self.target_accent2;
        }

        // Expire sheen sweep
        if let Some(st) = self.sheen_start {
            if st.elapsed().as_millis() >= 540 {
                self.sheen_start = None;
            }
        }

        // Toast spring & expiration
        if self.toast.is_some() {
            self.toast_spring.step(1.0, 340.0, 22.0, dt);
        }
        if let Some((_, st)) = &self.toast {
            if st.elapsed().as_millis() >= 1150 {
                self.toast = None;
            }
        }

        // Ballistic VU / Equalizer levels driven by real Spotify WASAPI stereo peaks
        let playing = self.media.connected && self.media.playing && !self.audio.muted;
        if playing && self.cfg.audio_reactive && self.has_audio_meter {
            let gain = (1.0 / self.audio.volume.max(0.18)).min(2.8);
            let raw_l = (self.raw_peak_l * gain).clamp(0.0, 1.0);
            let raw_r = (self.raw_peak_r * gain).clamp(0.0, 1.0);
            let raw_mono = (raw_l + raw_r) * 0.5;

            // Fast envelope captures kicks/transients; slow envelope tracks song loudness baseline
            let k_fast = 1.0 - (-if raw_mono > self.env_fast { 58.0 } else { 22.0 } * dt).exp();
            self.env_fast += (raw_mono - self.env_fast) * k_fast;

            let k_slow = 1.0 - (-if raw_mono > self.env_slow { 6.0 } else { 3.2 } * dt).exp();
            self.env_slow += (raw_mono - self.env_slow) * k_slow;

            // Dynamic range expansion (pow > 1) + punchy beat delta so mastered tracks bounce visibly
            let dyn_l = raw_l.powf(1.45);
            let dyn_r = raw_r.powf(1.45);
            let dyn_m = raw_mono.powf(1.45);
            let punch = ((self.env_fast - self.env_slow * 0.80) * 4.2).clamp(0.0, 1.0);
            let stereo_diff = ((raw_l - raw_r).abs() * 2.4).clamp(0.0, 0.45);

            // Subtle per-bar rhythmic contrast gated strictly by real audio energy (drops to 0 in silence)
            let t = self.anim_epoch.elapsed().as_secs_f32();
            let energy = (raw_mono * 2.2).clamp(0.0, 1.0);
            let w0 = (0.5 + 0.5 * (t * 8.4).sin()) * 0.28 * energy;
            let w1 = (0.5 + 0.5 * (t * 11.2 + 1.4).sin()) * 0.30 * energy;
            let w2 = (0.5 + 0.5 * (t * 9.6 + 2.8).sin()) * 0.24 * energy;
            let w3 = (0.5 + 0.5 * (t * 12.1 + 4.1).sin()) * 0.30 * energy;
            let w4 = (0.5 + 0.5 * (t * 7.9 + 5.3).sin()) * 0.28 * energy;

            let targets = [
                (dyn_l * 0.55 + punch * 0.70 + w0).clamp(0.0, 1.0),
                (dyn_m * 0.42 + punch * 0.82 + stereo_diff * 0.5 + w1).clamp(0.0, 1.0),
                (dyn_m * 0.35 + punch * 1.05 + w2).clamp(0.0, 1.0),
                (dyn_m * 0.42 + punch * 0.82 + stereo_diff * 0.5 + w3).clamp(0.0, 1.0),
                (dyn_r * 0.55 + punch * 0.70 + w4).clamp(0.0, 1.0),
            ];
            for (cur, tgt) in self.eq_levels.iter_mut().zip(targets.iter()) {
                let speed = if *tgt > *cur { 52.0 } else { 19.0 };
                let k = 1.0 - (-speed * dt).exp();
                *cur += (*tgt - *cur) * k;
            }
            let pk_target = (dyn_m * 0.45 + punch * 0.85).clamp(0.0, 1.0);
            let pk_speed = if pk_target > self.audio_peak { 42.0 } else { 15.0 };
            self.audio_peak += (pk_target - self.audio_peak) * (1.0 - (-pk_speed * dt).exp());

            let beat_target = if punch > 0.32 { punch } else { 0.0 };
            let beat_speed = if beat_target > self.beat_pulse { 48.0 } else { 9.5 };
            self.beat_pulse += (beat_target - self.beat_pulse) * (1.0 - (-beat_speed * dt).exp());
        } else if playing {
            let t = self.anim_epoch.elapsed().as_secs_f32();
            let targets = [
                0.25 + 0.65 * (0.5 + 0.5 * (t * 6.4).sin()),
                0.25 + 0.65 * (0.5 + 0.5 * (t * 8.1 + 1.2).sin()),
                0.25 + 0.70 * (0.5 + 0.5 * (t * 7.2 + 2.4).sin()),
                0.25 + 0.65 * (0.5 + 0.5 * (t * 8.9 + 3.8).sin()),
                0.25 + 0.65 * (0.5 + 0.5 * (t * 5.8 + 5.1).sin()),
            ];
            for (cur, tgt) in self.eq_levels.iter_mut().zip(targets.iter()) {
                let k = 1.0 - (-18.0 * dt).exp();
                *cur += (*tgt - *cur) * k;
            }
            self.audio_peak = 0.65;
            let breath_target = 0.15 + 0.15 * (0.5 + 0.5 * (t * 3.1).sin());
            approach(&mut self.beat_pulse, breath_target, 12.0, dt);
        } else {
            let k = 1.0 - (-10.0 * dt).exp();
            for cur in &mut self.eq_levels {
                *cur *= 1.0 - k;
            }
            self.env_fast *= 1.0 - k;
            self.env_slow *= 1.0 - k;
            self.audio_peak *= 1.0 - k;
            self.beat_pulse *= 1.0 - k;
            if self.beat_pulse < 0.004 {
                self.beat_pulse = 0.0;
            }
        }

        let (surf_target_w, surf_target_h) = self.desired_surface_size(self.mode);
        let surface_needs_shrink = (self.surface_w - surf_target_w).abs() > 0.5
            || (self.surface_h - surf_target_h).abs() > 0.5;
        let springs_settled = self.expand_w_spring.is_settled(target_expand)
            && self.expand_h_spring.is_settled(target_expand)
            && self.settings_spring.is_settled(target_settings);
        let morph_settled = springs_settled
            && (self.cur_w - target_w).abs() < 0.5
            && (self.cur_h - target_h).abs() < 0.5;
        if self.mode == UiMode::Pill
            && !surface_needs_shrink
            && morph_settled
            && self.expand_t == target_expand
            && self.settings_t == target_settings
        {
            self.anchor_cx = None;
            self.anchor_y = None;
        }
        surface_needs_shrink && morph_settled
    }

    pub fn needs_fast_animation(&self) -> bool {
        let (surf_target_w, surf_target_h) = self.desired_surface_size(self.mode);
        if (self.surface_w - surf_target_w).abs() > 0.5 || (self.surface_h - surf_target_h).abs() > 0.5 {
            return true;
        }
        let target_expand = if self.mode == UiMode::Pill { 0.0 } else { 1.0 };
        let target_settings = if self.mode == UiMode::Settings {
            1.0
        } else {
            0.0
        };
        let target_tab = if self.settings_tab == SettingsTab::Themes {
            1.0
        } else {
            0.0
        };
        let (pill_w, pill_h) = self.cfg.pill_size.logical_size();
        if !self.expand_w_spring.is_settled(target_expand)
            || !self.expand_h_spring.is_settled(target_expand)
            || !self.settings_spring.is_settled(target_settings)
            || !self.tab_slide_spring.is_settled(target_tab)
            || !self.pill_w_spring.is_settled(pill_w)
            || !self.pill_h_spring.is_settled(pill_h)
        {
            return true;
        }
        let target_play = if self.media.connected && self.media.playing {
            1.0
        } else {
            0.0
        };
        let target_pin = if self.cfg.pinned_expanded { 1.0 } else { 0.0 };
        if (self.play_morph_t - target_play).abs() > 0.003
            || (self.pin_t - target_pin).abs() > 0.003
            || self.press_t > 0.001
            || self.prev_kick_t > 0.001
            || self.next_kick_t > 0.001
            || self.copy_confirm_t > 0.001
            || self.track_change_t < 0.999
            || self.theme_pulse_t > 0.005
            || self.ripples.iter().any(|r| r.active)
        {
            return true;
        }
        let target_glint = if self.hovered || self.pre_hover {
            1.0
        } else {
            0.0
        };
        let target_pre = if self.pre_hover { 1.0 } else { 0.0 };
        let target_prog = if self.hover_target == HitTarget::ProgressSlider
            || self.active_drag == Some(DragSlider::Progress)
        {
            1.0
        } else {
            0.0
        };
        let target_vol = if self.hover_target == HitTarget::VolumeSlider
            || self.active_drag == Some(DragSlider::Volume)
        {
            1.0
        } else {
            0.0
        };
        let target_op = if self.hover_target == HitTarget::OpacitySlider
            || self.active_drag == Some(DragSlider::Opacity)
        {
            1.0
        } else {
            0.0
        };
        if (self.glint_alpha - target_glint).abs() > 0.003
            || (self.pre_hover_t - target_pre).abs() > 0.003
            || (self.prog_hover_t - target_prog).abs() > 0.003
            || (self.vol_hover_t - target_vol).abs() > 0.003
            || (self.op_hover_t - target_op).abs() > 0.003
        {
            return true;
        }
        let is_btn = matches!(
            self.hover_target,
            HitTarget::CardArt
                | HitTarget::CopyBtn
                | HitTarget::PinBtn
                | HitTarget::SettingsBtn
                | HitTarget::OpenSpotifyBtn
                | HitTarget::PrevBtn
                | HitTarget::PlayPauseBtn
                | HitTarget::NextBtn
                | HitTarget::MuteBtn
                | HitTarget::SettingsTab(_)
                | HitTarget::Chip(_)
                | HitTarget::Theme(_)
        );
        if is_btn && self.btn_hover_t < 0.997 {
            return true;
        }
        if !is_btn && self.btn_hover_target != HitTarget::None {
            return true;
        }
        if self.sheen_start.is_some() || self.toast.is_some() || self.active_drag.is_some() {
            return true;
        }
        if self.cur_accent1.dist(self.target_accent1) > 0.004
            || self.cur_accent2.dist(self.target_accent2) > 0.004
        {
            return true;
        }
        let mouse_delta = (self.mouse_x - self.smooth_mouse_x).abs()
            + (self.mouse_y - self.smooth_mouse_y).abs();
        mouse_delta > 0.4
    }

    /// Returns true while something visually animates. When paused & idle,
    /// the animation timer stops so CPU drops to ~0.0%.
    pub fn needs_animation(&self) -> bool {
        self.needs_fast_animation()
            || (self.media.connected && self.media.playing)
            || (self.marquee_needed && self.mode != UiMode::Pill)
    }

    pub fn chip_is_active(&self, id: ChipId) -> bool {
        match id {
            ChipId::Blur => self.cfg.backdrop_blur,
            ChipId::Tint => self.cfg.adaptive_tint,
            ChipId::LightGlass => self.cfg.light_glass,
            ChipId::AudioReactive => self.cfg.audio_reactive,
            ChipId::HighFps => self.cfg.high_fps,
            ChipId::LockPos => self.cfg.lock_position,
            ChipId::AutoHide => self.cfg.auto_hide_idle,
            ChipId::GameMode => self.click_through,
            ChipId::Autostart => self.autostart,
            ChipId::PillSize | ChipId::Center | ChipId::Hide => false,
        }
    }
}
