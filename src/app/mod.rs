mod drag;

pub(crate) use drag::{ResizeDrag, WindowDrag};

use crate::audio::{AudioCommand, AudioState, SpotifyAudioController};
use crate::config::{set_autostart, PillSize, ReactiveLevel};
use crate::renderer::GlassRenderer;
use crate::smtc::{MediaCommand, MediaState, SmtcController};
use crate::theme::ThemeId;
use crate::theme_editor::{self, EditorEvent};
use crate::tray::TrayHandles;
use crate::ui_layout::{compute_layout, hit_test, ChipId, DragSlider, HitTarget, UiMode, UiState};
use crate::win_glass;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::WindowsAndMessaging::{
    KillTimer, PostQuitMessage, SetTimer, ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE, WM_APP,
};

// Custom window messages sent by background threads
pub(crate) const WM_APP_MEDIA: u32 = WM_APP + 1;
pub(crate) const WM_APP_AUDIO: u32 = WM_APP + 2;
pub(crate) const WM_APP_HOTKEY: u32 = WM_APP + 3;
pub(crate) const WM_APP_TRAY_TOGGLE: u32 = WM_APP + 4;
pub(crate) const WM_APP_TRAY_MENU: u32 = WM_APP + 5;
pub(crate) const WM_APP_SHOW_EXISTING: u32 = WM_APP + 6;
pub(crate) const WM_APP_EDITOR: u32 = WM_APP + 7;

// Win32 Timers
pub(crate) const TIMER_HOVER_ENTER: usize = 1;
pub(crate) const TIMER_HOVER_LEAVE: usize = 2;
pub(crate) const TIMER_ANIM: usize = 3;
pub(crate) const TIMER_TOPMOST: usize = 4;

#[derive(Default)]
pub(crate) struct Mailbox {
    pub media: Option<MediaState>,
    pub audio: Option<AudioState>,
    pub hotkeys: Vec<i32>,
    pub menu_ids: Vec<String>,
    pub editor_events: Vec<EditorEvent>,
}

pub(crate) struct App {
    pub hwnd: HWND,
    pub ghost_hwnd: HWND,
    pub dpi: f32,
    pub monitor_hz: u32,
    pub renderer: GlassRenderer,
    pub ui: UiState,
    pub smtc: SmtcController,
    pub audio_ctrl: SpotifyAudioController,
    pub mailbox: Arc<Mutex<Mailbox>>,
    pub is_visible: bool,
    pub manually_hidden: bool,
    pub tracking_mouse: bool,
    pub ghost_tracking_mouse: bool,
    pub anim_interval_ms: u32,
    pub ignore_move_until: Instant,
    pub window_drag: Option<WindowDrag>,
    pub resize_drag: Option<ResizeDrag>,
    pub drag_hover_cooldown_until: Instant,
    pub last_hit_rgn: Option<(i32, i32, i32, i32)>,
    pub last_ghost_bounds: Option<(i32, i32, i32, i32)>,
    pub tray: TrayHandles,
}

impl App {
    pub(crate) fn scale(&self) -> f32 {
        (self.dpi / 96.0).max(1.0)
    }

    pub(crate) fn needs_vsync_loop(&self) -> bool {
        if !self.is_visible || !self.ui.cfg.high_fps {
            return false;
        }
        self.ui.needs_fast_animation()
            || self.window_drag_needs_frame()
            || (self.ui.media.connected && self.ui.media.playing)
            || (self.ui.marquee_needed && self.ui.mode != UiMode::Pill)
    }

    pub(crate) fn sync_anim_timer(&mut self) {
        // Hybrid scheduling controlled by `high_fps`:
        // - `high_fps == true`: all active playback (Pill, Card, Settings), transitions,
        //   drag, marquee, and audio-reactive run locked to hardware VSync via Present(1).
        // - `high_fps == false` (Eco FPS): disables VSync loop and caps playback at ~15 FPS
        //   (66ms), 50ms for audio-reactive, 33ms during brief morph/drag.
        // - When paused/idle or hidden, TIMER_ANIM stays off (~0% CPU).
        let active = self.ui.needs_animation() || self.window_drag_needs_frame();
        let desired = if !self.is_visible || self.needs_vsync_loop() || !active {
            0
        } else if self.ui.needs_fast_animation() || self.window_drag_needs_frame() {
            33
        } else if self.ui.media.connected
            && self.ui.media.playing
            && self.ui.cfg.reactive_level.is_enabled()
        {
            50
        } else {
            66
        };
        if desired != self.anim_interval_ms {
            unsafe {
                if desired == 0 {
                    let _ = KillTimer(self.hwnd, TIMER_ANIM);
                } else {
                    let _ = SetTimer(self.hwnd, TIMER_ANIM, desired, None);
                }
            }
            self.anim_interval_ms = desired;
        }
    }

