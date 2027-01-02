use crate::config::PillSize;
use crate::theme::ThemeId;

pub use crate::palette::{extract_cover_palette_from_bgra, CoverPalette, Rgb};
pub use crate::ui_state::UiState;

pub const CARD_W: f32 = 344.0;
pub const MIN_CARD_W: f32 = 320.0;
pub const MAX_CARD_W: f32 = 520.0;
pub const CARD_H: f32 = 180.0;
pub const MIN_CARD_H: f32 = 164.0;
pub const MAX_CARD_H: f32 = 260.0;
pub const SETTINGS_H: f32 = 420.0;
pub const SETTINGS_EXTRA_H: f32 = SETTINGS_H - CARD_H;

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
    pub fn logical_size(self, pill_size: PillSize, card_w: f32, card_h: f32) -> (f32, f32) {
        let cw = card_w.clamp(MIN_CARD_W, MAX_CARD_W);
        let ch = card_h.clamp(MIN_CARD_H, MAX_CARD_H);
        match self {
            UiMode::Pill => pill_size.logical_size(),
            UiMode::Card => (cw, ch),
            UiMode::Settings => (cw, ch + SETTINGS_EXTRA_H),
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
    PillControls,
    GlassLevel,
    Center,
    Hide,
}

impl ChipId {
    pub fn label(self) -> &'static str {
        match self {
            ChipId::Blur => "Blur fondo",
            ChipId::Tint => "Tinte: Medio",
            ChipId::LightGlass => "Cristal claro",
            ChipId::AudioReactive => "Reactivo: OFF",
            ChipId::LockPos => "Fijar pos.",
            ChipId::AutoHide => "Auto-ocultar",
            ChipId::GameMode => "Modo Juego",
            ChipId::HighFps => "Alto FPS",
            ChipId::Autostart => "Inicio Windows",
            ChipId::PillSize => "Pill: Normal",
            ChipId::PillControls => "Botones Pill",
            ChipId::GlassLevel => "Cristal FX: Medio",
            ChipId::Center => "Centrar",
            ChipId::Hide => "Ocultar",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    None,
    DragArea,
    Resize(ResizeEdge),
    PillPlayPauseBtn,
    PillNextBtn,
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
    OpenThemeEditor,
    Chip(ChipId),
    Theme(ThemeId),
}

impl HitTarget {
    pub fn is_interactive_button(self) -> bool {
        matches!(
            self,
            HitTarget::PillPlayPauseBtn
                | HitTarget::PillNextBtn
                | HitTarget::CardArt
                | HitTarget::CopyBtn
                | HitTarget::PinBtn
                | HitTarget::SettingsBtn
                | HitTarget::OpenSpotifyBtn
                | HitTarget::PrevBtn
                | HitTarget::PlayPauseBtn
                | HitTarget::NextBtn
                | HitTarget::MuteBtn
                | HitTarget::SettingsTab(_)
                | HitTarget::OpenThemeEditor
                | HitTarget::Chip(_)
                | HitTarget::Theme(_)
        )
    }

    pub fn is_resize_edge(self) -> bool {
        matches!(self, HitTarget::Resize(_))
    }

    pub fn resize_edge(self) -> Option<ResizeEdge> {
        match self {
            HitTarget::Resize(edge) => Some(edge),
            _ => None,
        }
    }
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
    pub pill_play_btn: RectF,
    pub pill_next_btn: RectF,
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
    pub tab_editor: RectF,
    pub opacity_label: RectF,
    pub opacity_slider_hit: RectF,
    pub opacity_val: RectF,
    pub chips: Vec<ChipRect>,
    pub theme_chips: Vec<ThemeChipRect>,
    pub wm_left: RectF,
    pub wm_right: RectF,
}

/// Helper to lay out a horizontal row of proportionally weighted chips across `x0..x0+total_w`.
fn layout_chip_row(
    out: &mut Vec<ChipRect>,
    y: f32,
    x0: f32,
    total_w: f32,
    gap: f32,
    items: &[(ChipId, f32)],
) {
    let n = items.len();
    if n == 0 {
        return;
    }
    let avail = (total_w - gap * (n as f32 - 1.0)).max(40.0);
    let sum_w: f32 = items.iter().map(|(_, w)| *w).sum();
    let mut cx = x0;
    for (idx, &(id, weight)) in items.iter().enumerate() {
        let w = if idx + 1 == n {
            (x0 + total_w - cx).max(20.0)
        } else {
            (avail * (weight / sum_w)).round()
        };
        out.push(ChipRect {
            id,
            rect: RectF::new(cx, y, w, 23.0),
        });
        cx += w + gap;
    }
}

/// Shared vertical dock metrics keeping `ui_layout` and `renderer` perfectly synced.
pub fn card_dock_metrics(card_h: f32) -> (f32, f32) {
    let ch = card_h.clamp(MIN_CARD_H, MAX_CARD_H);
    let dock_h = (52.0 + (ch - CARD_H) * 0.20).clamp(46.0, 60.0).round();
    let bot_margin = lerp(
        10.0,
        14.0,
        ((ch - MIN_CARD_H) / (CARD_H - MIN_CARD_H)).clamp(0.0, 1.0),
    )
    .round();
    let dock_top = ch - dock_h - bot_margin;
    (dock_top, dock_h)
}

pub fn compute_layout(
    mode: UiMode,
    pill_size: PillSize,
    pill_controls: bool,
    card_w: f32,
    card_h: f32,
) -> Layout {
    let cw = card_w.clamp(MIN_CARD_W, MAX_CARD_W);
    let ch = card_h.clamp(MIN_CARD_H, MAX_CARD_H);
    let s_off = ch - CARD_H;
    let (width, height) = mode.logical_size(pill_size, cw, ch);
    let inner_w = (cw - 30.0).max(260.0);

    let mut chips = Vec::with_capacity(14);
    let gap = 6.0;
    // Row 1 (y=248 + s_off) — Cristal & Color
    layout_chip_row(
        &mut chips,
        248.0 + s_off,
        15.0,
        inner_w,
        gap,
        &[
            (ChipId::Blur, 96.0),
            (ChipId::Tint, 112.0),
            (ChipId::LightGlass, 94.0),
        ],
    );
    // Row 2 (y=277 + s_off) — Efectos & Rendimiento
    layout_chip_row(
        &mut chips,
        277.0 + s_off,
        15.0,
        inner_w,
        gap,
        &[
            (ChipId::GlassLevel, 108.0),
            (ChipId::AudioReactive, 110.0),
            (ChipId::HighFps, 76.0),
        ],
    );
    // Row 3 (y=306 + s_off) — Pill & Ventana
    layout_chip_row(
        &mut chips,
        306.0 + s_off,
        15.0,
        inner_w,
        gap,
        &[
            (ChipId::PillSize, 84.0),
            (ChipId::PillControls, 84.0),
            (ChipId::LockPos, 66.0),
            (ChipId::AutoHide, 76.0),
        ],
    );
    // Row 4 (y=335 + s_off) — Sistema & Acciones
    layout_chip_row(
        &mut chips,
        335.0 + s_off,
        15.0,
        inner_w,
        gap,
        &[
            (ChipId::GameMode, 82.0),
            (ChipId::Autostart, 96.0),
            (ChipId::Center, 58.0),
            (ChipId::Hide, 58.0),
        ],
    );

    let mut theme_chips = Vec::with_capacity(ThemeId::ALL.len());
    let tgap = 6.0;
    let tw = ((inner_w - tgap * 3.0) / 4.0).floor();
    let th = 20.5;
    for (idx, theme_id) in ThemeId::ALL.iter().copied().enumerate() {
        let col = (idx % 4) as f32;
        let row = (idx / 4) as f32;
        theme_chips.push(ThemeChipRect {
            id: theme_id,
            rect: RectF::new(
                15.0 + col * (tw + tgap),
                216.0 + s_off + row * (th + 4.0),
                tw,
                th,
            ),
        });
    }

    let empty = RectF::new(0.0, 0.0, 0.0, 0.0);
    let (pill_art, pill_title, pill_artist, pill_play_btn, pill_next_btn, pill_ct_dot, pill_eq) =
        match pill_size {
            PillSize::Nano if pill_controls => (
                RectF::new(7.0, 7.0, 24.0, 24.0),
                RectF::new(38.0, 9.5, 76.0, 17.0),
                empty,
                RectF::new(117.0, 8.0, 20.0, 20.0),
                RectF::new(140.0, 8.0, 20.0, 20.0),
                RectF::new(162.0, 15.0, 5.0, 5.0),
                RectF::new(169.0, 11.0, 15.0, 14.0),
            ),
            PillSize::Nano => (
                RectF::new(7.0, 7.0, 24.0, 24.0),
                RectF::new(38.0, 10.0, 118.0, 18.0),
                empty,
                empty,
                empty,
                RectF::new(158.0, 16.0, 6.0, 6.0),
                RectF::new(167.0, 12.0, 16.0, 14.0),
            ),
            PillSize::Mini if pill_controls => (
                RectF::new(8.0, 8.0, 28.0, 28.0),
                RectF::new(44.0, 7.0, 94.0, 17.0),
                RectF::new(44.0, 23.0, 94.0, 14.0),
                RectF::new(142.0, 10.0, 22.0, 22.0),
                RectF::new(167.0, 10.0, 22.0, 22.0),
                RectF::new(191.5, 18.0, 5.5, 5.5),
                RectF::new(200.0, 14.0, 16.0, 14.0),
            ),
            PillSize::Mini => (
                RectF::new(8.0, 8.0, 28.0, 28.0),
                RectF::new(44.0, 7.0, 142.0, 17.0),
                RectF::new(44.0, 23.0, 142.0, 14.0),
                empty,
                empty,
                RectF::new(188.0, 19.0, 6.0, 6.0),
                RectF::new(198.0, 15.0, 16.0, 14.0),
            ),
            PillSize::Normal if pill_controls => (
                RectF::new(10.0, 9.5, 33.0, 33.0),
                RectF::new(53.0, 10.0, 106.0, 18.0),
                RectF::new(53.0, 27.5, 106.0, 15.0),
                RectF::new(164.0, 13.0, 25.0, 25.0),
                RectF::new(193.0, 13.0, 25.0, 25.0),
                RectF::new(221.0, 22.5, 5.5, 5.5),
                RectF::new(230.0, 19.0, 16.0, 14.0),
            ),
            PillSize::Normal => (
                RectF::new(10.0, 9.5, 33.0, 33.0),
                RectF::new(53.0, 10.0, 160.0, 18.0),
                RectF::new(53.0, 27.5, 160.0, 15.0),
                empty,
                empty,
                RectF::new(217.0, 23.0, 6.0, 6.0),
                RectF::new(227.0, 19.0, 16.0, 14.0),
            ),
            PillSize::Large if pill_controls => (
                RectF::new(10.0, 9.5, 33.0, 33.0),
                RectF::new(53.0, 10.0, 164.0, 18.0),
                RectF::new(53.0, 27.5, 164.0, 15.0),
                RectF::new(222.0, 13.0, 26.0, 26.0),
                RectF::new(252.0, 13.0, 26.0, 26.0),
                RectF::new(281.0, 23.0, 6.0, 6.0),
                RectF::new(290.0, 19.0, 16.0, 14.0),
            ),
            PillSize::Large => (
                RectF::new(10.0, 9.5, 33.0, 33.0),
                RectF::new(53.0, 10.0, 222.0, 18.0),
                RectF::new(53.0, 27.5, 222.0, 15.0),
                empty,
                empty,
                RectF::new(279.0, 23.0, 6.0, 6.0),
                RectF::new(289.0, 19.0, 16.0, 14.0),
            ),
        };

    // Responsive 2D Card geometry scaling cleanly in W (320..520) and H (164..260)
    let art_sz = (54.0 + (ch - CARD_H) * 0.26).clamp(50.0, 78.0).round();
    let text_x = 15.0 + art_sz + 12.0;
    let text_y = (13.0 + (art_sz - 46.0) * 0.5).round();
    let card_title_w = (cw - text_x - 79.0).max(96.0);
    let (dock_top, dock_h) = card_dock_metrics(ch);
    let dock_y = (dock_top + (dock_h - 32.0) * 0.5).round();
    let top_bottom = (13.0 + art_sz).max(67.0);
    let mid_space = (dock_top - top_bottom).max(34.0);
    let extra_mid = (mid_space - 33.0).max(0.0);
    let prog_hit_y = (top_bottom + 3.5 + extra_mid * 0.50)
        .min(dock_top - 30.5)
        .round();
    let time_y = (prog_hit_y + 17.5).min(dock_top - 16.0).round();
    let vol_cap_x = 147.0;
    let vol_cap_w = (cw - 162.0).max(158.0);
    let vol_slider_x = vol_cap_x + 31.0;
    let vol_slider_w = (vol_cap_w - 70.0).max(60.0);
    let tab_avail = (inner_w - 10.0).max(180.0);
    let tab_gen_w = (tab_avail * 0.35).floor();
    let tab_thm_w = (tab_avail * 0.33).floor();
    let tab_ed_w = (tab_avail - tab_gen_w - tab_thm_w - 4.0).max(60.0);
    let op_slider_w = (inner_w - 90.0).max(160.0);

    Layout {
        mode,
        width,
        height,
        // Pill (Nano / Mini / Normal / Large)
        pill_art,
        pill_title,
        pill_artist,
        pill_play_btn,
        pill_next_btn,
        pill_ct_dot,
        pill_eq,
        // Card (cw x ch)
        card_art: RectF::new(15.0, 13.0, art_sz, art_sz),
        card_title: RectF::new(text_x, text_y, card_title_w, 22.0),
        card_artist: RectF::new(text_x, text_y + 24.0, card_title_w, 18.0),
        copy_btn: RectF::new(cw - 71.0, 13.0, 25.0, 25.0),
        pin_btn: RectF::new(cw - 40.0, 13.0, 25.0, 25.0),
        settings_btn: RectF::new(cw - 40.0, 42.0, 25.0, 25.0),
        progress_hit: RectF::new(15.0, prog_hit_y, inner_w, 16.0),
        progress_rail: RectF::new(15.0, prog_hit_y + 6.0, inner_w, 4.5),
        time_elapsed: RectF::new(15.0, time_y, 60.0, 15.0),
        time_total: RectF::new(cw - 75.0, time_y, 60.0, 15.0),
        open_spotify_btn: RectF::new(15.0, dock_y + 1.0, 118.0, 30.0),
        prev_btn: RectF::new(15.0, dock_y, 32.0, 32.0),
        play_pause_btn: RectF::new(54.0, dock_y - 3.5, 39.0, 39.0),
        next_btn: RectF::new(100.0, dock_y, 32.0, 32.0),
        vol_capsule: RectF::new(vol_cap_x, dock_y, vol_cap_w, 32.0),
        mute_btn: RectF::new(vol_cap_x + 6.0, dock_y + 5.0, 22.0, 22.0),
        vol_slider_hit: RectF::new(vol_slider_x, dock_y + 3.0, vol_slider_w, 26.0),
        vol_pct: RectF::new(vol_cap_x + vol_cap_w - 36.0, dock_y + 8.0, 30.0, 16.0),
        // Settings (cw x (ch + 226), tabbed: Ajustes | Temas)
        divider_y: 176.0 + s_off,
        tab_bar: RectF::new(15.0, 184.0 + s_off, inner_w, 26.0),
        tab_general: RectF::new(18.0, 187.0 + s_off, tab_gen_w, 20.0),
        tab_themes: RectF::new(18.0 + tab_gen_w + 2.0, 187.0 + s_off, tab_thm_w, 20.0),
        tab_editor: RectF::new(cw - 18.0 - tab_ed_w, 187.0 + s_off, tab_ed_w, 20.0),
        opacity_label: RectF::new(15.0, 218.0 + s_off, 46.0, 20.0),
        opacity_slider_hit: RectF::new(62.0, 217.0 + s_off, op_slider_w, 22.0),
        opacity_val: RectF::new(cw - 52.0, 218.0 + s_off, 37.0, 20.0),
        chips,
        theme_chips,
        wm_left: RectF::new(15.0, 395.0 + s_off, 130.0, 16.0),
        wm_right: RectF::new(cw - 164.0, 395.0 + s_off, 149.0, 16.0),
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
        if connected && layout.pill_play_btn.w > 1.0 && layout.pill_play_btn.contains(px, py) {
            return HitTarget::PillPlayPauseBtn;
        }
        if connected && layout.pill_next_btn.w > 1.0 && layout.pill_next_btn.contains(px, py) {
            return HitTarget::PillNextBtn;
        }
        return HitTarget::DragArea;
    }

    // 8-direction edge & corner drag-resize zones when expanded (Card / Settings)
    let edge = 7.0f32;
    let corner = 13.0f32;
    let dx_r = layout.width - px;
    let dy_b = layout.height - py;
    if px <= corner && py <= corner && (px <= edge || py <= edge || px + py <= corner + 3.0) {
        return HitTarget::Resize(ResizeEdge::TopLeft);
    }
    if dx_r <= corner && py <= corner && (dx_r <= edge || py <= edge || dx_r + py <= corner + 3.0) {
        return HitTarget::Resize(ResizeEdge::TopRight);
    }
    if px <= corner && dy_b <= corner && (px <= edge || dy_b <= edge || px + dy_b <= corner + 3.0) {
        return HitTarget::Resize(ResizeEdge::BottomLeft);
    }
    if dx_r <= corner && dy_b <= corner && (dx_r <= edge || dy_b <= edge || dx_r + dy_b <= corner + 3.0) {
        return HitTarget::Resize(ResizeEdge::BottomRight);
    }
    if px <= edge {
        return HitTarget::Resize(ResizeEdge::Left);
    }
    if dx_r <= edge {
        return HitTarget::Resize(ResizeEdge::Right);
    }
    if py <= edge {
        return HitTarget::Resize(ResizeEdge::Top);
    }
    if dy_b <= edge {
        return HitTarget::Resize(ResizeEdge::Bottom);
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
        if layout.tab_editor.contains(px, py) {
            return HitTarget::OpenThemeEditor;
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
pub(crate) fn approach(cur: &mut f32, target: f32, speed: f32, dt: f32) {
    let k = 1.0 - (-speed * dt).exp();
    *cur += (target - *cur) * k;
    if (*cur - target).abs() < 0.003 {
        *cur = target;
    }
}

pub fn format_time(ms: u64) -> String {
    let total_sec = ms / 1000;
    let m = total_sec / 60;
    let s = total_sec % 60;
    format!("{m}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_progress_bar_clears_row1_and_dock_at_all_heights() {
        for ch in [MIN_CARD_H, 172.0, CARD_H, 220.0, MAX_CARD_H] {
            let l = compute_layout(UiMode::Card, PillSize::Normal, true, CARD_W, ch);
            let (dock_top, _) = card_dock_metrics(ch);
            assert!(
                l.progress_hit.y >= l.settings_btn.bottom() + 4.0,
                "ch={ch}: progress_hit.y={} overlaps settings_btn.bottom()={}",
                l.progress_hit.y,
                l.settings_btn.bottom()
            );
            assert!(
                l.progress_hit.y >= l.card_art.bottom() + 4.0,
                "ch={ch}: progress_hit.y={} overlaps card_art.bottom()={}",
                l.progress_hit.y,
                l.card_art.bottom()
            );
            assert!(
                l.time_elapsed.y >= l.progress_hit.bottom(),
                "ch={ch}: time_elapsed.y={} overlaps progress_hit.bottom()={}",
                l.time_elapsed.y,
                l.progress_hit.bottom()
            );
            assert!(
                l.time_elapsed.bottom() <= dock_top,
                "ch={ch}: time_elapsed.bottom()={} overlaps dock_top={dock_top}",
                l.time_elapsed.bottom()
            );
        }
    }
}
