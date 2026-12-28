#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod renderer;
mod smtc;
mod theme;
mod ui_layout;
mod win_glass;

use audio::{AudioCommand, AudioState, SpotifyAudioController};
use config::{is_autostart_enabled, set_autostart, AppConfig, PillSize};
use renderer::GlassRenderer;
use smtc::{MediaCommand, MediaState, SmtcController};
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use theme::ThemeId;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW,
    KillTimer,
    LoadCursorW, PeekMessageW, PostMessageW, PostQuitMessage, RegisterClassExW, SetTimer,
    ShowWindow, TranslateMessage, HTCLIENT, HTTRANSPARENT, IDC_ARROW, MSG, PM_REMOVE, SW_HIDE,
    SW_SHOWNOACTIVATE, WM_APP, WM_CAPTURECHANGED, WM_DESTROY, WM_DPICHANGED, WM_EXITSIZEMOVE,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_MOVE,
    WM_NCHITTEST, WM_QUIT, WM_TIMER, WNDCLASSEXW, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use ui_layout::{
    compute_layout, hit_test, ChipId, DragSlider, HitTarget, UiMode, UiState, CARD_W,
};

// Custom window messages sent by background threads
const WM_APP_MEDIA: u32 = WM_APP + 1;
const WM_APP_AUDIO: u32 = WM_APP + 2;
const WM_APP_HOTKEY: u32 = WM_APP + 3;
const WM_APP_TRAY_TOGGLE: u32 = WM_APP + 4;
const WM_APP_TRAY_MENU: u32 = WM_APP + 5;
const WM_APP_SHOW_EXISTING: u32 = WM_APP + 6;

// Win32 Timers
const TIMER_HOVER_ENTER: usize = 1;
const TIMER_HOVER_LEAVE: usize = 2;
const TIMER_ANIM: usize = 3;
const TIMER_TOPMOST: usize = 4;

#[derive(Default)]
struct Mailbox {
    media: Option<MediaState>,
    audio: Option<AudioState>,
    hotkeys: Vec<i32>,
    menu_ids: Vec<String>,
}

struct WindowDrag {
    start_cursor: POINT,
    active: bool,
    offset_x: f32,
    offset_y: f32,
    target_offset_x: f32,
    target_offset_y: f32,
    last_step: Instant,
}

struct App {
    hwnd: HWND,
    dpi: f32,
    renderer: GlassRenderer,
    ui: UiState,
    smtc: SmtcController,
    audio_ctrl: SpotifyAudioController,
    mailbox: Arc<Mutex<Mailbox>>,
    is_visible: bool,
    manually_hidden: bool,
    tracking_mouse: bool,
    anim_interval_ms: u32,
    ignore_move_until: Instant,
    window_drag: Option<WindowDrag>,
    drag_hover_cooldown_until: Instant,

    // Keep tray icon & check items alive
    _tray: TrayIcon,
    item_clickthrough: CheckMenuItem,
    item_autohide: CheckMenuItem,
    item_autostart: CheckMenuItem,
    item_topmost: CheckMenuItem,
    item_reactive: CheckMenuItem,
    item_high_fps: CheckMenuItem,
    theme_items: Vec<(ThemeId, CheckMenuItem)>,
    size_items: Vec<(PillSize, CheckMenuItem)>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

impl App {
    fn scale(&self) -> f32 {
        (self.dpi / 96.0).max(1.0)
    }

    fn needs_vsync_loop(&self) -> bool {
        if !self.is_visible || !self.ui.cfg.high_fps {
            return false;
        }
        self.ui.needs_fast_animation()
            || self.window_drag_needs_frame()
            || (self.ui.media.connected
                && self.ui.media.playing
                && (self.ui.cfg.audio_reactive || self.ui.mode != UiMode::Pill))
    }

