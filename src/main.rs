#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod config;
mod palette;
mod renderer;
mod smtc;
mod theme;
mod theme_editor;
mod tray;
mod ui_layout;
mod ui_state;
mod win_glass;

use app::{
    App, Mailbox, TIMER_ANIM, TIMER_HOVER_ENTER, TIMER_HOVER_LEAVE, TIMER_TOPMOST, WM_APP_AUDIO,
    WM_APP_EDITOR, WM_APP_HOTKEY, WM_APP_MEDIA, WM_APP_SHOW_EXISTING, WM_APP_TRAY_MENU,
    WM_APP_TRAY_TOGGLE,
};
use audio::{AudioCommand, SpotifyAudioController};
use config::{is_autostart_enabled, AppConfig};
use renderer::GlassRenderer;
use smtc::{MediaCommand, SmtcController};
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use ui_layout::{DragSlider, HitTarget, ResizeEdge, UiMode, UiState};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetMessageW,
    KillTimer, LoadCursorW, LoadImageW, PeekMessageW, PostMessageW, PostQuitMessage,
    RegisterClassExW, SetCursor, SetTimer, ShowWindow, TranslateMessage, CS_DBLCLKS, HICON,
    HTCLIENT, HTTRANSPARENT, IDC_ARROW, IDC_HAND, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE,
    IDC_SIZEWE, IMAGE_ICON, LR_DEFAULTCOLOR, MA_NOACTIVATE, MSG,
    PM_REMOVE, SW_SHOWNOACTIVATE, WM_CAPTURECHANGED, WM_DESTROY, WM_DPICHANGED, WM_EXITSIZEMOVE, WM_LBUTTONDBLCLK,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_MOVE, WM_NCHITTEST, WM_QUIT, WM_SETCURSOR, WM_TIMER, WNDCLASSEXW, WS_CLIPCHILDREN,
    WS_CLIPSIBLINGS, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn mouse_dip(lparam: LPARAM, dpi: f32) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as i16 as f32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    let scale = (dpi / 96.0).max(1.0);
    (x / scale, y / scale)
}