    pub(crate) fn render_now(&mut self) {
        self.renderer.render(&mut self.ui, 0);
        self.sync_anim_timer();
    }

    pub(crate) fn sync_audio_capture_state(&self) {
        // Don't gate loopback on `self.audio.muted`: WASAPI loopback naturally reads 0.0 when
        // muted, whereas gating on a background session's mute state can block YouTube videos.
        let live = self.is_visible && self.ui.media.connected && self.ui.media.playing;
        self.audio_ctrl.set_playing(live);
    }

    pub(crate) fn tick_frame(&mut self, vsync: bool) {
        if self.ui.cfg.reactive_level.is_enabled() {
            let frame = self.audio_ctrl.audio_frame();
            self.ui.set_audio_frame(frame);
        }
        self.step_window_drag();
        let should_shrink = self.ui.step_animations();
        if should_shrink && self.window_drag.is_none() && self.resize_drag.is_none() {
            self.resize_surface_to(self.ui.mode);
            if self.ui.mode == UiMode::Pill {
                self.clear_anchor();
            }
        } else {
            self.sync_anchor_window_pos();
            // Smart VSync cadence:
            // - Fast transitions (morph, hover, drag, toast): sync_interval = 1 (full native monitor Hz).
            // - Passive playback on high-refresh monitors (120/144/165/240Hz): sync_interval = 2..4
            //   (~60 FPS locked VSync with zero tearing and ~50-70% lower GPU/CPU usage).
            let sync_interval = if !vsync {
                0
            } else if self.ui.needs_fast_animation() || self.window_drag_needs_frame() {
                1
            } else {
                (self.monitor_hz / 55).clamp(1, 4)
            };
            self.renderer.render(&mut self.ui, sync_interval);
            if self.ui.mode == UiMode::Pill
                && self.window_drag.is_none()
                && self.resize_drag.is_none()
            {
                self.sync_resting_hit_region();
                self.sync_ghost_controls_window();
            }
        }
        self.sync_anim_timer();
    }

    pub(crate) fn hit_test_at(&self, px: f32, py: f32) -> HitTarget {
        let glass = self.ui.glass_rect();
        if !glass.contains(px, py) {
            return HitTarget::None;
        }
        let layout = compute_layout(
            self.ui.mode,
            self.ui.cfg.pill_size,
            self.ui.cfg.pill_controls,
            self.ui.card_w(),
            self.ui.card_h(),
        );
        let content_ox = glass.x + (glass.w - layout.width) * 0.5;
        hit_test(
            &layout,
            self.ui.media.connected,
            self.ui.settings_tab,
            px - content_ox,
            py,
        )
    }

    pub(crate) fn cancel_all_drags(&mut self) {
        if self.window_drag.is_some() {
            self.finish_window_drag(true);
        }
        if self.resize_drag.is_some() {
            self.finish_window_resize(true);
        }
        if let Some(slider) = self.ui.active_drag.take() {
            if slider == DragSlider::Opacity {
                self.ui.cfg.save();
            }
            unsafe {
                let _ = ReleaseCapture();
            }
        }
    }

    pub(crate) fn sync_resting_hit_region(&mut self) {
        let (pill_w, pill_h) = self.ui.cfg.pill_size.logical_size();
        let resting_pill = !self.ui.uses_dwm_acrylic()
            && self.ui.mode == UiMode::Pill
            && self.window_drag.is_none()
            && (self.ui.cur_w - pill_w).abs() < 0.5
            && (self.ui.cur_h - pill_h).abs() < 0.5
            && (self.ui.surface_h - pill_h).abs() < 0.5;
        let desired = if resting_pill {
            let g = self.ui.glass_rect();
            let s = self.scale();
            Some((
                (g.x * s).floor() as i32,
                (g.y * s).floor() as i32,
                ((g.x + g.w) * s).ceil() as i32,
                ((g.y + g.h) * s).ceil() as i32,
            ))
        } else {
            None
        };
        if desired != self.last_hit_rgn {
            win_glass::set_window_hit_region(self.hwnd, desired);
            self.last_hit_rgn = desired;
        }
    }

    /// True when Ghost Mode (click-through) is active on any settled Pill with visible
    /// Play/Pause & Next controls — in this state ONLY those two buttons should capture clicks.
    pub(crate) fn ghost_controls_active(&self) -> bool {
        let (pill_w, pill_h) = self.ui.cfg.pill_size.logical_size();
        self.is_visible
            && self.ui.click_through
            && self.ui.mode == UiMode::Pill
            && self.ui.media.connected
            && self.ui.cfg.pill_controls
            && self.window_drag.is_none()
            && self.resize_drag.is_none()
            && (self.ui.cur_w - pill_w).abs() < 1.0
            && (self.ui.cur_h - pill_h).abs() < 1.0
    }