    fn sync_anim_timer(&mut self) {
        // Hybrid scheduling controlled by `high_fps`:
        // - `high_fps == true`: transitions, expanded playback (incl. Astral train &
        //   Pulse wave), drag, and audio-reactive run locked to hardware VSync via Present(1).
        //   Passive collapsed Pill runs at 30 FPS (33ms).
        // - `high_fps == false` (Eco FPS): disables VSync loop and caps playback at ~15 FPS
        //   (66ms), 50ms for audio-reactive, 33ms during brief morph/drag.
        // - When paused/idle or hidden, TIMER_ANIM stays off (~0% CPU).
        let active = self.ui.needs_animation() || self.window_drag_needs_frame();
        let desired = if !self.is_visible || self.needs_vsync_loop() || !active {
            0
        } else if self.ui.cfg.high_fps {
            33
        } else if self.ui.needs_fast_animation() || self.window_drag_needs_frame() {
            33
        } else if self.ui.media.connected && self.ui.media.playing && self.ui.cfg.audio_reactive {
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

    fn render_now(&mut self) {
        self.renderer.render(&mut self.ui, false);
        self.sync_anim_timer();
    }

    fn clear_anchor(&mut self) {
        self.ui.anchor_cx = None;
        self.ui.anchor_y = None;
    }

    fn anchored_pos_for_current_morph(&self) -> Option<(i32, i32)> {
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

    fn sync_anchor_window_pos(&mut self) {
        if self.ui.cfg.backdrop_blur || self.window_drag.is_some() {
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

    fn clamp_for_mode(&self, x: i32, y: i32, mode: UiMode) -> (i32, i32) {
        let s = self.scale();
        let (surf_w, _) = self.ui.desired_surface_size(mode);
        let (vis_w_dip, vis_h_dip) = mode.logical_size(self.ui.cfg.pill_size);
        let vis_left = (((surf_w - vis_w_dip) * 0.5) * s).round() as i32;
        let vis_w = (vis_w_dip * s).round() as i32;
        let vis_h = (vis_h_dip * s).round() as i32;
        win_glass::clamp_visible_to_virtual_screen(x, y, vis_left, vis_w, vis_h)
    }

    fn window_drag_needs_frame(&self) -> bool {
        let Some(drag) = &self.window_drag else {
            return false;
        };
        drag.active
            && ((drag.target_offset_x - drag.offset_x).abs() > 0.35
                || (drag.target_offset_y - drag.offset_y).abs() > 0.35)
    }

    fn begin_window_drag(&mut self) {
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) }.is_err() {
            return;
        }
        let Some((win_x, win_y, _, _)) = win_glass::get_window_bounds(self.hwnd) else {
            return;
        };
        let offset_x = (pt.x - win_x) as f32;
        let offset_y = (pt.y - win_y) as f32;
        self.window_drag = Some(WindowDrag {
            start_cursor: pt,
            active: false,
            offset_x,
            offset_y,
            target_offset_x: offset_x,
            target_offset_y: offset_y,
            last_step: Instant::now(),
        });
        unsafe {
            let _ = SetCapture(self.hwnd);
        }
    }

    fn apply_drag_window_pos(&mut self, pt: POINT) {
        let Some(drag) = &self.window_drag else {
            return;
        };
        if !drag.active {
            return;
        }
        let raw_x = pt.x - drag.offset_x.round() as i32;
        let raw_y = pt.y - drag.offset_y.round() as i32;
        let (nx, ny) = self.clamp_for_mode(raw_x, raw_y, UiMode::Pill);
        self.ignore_move_until = Instant::now() + Duration::from_millis(200);
        win_glass::set_window_pos_only(self.hwnd, nx, ny);
    }

    fn update_window_drag(&mut self) {
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) }.is_err() {
            return;
        }
        let mut just_activated = false;
        if let Some(drag) = self.window_drag.as_mut() {
            if !drag.active {
                if (pt.x - drag.start_cursor.x).abs() < 4
                    && (pt.y - drag.start_cursor.y).abs() < 4
                {
                    return;
                }
                drag.active = true;
                drag.last_step = Instant::now();
                just_activated = true;
            }
        } else {
            return;
        }

        if just_activated {
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_HOVER_ENTER);
                let _ = KillTimer(self.hwnd, TIMER_HOVER_LEAVE);
            }
            self.ui.hovered = false;
            self.ui.pre_hover = false;
            self.ui.hover_target = HitTarget::None;
            self.clear_anchor();

            if self.ui.mode != UiMode::Pill {
                let s = self.scale();
                let (pill_w, pill_h) = self.ui.cfg.pill_size.logical_size();
                let pill_w_phys = pill_w * s;
                let pill_h_phys = pill_h * s;
                let margin_x = (18.0 * s).min(pill_w_phys * 0.4);
                let margin_y = (8.0 * s).min(pill_h_phys * 0.4);
                let card_pill_left_phys = ((CARD_W - pill_w) * 0.5) * s;

                if let Some(drag) = self.window_drag.as_mut() {
                    if self.ui.cfg.backdrop_blur {
                        let nx = (drag.offset_x - card_pill_left_phys)
                            .clamp(margin_x, (pill_w_phys - margin_x).max(margin_x));
                        let ny = if drag.offset_y <= pill_h_phys - margin_y {
                            drag.offset_y.max(margin_y)
                        } else {
                            pill_h_phys * 0.5
                        };
                        drag.offset_x = nx;
                        drag.target_offset_x = nx;
                        drag.offset_y = ny;
                        drag.target_offset_y = ny;
                    } else {
                        let min_x = card_pill_left_phys + margin_x;
                        let max_x = (card_pill_left_phys + pill_w_phys - margin_x).max(min_x);
                        drag.target_offset_x = drag.offset_x.clamp(min_x, max_x);
                        drag.target_offset_y = if drag.offset_y <= pill_h_phys - margin_y {
                            drag.offset_y.max(margin_y)
                        } else {
                            pill_h_phys * 0.5
                        };
                    }
                    drag.last_step = Instant::now();
                }

                self.set_mode(UiMode::Pill);
                self.clear_anchor();
            }
        }

        self.apply_drag_window_pos(pt);
    }

    fn step_window_drag(&mut self) {
        let should_apply = if let Some(drag) = self.window_drag.as_mut() {
            if !drag.active {
                false
            } else {
                let dt = drag.last_step.elapsed().as_secs_f32().clamp(0.001, 0.05);
                drag.last_step = Instant::now();
                let dx = drag.target_offset_x - drag.offset_x;
                let dy = drag.target_offset_y - drag.offset_y;
                if dx.abs() <= 0.35 && dy.abs() <= 0.35 {
                    if dx != 0.0 || dy != 0.0 {
                        drag.offset_x = drag.target_offset_x;
                        drag.offset_y = drag.target_offset_y;
                        true
                    } else {
                        false
                    }
                } else {
                    let k = 1.0 - (-18.0 * dt).exp();
                    drag.offset_x += dx * k;
                    drag.offset_y += dy * k;
                    true
                }
            }
        } else {
            false
        };

        if should_apply {
            let mut pt = POINT::default();
            if unsafe { GetCursorPos(&mut pt) }.is_ok() {
                self.apply_drag_window_pos(pt);
            }
        }
    }

    fn finish_window_drag(&mut self, release_capture: bool) {
        let Some(drag) = self.window_drag.take() else {
            return;
        };
        if release_capture {
            unsafe {
                let _ = ReleaseCapture();
            }
        }
        if !drag.active {
            return;
        }
        self.clear_anchor();
        if let Some((x, y, _, _)) = win_glass::get_window_bounds(self.hwnd) {
            if self.ui.cfg.x != Some(x) || self.ui.cfg.y != Some(y) {
                self.ui.cfg.x = Some(x);
                self.ui.cfg.y = Some(y);
                self.ui.cfg.save();
            }
        }
        if self.ui.cfg.pinned_expanded {
            self.set_mode(UiMode::Card);
        } else {
            self.drag_hover_cooldown_until = Instant::now() + Duration::from_millis(350);
        }
        self.render_now();
    }

