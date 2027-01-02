use super::{App, TIMER_HOVER_ENTER, TIMER_HOVER_LEAVE};
use crate::ui_layout::{
    HitTarget, ResizeEdge, UiMode, CARD_H, CARD_W, MAX_CARD_H, MAX_CARD_W, MIN_CARD_H, MIN_CARD_W,
};
use crate::win_glass;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, KillTimer};

pub(crate) struct WindowDrag {
    pub(crate) start_cursor: POINT,
    pub(crate) active: bool,
    pub(crate) offset_x: f32,
    pub(crate) offset_y: f32,
    pub(crate) target_offset_x: f32,
    pub(crate) target_offset_y: f32,
    pub(crate) last_step: Instant,
}

pub(crate) struct ResizeDrag {
    pub(crate) edge: ResizeEdge,
    pub(crate) start_cursor: POINT,
    pub(crate) start_card_w: f32,
    pub(crate) start_card_h: f32,
    pub(crate) start_win_x: i32,
    pub(crate) start_win_y: i32,
    pub(crate) start_win_w: i32,
    pub(crate) start_win_h: i32,
}

impl App {
    pub(crate) fn clamp_with_surface_w(
        &self,
        x: i32,
        y: i32,
        surf_w_dip: f32,
        vis_mode: UiMode,
    ) -> (i32, i32) {
        let s = self.scale();
        let (vis_w_dip, vis_h_dip) =
            vis_mode.logical_size(self.ui.cfg.pill_size, self.ui.card_w(), self.ui.card_h());
        let vis_left = (((surf_w_dip - vis_w_dip) * 0.5) * s).round() as i32;
        let vis_w = (vis_w_dip * s).round() as i32;
        let vis_h = (vis_h_dip * s).round() as i32;
        win_glass::clamp_visible_to_virtual_screen(x, y, vis_left, vis_w, vis_h)
    }

    pub(crate) fn clamp_for_mode(&self, x: i32, y: i32, mode: UiMode) -> (i32, i32) {
        self.clamp_with_surface_w(x, y, self.ui.desired_surface_size(mode).0, mode)
    }

    pub(crate) fn window_drag_needs_frame(&self) -> bool {
        let Some(drag) = &self.window_drag else {
            return false;
        };
        drag.active
            && ((drag.target_offset_x - drag.offset_x).abs() > 0.35
                || (drag.target_offset_y - drag.offset_y).abs() > 0.35)
    }