    /// Keep the invisible ghost-mode button hit-proxy HWND synced to the exact screen bounds
    /// of Play/Pause and Next (or hidden whenever those controls shouldn't intercept clicks).
    pub(crate) fn sync_ghost_controls_window(&mut self) {
        if !self.ghost_controls_active() {
            if self.last_ghost_bounds.take().is_some() {
                unsafe {
                    let _ = ShowWindow(self.ghost_hwnd, SW_HIDE);
                }
                self.ghost_tracking_mouse = false;
                if matches!(
                    self.ui.hover_target,
                    HitTarget::PillPlayPauseBtn | HitTarget::PillNextBtn
                ) {
                    self.ui.hover_target = HitTarget::None;
                }
            }
            return;
        }

        let Some((win_x, win_y, _, _)) = win_glass::get_window_bounds(self.hwnd) else {
            return;
        };
        let glass = self.ui.glass_rect();
        let layout = compute_layout(
            UiMode::Pill,
            self.ui.cfg.pill_size,
            true,
            self.ui.card_w(),
            self.ui.card_h(),
        );
        let content_ox = glass.x + (glass.w - layout.width) * 0.5;
        let play = layout.pill_play_btn;
        let next = layout.pill_next_btn;
        let s = self.scale();

        let left = win_x + ((content_ox + play.x) * s).floor() as i32;
        let top = win_y + ((glass.y + play.y) * s).floor() as i32;
        let right = win_x + ((content_ox + next.right()) * s).ceil() as i32;
        let bottom = win_y + ((glass.y + next.bottom()) * s).ceil() as i32;
        let w = (right - left).max(1);
        let h = (bottom - top).max(1);
        let bounds = (left, top, w, h);

        if self.last_ghost_bounds != Some(bounds) {
            let play_w = (play.w * s).ceil() as i32;
            let next_x = ((next.x - play.x) * s).floor() as i32;
            win_glass::set_window_dual_hit_region(
                self.ghost_hwnd,
                (0, 0, play_w, h),
                (next_x, 0, w, h),
            );
            win_glass::position_ghost_proxy_window(
                self.ghost_hwnd,
                left,
                top,
                w,
                h,
                self.ui.cfg.always_on_top,
            );
            self.last_ghost_bounds = Some(bounds);
        }
    }

    pub(crate) fn ghost_hit_test(&self, lx_dip: f32, ly_dip: f32) -> HitTarget {
        if !self.ghost_controls_active() {
            return HitTarget::None;
        }
        let layout = compute_layout(
            UiMode::Pill,
            self.ui.cfg.pill_size,
            true,
            self.ui.card_w(),
            self.ui.card_h(),
        );
        let px = layout.pill_play_btn.x + lx_dip;
        let py = layout.pill_play_btn.y + ly_dip;
        if layout.pill_play_btn.contains(px, py) {
            HitTarget::PillPlayPauseBtn
        } else if layout.pill_next_btn.contains(px, py) {
            HitTarget::PillNextBtn
        } else {
            HitTarget::None
        }
    }

    pub(crate) fn clear_anchor(&mut self) {
        self.ui.anchor_cx = None;
        self.ui.anchor_y = None;
    }

    pub(crate) fn anchored_pos_for_current_morph(&self) -> Option<(i32, i32)> {
        let home_cx = self.ui.anchor_cx?;
        let home_y = self.ui.anchor_y?;
        let s = self.scale();
        let raw_x_for = |mode: UiMode| -> i32 {
            let (lw, _) = self.ui.desired_surface_size(mode);
            (home_cx - (lw * s) * 0.5).round() as i32
        };
        let (px, py) = self.clamp_for_mode(raw_x_for(UiMode::Pill), home_y, UiMode::Pill);
        let (cx, cy) = self.clamp_for_mode(raw_x_for(UiMode::Card), home_y, UiMode::Card);
        let (sx, sy) = self.clamp_for_mode(raw_x_for(UiMode::Settings), home_y, UiMode::Settings);
        let x = (px as f32
            + (cx - px) as f32 * self.ui.expand_t
            + (sx - cx) as f32 * self.ui.settings_t)
            .round() as i32;
        let y = (py as f32
            + (cy - py) as f32 * self.ui.expand_t
            + (sy - cy) as f32 * self.ui.settings_t)
            .round() as i32;
        Some((x, y))
    }

    pub(crate) fn sync_anchor_window_pos(&mut self) {
        if self.ui.uses_dwm_acrylic()
            || self.window_drag.is_some()
            || self.resize_drag.is_some()
        {
            return;
        }
        let Some((tx, ty)) = self.anchored_pos_for_current_morph() else {
            return;
        };
        if let Some((cur_x, cur_y, _, _)) = win_glass::get_window_bounds(self.hwnd) {
            if cur_x != tx || cur_y != ty {
                self.ignore_move_until = Instant::now() + Duration::from_millis(200);
                win_glass::set_window_pos_only(self.hwnd, tx, ty);
            }
        }
    }