    fn resize_surface_to(&mut self, target_mode: UiMode) {
        let (lw, lh) = self.ui.desired_surface_size(target_mode);
        let s = self.scale();
        let phys_w = (lw * s).round() as i32;
        let phys_h = (lh * s).round() as i32;

        if let Some((cur_x, cur_y, cur_w, _)) = win_glass::get_window_bounds(self.hwnd) {
            let (nx, ny) = if !self.ui.cfg.backdrop_blur {
                if let Some(pos) = self.anchored_pos_for_current_morph() {
                    pos
                } else {
                    let cx = self
                        .ui
                        .anchor_cx
                        .unwrap_or(cur_x as f32 + (cur_w as f32) * 0.5);
                    let base_y = self.ui.anchor_y.unwrap_or(cur_y);
                    let desired_x = (cx - (phys_w as f32) * 0.5).round() as i32;
                    self.clamp_for_mode(desired_x, base_y, target_mode)
                }
            } else {
                let cx = self
                    .ui
                    .anchor_cx
                    .unwrap_or(cur_x as f32 + (cur_w as f32) * 0.5);
                let base_y = self.ui.anchor_y.unwrap_or(cur_y);
                let desired_x = (cx - (phys_w as f32) * 0.5).round() as i32;
                self.clamp_for_mode(desired_x, base_y, target_mode)
            };
            self.ignore_move_until = Instant::now() + Duration::from_millis(200);
            win_glass::set_window_bounds(self.hwnd, nx, ny, phys_w, phys_h);
        }
        self.renderer
            .resize(phys_w.max(1) as u32, phys_h.max(1) as u32, self.dpi);
        self.ui.surface_w = lw;
        self.ui.surface_h = lh;
        self.renderer.render(&mut self.ui, false);
    }

    fn set_mode(&mut self, next: UiMode) {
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
        self.ui.last_step = Instant::now();
        if expanding {
            self.ui.sheen_start = Some(Instant::now());
            self.ui.marquee_start = Instant::now();
        }

        // Only resize the swapchain ONCE when growing (or when Acrylic blur is on).
        // When shrinking in pure Liquid Glass mode, keep the current surface so the
        // glass collapses at locked VSync FPS, then shrink ONCE when settled!
        let (target_w, target_h) = next.logical_size(self.ui.cfg.pill_size);
        let (surf_w, surf_h) = self.ui.desired_surface_size(next);
        if self.ui.cfg.backdrop_blur {
            // DWM Acrylic resizes the window immediately (no transparent margin).
            // Snap collapse states so Card content never slides in from off-screen left.
            if next == UiMode::Pill {
                self.ui.expand_t = 0.0;
                self.ui.settings_t = 0.0;
                self.ui.expand_w_spring.snap(0.0);
                self.ui.expand_h_spring.snap(0.0);
                self.ui.settings_spring.snap(0.0);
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

    fn show_window(&mut self, show: bool) {
        if !show && self.window_drag.is_some() {
            self.finish_window_drag(true);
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
                self.ui.cfg.backdrop_blur,
                self.ui.cfg.theme.palette().acrylic_tint,
            );
            self.render_now();
        }
    }

    fn toggle_click_through(&mut self, enabled: bool) {
        self.ui.click_through = enabled;
        win_glass::set_click_through(self.hwnd, enabled);
        self.item_clickthrough.set_checked(enabled);
        if enabled {
            if self.window_drag.is_some() {
                self.finish_window_drag(true);
            }
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_HOVER_ENTER);
                let _ = KillTimer(self.hwnd, TIMER_HOVER_LEAVE);
            }
            self.ui.hovered = false;
            self.ui.pre_hover = false;
            self.set_mode(UiMode::Pill);
        }
        self.render_now();
    }

    fn center_top(&mut self) {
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
    }

    fn apply_slider_value(&mut self, slider: DragSlider, px: f32) {
        let layout = compute_layout(self.ui.mode, self.ui.cfg.pill_size);
        match slider {
            DragSlider::Progress => {
                if self.ui.media.connected && self.ui.media.duration_ms > 0 {
                    let ratio = ((px - layout.progress_hit.x) / layout.progress_hit.w).clamp(0.0, 1.0);
                    let target_ms = (ratio * self.ui.media.duration_ms as f32).round() as u64;
                    self.ui.media.position_ms = target_ms;
                    self.ui.media_sync = Instant::now();
                    self.smtc.send(MediaCommand::SeekMs(target_ms));
                }
            }
            DragSlider::Volume => {
                if self.ui.audio.available {
                    let ratio =
                        ((px - layout.vol_slider_hit.x) / layout.vol_slider_hit.w).clamp(0.0, 1.0);
                    self.ui.audio.volume = ratio;
                    self.ui.audio.muted = ratio <= 0.001;
                    self.audio_ctrl.send(AudioCommand::SetVolume(ratio));
                }
            }
            DragSlider::Opacity => {
                let ratio = ((px - layout.opacity_slider_hit.x) / layout.opacity_slider_hit.w)
                    .clamp(0.0, 1.0);
                self.ui.cfg.opacity = (0.10 + ratio * (0.95 - 0.10)).clamp(0.10, 0.95);
                self.ui.cfg.save();
            }
        }
        self.render_now();
    }

    fn apply_theme(&mut self, theme: ThemeId) {
        self.ui.cfg.theme = theme;
        self.ui.cfg.light_glass = theme.is_light();
        self.ui.cfg.save();
        let pal = theme.palette();
        win_glass::apply_backdrop_blur(self.hwnd, self.ui.cfg.backdrop_blur, pal.acrylic_tint);
        if !self.ui.cfg.adaptive_tint {
            self.ui.set_target_palette(pal.accent1, pal.accent2);
        }
        self.ui.trigger_theme_pulse();
        for (id, item) in &self.theme_items {
            item.set_checked(*id == theme);
        }
        self.ui.show_toast(format!("Tema: {}", theme.label()));
        self.render_now();
    }