/// Invisible non-activating hit-proxy window procedure active ONLY during Ghost Mode on
/// Large Pill with controls enabled: intercepts ONLY Play/Pause and Next clicks/hover while
/// the rest of the Pill remains 100% click-through across processes.
unsafe extern "system" fn ghost_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            if let Ok(cur) = LoadCursorW(None, IDC_HAND) {
                SetCursor(cur);
                return LRESULT(1);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if !app.ghost_tracking_mouse {
                            let mut tme = TRACKMOUSEEVENT {
                                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                                dwFlags: TME_LEAVE,
                                hwndTrack: hwnd,
                                dwHoverTime: 0,
                            };
                            let _ = TrackMouseEvent(&mut tme);
                            app.ghost_tracking_mouse = true;
                        }
                        let (lx, ly) = mouse_dip(lparam, app.dpi);
                        let target = app.ghost_hit_test(lx, ly);
                        if app.ui.hover_target != target {
                            if app.anim_interval_ms == 0 {
                                app.ui.last_step = Instant::now();
                            }
                            app.ui.hover_target = target;
                            if !app.needs_vsync_loop() {
                                app.render_now();
                            } else {
                                app.sync_anim_timer();
                            }
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.ghost_tracking_mouse = false;
                        if matches!(
                            app.ui.hover_target,
                            HitTarget::PillPlayPauseBtn | HitTarget::PillNextBtn
                        ) {
                            app.ui.hover_target = HitTarget::None;
                            if !app.needs_vsync_loop() {
                                app.render_now();
                            } else {
                                app.sync_anim_timer();
                            }
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        let (lx, ly) = mouse_dip(lparam, app.dpi);
                        match app.ghost_hit_test(lx, ly) {
                            HitTarget::PillPlayPauseBtn => {
                                app.smtc.send(MediaCommand::PlayPause);
                                app.render_now();
                            }
                            HitTarget::PillNextBtn => {
                                app.smtc.send(MediaCommand::Next);
                                app.render_now();
                            }
                            _ => {}
                        }
                    }
                }
            });
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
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
                        if app.ui.click_through {
                            hit = LRESULT(HTTRANSPARENT as isize);
                        } else if app.ui.cur_w < app.ui.surface_w - 1.0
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
        WM_SETCURSOR => {
            let mut handled = false;
            APP.with(|cell| {
                if let Ok(guard) = cell.try_borrow() {
                    if let Some(app) = guard.as_ref() {
                        let edge_opt = app
                            .resize_drag
                            .as_ref()
                            .map(|d| d.edge)
                            .or_else(|| app.ui.hover_target.resize_edge());
                        if let Some(edge) = edge_opt {
                            let cur_id = match edge {
                                ResizeEdge::Left | ResizeEdge::Right => IDC_SIZEWE,
                                ResizeEdge::Top | ResizeEdge::Bottom => IDC_SIZENS,
                                ResizeEdge::TopLeft | ResizeEdge::BottomRight => IDC_SIZENWSE,
                                ResizeEdge::TopRight | ResizeEdge::BottomLeft => IDC_SIZENESW,
                            };
                            if let Ok(cur) = LoadCursorW(None, cur_id) {
                                SetCursor(cur);
                                handled = true;
                            }
                        }
                    }
                }
            });
            if handled {
                LRESULT(1)
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_MOUSEMOVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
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

                        if app.resize_drag.is_some() {
                            app.update_window_resize();
                            return;
                        }

                        if app.window_drag.is_some() {
                            app.update_window_drag();
                            return;
                        }

                        if let Some(slider) = app.ui.active_drag {
                            app.apply_slider_value(slider, px);
                            return;
                        }

                        let in_glass = app.ui.glass_rect().contains(px, py);
                        let target = app.hit_test_at(px, py);
                        let on_pill_btn = matches!(
                            target,
                            HitTarget::PillPlayPauseBtn | HitTarget::PillNextBtn
                        );

                        if !in_glass && app.ui.mode == UiMode::Pill {
                            app.ui.hovered = false;
                            app.ui.pre_hover = false;
                            let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                        } else if in_glass && app.ui.mode == UiMode::Pill && on_pill_btn {
                            // Hovering inline Play/Next controls on Large Pill should NOT pop open Card
                            app.ui.hovered = true;
                            app.ui.pre_hover = false;
                            let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                        } else if in_glass
                            && Instant::now() >= app.drag_hover_cooldown_until
                        {
                            if !app.ui.hovered {
                                if app.anim_interval_ms == 0 {
                                    app.ui.last_step = Instant::now();
                                }
                                app.ui.hovered = true;
                                let _ = KillTimer(hwnd, TIMER_HOVER_LEAVE);
                            }
                            if app.ui.mode == UiMode::Pill
                                && !app.ui.click_through
                                && !app.ui.pre_hover
                            {
                                app.ui.pre_hover = true;
                                let _ = SetTimer(hwnd, TIMER_HOVER_ENTER, 80, None);
                            }
                        }

                        let prev_target = app.ui.hover_target;
                        app.ui.hover_target = target;
                        if target != prev_target && !app.needs_vsync_loop() {
                            app.render_now();
                        } else {
                            app.sync_anim_timer();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.tracking_mouse = false;
                        app.ui.hovered = false;
                        app.ui.pre_hover = false;
                        app.ui.hover_target = HitTarget::None;
                        let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                        app.evaluate_collapse();
                        app.render_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        let (px, py) = mouse_dip(lparam, app.dpi);
                        if app.hit_test_at(px, py).is_resize_edge() {
                            app.reset_card_size();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        let (px, py) = mouse_dip(lparam, app.dpi);
                        let target = app.hit_test_at(px, py);
                        match target {
                            HitTarget::Resize(edge) => app.begin_window_resize(edge),
                            HitTarget::PillPlayPauseBtn => {
                                let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                                app.ui.pre_hover = false;
                                app.smtc.send(MediaCommand::PlayPause);
                                app.render_now();
                            }
                            HitTarget::PillNextBtn => {
                                let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                                app.ui.pre_hover = false;
                                app.smtc.send(MediaCommand::Next);
                                app.render_now();
                            }
                            HitTarget::DragArea => {
                                if !app.ui.cfg.lock_position {
                                    app.begin_window_drag();
                                }
                            }
                            HitTarget::CardArt | HitTarget::OpenSpotifyBtn => {
                                app.smtc.send(MediaCommand::OpenSpotify);
                            }
                            HitTarget::CopyBtn => {
                                if app.ui.media.connected && !app.ui.media.title.is_empty() {
                                    let text = if app.ui.media.artist.is_empty() {
                                        app.ui.media.title.clone()
                                    } else {
                                        format!("{} — {}", app.ui.media.title, app.ui.media.artist)
                                    };
                                    if win_glass::copy_to_clipboard(hwnd, &text) {
                                        app.ui.show_toast("Copiado ✓");
                                        app.render_now();
                                    }
                                }
                            }
                            HitTarget::PinBtn => {
                                app.ui.cfg.pinned_expanded = !app.ui.cfg.pinned_expanded;
                                app.ui.cfg.save();
                                app.render_now();
                            }
                            HitTarget::SettingsBtn => {
                                let next = if app.ui.mode == UiMode::Settings {
                                    UiMode::Card
                                } else {
                                    UiMode::Settings
                                };
                                app.set_mode(next);
                            }
                            HitTarget::PrevBtn => app.smtc.send(MediaCommand::Prev),
                            HitTarget::PlayPauseBtn => app.smtc.send(MediaCommand::PlayPause),
                            HitTarget::NextBtn => app.smtc.send(MediaCommand::Next),
                            HitTarget::MuteBtn => {
                                if app.ui.audio.available {
                                    app.audio_ctrl.send(AudioCommand::ToggleMute);
                                }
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
                                if app.ui.settings_tab != tab {
                                    app.ui.settings_tab = tab;
                                    app.render_now();
                                }
                            }
                            HitTarget::OpenThemeEditor => app.open_theme_editor(),
                            HitTarget::Chip(id) => app.handle_chip(id),
                            HitTarget::Theme(id) => app.apply_theme(id),
                            HitTarget::None => {}
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if app.resize_drag.is_some() {
                            app.finish_window_resize(true);
                        } else if app.window_drag.is_some() {
                            app.finish_window_drag(true);
                        } else if let Some(slider) = app.ui.active_drag.take() {
                            if slider == DragSlider::Opacity {
                                app.ui.cfg.save();
                            }
                            let _ = ReleaseCapture();
                            app.evaluate_collapse();
                            app.render_now();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if app.resize_drag.is_some() {
                            app.finish_window_resize(false);
                        }
                        if app.window_drag.is_some() {
                            app.finish_window_drag(false);
                        }
                        if let Some(slider) = app.ui.active_drag.take() {
                            if slider == DragSlider::Opacity {
                                app.ui.cfg.save();
                            }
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
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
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
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if !app.ui.audio.available {
                            app.ui.show_toast("Sin audio");
                            app.render_now();
                            return;
                        }
                        let step = if delta > 0 { 0.05 } else { -0.05 };
                        let next = ((app.ui.audio.volume + step) * 20.0).round() / 20.0;
                        let clamped = next.clamp(0.0, 1.0);
                        app.ui.audio.volume = clamped;
                        if clamped > 0.0 {
                            app.ui.audio.muted = false;
                        }
                        app.audio_ctrl.send(AudioCommand::SetVolume(clamped));
                        app.ui
                            .show_toast(format!("Vol {}%", (clamped * 100.0).round() as i32));
                        app.render_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOVE | WM_EXITSIZEMOVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if app.window_drag.is_none()
                            && app.resize_drag.is_none()
                            && Instant::now() >= app.ignore_move_until
                        {
                            if let Some((x, y, _, _)) = win_glass::get_window_bounds(hwnd) {
                                if app.ui.cfg.x != Some(x) || app.ui.cfg.y != Some(y) {
                                    app.ui.cfg.x = Some(x);
                                    app.ui.cfg.y = Some(y);
                                    app.ui.cfg.save();
                                }
                            }
                        }
                        app.sync_ghost_controls_window();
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
                        app.monitor_hz = win_glass::current_refresh_hz();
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
                        let suggested = if lparam.0 != 0 {
                            let r = *(lparam.0 as *const RECT);
                            Some((r.left, r.top))
                        } else {
                            win_glass::get_window_bounds(hwnd).map(|(x, y, _, _)| (x, y))
                        };
                        if let Some((wx, wy)) = suggested {
                            app.ignore_move_until = Instant::now() + Duration::from_millis(200);
                            win_glass::set_window_bounds(hwnd, wx, wy, pw, ph);
                        }
                        app.renderer
                            .resize(pw.max(1) as u32, ph.max(1) as u32, app.dpi);
                        app.sync_resting_hit_region();
                        app.sync_ghost_controls_window();
                        app.render_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        match wparam.0 {
                            TIMER_HOVER_ENTER => {
                                let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
                                if app.ui.hovered
                                    && app.ui.mode == UiMode::Pill
                                    && !app.ui.click_through
                                    && app.window_drag.is_none()
                                    && app.resize_drag.is_none()
                                    && !matches!(
                                        app.ui.hover_target,
                                        HitTarget::PillPlayPauseBtn | HitTarget::PillNextBtn
                                    )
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
                                    && app.resize_drag.is_none()
                                    && app.ui.mode != UiMode::Settings
                                    && !app.ui.cfg.pinned_expanded
                                {
                                    app.set_mode(UiMode::Pill);
                                }
                            }
                            TIMER_ANIM => app.tick_frame(false),
                            TIMER_TOPMOST if app.is_visible && app.ui.cfg.always_on_top => {
                                win_glass::set_always_on_top(hwnd, true);
                                if app.last_ghost_bounds.is_some() {
                                    win_glass::set_always_on_top(app.ghost_hwnd, true);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_APP_MEDIA | WM_APP_AUDIO | WM_APP_HOTKEY | WM_APP_TRAY_TOGGLE | WM_APP_TRAY_MENU
        | WM_APP_EDITOR => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.process_mailbox(msg);
                    }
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
            theme_editor::close_if_open();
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

        let app_icon_lg = LoadImageW(
            hinstance,
            PCWSTR(std::ptr::without_provenance(1)),
            IMAGE_ICON,
            32,
            32,
            LR_DEFAULTCOLOR,
        )
        .map(|h| HICON(h.0))
        .unwrap_or_default();
        let app_icon_sm = LoadImageW(
            hinstance,
            PCWSTR(std::ptr::without_provenance(1)),
            IMAGE_ICON,
            16,
            16,
            LR_DEFAULTCOLOR,
        )
        .map(|h| HICON(h.0))
        .unwrap_or_default();

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            hIcon: app_icon_lg,
            hIconSm: app_icon_sm,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let ghost_class_name: Vec<u16> = "GlassPlayGhostControls\0".encode_utf16().collect();
        let ghost_wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(ghost_wnd_proc),
            hInstance: hinstance.into(),
            hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
            lpszClassName: PCWSTR(ghost_class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassExW(&ghost_wc);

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

        let ghost_hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            PCWSTR(ghost_class_name.as_ptr()),
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            hinstance,
            None,
        )
        .expect("No se pudo crear la ventana auxiliar de controles fantasma");
        win_glass::configure_ghost_proxy_window(ghost_hwnd);

        // Move to saved monitor first so GetDpiForWindow reflects the target monitor's DPI
        if let (Some(sx), Some(sy)) = (ui.cfg.x, ui.cfg.y) {
            win_glass::set_window_pos_only(hwnd, sx, sy);
        }
        let dpi = (GetDpiForWindow(hwnd) as f32).max(96.0);
        let scale = dpi / 96.0;
        let phys_w = (init_lw * scale).round() as i32;
        let phys_h = (init_lh * scale).round() as i32;

        let (vis_w_dip, vis_h_dip) =
            ui.mode.logical_size(ui.cfg.pill_size, ui.card_w(), ui.card_h());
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
            ui.uses_dwm_acrylic(),
            ui.active_base_palette().acrylic_tint,
        );

        let mut renderer = GlassRenderer::new(hwnd, phys_w as u32, phys_h as u32, dpi)
            .expect("No se pudo inicializar Direct2D / DirectComposition");


        let mailbox = Arc::new(Mutex::new(Mailbox::default()));
        let hwnd_raw = hwnd.0 as isize;
        let tray = tray::create_tray(hwnd_raw, &ui, autostart, mailbox.clone());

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
        audio_ctrl.set_reactive_enabled(ui.cfg.reactive_level.is_enabled());

        let mut ui = ui;
        let monitor_hz = win_glass::current_refresh_hz();
        renderer.render(&mut ui, 0);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetTimer(hwnd, TIMER_TOPMOST, 2500, None);

        APP.with(|cell| {
            *cell.borrow_mut() = Some(App {
                hwnd,
                ghost_hwnd,
                dpi,
                monitor_hz,
                renderer,
                ui,
                smtc,
                audio_ctrl,
                mailbox,
                is_visible: true,
                manually_hidden: false,
                tracking_mouse: false,
                ghost_tracking_mouse: false,
                anim_interval_ms: 0,
                ignore_move_until: Instant::now(),
                window_drag: None,
                resize_drag: None,
                drag_hover_cooldown_until: Instant::now(),
                last_hit_rgn: None,
                last_ghost_bounds: None,
                tray,
            });
        });
        APP.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                if let Some(app) = guard.as_mut() {
                    app.sync_resting_hit_region();
                }
            }
        });

        // Hybrid event pump:
        // - With `high_fps == true`: while playing (Pill, Card, Settings), interacting
        //   (morph, hover, drag, toast, color fade), or scrolling marquee, drain messages
        //   and lock directly to hardware VSync via Present(1).
        // - With `high_fps == false` (Eco FPS): block in GetMessageW driven by TIMER_ANIM.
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
                                app.tick_frame(true);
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
        theme_editor::close_if_open();
        let _ = KillTimer(hwnd, TIMER_ANIM);
        let _ = KillTimer(hwnd, TIMER_TOPMOST);
        let _ = KillTimer(hwnd, TIMER_HOVER_ENTER);
        let _ = KillTimer(hwnd, TIMER_HOVER_LEAVE);
        APP.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                *guard = None;
            }
        });
        let _ = DestroyWindow(ghost_hwnd);
        if let Some(h) = instance_mutex {
            let _ = CloseHandle(h);
        }
        CoUninitialize();
    }
}