    pub(crate) fn resize_surface_to(&mut self, target_mode: UiMode) {
        let (lw, lh) = self.ui.desired_surface_size(target_mode);
        let s = self.scale();
        let phys_w = (lw * s).round() as i32;
        let phys_h = (lh * s).round() as i32;

        let target_pos = win_glass::get_window_bounds(self.hwnd).map(|(cur_x, cur_y, cur_w, _)| {
            let anchored = if !self.ui.uses_dwm_acrylic() {
                self.anchored_pos_for_current_morph()
            } else {
                None
            };
            anchored.unwrap_or_else(|| {
                let cx = self
                    .ui
                    .anchor_cx
                    .unwrap_or(cur_x as f32 + (cur_w as f32) * 0.5);
                let base_y = self.ui.anchor_y.unwrap_or(cur_y);
                let desired_x = (cx - (phys_w as f32) * 0.5).round() as i32;
                self.clamp_for_mode(desired_x, base_y, target_mode)
            })
        });

        win_glass::flush_dwm();
        self.renderer
            .resize(phys_w.max(1) as u32, phys_h.max(1) as u32, self.dpi);
        self.ui.surface_w = lw;
        self.ui.surface_h = lh;
        self.renderer.draw_frame(&mut self.ui);
        if let Some((nx, ny)) = target_pos {
            self.ignore_move_until = Instant::now() + Duration::from_millis(200);
            win_glass::set_window_bounds(self.hwnd, nx, ny, phys_w, phys_h);
        }
        self.renderer.present(0);
        self.renderer.commit();
        self.sync_resting_hit_region();
        self.sync_ghost_controls_window();
    }

    pub(crate) fn set_mode(&mut self, next: UiMode) {
        if self.ui.mode == next {
            return;
        }
        let expanding = next != UiMode::Pill && self.ui.mode == UiMode::Pill;
        if self.ui.anchor_cx.is_none() || self.ui.anchor_y.is_none() {
            if let Some((cur_x, cur_y, cur_w, _)) = win_glass::get_window_bounds(self.hwnd) {
                self.ui.anchor_cx = Some(cur_x as f32 + (cur_w as f32) * 0.5);
                self.ui.anchor_y = Some(cur_y);
            }
        }
        self.ui.mode = next;
        self.sync_resting_hit_region();
        self.sync_ghost_controls_window();
        self.ui.last_step = Instant::now();
        if expanding {
            self.ui.sheen_start = Some(Instant::now());
            self.ui.marquee_start = Instant::now();
        }

        // Only resize the swapchain ONCE when growing (or when Acrylic blur is on).
        // When shrinking in pure Liquid Glass mode, keep the current surface so the
        // glass collapses at locked VSync FPS, then shrink ONCE when settled!
        let (target_w, target_h) =
            next.logical_size(self.ui.cfg.pill_size, self.ui.card_w(), self.ui.card_h());
        let (surf_w, surf_h) = self.ui.desired_surface_size(next);
        if self.ui.uses_dwm_acrylic() {
            // DWM Acrylic resizes the window immediately (no transparent margin).
            // Snap collapse states so Card content never slides in from off-screen left.
            if next == UiMode::Pill {
                self.ui.expand_t = 0.0;
                self.ui.settings_t = 0.0;
            }
            self.ui.cur_w = target_w;
            self.ui.cur_h = target_h;
            self.resize_surface_to(next);
            if next == UiMode::Pill {
                self.clear_anchor();
            }
        } else if surf_w > self.ui.surface_w + 0.5 || surf_h > self.ui.surface_h + 0.5 {
            self.resize_surface_to(next);
        }
        self.sync_anim_timer();
    }