    fn apply_pill_size(&mut self, size: PillSize) {
        self.ui.cfg.pill_size = size;
        self.ui.cfg.save();
        for (sz, item) in &self.size_items {
            item.set_checked(*sz == size);
        }
        let (pw, ph) = size.logical_size();
        if self.ui.cfg.backdrop_blur || self.ui.mode == UiMode::Pill {
            self.ui.pill_w_spring.snap(pw);
            self.ui.pill_h_spring.snap(ph);
            if self.ui.mode == UiMode::Pill {
                self.ui.cur_w = pw;
                self.ui.cur_h = ph;
                self.resize_surface_to(UiMode::Pill);
            }
        }
        self.ui.show_toast(format!("Pill: {}", size.label()));
        self.render_now();
    }

    fn handle_chip(&mut self, id: ChipId) {
        match id {
            ChipId::Blur => {
                self.ui.cfg.backdrop_blur = !self.ui.cfg.backdrop_blur;
                self.ui.cfg.save();
                win_glass::apply_backdrop_blur(
                    self.hwnd,
                    self.ui.cfg.backdrop_blur,
                    self.ui.cfg.theme.palette().acrylic_tint,
                );
                self.resize_surface_to(self.ui.mode);
            }
            ChipId::Tint => {
                self.ui.cfg.adaptive_tint = !self.ui.cfg.adaptive_tint;
                self.ui.cfg.save();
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
                let next = !self.ui.cfg.audio_reactive;
                self.ui.cfg.audio_reactive = next;
                self.ui.cfg.save();
                self.audio_ctrl.set_reactive_enabled(next);
                self.item_reactive.set_checked(next);
                self.ui.show_toast(if next {
                    "Reactivo: ON"
                } else {
                    "Reactivo: OFF"
                });
            }
            ChipId::HighFps => {
                let next = !self.ui.cfg.high_fps;
                self.ui.cfg.high_fps = next;
                self.ui.cfg.save();
                self.item_high_fps.set_checked(next);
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
                self.item_autohide.set_checked(self.ui.cfg.auto_hide_idle);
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
                    self.item_autostart.set_checked(next);
                }
            }
            ChipId::PillSize => {
                let next = self.ui.cfg.pill_size.next();
                self.apply_pill_size(next);
                return;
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

    fn evaluate_collapse(&mut self) {
        if self.ui.hovered
            || self.ui.active_drag.is_some()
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

    fn process_mailbox(&mut self, msg: u32) {
        match msg {
            WM_APP_MEDIA => {
                let next = self.mailbox.lock().ok().and_then(|mut m| m.media.take());
                if let Some(state) = next {
                    let track_changed = state.track_key != self.ui.media.track_key;
                    let art_updated = self
                        .renderer
                        .update_artwork(&state.track_key, state.artwork_bytes.as_deref());
                    if let Some((c1, c2)) = art_updated {
                        self.ui.set_target_palette(c1, c2);
                        if !track_changed {
                            self.ui.trigger_artwork_fade();
                        }
                    } else if !state.connected || state.artwork_bytes.is_none() {
                        let pal = self.ui.cfg.theme.palette();
                        self.ui.set_target_palette(pal.accent1, pal.accent2);
                    }
                    if track_changed {
                        self.ui.marquee_start = Instant::now();
                        let dir = if self.ui.track_slide_dir.abs() > 0.1 {
                            self.ui.track_slide_dir
                        } else {
                            1.0
                        };
                        self.ui.trigger_track_change(dir);
                    }
                    self.ui.media = state;
                    self.ui.media_sync = Instant::now();

                    if self.ui.cfg.auto_hide_idle && !self.manually_hidden {
                        let should_show = self.ui.media.connected;
                        if should_show != self.is_visible {
                            self.show_window(should_show);
                        }
                    }
                    self.render_now();
                }
            }
            WM_APP_AUDIO => {
                let next = self.mailbox.lock().ok().and_then(|mut m| m.audio.take());
                if let Some(audio) = next {
                    self.ui.audio = audio;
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
                        "autohide" => {
                            self.ui.cfg.auto_hide_idle = !self.ui.cfg.auto_hide_idle;
                            self.ui.cfg.save();
                            self.item_autohide.set_checked(self.ui.cfg.auto_hide_idle);
                            if !self.ui.cfg.auto_hide_idle
                                && !self.manually_hidden
                                && !self.is_visible
                            {
                                self.show_window(true);
                            }
                            self.render_now();
                        }
                        "autostart" => {
                            let next = !self.ui.autostart;
                            if set_autostart(next).is_ok() {
                                self.ui.autostart = next;
                                self.item_autostart.set_checked(next);
                                self.render_now();
                            }
                        }
                        "topmost" => {
                            self.ui.cfg.always_on_top = !self.ui.cfg.always_on_top;
                            self.ui.cfg.save();
                            self.item_topmost.set_checked(self.ui.cfg.always_on_top);
                            win_glass::set_always_on_top(self.hwnd, self.ui.cfg.always_on_top);
                        }
                        "reactive" => {
                            let next = !self.ui.cfg.audio_reactive;
                            self.ui.cfg.audio_reactive = next;
                            self.ui.cfg.save();
                            self.audio_ctrl.set_reactive_enabled(next);
                            self.item_reactive.set_checked(next);
                            self.ui.show_toast(if next {
                                "Reactivo: ON"
                            } else {
                                "Reactivo: OFF"
                            });
                            self.render_now();
                        }
                        "high_fps" => {
                            let next = !self.ui.cfg.high_fps;
                            self.ui.cfg.high_fps = next;
                            self.ui.cfg.save();
                            self.item_high_fps.set_checked(next);
                            self.ui.show_toast(if next {
                                "Alto FPS: ON"
                            } else {
                                "Eco FPS: ON"
                            });
                            self.render_now();
                        }
                        "quit" => unsafe {
                            PostQuitMessage(0);
                        },
                        other => {
                            if let Some(key) = other.strip_prefix("theme:") {
                                if let Some(theme) = ThemeId::from_config_key(key) {
                                    self.apply_theme(theme);
                                }
                            } else if let Some(key) = other.strip_prefix("size:") {
                                if let Some(sz) = PillSize::from_config_key(key) {
                                    self.apply_pill_size(sz);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn mouse_dip(lparam: LPARAM, dpi: f32) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as i16 as f32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    let scale = (dpi / 96.0).max(1.0);
    (x / scale, y / scale)
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => {
            let mut hit = DefWindowProcW(hwnd, msg, wparam, lparam);
            APP.with(|cell| {
                if let Ok(guard) = cell.try_borrow() {
                    if let Some(app) = guard.as_ref() {
                        if app.ui.cur_w < app.ui.surface_w - 1.0
                            || app.ui.cur_h < app.ui.surface_h - 1.0
                        {
                            let mut pt_s = POINT {
                                x: (lparam.0 & 0xFFFF) as i16 as i32,
                                y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                            };
                            let _ = ScreenToClient(hwnd, &mut pt_s);
                            let s = app.scale();
                            let px = pt_s.x as f32 / s;
                            let py = pt_s.y as f32 / s;
                            if app.ui.glass_rect().contains(px, py) {
                                hit = LRESULT(HTCLIENT as isize);
                            } else {
                                hit = LRESULT(HTTRANSPARENT as isize);
                            }
                        }
                    }
                }
            });
            hit
        }
        WM_MOUSEMOVE => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if !app.tracking_mouse {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        let _ = TrackMouseEvent(&mut tme);
                        app.tracking_mouse = true;
                    }
                    let (px, py) = mouse_dip(lparam, app.dpi);
                    app.ui.mouse_x = px;
                    app.ui.mouse_y = py;

                    if app.window_drag.is_some() {
                        app.update_window_drag();
                        return;
                    }

                    if let Some(slider) = app.ui.active_drag {
                        app.apply_slider_value(slider, px);
                        return;
                    }

                    if !app.ui.hovered && Instant::now() >= app.drag_hover_cooldown_until {
                        if app.anim_interval_ms == 0 {
                            app.ui.last_step = Instant::now();
                        }
                        app.ui.hovered = true;
                        let _ = KillTimer(hwnd, TIMER_HOVER_LEAVE);
                        if app.ui.mode == UiMode::Pill && !app.ui.click_through {
                            app.ui.pre_hover = true;
                            let _ = SetTimer(hwnd, TIMER_HOVER_ENTER, 80, None);
                        }
                    }

                    let layout = compute_layout(app.ui.mode, app.ui.cfg.pill_size);
                    let content_ox = (app.ui.surface_w - layout.width) * 0.5;
                    app.ui.hover_target = if app.ui.glass_rect().contains(px, py) {
                        hit_test(
                            &layout,
                            app.ui.media.connected,
                            app.ui.settings_tab,
                            px - content_ox,
                            py,
                        )
                    } else {
                        HitTarget::None
                    };
                    app.sync_anim_timer();
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    app.tracking_mouse = false;
                    app.ui.hovered = false;
                    app.ui.pre_hover = false;
                    app.ui.hover_target = HitTarget::None;
                    let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                    app.evaluate_collapse();
                    app.render_now();
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    let (px, py) = mouse_dip(lparam, app.dpi);
                    let layout = compute_layout(app.ui.mode, app.ui.cfg.pill_size);
                    let content_ox = (app.ui.surface_w - layout.width) * 0.5;
                    let target = if app.ui.glass_rect().contains(px, py) {
                        hit_test(
                            &layout,
                            app.ui.media.connected,
                            app.ui.settings_tab,
                            px - content_ox,
                            py,
                        )
                    } else {
                        HitTarget::None
                    };
                    let accent = app.ui.effective_accent();
                    match target {
                        HitTarget::DragArea => {
                            if !app.ui.cfg.lock_position {
                                app.begin_window_drag();
                            }
                        }
                        HitTarget::CardArt | HitTarget::OpenSpotifyBtn => {
                            app.ui.spawn_ripple(px, py, 56.0, accent);
                            app.ui.trigger_press(target);
                            app.smtc.send(MediaCommand::OpenSpotify);
                            app.render_now();
                        }
                        HitTarget::CopyBtn => {
                            app.ui.spawn_ripple(px, py, 28.0, accent);
                            app.ui.trigger_press(target);
                            if app.ui.media.connected && !app.ui.media.title.is_empty() {
                                let text = if app.ui.media.artist.is_empty() {
                                    app.ui.media.title.clone()
                                } else {
                                    format!("{} — {}", app.ui.media.title, app.ui.media.artist)
                                };
                                if win_glass::copy_to_clipboard(hwnd, &text) {
                                    app.ui.trigger_copy_confirm();
                                    app.ui.show_toast("Copiado ✓");
                                }
                            }
                            app.render_now();
                        }
                        HitTarget::PinBtn => {
                            app.ui.spawn_ripple(px, py, 28.0, accent);
                            app.ui.trigger_press(target);
                            app.ui.cfg.pinned_expanded = !app.ui.cfg.pinned_expanded;
                            app.ui.cfg.save();
                            app.render_now();
                        }
                        HitTarget::SettingsBtn => {
                            app.ui.spawn_ripple(px, py, 28.0, accent);
                            app.ui.trigger_press(target);
                            let next = if app.ui.mode == UiMode::Settings {
                                UiMode::Card
                            } else {
                                UiMode::Settings
                            };
                            app.set_mode(next);
                        }
                        HitTarget::PrevBtn => {
                            app.ui.spawn_ripple(px, py, 34.0, accent);
                            app.ui.trigger_press(target);
                            app.ui.trigger_kick(false);
                            app.ui.track_slide_dir = -1.0;
                            app.smtc.send(MediaCommand::Prev);
                            app.render_now();
                        }
                        HitTarget::PlayPauseBtn => {
                            app.ui.spawn_ripple(px, py, 42.0, accent);
                            app.ui.trigger_press(target);
                            app.smtc.send(MediaCommand::PlayPause);
                            app.render_now();
                        }
                        HitTarget::NextBtn => {
                            app.ui.spawn_ripple(px, py, 34.0, accent);
                            app.ui.trigger_press(target);
                            app.ui.trigger_kick(true);
                            app.ui.track_slide_dir = 1.0;
                            app.smtc.send(MediaCommand::Next);
                            app.render_now();
                        }
                        HitTarget::MuteBtn => {
                            app.ui.spawn_ripple(px, py, 24.0, accent);
                            app.ui.trigger_press(target);
                            if app.ui.audio.available {
                                app.audio_ctrl.send(AudioCommand::ToggleMute);
                            }
                            app.render_now();
                        }
                        HitTarget::ProgressSlider => {
                            app.ui.active_drag = Some(DragSlider::Progress);
                            let _ = SetCapture(hwnd);
                            app.apply_slider_value(DragSlider::Progress, px);
                        }
                        HitTarget::VolumeSlider => {
                            app.ui.active_drag = Some(DragSlider::Volume);
                            let _ = SetCapture(hwnd);
                            app.apply_slider_value(DragSlider::Volume, px);
                        }
                        HitTarget::OpacitySlider => {
                            app.ui.active_drag = Some(DragSlider::Opacity);
                            let _ = SetCapture(hwnd);
                            app.apply_slider_value(DragSlider::Opacity, px);
                        }
                        HitTarget::SettingsTab(tab) => {
                            app.ui.spawn_ripple(px, py, 64.0, accent);
                            app.ui.trigger_press(target);
                            if app.ui.settings_tab != tab {
                                app.ui.settings_tab = tab;
                            }
                            app.render_now();
                        }
                        HitTarget::Chip(id) => {
                            app.ui.spawn_ripple(px, py, 48.0, accent);
                            app.ui.trigger_press(target);
                            app.handle_chip(id);
                        }
                        HitTarget::Theme(id) => {
                            app.ui.spawn_ripple(px, py, 46.0, id.palette().accent1);
                            app.ui.trigger_press(target);
                            app.apply_theme(id);
                        }
                        HitTarget::None => {}
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if app.window_drag.is_some() {
                        app.finish_window_drag(true);
                    } else if app.ui.active_drag.take().is_some() {
                        let _ = ReleaseCapture();
                        app.evaluate_collapse();
                        app.render_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if app.window_drag.is_some() {
                            app.finish_window_drag(false);
                        }
                        if app.ui.active_drag.take().is_some() {
                            app.evaluate_collapse();
                            app.render_now();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_MBUTTONDOWN => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if app.ui.media.connected {
                        let msg = if app.ui.media.playing {
                            "Pausa"
                        } else {
                            "Play"
                        };
                        app.smtc.send(MediaCommand::PlayPause);
                        app.ui.show_toast(msg);
                        app.render_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if !app.ui.audio.available {
                        app.ui.show_toast("Sin audio");
                        app.render_now();
                        return;
                    }
                    let step = if delta > 0 { 0.05 } else { -0.05 };
                    let next = ((app.ui.audio.volume + step) * 20.0).round() / 20.0;
                    let clamped = next.clamp(0.0, 1.0);
                    app.ui.audio.volume = clamped;
                    app.ui.audio.muted = clamped <= 0.001;
                    app.audio_ctrl.send(AudioCommand::SetVolume(clamped));
                    app.ui
                        .show_toast(format!("Vol {}%", (clamped * 100.0).round() as i32));
                    app.render_now();
                }
            });
            LRESULT(0)
        }
        WM_MOVE | WM_EXITSIZEMOVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if app.window_drag.is_none() && Instant::now() >= app.ignore_move_until {
                            if let Some((x, y, _, _)) = win_glass::get_window_bounds(hwnd) {
                                if app.ui.cfg.x != Some(x) || app.ui.cfg.y != Some(y) {
                                    app.ui.cfg.x = Some(x);
                                    app.ui.cfg.y = Some(y);
                                    app.ui.cfg.save();
                                }
                            }
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as f32;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        let old_scale = app.scale();
                        app.dpi = new_dpi.max(96.0);
                        let new_scale = app.scale();
                        let ratio = new_scale / old_scale;
                        app.clear_anchor();
                        if let Some(drag) = app.window_drag.as_mut() {
                            drag.offset_x *= ratio;
                            drag.offset_y *= ratio;
                            drag.target_offset_x *= ratio;
                            drag.target_offset_y *= ratio;
                        }
                        let pw = (app.ui.surface_w * new_scale).round() as i32;
                        let ph = (app.ui.surface_h * new_scale).round() as i32;
                        if let Some((wx, wy, _, _)) = win_glass::get_window_bounds(hwnd) {
                            app.ignore_move_until = Instant::now() + Duration::from_millis(200);
                            win_glass::set_window_bounds(hwnd, wx, wy, pw, ph);
                        }
                        app.renderer
                            .resize(pw.max(1) as u32, ph.max(1) as u32, app.dpi);
                        app.render_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    match wparam.0 {
                        TIMER_HOVER_ENTER => {
                            let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                            if app.ui.hovered
                                && app.ui.mode == UiMode::Pill
                                && !app.ui.click_through
                                && app.window_drag.is_none()
                                && Instant::now() >= app.drag_hover_cooldown_until
                            {
                                app.ui.pre_hover = false;
                                app.set_mode(UiMode::Card);
                            }
                        }
                        TIMER_HOVER_LEAVE => {
                            let _ = KillTimer(hwnd, TIMER_HOVER_LEAVE);
                            if !app.ui.hovered
                                && app.ui.active_drag.is_none()
                                && app.ui.mode != UiMode::Settings
                                && !app.ui.cfg.pinned_expanded
                            {
                                app.set_mode(UiMode::Pill);
                            }
                        }
                        TIMER_ANIM => {
                            if app.ui.cfg.audio_reactive {
                                let (pl, pr, has_m) = app.audio_ctrl.peaks();
                                app.ui.set_audio_peaks(pl, pr, has_m);
                            }
                            app.step_window_drag();
                            let should_shrink = app.ui.step_animations();
                            app.sync_anchor_window_pos();
                            if should_shrink {
                                app.resize_surface_to(app.ui.mode);
                                if app.ui.mode == UiMode::Pill {
                                    app.clear_anchor();
                                }
                            }
                            app.renderer.render(&mut app.ui, false);
                            app.sync_anim_timer();
                        }
                        TIMER_TOPMOST => {
                            if app.is_visible && app.ui.cfg.always_on_top {
                                win_glass::set_always_on_top(hwnd, true);
                            }
                        }
                        _ => {}
                    }
                }
            });
            LRESULT(0)
        }
        WM_APP_MEDIA | WM_APP_AUDIO | WM_APP_HOTKEY | WM_APP_TRAY_TOGGLE | WM_APP_TRAY_MENU => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    app.process_mailbox(msg);
                }
            });
            LRESULT(0)
        }
        WM_APP_SHOW_EXISTING => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.manually_hidden = false;
                        if !app.is_visible {
                            app.show_window(true);
                        }
                        if app.ui.cfg.always_on_top {
                            win_glass::set_always_on_top(hwnd, true);
                        }
                        app.ui.show_toast("GlassPlay ya abierto");
                        app.render_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        let class_name: Vec<u16> = "GlassPlayNative\0".encode_utf16().collect();
        let mutex_name: Vec<u16> = "Local\\GlassPlay_Frost343_SingleInstance\0"
            .encode_utf16()
            .collect();
        let instance_mutex = CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())).ok();
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(existing) = FindWindowW(PCWSTR(class_name.as_ptr()), PCWSTR::null()) {
                if !existing.0.is_null() {
                    let _ = PostMessageW(existing, WM_APP_SHOW_EXISTING, WPARAM(0), LPARAM(0));
                }
            }
            if let Some(h) = instance_mutex {
                let _ = CloseHandle(h);
            }
            return;
        }

        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let title: Vec<u16> = "GlassPlay\0".encode_utf16().collect();
        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let cfg = AppConfig::load();
        let autostart = is_autostart_enabled();
        let ui = UiState::new(cfg, autostart);
        let (init_lw, init_lh) = ui.desired_surface_size(ui.mode);

