use crate::audio::{AudioFrame, AudioState};
use crate::config::{AppConfig, GlassLevel};
use crate::palette::Rgb;
use crate::smtc::MediaState;
use crate::theme::ThemePalette;
use crate::ui_layout::{
    approach, lerp, ChipId, DragSlider, HitTarget, RectF, SettingsTab, UiMode, MAX_CARD_H,
    MAX_CARD_W, MIN_CARD_H, MIN_CARD_W, SETTINGS_EXTRA_H,
};
use std::time::Instant;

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
    pub glint_alpha: f32,
    pub pre_hover_t: f32,
    pub prog_hover_t: f32,
    pub vol_hover_t: f32,
    pub op_hover_t: f32,
    pub btn_hover_target: HitTarget,
    pub btn_hover_t: f32,
    pub anchor_cx: Option<f32>,
    pub anchor_y: Option<i32>,
    pub art_angle_deg: f32,
    pub last_step: Instant,
    // Real-time WASAPI FFT spectrum, beat detection & VU ballistics
    pub raw_audio: AudioFrame,
    pub env_fast: f32,
    pub env_slow: f32,
    pub audio_peak: f32,
    pub audio_bass: f32,
    pub audio_treble: f32,
    pub audio_beat: f32,
    pub eq_levels: [f32; 5],
    pub eq_peaks: [f32; 5],
    pub eq_peak_hold: [f32; 5],
    pub spec_bands: [f32; 8],
    pub spec_peaks: [f32; 8],
    pub spec_peak_hold: [f32; 8],
}