    pub(crate) fn show_window(&mut self, show: bool) {
        if !show {
            self.cancel_all_drags();
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_HOVER_ENTER);
                let _ = KillTimer(self.hwnd, TIMER_HOVER_LEAVE);
            }
            self.ui.hovered = false;
            self.ui.pre_hover = false;
        }
        self.is_visible = show;
        unsafe {
            let _ = ShowWindow(
                self.hwnd,
                if show { SW_SHOWNOACTIVATE } else { SW_HIDE },
            );
        }
        if show {
            win_glass::configure_overlay_window(self.hwnd, self.ui.cfg.always_on_top);
            win_glass::set_click_through(self.hwnd, self.ui.click_through);
            win_glass::apply_backdrop_blur(
                self.hwnd,
                self.ui.uses_dwm_acrylic(),
                self.ui.active_base_palette().acrylic_tint,
            );
            self.sync_audio_capture_state();
            self.sync_ghost_controls_window();
            self.render_now();
        } else {
            self.renderer.release_backdrop_capture();
            self.sync_ghost_controls_window();
            self.sync_audio_capture_state();
            self.sync_anim_timer();
            win_glass::trim_working_set();
        }
    }

    pub(crate) fn toggle_click_through(&mut self, enabled: bool) {
        self.ui.click_through = enabled;
        win_glass::set_click_through(self.hwnd, enabled);
        self.tray.item_clickthrough.set_checked(enabled);
        if enabled {
            self.cancel_all_drags();
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_HOVER_ENTER);
                let _ = KillTimer(self.hwnd, TIMER_HOVER_LEAVE);
            }
            self.ui.hovered = false;
            self.ui.pre_hover = false;
            self.set_mode(UiMode::Pill);
        }
        self.sync_ghost_controls_window();
        self.render_now();
    }

    pub(crate) fn center_top(&mut self) {
        self.clear_anchor();
        let lw = self.ui.surface_w;
        let lh = self.ui.surface_h;
        let s = self.scale();
        let phys_w = (lw * s).round() as i32;
        let phys_h = (lh * s).round() as i32;
        let (x, y) = win_glass::default_top_center_pos(phys_w, s);
        self.ignore_move_until = Instant::now() + Duration::from_millis(200);
        win_glass::set_window_bounds(self.hwnd, x, y, phys_w, phys_h);
        self.ui.cfg.x = Some(x);
        self.ui.cfg.y = Some(y);
        self.ui.cfg.save();
        self.manually_hidden = false;
        self.show_window(true);
        self.sync_ghost_controls_window();
    }

    pub(crate) fn apply_slider_value(&mut self, slider: DragSlider, px: f32) {
        let glass = self.ui.glass_rect();
        let layout = compute_layout(
            self.ui.mode,
            self.ui.cfg.pill_size,
            self.ui.cfg.pill_controls,
            self.ui.card_w(),
            self.ui.card_h(),
        );
        let lx = px - (glass.x + (glass.w - layout.width) * 0.5);
        match slider {
            DragSlider::Progress => {
                if self.ui.media.connected && self.ui.media.duration_ms > 0 {
                    let ratio = ((lx - layout.progress_hit.x) / layout.progress_hit.w).clamp(0.0, 1.0);
                    let target_ms = (ratio * self.ui.media.duration_ms as f32).round() as u64;
                    self.ui.media.position_ms = target_ms;
                    self.ui.media_sync = Instant::now();
                    self.smtc.send(MediaCommand::SeekMs(target_ms));
                }
            }
            DragSlider::Volume => {
                if self.ui.audio.available {
                    let ratio =
                        ((lx - layout.vol_slider_hit.x) / layout.vol_slider_hit.w).clamp(0.0, 1.0);
                    self.ui.audio.volume = ratio;
                    if ratio > 0.0 {
                        self.ui.audio.muted = false;
                    }
                    self.audio_ctrl.send(AudioCommand::SetVolume(ratio));
                }
            }
            DragSlider::Opacity => {
                let ratio = ((lx - layout.opacity_slider_hit.x) / layout.opacity_slider_hit.w)
                    .clamp(0.0, 1.0);
                self.ui.cfg.opacity = (0.10 + ratio * (0.95 - 0.10)).clamp(0.10, 0.95);
            }
        }
        self.render_now();
    }

    pub(crate) fn open_theme_editor(&mut self) {
        theme_editor::open_or_focus(
            self.hwnd,
            self.mailbox.clone(),
            self.ui.cfg.custom_themes.clone(),
            self.ui.cfg.active_custom_theme,
            self.ui.cfg.theme,
        );
    }

    fn refresh_active_theme_visuals(&mut self, prev_acrylic: bool) {
        let pal = self.ui.active_base_palette();
        let now_acrylic = self.ui.uses_dwm_acrylic();
        win_glass::apply_backdrop_blur(self.hwnd, now_acrylic, pal.acrylic_tint);
        if prev_acrylic != now_acrylic {
            self.resize_surface_to(self.ui.mode);
        }
        // Keep the current track's cover palette intact even while tint_level == Off so
        // re-enabling Tinte paints the active album cover immediately without waiting for a track change.
        if !self.renderer.has_artwork() {
            self.ui.set_target_palette(pal.accent1, pal.accent2);
        }
    }

    pub(crate) fn apply_theme(&mut self, theme: ThemeId) {
        let prev_acrylic = self.ui.uses_dwm_acrylic();
        self.ui.editor_preview = None;
        self.ui.cfg.active_custom_theme = None;
        self.ui.cfg.theme = theme;
        self.ui.cfg.light_glass = theme.is_light();
        self.ui.cfg.save();
        self.refresh_active_theme_visuals(prev_acrylic);
        self.tray.sync_themes(
            self.ui.cfg.theme,
            &self.ui.cfg.custom_themes,
            self.ui.cfg.active_custom_theme,
        );
        theme_editor::sync_if_open(
            &self.ui.cfg.custom_themes,
            self.ui.cfg.active_custom_theme,
        );
        self.ui.show_toast(format!("Tema: {}", theme.label()));
        self.render_now();
    }

    pub(crate) fn apply_custom_theme(&mut self, idx: usize) {
        let Some(mix) = self.ui.cfg.custom_themes.get(idx).cloned() else {
            return;
        };
        let prev_acrylic = self.ui.uses_dwm_acrylic();
        self.ui.editor_preview = None;
        self.ui.cfg.active_custom_theme = Some(idx);
        self.ui.cfg.light_glass = mix.is_light();
        self.ui.cfg.save();
        self.refresh_active_theme_visuals(prev_acrylic);
        self.tray.sync_themes(
            self.ui.cfg.theme,
            &self.ui.cfg.custom_themes,
            self.ui.cfg.active_custom_theme,
        );
        theme_editor::sync_if_open(
            &self.ui.cfg.custom_themes,
            self.ui.cfg.active_custom_theme,
        );
        self.ui.show_toast(format!("Mix: {}", mix.name));
        self.render_now();
    }

    pub(crate) fn apply_pill_size(&mut self, size: PillSize) {
        self.ui.cfg.pill_size = size;
        self.ui.cfg.save();
        for (sz, item) in &self.tray.size_items {
            item.set_checked(*sz == size);
        }
        if self.ui.mode == UiMode::Pill {
            let (pw, ph) = size.logical_size();
            self.ui.cur_w = pw;
            self.ui.cur_h = ph;
            self.resize_surface_to(UiMode::Pill);
        }
        self.sync_ghost_controls_window();
        self.ui.show_toast(format!("Pill: {}", size.label()));
        self.render_now();
    }

    pub(crate) fn apply_reactive_level(&mut self, level: ReactiveLevel) {
        self.ui.cfg.reactive_level = level;
        self.ui.cfg.audio_reactive = level.is_enabled();
        self.ui.cfg.save();
        self.audio_ctrl.set_reactive_enabled(level.is_enabled());
        self.sync_audio_capture_state();
        for (lv, item) in &self.tray.reactive_items {
            item.set_checked(*lv == level);
        }
        self.ui.show_toast(format!("Reactivo: {}", level.label()));
        self.render_now();
    }

    pub(crate) fn handle_chip(&mut self, id: ChipId) {
        match id {
            ChipId::Blur => {
                self.ui.cfg.backdrop_blur = !self.ui.cfg.backdrop_blur;
                self.ui.cfg.save();
                win_glass::apply_backdrop_blur(
                    self.hwnd,
                    self.ui.uses_dwm_acrylic(),
                    self.ui.active_base_palette().acrylic_tint,
                );
                self.resize_surface_to(self.ui.mode);
            }
            ChipId::Tint => {
                let was_enabled = self.ui.cfg.tint_level.is_enabled();
                let next = self.ui.cfg.tint_level.next();
                self.ui.cfg.tint_level = next;
                self.ui.cfg.adaptive_tint = next.is_enabled();
                self.ui.cfg.save();
                if next.is_enabled() {
                    if let Some(cover_pal) = self.renderer.cached_cover_palette() {
                        if !was_enabled {
                            // Snap immediately when turning Tinte from OFF -> ON so the background
                            // paints right away even if music is paused.
                            self.ui.apply_cover_palette_now(cover_pal);
                        } else {
                            self.ui.set_target_cover_palette(cover_pal);
                        }
                    } else if let Some(cover_pal) = self
                        .renderer
                        .update_artwork(&self.ui.media.track_key, self.ui.media.artwork_bytes.as_ref())
                    {
                        self.ui.apply_cover_palette_now(cover_pal);
                    } else if self.ui.media.connected {
                        self.smtc.send(MediaCommand::RefreshArtwork);
                    }
                }
                self.ui.show_toast(format!("Tinte: {}", next.label()));
            }
            ChipId::LightGlass => {
                let next = if self.ui.cfg.theme == ThemeId::LiquidLight {
                    ThemeId::LiquidDark
                } else {
                    ThemeId::LiquidLight
                };
                self.apply_theme(next);
                return;
            }
            ChipId::AudioReactive => {
                let next = self.ui.cfg.reactive_level.next();
                self.apply_reactive_level(next);
                return;
            }
            ChipId::HighFps => {
                let next = !self.ui.cfg.high_fps;
                self.ui.cfg.high_fps = next;
                self.ui.cfg.save();
                self.tray.item_high_fps.set_checked(next);
                self.ui.show_toast(if next {
                    "Alto FPS: ON"
                } else {
                    "Eco FPS: ON"
                });
            }
            ChipId::LockPos => {
                self.ui.cfg.lock_position = !self.ui.cfg.lock_position;
                self.ui.cfg.save();
                self.ui.show_toast(if self.ui.cfg.lock_position {
                    "Posición fija"
                } else {
                    "Posición libre"
                });
            }
            ChipId::AutoHide => {
                self.ui.cfg.auto_hide_idle = !self.ui.cfg.auto_hide_idle;
                self.ui.cfg.save();
                self.tray.item_autohide.set_checked(self.ui.cfg.auto_hide_idle);
                if !self.ui.cfg.auto_hide_idle && !self.manually_hidden && !self.is_visible {
                    self.show_window(true);
                }
            }
            ChipId::GameMode => {
                let next = !self.ui.click_through;
                self.toggle_click_through(next);
                return;
            }
            ChipId::Autostart => {
                let next = !self.ui.autostart;
                if set_autostart(next).is_ok() {
                    self.ui.autostart = next;
                    self.tray.item_autostart.set_checked(next);
                }
            }
            ChipId::PillSize => {
                let next = self.ui.cfg.pill_size.next();
                self.apply_pill_size(next);
                return;
            }
            ChipId::PillControls => {
                let next = !self.ui.cfg.pill_controls;
                self.ui.cfg.pill_controls = next;
                self.ui.cfg.save();
                self.tray.item_pill_controls.set_checked(next);
                self.sync_ghost_controls_window();
                self.ui.show_toast(if next {
                    "Botones Pill: ON"
                } else {
                    "Botones Pill: OFF"
                });
            }
            ChipId::GlassLevel => {
                let prev_acrylic = self.ui.uses_dwm_acrylic();
                let next = self.ui.cfg.glass_level.next();
                self.ui.cfg.glass_level = next;
                self.ui.cfg.save();
                let now_acrylic = self.ui.uses_dwm_acrylic();
                if prev_acrylic != now_acrylic {
                    win_glass::apply_backdrop_blur(
                        self.hwnd,
                        now_acrylic,
                        self.ui.active_base_palette().acrylic_tint,
                    );
                    self.resize_surface_to(self.ui.mode);
                }
                self.ui.show_toast(format!("Cristal FX: {}", next.label()));
            }
            ChipId::Center => {
                self.center_top();
                return;
            }
            ChipId::Hide => {
                self.manually_hidden = true;
                self.show_window(false);
                return;
            }
        }
        self.render_now();
    }

    pub(crate) fn evaluate_collapse(&mut self) {
        if self.ui.hovered
            || self.ui.active_drag.is_some()
            || self.resize_drag.is_some()
            || self.ui.mode == UiMode::Settings
            || self.ui.cfg.pinned_expanded
        {
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_HOVER_LEAVE);
            }
            return;
        }
        if self.ui.mode != UiMode::Pill {
            unsafe {
                let _ = SetTimer(self.hwnd, TIMER_HOVER_LEAVE, 340, None);
            }
        }
    }

    pub(crate) fn process_mailbox(&mut self, msg: u32) {
        match msg {
            WM_APP_MEDIA => {
                let next = self.mailbox.lock().ok().and_then(|mut m| m.media.take());
                if let Some(state) = next {
                    if let Some(cover_pal) = self
                        .renderer
                        .update_artwork(&state.track_key, state.artwork_bytes.as_ref())
                    {
                        self.ui.set_target_cover_palette(cover_pal);
                    } else if !state.connected || !self.renderer.has_artwork() {
                        let pal = self.ui.active_base_palette();
                        self.ui.set_target_palette(pal.accent1, pal.accent2);
                    }
                    if state.track_key != self.ui.media.track_key {
                        self.ui.marquee_start = Instant::now();
                    }
                    self.ui.media = state;
                    self.ui.media_sync = Instant::now();
                    self.sync_audio_capture_state();

                    if self.ui.cfg.auto_hide_idle && !self.manually_hidden {
                        let should_show = self.ui.media.connected;
                        if should_show != self.is_visible {
                            self.show_window(should_show);
                        }
                    }
                    self.sync_ghost_controls_window();
                    self.render_now();
                }
            }
            WM_APP_AUDIO => {
                let next = self.mailbox.lock().ok().and_then(|mut m| m.audio.take());
                if let Some(audio) = next {
                    self.ui.audio = audio;
                    self.sync_audio_capture_state();
                    self.render_now();
                }
            }
            WM_APP_HOTKEY => {
                let ids: Vec<i32> = self
                    .mailbox
                    .lock()
                    .map(|mut m| std::mem::take(&mut m.hotkeys))
                    .unwrap_or_default();
                for id in ids {
                    if id == win_glass::HOTKEY_TOGGLE_VISIBILITY {
                        let next_vis = !self.is_visible;
                        self.manually_hidden = !next_vis;
                        self.show_window(next_vis);
                    } else if id == win_glass::HOTKEY_TOGGLE_CLICK_THROUGH {
                        self.toggle_click_through(!self.ui.click_through);
                    }
                }
            }
            WM_APP_TRAY_TOGGLE => {
                let next_vis = !self.is_visible;
                self.manually_hidden = !next_vis;
                self.show_window(next_vis);
            }
            WM_APP_TRAY_MENU => {
                let ids: Vec<String> = self
                    .mailbox
                    .lock()
                    .map(|mut m| std::mem::take(&mut m.menu_ids))
                    .unwrap_or_default();
                for id in ids {
                    match id.as_str() {
                        "toggle" => {
                            let next_vis = !self.is_visible;
                            self.manually_hidden = !next_vis;
                            self.show_window(next_vis);
                        }
                        "center" => self.center_top(),
                        "clickthrough" => self.toggle_click_through(!self.ui.click_through),
                        "autohide" => self.handle_chip(ChipId::AutoHide),
                        "autostart" => self.handle_chip(ChipId::Autostart),
                        "topmost" => {
                            self.ui.cfg.always_on_top = !self.ui.cfg.always_on_top;
                            self.ui.cfg.save();
                            self.tray.item_topmost.set_checked(self.ui.cfg.always_on_top);
                            win_glass::set_always_on_top(self.hwnd, self.ui.cfg.always_on_top);
                            if self.last_ghost_bounds.is_some() {
                                win_glass::set_always_on_top(
                                    self.ghost_hwnd,
                                    self.ui.cfg.always_on_top,
                                );
                            }
                        }
                        "high_fps" => self.handle_chip(ChipId::HighFps),
                        "pill_controls" => self.handle_chip(ChipId::PillControls),
                        "open_theme_editor" => self.open_theme_editor(),
                        "quit" => unsafe {
                            theme_editor::close_if_open();
                            PostQuitMessage(0);
                        },
                        other => {
                            if let Some(key) = other.strip_prefix("theme:") {
                                if let Some(theme) = ThemeId::from_config_key(key) {
                                    self.apply_theme(theme);
                                }
                            } else if let Some(idx_str) = other.strip_prefix("custom_theme:") {
                                if let Ok(idx) = idx_str.parse::<usize>() {
                                    self.apply_custom_theme(idx);
                                }
                            } else if let Some(key) = other.strip_prefix("size:") {
                                if let Some(sz) = PillSize::from_config_key(key) {
                                    self.apply_pill_size(sz);
                                }
                            } else if let Some(key) = other.strip_prefix("reactive:") {
                                if let Some(lv) = ReactiveLevel::from_config_key(key) {
                                    self.apply_reactive_level(lv);
                                }
                            }
                        }
                    }
                }
            }
            WM_APP_EDITOR => {
                let events: Vec<EditorEvent> = self
                    .mailbox
                    .lock()
                    .map(|mut m| std::mem::take(&mut m.editor_events))
                    .unwrap_or_default();
                for ev in events {
                    match ev {
                        EditorEvent::Preview(mix) => {
                            let prev_acrylic = self.ui.uses_dwm_acrylic();
                            self.ui.editor_preview = Some(mix);
                            self.refresh_active_theme_visuals(prev_acrylic);
                            self.render_now();
                        }
                        EditorEvent::SaveAndApply { index, theme } => {
                            let idx = match index {
                                Some(i) if i < self.ui.cfg.custom_themes.len() => {
                                    self.ui.cfg.custom_themes[i] = theme;
                                    i
                                }
                                _ => {
                                    self.ui.cfg.custom_themes.push(theme);
                                    self.ui.cfg.custom_themes.len() - 1
                                }
                            };
                            self.apply_custom_theme(idx);
                        }
                        EditorEvent::Delete(idx) => {
                            if idx < self.ui.cfg.custom_themes.len() {
                                let prev_acrylic = self.ui.uses_dwm_acrylic();
                                self.ui.cfg.custom_themes.remove(idx);
                                if self.ui.cfg.active_custom_theme == Some(idx) {
                                    self.ui.cfg.active_custom_theme = None;
                                } else if let Some(a) = self.ui.cfg.active_custom_theme {
                                    if a > idx {
                                        self.ui.cfg.active_custom_theme = Some(a - 1);
                                    }
                                }
                                self.ui.cfg.save();
                                self.refresh_active_theme_visuals(prev_acrylic);
                                self.tray.sync_themes(
                                    self.ui.cfg.theme,
                                    &self.ui.cfg.custom_themes,
                                    self.ui.cfg.active_custom_theme,
                                );
                                self.ui.show_toast("Mix eliminado");
                                self.render_now();
                            }
                        }
                        EditorEvent::ApplyBuiltIn(id) => {
                            self.apply_theme(id);
                        }
                        EditorEvent::Closed => {
                            if self.ui.editor_preview.is_some() {
                                let prev_acrylic = self.ui.uses_dwm_acrylic();
                                self.ui.editor_preview = None;
                                self.refresh_active_theme_visuals(prev_acrylic);
                                self.render_now();
                            }
                            win_glass::trim_working_set();
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