    pub(crate) fn begin_window_drag(&mut self) {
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

    pub(crate) fn apply_drag_window_pos(&mut self, pt: POINT) {
        let Some(drag) = &self.window_drag else {
            return;
        };
        if !drag.active {
            return;
        }
        let raw_x = pt.x - drag.offset_x.round() as i32;
        let raw_y = pt.y - drag.offset_y.round() as i32;
        let (nx, ny) = self.clamp_with_surface_w(raw_x, raw_y, self.ui.surface_w, UiMode::Pill);
        self.ignore_move_until = Instant::now() + Duration::from_millis(200);
        win_glass::set_window_pos_only(self.hwnd, nx, ny);
    }

    pub(crate) fn update_window_drag(&mut self) {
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
                let card_pill_left_phys = ((self.ui.surface_w - pill_w).max(0.0) * 0.5) * s;

                if let Some(drag) = self.window_drag.as_mut() {
                    if self.ui.uses_dwm_acrylic() {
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
            self.sync_resting_hit_region();
        }

        self.apply_drag_window_pos(pt);
    }

    pub(crate) fn step_window_drag(&mut self) {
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

    pub(crate) fn finish_window_drag(&mut self, release_capture: bool) {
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
        let (pill_w, pill_h) = self.ui.cfg.pill_size.logical_size();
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
            if self.ui.mode == UiMode::Pill
                && (self.ui.cur_w - pill_w).abs() < 0.5
                && (self.ui.cur_h - pill_h).abs() < 0.5
                && (self.ui.surface_h - pill_h).abs() > 0.5
            {
                self.ui.cur_w = pill_w;
                self.ui.cur_h = pill_h;
                self.ui.expand_t = 0.0;
                self.ui.settings_t = 0.0;
                self.resize_surface_to(UiMode::Pill);
                self.clear_anchor();
                self.sync_anim_timer();
                return;
            }
            self.sync_resting_hit_region();
        }
        self.render_now();
    }

    pub(crate) fn begin_window_resize(&mut self, edge: ResizeEdge) {
        if self.ui.mode == UiMode::Pill {
            return;
        }
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) }.is_err() {
            return;
        }
        let Some((win_x, win_y, win_w, win_h)) = win_glass::get_window_bounds(self.hwnd) else {
            return;
        };
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_HOVER_ENTER);
            let _ = KillTimer(self.hwnd, TIMER_HOVER_LEAVE);
            let _ = SetCapture(self.hwnd);
        }
        self.clear_anchor();
        self.resize_drag = Some(ResizeDrag {
            edge,
            start_cursor: pt,
            start_card_w: self.ui.card_w(),
            start_card_h: self.ui.card_h(),
            start_win_x: win_x,
            start_win_y: win_y,
            start_win_w: win_w,
            start_win_h: win_h,
        });
    }

    pub(crate) fn update_window_resize(&mut self) {
        let Some(drag) = &self.resize_drag else {
            return;
        };
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) }.is_err() {
            return;
        }
        let scale = self.scale();
        let dx_dip = (pt.x - drag.start_cursor.x) as f32 / scale;
        let dy_dip = (pt.y - drag.start_cursor.y) as f32 / scale;
        let edge = drag.edge;
        let resize_left = matches!(
            edge,
            ResizeEdge::Left | ResizeEdge::TopLeft | ResizeEdge::BottomLeft
        );
        let resize_right = matches!(
            edge,
            ResizeEdge::Right | ResizeEdge::TopRight | ResizeEdge::BottomRight
        );
        let resize_top = matches!(
            edge,
            ResizeEdge::Top | ResizeEdge::TopLeft | ResizeEdge::TopRight
        );
        let resize_bottom = matches!(
            edge,
            ResizeEdge::Bottom | ResizeEdge::BottomLeft | ResizeEdge::BottomRight
        );

        let new_w = if resize_left {
            drag.start_card_w - dx_dip
        } else if resize_right {
            drag.start_card_w + dx_dip
        } else {
            drag.start_card_w
        }
        .clamp(MIN_CARD_W, MAX_CARD_W)
        .round();

        let new_h = if resize_top {
            drag.start_card_h - dy_dip
        } else if resize_bottom {
            drag.start_card_h + dy_dip
        } else {
            drag.start_card_h
        }
        .clamp(MIN_CARD_H, MAX_CARD_H)
        .round();

        if (new_w - self.ui.cfg.card_width).abs() < 0.5
            && (new_h - self.ui.cfg.card_height).abs() < 0.5
        {
            return;
        }

        let start_win_x = drag.start_win_x;
        let start_win_y = drag.start_win_y;
        let start_win_w = drag.start_win_w;
        let start_win_h = drag.start_win_h;

        self.ui.cfg.card_width = new_w;
        self.ui.cfg.card_height = new_h;
        let (target_w, target_h) = self
            .ui
            .mode
            .logical_size(self.ui.cfg.pill_size, new_w, new_h);
        self.ui.cur_w = target_w;
        self.ui.cur_h = target_h;
        let (surf_w, surf_h) = self.ui.desired_surface_size(self.ui.mode);
        let new_phys_w = (surf_w * scale).round() as i32;
        let new_phys_h = (surf_h * scale).round() as i32;
        let raw_x = if resize_left {
            start_win_x + (start_win_w - new_phys_w)
        } else {
            start_win_x
        };
        let raw_y = if resize_top {
            start_win_y + (start_win_h - new_phys_h)
        } else {
            start_win_y
        };
        let (new_x, new_y) = self.clamp_with_surface_w(raw_x, raw_y, surf_w, self.ui.mode);

        win_glass::flush_dwm();
        self.renderer
            .resize(new_phys_w.max(1) as u32, new_phys_h.max(1) as u32, self.dpi);
        self.ui.surface_w = surf_w;
        self.ui.surface_h = surf_h;
        self.renderer.draw_frame(&mut self.ui);
        self.ignore_move_until = Instant::now() + Duration::from_millis(200);
        win_glass::set_window_bounds(self.hwnd, new_x, new_y, new_phys_w, new_phys_h);
        self.renderer.present(0);
        self.renderer.commit();
    }

    pub(crate) fn finish_window_resize(&mut self, release_capture: bool) {
        if self.resize_drag.take().is_none() {
            return;
        }
        if release_capture {
            unsafe {
                let _ = ReleaseCapture();
            }
        }
        self.clear_anchor();
        if let Some((x, y, _, _)) = win_glass::get_window_bounds(self.hwnd) {
            self.ui.cfg.x = Some(x);
            self.ui.cfg.y = Some(y);
        }
        self.ui.cfg.save();
        self.ui.show_toast(format!(
            "Tamaño: {}×{}",
            self.ui.card_w().round() as i32,
            self.ui.card_h().round() as i32
        ));
        self.evaluate_collapse();
        self.render_now();
    }

    pub(crate) fn reset_card_size(&mut self) {
        self.ui.cfg.card_width = CARD_W;
        self.ui.cfg.card_height = CARD_H;
        if self.ui.mode != UiMode::Pill {
            let (tw, th) = self
                .ui
                .mode
                .logical_size(self.ui.cfg.pill_size, CARD_W, CARD_H);
            self.ui.cur_w = tw;
            self.ui.cur_h = th;
        }
        self.ui.cfg.save();
        self.clear_anchor();
        self.resize_surface_to(self.ui.mode);
        self.ui.show_toast("Tamaño por defecto");
        self.render_now();
    }
}