impl UiState {
    pub fn new(cfg: AppConfig, autostart: bool) -> Self {
        let mode = if cfg.pinned_expanded {
            UiMode::Card
        } else {
            UiMode::Pill
        };
        let card_w = cfg.card_width.clamp(MIN_CARD_W, MAX_CARD_W);
        let card_h = cfg.card_height.clamp(MIN_CARD_H, MAX_CARD_H);
        let (init_w, init_h) = mode.logical_size(cfg.pill_size, card_w, card_h);
        let uses_acrylic = cfg.backdrop_blur && cfg.glass_level == GlassLevel::Off;
        let surf_w = if uses_acrylic {
            init_w
        } else {
            card_w.max(cfg.pill_size.logical_size().0)
        };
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
            glint_alpha: 0.0,
            pre_hover_t: 0.0,
            prog_hover_t: 0.0,
            vol_hover_t: 0.0,
            op_hover_t: 0.0,
            btn_hover_target: HitTarget::None,
            btn_hover_t: 0.0,
            anchor_cx: None,
            anchor_y: None,
            art_angle_deg: 0.0,
            last_step: now,
            raw_audio: AudioFrame::default(),
            env_fast: 0.0,
            env_slow: 0.0,
            audio_peak: 0.0,
            audio_bass: 0.0,
            audio_treble: 0.0,
            audio_beat: 0.0,
            eq_levels: [0.0; 5],
            eq_peaks: [0.0; 5],
            eq_peak_hold: [0.0; 5],
            spec_bands: [0.0; 8],
            spec_peaks: [0.0; 8],
            spec_peak_hold: [0.0; 8],
        }
    }

    /// Windows DWM Acrylic always clamps corners to 8px (square-looking).
    /// We now route all backdrop blur (even when Cristal FX is OFF) through our native GPU
    /// frosted shader with full anti-aliased rounded corners, so DWM Acrylic is never used.
    #[inline]
    pub fn uses_dwm_acrylic(&self) -> bool {
        false
    }

    #[inline]
    pub fn card_w(&self) -> f32 {
        self.cfg.card_width.clamp(MIN_CARD_W, MAX_CARD_W)
    }

    #[inline]
    pub fn card_h(&self) -> f32 {
        self.cfg.card_height.clamp(MIN_CARD_H, MAX_CARD_H)
    }

    #[inline]
    pub fn desired_surface_size(&self, mode: UiMode) -> (f32, f32) {
        let cw = self.card_w();
        let ch = self.card_h();
        let (lw, lh) = mode.logical_size(self.cfg.pill_size, cw, ch);
        if self.uses_dwm_acrylic() {
            (lw, lh)
        } else {
            (cw.max(self.cfg.pill_size.logical_size().0), lh)
        }
    }

    #[inline]
    pub fn set_audio_frame(&mut self, frame: AudioFrame) {
        self.raw_audio = frame;
    }

    #[inline]
    pub fn reactive_intensity(&self) -> f32 {
        if self.cfg.reactive_level.is_enabled() {
            self.cfg.reactive_level.intensity()
        } else {
            0.0
        }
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

    pub fn set_target_palette(&mut self, c1: Rgb, c2: Rgb) {
        self.target_accent1 = c1;
        self.target_accent2 = c2;
    }

    #[inline]
    pub fn effective_palette(&self) -> (Rgb, Rgb) {
        let p = self.cfg.theme.palette();
        let blend = self.cfg.tint_level.blend();
        if blend <= 0.001 || !self.media.connected {
            return (p.accent1, p.accent2);
        }
        let c1 = self.cur_accent1.adapt_for_surface(p.is_light);
        let c2 = self.cur_accent2.adapt_for_surface(p.is_light);
        if blend >= 0.999 {
            (c1, c2)
        } else {
            (p.accent1.lerp(c1, blend), p.accent2.lerp(c2, blend))
        }
    }

    #[inline]
    pub fn effective_accent(&self) -> Rgb {
        self.effective_palette().0
    }

    /// Returns the active theme's full `ThemePalette`, cohesively re-tinted toward the
    /// album cover's adapted `(c1, c2)` colors according to `cfg.tint_level`.
    /// When `tint_level == Off` or no media is connected, returns the untouched theme palette.
    pub fn effective_theme_palette(&self) -> ThemePalette {
        let mut p = self.cfg.theme.palette();
        let blend = self.cfg.tint_level.blend();
        if blend <= 0.001 || !self.media.connected {
            return p;
        }
        let (c1, c2) = self.effective_palette();
        let light = p.is_light;
        let lerp4_rgb = |orig: [f32; 4], target: Rgb, t: f32| -> [f32; 4] {
            [
                lerp(orig[0], target.r, t),
                lerp(orig[1], target.g, t),
                lerp(orig[2], target.b, t),
                orig[3],
            ]
        };

        // 1. Base crystal body color (preserves theme's dark/light feel while shifting hue)
        let base_luma = (0.299 * p.base_rgb.r + 0.587 * p.base_rgb.g + 0.114 * p.base_rgb.b)
            .clamp(0.0, 1.0);
        let tinted_base = if light {
            Rgb::new(
                lerp(0.95, c1.r, 0.22),
                lerp(0.96, c1.g, 0.22),
                lerp(0.97, c1.b, 0.22),
            )
        } else if base_luma < 0.02 {
            Rgb::new(c1.r * 0.10, c1.g * 0.10, c1.b * 0.10)
        } else {
            let target_luma = base_luma.clamp(0.07, 0.22);
            let c1_luma = (0.299 * c1.r + 0.587 * c1.g + 0.114 * c1.b).max(0.08);
            let scale = (target_luma / c1_luma).clamp(0.10, 0.36);
            Rgb::new(
                (c1.r * scale).clamp(0.02, 0.26),
                (c1.g * scale).clamp(0.02, 0.26),
                (c1.b * scale).clamp(0.02, 0.26),
            )
        };
        p.base_rgb = p.base_rgb.lerp(tinted_base, (blend * 0.92).min(1.0));
        p.accent1 = c1;
        p.accent2 = c2;

        // 2. Sliders (Volume & Cristal) + colored knobs (Hazard orange, Astral gold, etc.)
        p.rail_fg = lerp4_rgb(p.rail_fg, c1, blend);
        let rail_bg_tint = if light {
            Rgb::new(c1.r * 0.35, c1.g * 0.35, c1.b * 0.35)
        } else {
            c1.lerp(Rgb::new(1.0, 1.0, 1.0), 0.32)
        };
        p.rail_bg = lerp4_rgb(p.rail_bg, rail_bg_tint, blend * 0.45);
        let thumb_chroma = p.thumb[0].max(p.thumb[1]).max(p.thumb[2])
            - p.thumb[0].min(p.thumb[1]).min(p.thumb[2]);
        if thumb_chroma > 0.10 {
            let target_thumb = c2.lerp(Rgb::new(1.0, 1.0, 1.0), 0.18);
            p.thumb = lerp4_rgb(p.thumb, target_thumb, blend);
        }

        // 3. Surfaces, borders, divider, rim, toast & watermark
        let surf_tint = if light {
            Rgb::new(
                lerp(0.96, c1.r, 0.18),
                lerp(0.96, c1.g, 0.18),
                lerp(0.97, c1.b, 0.18),
            )
        } else {
            Rgb::new(c1.r * 0.20, c1.g * 0.20, c1.b * 0.20)
        };
        let surf_h_tint = if light {
            Rgb::new(
                lerp(0.92, c1.r, 0.26),
                lerp(0.92, c1.g, 0.26),
                lerp(0.94, c1.b, 0.26),
            )
        } else {
            Rgb::new(c1.r * 0.30, c1.g * 0.30, c1.b * 0.30)
        };
        p.surface_bg = lerp4_rgb(p.surface_bg, surf_tint, blend * 0.72);
        p.surface_bg_hover = lerp4_rgb(p.surface_bg_hover, surf_h_tint, blend * 0.78);
        p.surface_bd = lerp4_rgb(p.surface_bd, c1, blend * 0.90);
        p.surface_bd_hover = lerp4_rgb(
            p.surface_bd_hover,
            c1.lerp(Rgb::new(1.0, 1.0, 1.0), 0.20),
            blend * 0.92,
        );
        p.divider = lerp4_rgb(p.divider, c1, blend * 0.90);
        p.rim_bevel = lerp4_rgb(
            p.rim_bevel,
            c1.lerp(Rgb::new(1.0, 1.0, 1.0), 0.45),
            blend * 0.55,
        );
        p.rim_mid_hi = lerp4_rgb(p.rim_mid_hi, c1, blend);
        p.rim_mid_lo = lerp4_rgb(p.rim_mid_lo, c2, blend);
        p.wm_col = lerp4_rgb(p.wm_col, c1.lerp(c2, 0.35), blend * 0.92);
        let toast_tint = if light {
            Rgb::new(
                lerp(0.94, c1.r, 0.22),
                lerp(0.95, c1.g, 0.22),
                lerp(0.96, c1.b, 0.22),
            )
        } else {
            Rgb::new(c1.r * 0.16, c1.g * 0.16, c1.b * 0.16)
        };
        p.toast_bg = lerp4_rgb(p.toast_bg, toast_tint, blend * 0.85);
        p.tint_scale = lerp(p.tint_scale, p.tint_scale.max(0.96), blend);
        p
    }

    pub fn show_toast(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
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

        let cw = self.card_w();
        let ch = self.card_h();
        let (target_w, target_h) = self.mode.logical_size(self.cfg.pill_size, cw, ch);
        let (pill_w, pill_h) = self.cfg.pill_size.logical_size();
        let target_expand = if self.mode == UiMode::Pill { 0.0 } else { 1.0 };
        let expand_speed = if target_expand > self.expand_t {
            15.0
        } else {
            18.0
        };
        approach(&mut self.expand_t, target_expand, expand_speed, dt);

        let target_settings = if self.mode == UiMode::Settings {
            1.0
        } else {
            0.0
        };
        approach(&mut self.settings_t, target_settings, 16.0, dt);

        if self.uses_dwm_acrylic() {
            // Keep outer bounds matched to mode while Acrylic is active so DWM blur
            // never leaves an empty frosted margin around a smaller pill.
            self.cur_w = target_w;
            self.cur_h = target_h;
        } else {
            self.cur_w = lerp(pill_w, cw, self.expand_t);
            self.cur_h = lerp(pill_h, ch, self.expand_t) + SETTINGS_EXTRA_H * self.settings_t;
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

        // Smooth button / chip / art hover spring
        if self.hover_target.is_interactive_button() {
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

        // Expire toast
        if let Some((_, st)) = &self.toast {
            if st.elapsed().as_millis() >= 1150 {
                self.toast = None;
            }
        }

        // Real-time WASAPI FFT Spectrum / Beat Detector / Ballistic VU levels
        let media_playing = self.media.connected && self.media.playing;
        let playing = media_playing && !self.audio.muted;
        let rx_on = self.cfg.reactive_level.is_enabled();
        let rx_gain = match self.cfg.reactive_level {
            crate::config::ReactiveLevel::Off => 0.0,
            crate::config::ReactiveLevel::Subtle => 0.88,
            crate::config::ReactiveLevel::Medium => 1.12,
            crate::config::ReactiveLevel::High => 1.32,
        };
        if media_playing && rx_on && self.raw_audio.has_fft {
            let raw = self.raw_audio;
            // Snappy single-stage ballistics: instant attack on kicks/vocals, smooth gravity release
            for i in 0..8 {
                let tgt = (raw.bands[i] * rx_gain).clamp(0.0, 1.0);
                let speed = if tgt > self.spec_bands[i] { 92.0 } else { 13.5 };
                let k = 1.0 - (-speed * dt).exp();
                self.spec_bands[i] += (tgt - self.spec_bands[i]) * k;

                // Floating studio peak-hold caps
                if self.spec_bands[i] >= self.spec_peaks[i] {
                    self.spec_peaks[i] = self.spec_bands[i];
                    self.spec_peak_hold[i] = 0.24;
                } else if self.spec_peak_hold[i] > 0.0 {
                    self.spec_peak_hold[i] = (self.spec_peak_hold[i] - dt).max(0.0);
                } else {
                    self.spec_peaks[i] = (self.spec_peaks[i] - 0.95 * dt).max(self.spec_bands[i]);
                }
            }

            // Map 8 real FFT bands directly onto the 5 Pill EQ channels (no triple-smoothing lag)
            let eq_targets = [
                self.spec_bands[0],
                self.spec_bands[1].max(self.spec_bands[2] * 0.92),
                self.spec_bands[3].max(self.spec_bands[4] * 0.94),
                self.spec_bands[5].max(self.spec_bands[6] * 0.92),
                self.spec_bands[6].max(self.spec_bands[7]),
            ];
            for i in 0..5 {
                let tgt = eq_targets[i];
                let speed = if tgt > self.eq_levels[i] { 110.0 } else { 16.0 };
                let k = 1.0 - (-speed * dt).exp();
                self.eq_levels[i] += (tgt - self.eq_levels[i]) * k;

                if self.eq_levels[i] >= self.eq_peaks[i] {
                    self.eq_peaks[i] = self.eq_levels[i];
                    self.eq_peak_hold[i] = 0.22;
                } else if self.eq_peak_hold[i] > 0.0 {
                    self.eq_peak_hold[i] = (self.eq_peak_hold[i] - dt).max(0.0);
                } else {
                    self.eq_peaks[i] = (self.eq_peaks[i] - 0.95 * dt).max(self.eq_levels[i]);
                }
            }

            let bass_tgt = (raw.bass * rx_gain).clamp(0.0, 1.0);
            let k_bass = 1.0 - (-if bass_tgt > self.audio_bass { 64.0 } else { 10.0 } * dt).exp();
            self.audio_bass += (bass_tgt - self.audio_bass) * k_bass;

            let treble_tgt = (raw.treble * rx_gain).clamp(0.0, 1.0);
            let k_treb = 1.0 - (-if treble_tgt > self.audio_treble { 68.0 } else { 12.0 } * dt).exp();
            self.audio_treble += (treble_tgt - self.audio_treble) * k_treb;

            let beat_in = (raw.beat * rx_gain).clamp(0.0, 1.0);
            if beat_in > self.audio_beat {
                self.audio_beat += (beat_in - self.audio_beat) * (1.0 - (-95.0 * dt).exp());
            } else {
                self.audio_beat *= (-8.5 * dt).exp();
                if self.audio_beat < 0.004 {
                    self.audio_beat = 0.0;
                }
            }

            let avg_spec = self.spec_bands.iter().sum::<f32>() / 8.0;
            let pk_target = (avg_spec * 0.65 + self.audio_beat * 0.65).clamp(0.0, 1.0);
            let pk_speed = if pk_target > self.audio_peak { 60.0 } else { 12.0 };
            self.audio_peak += (pk_target - self.audio_peak) * (1.0 - (-pk_speed * dt).exp());
        } else if playing && rx_on && self.raw_audio.has_meter {
            // Fallback: stereo WASAPI session peak meter with dynamic expansion & beat delta
            let gain = (1.0 / self.audio.volume.max(0.18)).min(2.8) * rx_gain;
            let raw_l = (self.raw_audio.peak_l * gain).clamp(0.0, 1.0);
            let raw_r = (self.raw_audio.peak_r * gain).clamp(0.0, 1.0);
            let raw_mono = (raw_l + raw_r) * 0.5;

            let k_fast = 1.0 - (-if raw_mono > self.env_fast { 58.0 } else { 22.0 } * dt).exp();
            self.env_fast += (raw_mono - self.env_fast) * k_fast;

            let k_slow = 1.0 - (-if raw_mono > self.env_slow { 6.0 } else { 3.2 } * dt).exp();
            self.env_slow += (raw_mono - self.env_slow) * k_slow;

            let dyn_l = raw_l.powf(1.45);
            let dyn_r = raw_r.powf(1.45);
            let dyn_m = raw_mono.powf(1.45);
            let punch = ((self.env_fast - self.env_slow * 0.80) * 4.2).clamp(0.0, 1.0);
            let stereo_diff = ((raw_l - raw_r).abs() * 2.4).clamp(0.0, 0.45);

            let t = self.anim_epoch.elapsed().as_secs_f32();
            let energy = (raw_mono * 2.2).clamp(0.0, 1.0);
            let w = [
                (0.5 + 0.5 * (t * 8.4).sin()) * 0.28 * energy,
                (0.5 + 0.5 * (t * 11.2 + 1.4).sin()) * 0.30 * energy,
                (0.5 + 0.5 * (t * 9.6 + 2.8).sin()) * 0.24 * energy,
                (0.5 + 0.5 * (t * 12.1 + 4.1).sin()) * 0.30 * energy,
                (0.5 + 0.5 * (t * 7.9 + 5.3).sin()) * 0.28 * energy,
            ];
            let targets = [
                (dyn_l * 0.55 + punch * 0.70 + w[0]).clamp(0.0, 1.0),
                (dyn_m * 0.42 + punch * 0.82 + stereo_diff * 0.5 + w[1]).clamp(0.0, 1.0),
                (dyn_m * 0.35 + punch * 1.05 + w[2]).clamp(0.0, 1.0),
                (dyn_m * 0.42 + punch * 0.82 + stereo_diff * 0.5 + w[3]).clamp(0.0, 1.0),
                (dyn_r * 0.55 + punch * 0.70 + w[4]).clamp(0.0, 1.0),
            ];
            for i in 0..5 {
                let speed = if targets[i] > self.eq_levels[i] { 52.0 } else { 19.0 };
                let k = 1.0 - (-speed * dt).exp();
                self.eq_levels[i] += (targets[i] - self.eq_levels[i]) * k;
                if self.eq_levels[i] >= self.eq_peaks[i] {
                    self.eq_peaks[i] = self.eq_levels[i];
                    self.eq_peak_hold[i] = 0.20;
                } else if self.eq_peak_hold[i] > 0.0 {
                    self.eq_peak_hold[i] = (self.eq_peak_hold[i] - dt).max(0.0);
                } else {
                    self.eq_peaks[i] = (self.eq_peaks[i] - 1.10 * dt).max(self.eq_levels[i]);
                }
            }
            for i in 0..8 {
                let idx = (i * 4) / 7;
                let tgt = self.eq_levels[idx];
                self.spec_bands[i] += (tgt - self.spec_bands[i]) * (1.0 - (-28.0 * dt).exp());
                if self.spec_bands[i] >= self.spec_peaks[i] {
                    self.spec_peaks[i] = self.spec_bands[i];
                    self.spec_peak_hold[i] = 0.20;
                } else if self.spec_peak_hold[i] > 0.0 {
                    self.spec_peak_hold[i] = (self.spec_peak_hold[i] - dt).max(0.0);
                } else {
                    self.spec_peaks[i] = (self.spec_peaks[i] - 1.10 * dt).max(self.spec_bands[i]);
                }
            }
            self.audio_bass += (dyn_m - self.audio_bass) * (1.0 - (-18.0 * dt).exp());
            self.audio_treble += (stereo_diff * 1.6 - self.audio_treble) * (1.0 - (-18.0 * dt).exp());
            self.audio_beat += (punch - self.audio_beat) * (1.0 - (-24.0 * dt).exp());
            let pk_target = (dyn_m * 0.45 + punch * 0.85).clamp(0.0, 1.0);
            let pk_speed = if pk_target > self.audio_peak { 42.0 } else { 15.0 };
            self.audio_peak += (pk_target - self.audio_peak) * (1.0 - (-pk_speed * dt).exp());
        } else if playing {
            let t = self.anim_epoch.elapsed().as_secs_f32();
            let targets = [
                0.25 + 0.65 * (0.5 + 0.5 * (t * 6.4).sin()),
                0.25 + 0.65 * (0.5 + 0.5 * (t * 8.1 + 1.2).sin()),
                0.25 + 0.70 * (0.5 + 0.5 * (t * 7.2 + 2.4).sin()),
                0.25 + 0.65 * (0.5 + 0.5 * (t * 8.9 + 3.8).sin()),
                0.25 + 0.65 * (0.5 + 0.5 * (t * 5.8 + 5.1).sin()),
            ];
            let k = 1.0 - (-18.0 * dt).exp();
            for i in 0..5 {
                self.eq_levels[i] += (targets[i] - self.eq_levels[i]) * k;
                self.eq_peaks[i] = self.eq_levels[i];
                self.eq_peak_hold[i] = 0.0;
            }
            let decay = 1.0 - (-10.0 * dt).exp();
            for i in 0..8 {
                self.spec_bands[i] *= 1.0 - decay;
                self.spec_peaks[i] *= 1.0 - decay;
                self.spec_peak_hold[i] = 0.0;
            }
            self.audio_bass *= 1.0 - decay;
            self.audio_treble *= 1.0 - decay;
            self.audio_beat *= 1.0 - decay;
            self.audio_peak = 0.65;
        } else {
            let k = 1.0 - (-10.0 * dt).exp();
            for i in 0..5 {
                self.eq_levels[i] *= 1.0 - k;
                self.eq_peaks[i] *= 1.0 - k;
                self.eq_peak_hold[i] = 0.0;
            }
            for i in 0..8 {
                self.spec_bands[i] *= 1.0 - k;
                self.spec_peaks[i] *= 1.0 - k;
                self.spec_peak_hold[i] = 0.0;
            }
            self.env_fast *= 1.0 - k;
            self.env_slow *= 1.0 - k;
            self.audio_peak *= 1.0 - k;
            self.audio_bass *= 1.0 - k;
            self.audio_treble *= 1.0 - k;
            self.audio_beat *= 1.0 - k;
        }

        let (surf_target_w, surf_target_h) = self.desired_surface_size(self.mode);
        let surface_needs_shrink = (self.surface_w - surf_target_w).abs() > 0.5
            || (self.surface_h - surf_target_h).abs() > 0.5;
        let morph_settled = (self.cur_w - target_w).abs() < 0.5
            && (self.cur_h - target_h).abs() < 0.5;
        if surface_needs_shrink && morph_settled {
            self.cur_w = target_w;
            self.cur_h = target_h;
            self.expand_t = target_expand;
            self.settings_t = target_settings;
        }
        if self.mode == UiMode::Pill
            && !surface_needs_shrink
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
        if (self.expand_t - target_expand).abs() > 0.003
            || (self.settings_t - target_settings).abs() > 0.003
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
        let is_btn = self.hover_target.is_interactive_button();
        if is_btn && (self.btn_hover_target != self.hover_target || self.btn_hover_t < 0.997) {
            return true;
        }
        if !is_btn && self.btn_hover_target != HitTarget::None {
            return true;
        }
        if self.sheen_start.is_some() || self.toast.is_some() || self.active_drag.is_some() {
            return true;
        }
        if !self.media.playing
            && ((self.art_angle_deg > 0.2 && self.art_angle_deg < 359.8)
                || self.audio_peak > 0.01
                || self.audio_bass > 0.01
                || self.audio_beat > 0.01
                || self.eq_levels.iter().any(|&v| v > 0.01)
                || self.spec_bands.iter().any(|&v| v > 0.01))
        {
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
            ChipId::Tint => self.cfg.tint_level.is_enabled(),
            ChipId::LightGlass => self.cfg.light_glass,
            ChipId::AudioReactive => self.cfg.reactive_level.is_enabled(),
            ChipId::HighFps => self.cfg.high_fps,
            ChipId::LockPos => self.cfg.lock_position,
            ChipId::AutoHide => self.cfg.auto_hide_idle,
            ChipId::GameMode => self.click_through,
            ChipId::Autostart => self.autostart,
            ChipId::PillControls => self.cfg.pill_controls,
            ChipId::PillSize | ChipId::GlassLevel | ChipId::Center | ChipId::Hide => false,
        }
    }
}