        let hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            init_lw as i32,
            init_lh as i32,
            None,
            None,
            hinstance,
            None,
        )
        .expect("No se pudo crear la ventana nativa");

        let dpi = (GetDpiForWindow(hwnd) as f32).max(96.0);
        let scale = dpi / 96.0;
        let phys_w = (init_lw * scale).round() as i32;
        let phys_h = (init_lh * scale).round() as i32;

        let (vis_w_dip, vis_h_dip) = ui.mode.logical_size(ui.cfg.pill_size);
        let vis_left = (((init_lw - vis_w_dip) * 0.5) * scale).round() as i32;
        let vis_w = (vis_w_dip * scale).round() as i32;
        let vis_h = (vis_h_dip * scale).round() as i32;
        let (x, y) = match (ui.cfg.x, ui.cfg.y) {
            (Some(sx), Some(sy)) => {
                win_glass::clamp_visible_to_virtual_screen(sx, sy, vis_left, vis_w, vis_h)
            }
            _ => win_glass::default_top_center_pos(phys_w, scale),
        };
        win_glass::set_window_bounds(hwnd, x, y, phys_w, phys_h);
        win_glass::configure_overlay_window(hwnd, ui.cfg.always_on_top);
        win_glass::apply_backdrop_blur(
            hwnd,
            ui.cfg.backdrop_blur,
            ui.cfg.theme.palette().acrylic_tint,
        );

        let mut renderer = GlassRenderer::new(hwnd, phys_w as u32, phys_h as u32, dpi)
            .expect("No se pudo inicializar Direct2D / DirectComposition");

        // System tray menu & icon
        let item_toggle =
            MenuItem::with_id("toggle", "Mostrar / Ocultar (Ctrl+Alt+S)", true, None);
        let item_center = MenuItem::with_id("center", "Centrar arriba", true, None);
        let item_clickthrough = CheckMenuItem::with_id(
            "clickthrough",
            "Modo Juego / Pasar clics (Ctrl+Alt+G)",
            true,
            false,
            None,
        );
        let item_autohide = CheckMenuItem::with_id(
            "autohide",
            "Auto-ocultar sin música",
            true,
            ui.cfg.auto_hide_idle,
            None,
        );
        let item_autostart =
            CheckMenuItem::with_id("autostart", "Iniciar con Windows", true, autostart, None);
        let item_topmost = CheckMenuItem::with_id(
            "topmost",
            "Siempre visible",
            true,
            ui.cfg.always_on_top,
            None,
        );
        let item_reactive = CheckMenuItem::with_id(
            "reactive",
            "Audio reactivo",
            true,
            ui.cfg.audio_reactive,
            None,
        );
        let item_high_fps = CheckMenuItem::with_id(
            "high_fps",
            "Alto FPS (VSync)",
            true,
            ui.cfg.high_fps,
            None,
        );
        let item_quit = MenuItem::with_id("quit", "Salir", true, None);

        let theme_menu = Submenu::new("Tema", true);
        let mut theme_items = Vec::with_capacity(ThemeId::ALL.len());
        for theme_id in ThemeId::ALL {
            let item = CheckMenuItem::with_id(
                format!("theme:{}", theme_id.config_key()),
                theme_id.label(),
                true,
                ui.cfg.theme == theme_id,
                None,
            );
            let _ = theme_menu.append(&item);
            theme_items.push((theme_id, item));
        }

        let size_menu = Submenu::new("Tamaño Pill", true);
        let mut size_items = Vec::with_capacity(PillSize::ALL.len());
        for sz in PillSize::ALL {
            let item = CheckMenuItem::with_id(
                format!("size:{}", sz.config_key()),
                sz.label(),
                true,
                ui.cfg.pill_size == sz,
                None,
            );
            let _ = size_menu.append(&item);
            size_items.push((sz, item));
        }

        let tray_menu = Menu::new();
        let _ = tray_menu.append(&item_toggle);
        let _ = tray_menu.append(&item_center);
        let _ = tray_menu.append(&theme_menu);
        let _ = tray_menu.append(&size_menu);
        let _ = tray_menu.append(&PredefinedMenuItem::separator());
        let _ = tray_menu.append(&item_clickthrough);
        let _ = tray_menu.append(&item_autohide);
        let _ = tray_menu.append(&PredefinedMenuItem::separator());
        let _ = tray_menu.append(&item_autostart);
        let _ = tray_menu.append(&item_topmost);
        let _ = tray_menu.append(&item_reactive);
        let _ = tray_menu.append(&item_high_fps);
        let _ = tray_menu.append(&PredefinedMenuItem::separator());
        let _ = tray_menu.append(&item_quit);

        let tray_rgba = include_bytes!("../assets/tray_icon.rgba").to_vec();
        let tray_icon = Icon::from_rgba(tray_rgba, 32, 32).expect("Tray icon inválido");
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("GlassPlay v2.1 — Ctrl+Alt+S mostrar/ocultar · Ctrl+Alt+G Modo Juego")
            .with_icon(tray_icon)
            .build()
            .expect("No se pudo crear el ícono de bandeja");

        let mailbox = Arc::new(Mutex::new(Mailbox::default()));
        let hwnd_raw = hwnd.0 as isize;

        // Tray event hooks
        TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                let _ = PostMessageW(
                    HWND(hwnd_raw as *mut _),
                    WM_APP_TRAY_TOGGLE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }));

        let mb_menu = mailbox.clone();
        MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
            if let Ok(mut m) = mb_menu.lock() {
                m.menu_ids.push(ev.id.0);
            }
            let _ = PostMessageW(
                HWND(hwnd_raw as *mut _),
                WM_APP_TRAY_MENU,
                WPARAM(0),
                LPARAM(0),
            );
        }));

        // Global hotkeys
        let mb_hk = mailbox.clone();
        win_glass::start_global_hotkeys(move |id| {
            if let Ok(mut m) = mb_hk.lock() {
                m.hotkeys.push(id);
            }
            let _ = PostMessageW(
                HWND(hwnd_raw as *mut _),
                WM_APP_HOTKEY,
                WPARAM(0),
                LPARAM(0),
            );
        });

        // SMTC controller
        let mb_media = mailbox.clone();
        let smtc = SmtcController::start(move |state| {
            if let Ok(mut m) = mb_media.lock() {
                m.media = Some(state);
            }
            let _ = PostMessageW(
                HWND(hwnd_raw as *mut _),
                WM_APP_MEDIA,
                WPARAM(0),
                LPARAM(0),
            );
        });

        // WASAPI Spotify-exclusive audio controller
        let mb_audio = mailbox.clone();
        let audio_ctrl = SpotifyAudioController::start(move |state| {
            if let Ok(mut m) = mb_audio.lock() {
                m.audio = Some(state);
            }
            let _ = PostMessageW(
                HWND(hwnd_raw as *mut _),
                WM_APP_AUDIO,
                WPARAM(0),
                LPARAM(0),
            );
        });
        audio_ctrl.set_reactive_enabled(ui.cfg.audio_reactive);

        let mut ui = ui;
        renderer.render(&mut ui, false);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetTimer(hwnd, TIMER_TOPMOST, 2500, None);

        APP.with(|cell| {
            *cell.borrow_mut() = Some(App {
                hwnd,
                dpi,
                renderer,
                ui,
                smtc,
                audio_ctrl,
                mailbox,
                is_visible: true,
                manually_hidden: false,
                tracking_mouse: false,
                anim_interval_ms: 0,
                ignore_move_until: Instant::now(),
                window_drag: None,
                drag_hover_cooldown_until: Instant::now(),
                _tray: tray,
                item_clickthrough,
                item_autohide,
                item_autostart,
                item_topmost,
                item_reactive,
                item_high_fps,
                theme_items,
                size_items,
            });
        });

        // Hybrid event pump:
        // - While interacting (morph, hover, drag, toast, color fade) or audio-reactive:
        //   drain messages and lock directly to hardware VSync via Present(1).
        // - During passive playback: block in GetMessageW driven by 33ms (~30 FPS) TIMER_ANIM.
        // - When paused & idle or hidden: block cleanly in kernel GetMessageW (~0% CPU).
        let mut msg = MSG::default();
        loop {
            let fast = APP.with(|cell| {
                cell.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().map(|a| a.needs_vsync_loop()))
                    .unwrap_or(false)
            });

            if fast {
                let mut quit = false;
                while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        quit = true;
                        break;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                if quit {
                    break;
                }
                APP.with(|cell| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            if app.needs_vsync_loop() {
                                let (pl, pr, has_m) = app.audio_ctrl.peaks();
                                app.ui.set_audio_peaks(pl, pr, has_m);
                                app.step_window_drag();
                                let should_shrink = app.ui.step_animations();
                                app.sync_anchor_window_pos();
                                if should_shrink {
                                    app.resize_surface_to(app.ui.mode);
                                    if app.ui.mode == UiMode::Pill {
                                        app.clear_anchor();
                                    }
                                }
                                app.renderer.render(&mut app.ui, true);
                                app.sync_anim_timer();
                            }
                        }
                    }
                });
            } else {
                let ret = GetMessageW(&mut msg, HWND::default(), 0, 0);
                if !ret.as_bool() || ret.0 == -1 {
                    break;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if let Some(h) = instance_mutex {
            let _ = CloseHandle(h);
        }
    }
}
