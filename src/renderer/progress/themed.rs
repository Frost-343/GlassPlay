use super::super::primitives::{d2d_rect, pt, rgb_a, rgba, rounded_rect};
use super::super::GlassRenderer;
use super::ProgCtx;
use crate::theme::ProgressStyle;
use crate::ui_layout::{lerp, Layout, RectF, UiState};
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;

impl GlassRenderer {
    pub(super) unsafe fn draw_themed_progress(&self, layout: &Layout, ui: &UiState, p: ProgCtx) {
        let (ratio, ph, c1, c2, track_bg) = (p.ratio, p.ph, p.c1, p.c2, p.track_bg);
        match ui.active_design().progress {
                ProgressStyle::OrnateRail => {
                    let rail_h = lerp(3.0, 4.5, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.95) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.98) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, fill_rect.y),
                            pt(fill_rect.right(), fill_rect.y),
                            &stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), &lin);
                        }
                    }
                    // Subtle brass graduation ticks beneath the ornate rail
                    let tick_br = self.brush(rgb_a(c2, 0.24));
                    for ti in 1..12 {
                        let gx = rail_rect.x + rail_rect.w * (ti as f32 / 12.0);
                        let tick_h = if ti % 3 == 0 { 3.4 } else { 2.0 };
                        self.d2d_ctx.DrawLine(
                            pt(gx, rail_rect.bottom() + 1.0),
                            pt(gx, rail_rect.bottom() + 1.0 + tick_h),
                            tick_br,
                            0.8,
                            None,
                        );
                    }
                    // Silver diamond end-caps on rail
                    let cap_br = self.brush(rgb_a(c1, 0.84));
                    for ex in [rail_rect.x, rail_rect.right()] {
                        self.fill_triangle(&self.d2d_ctx, pt(ex, cy - 2.6), pt(ex + 2.4, cy), pt(ex, cy + 2.6), cap_br);
                        self.fill_triangle(&self.d2d_ctx, pt(ex, cy - 2.6), pt(ex, cy + 2.6), pt(ex - 2.4, cy), cap_br);
                    }
                    // Soft warm gold halo behind diamond thumb (pulses gently on beats when reactive is ON)
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let rx_b = ui.audio_beat * ui.reactive_intensity();
                    let dr = lerp(4.2, 5.6, ph) + (0.9 * rx_b).min(1.2);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: dr + 3.2 + 1.8 * rx_b, radiusY: dr + 3.2 + 1.8 * rx_b },
                        self.brush(rgb_a(c2, (0.20 + 0.22 * rx_b).min(0.48))),
                    );
                    let gold_br = self.brush(rgb_a(c2, 0.99));
                    let p_top = pt(tx, cy - dr);
                    let p_right = pt(tx + dr, cy);
                    let p_bot = pt(tx, cy + dr);
                    let p_left = pt(tx - dr, cy);
                    self.fill_triangle(&self.d2d_ctx, p_top, p_right, p_bot, gold_br);
                    self.fill_triangle(&self.d2d_ctx, p_top, p_bot, p_left, gold_br);
                    let wbr = self.brush(rgba(1.0, 0.98, 0.92, 0.72));
                    self.d2d_ctx.DrawLine(p_top, p_right, wbr, 0.8, None);
                    self.d2d_ctx.DrawLine(p_right, p_bot, wbr, 0.8, None);
                    self.d2d_ctx.DrawLine(p_bot, p_left, wbr, 0.8, None);
                    self.d2d_ctx.DrawLine(p_left, p_top, wbr, 0.8, None);
                    let glint = D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.3, radiusY: 1.3 };
                    self.d2d_ctx.FillEllipse(&glint, self.brush(rgba(1.0, 0.97, 0.88, 0.95)));
                }
                ProgressStyle::ZzzHazard => {
                    // ZZZ Combat Decibel Gauge (0–3000 dB)
                    let rail_h = lerp(7.5, 9.5, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let rail_rr = rounded_rect(rail_rect, 2.2);
                    // Comic jet-black hard-shadow offset (+1.5, +1.5)
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(rail_rect.x + 1.5, rail_rect.y + 1.5, rail_rect.w, rail_rect.h), 2.2),
                        self.brush(rgba(0.0, 0.0, 0.0, 0.62)),
                    );
                    self.d2d_ctx.FillRoundedRectangle(&rail_rr, self.brush(track_bg));
                    // 3-tier Decibel dividers (1000 / 2000 dB)
                    let div_br = self.brush(rgba(1.0, 1.0, 1.0, 0.24));
                    for frac in [1.0f32 / 3.0, 2.0f32 / 3.0] {
                        let dx = rail_rect.x + rail_rect.w * frac;
                        self.d2d_ctx.DrawLine(
                            pt(dx, rail_rect.y + 1.0),
                            pt(dx, rail_rect.bottom() - 1.0),
                            div_br,
                            1.0,
                            None,
                        );
                    }
                    // Small c2 MAX terminal cap block on right end
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(rail_rect.right() - 4.0, rail_rect.y + 1.2, 3.2, rail_rect.h - 2.4), 1.0),
                        self.brush(rgb_a(c2, 0.85)),
                    );
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let fill_rr = rounded_rect(fill_rect, 2.0);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.99) },
                            D2D1_GRADIENT_STOP { position: 0.58, color: rgb_a(c1.lerp(c2, 0.42), 0.99) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, cy),
                            pt(fill_rect.right(), cy),
                            &stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&fill_rr, &lin);
                        } else {
                            self.d2d_ctx.FillRoundedRectangle(&fill_rr, self.brush(rgb_a(c1, 0.98)));
                        }
                        // Animated scrolling slanted dark hazard stripes clamped inside fill_rect
                        let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                        let shift = if ui.media.playing { (t_now * 16.0) % 9.0 } else { 0.0 };
                        let slant = 3.6f32;
                        let notch_br = self.brush(rgba(0.06, 0.06, 0.08, 0.52));
                        let mut nx = fill_rect.x + shift;
                        while nx < fill_rect.right() + slant {
                            // Parametric line x(u) = nx - slant * u, u in [0, 1]
                            let u_lo = ((nx - fill_rect.right()) / slant).max(0.0);
                            let u_hi = ((nx - fill_rect.x) / slant).min(1.0);
                            if u_hi > u_lo + 0.02 {
                                self.d2d_ctx.DrawLine(
                                    pt(nx - slant * u_lo, fill_rect.y + rail_h * u_lo),
                                    pt(nx - slant * u_hi, fill_rect.y + rail_h * u_hi),
                                    notch_br,
                                    2.1,
                                    None,
                                );
                            }
                            nx += 9.0;
                        }
                        // Crisp upper white gloss highlight strip
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(fill_rect.x + 1.5, fill_rect.y + 1.1, (fill_rect.w - 3.0).max(0.0), 1.4)),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.36)),
                        );
                    }
                    // Pitch-black outer housing border around full rail
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rail_rr,
                        self.brush(rgba(0.0, 0.0, 0.0, 0.92)),
                        1.35,
                        None,
                    );
                    // Slanted kinetic ZZZ parallelogram playhead with comic outline & white slash
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let rx_b = ui.audio_beat * ui.reactive_intensity();
                    let slant = 2.6f32;
                    let pw = 5.6f32;
                    let th = lerp(12.5, 15.0, ph) + (2.0 * rx_b).min(2.6);
                    let hy = th * 0.5;
                    // Reactive c2 glow halo
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(tx - pw * 0.5 - 3.2, cy - hy - 1.6, pw + 6.4, th + 3.2), 2.8),
                        self.brush(rgb_a(c2, (0.24 + 0.28 * rx_b).min(0.56))),
                    );
                    // Slightly larger black comic outline quad
                    let ow = pw * 0.5 + 1.3;
                    let oh = hy + 1.3;
                    let os = slant + 0.45;
                    let blk_br = self.brush(rgba(0.0, 0.0, 0.0, 0.96));
                    let o_tl = pt(tx - ow + os, cy - oh);
                    let o_tr = pt(tx + ow + os, cy - oh);
                    let o_br = pt(tx + ow - os, cy + oh);
                    let o_bl = pt(tx - ow - os, cy + oh);
                    self.fill_triangle(&self.d2d_ctx, o_tl, o_tr, o_br, blk_br);
                    self.fill_triangle(&self.d2d_ctx, o_tl, o_br, o_bl, blk_br);
                    // Vivid c2 tilted quad core
                    let cw = pw * 0.5;
                    let core_br = self.brush(rgb_a(c2, 0.99));
                    let c_tl = pt(tx - cw + slant, cy - hy);
                    let c_tr = pt(tx + cw + slant, cy - hy);
                    let c_br = pt(tx + cw - slant, cy + hy);
                    let c_bl = pt(tx - cw - slant, cy + hy);
                    self.fill_triangle(&self.d2d_ctx, c_tl, c_tr, c_br, core_br);
                    self.fill_triangle(&self.d2d_ctx, c_tl, c_br, c_bl, core_br);
                    // Tilted pure-white center slash line
                    self.d2d_ctx.DrawLine(
                        pt(tx + slant * 0.80, cy - hy + 1.5),
                        pt(tx - slant * 0.80, cy + hy - 1.5),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.94)),
                        1.2,
                        None,
                    );
                }
                ProgressStyle::WarpTrail => {
                    // Upgraded Astral Express Train on Starlight Railway Track
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rx = layout.progress_rail.x;
                    let rw = layout.progress_rail.w;
                    let rail_top_y = cy + 2.8;
                    let rail_bot_y = cy + 4.3;
                    let t = ui.anim_epoch.elapsed().as_secs_f32();
                    let shimmer = if ui.media.playing {
                        0.88 + 0.12 * (t * 5.0).sin()
                    } else {
                        0.92
                    };

                    // 1. Subtle starlight railway cross-ties + twin tracks + 0%/100% station star nodes
                    let tie_br = self.brush(rgb_a(c1, 0.16));
                    let mut tx_tie = rx + 4.0;
                    while tx_tie < rx + rw - 3.0 {
                        self.d2d_ctx.DrawLine(
                            pt(tx_tie, rail_top_y - 0.3),
                            pt(tx_tie, rail_bot_y + 0.3),
                            tie_br,
                            0.8,
                            None,
                        );
                        tx_tie += 11.0;
                    }
                    self.d2d_ctx.DrawLine(
                        pt(rx, rail_top_y),
                        pt(rx + rw, rail_top_y),
                        self.brush(rgb_a(c1, 0.44)),
                        0.95,
                        None,
                    );
                    self.d2d_ctx.DrawLine(
                        pt(rx, rail_bot_y),
                        pt(rx + rw, rail_bot_y),
                        self.brush(rgb_a(c2, 0.28)),
                        0.85,
                        None,
                    );
                    let st_y = (rail_top_y + rail_bot_y) * 0.5;
                    for sx in [rx, rx + rw] {
                        let d = 2.2f32;
                        let sbr = self.brush(rgb_a(c1, 0.78));
                        self.fill_triangle(&self.d2d_ctx, pt(sx, st_y - d), pt(sx + d, st_y), pt(sx, st_y + d), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx, st_y - d), pt(sx, st_y + d), pt(sx - d, st_y), sbr);
                    }

                    // Compute train geometry first so comet tail locks precisely to the rear car
                    let tx = rx + rw * ratio;
                    let loco_w = 23.0f32;
                    let loco_h = lerp(7.6, 8.6, ph);
                    let loco_right = tx.clamp(rx + 8.0, rx + rw);
                    let loco_left = (loco_right - loco_w).max(rx);
                    let body_w = (loco_right - loco_left).max(6.0);
                    let body_top = rail_top_y - loco_h - 0.8;

                    let car_w = 15.5f32;
                    let car_h = lerp(6.6, 7.6, ph);
                    let car_gap = 2.4f32;
                    let car_top = rail_top_y - car_h - 0.8;

                    let mut visible_cars = 0usize;
                    let mut probe_right = loco_left - car_gap;
                    for _ in 0..3 {
                        if probe_right - car_w < rx {
                            break;
                        }
                        visible_cars += 1;
                        probe_right -= car_w + car_gap;
                    }
                    let tail_x = if visible_cars > 0 {
                        probe_right + car_gap
                    } else {
                        loco_left
                    };

                    // 2. Tapered comet warp exhaust trail + animated starlight sparks behind the train
                    let trail_y = rail_top_y - 2.6;
                    if tail_x > rx + 2.0 {
                        let aura_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.45, 0.32, 0.88, 0.0) },
                            D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(c2, 0.24 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.36 * shimmer) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(rx, trail_y), pt(tail_x, trail_y), &aura_stops) {
                            self.fill_triangle(&self.d2d_ctx, pt(rx, trail_y), pt(tail_x, trail_y - 3.2), pt(tail_x, trail_y + 3.2), &lin);
                        }
                        let core_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.55, 0.40, 0.96, 0.08) },
                            D2D1_GRADIENT_STOP { position: 0.52, color: rgb_a(c2, 0.78 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.98 * shimmer) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(rx, trail_y), pt(tail_x, trail_y), &core_stops) {
                            self.fill_triangle(&self.d2d_ctx, pt(rx, trail_y - 0.2), pt(tail_x, trail_y - 1.2), pt(tail_x, trail_y + 1.1), &lin);
                        }
                        // Drifting sparks fading backward along comet trail
                        let trail_len = tail_x - rx;
                        for si in 0..5usize {
                            let phase = if ui.media.playing {
                                (t * 0.65 + si as f32 * 0.20).fract()
                            } else {
                                0.12 + si as f32 * 0.19
                            };
                            let sx = tail_x - phase * trail_len;
                            let y_off = ((si as f32 * 2.3 + 0.8).sin()) * (1.2 + phase * 1.4);
                            let fade = (1.0 - phase).clamp(0.0, 1.0);
                            let col = if si % 2 == 0 {
                                rgb_a(c1, fade * 0.92 * shimmer)
                            } else {
                                rgb_a(c2, fade * 0.88 * shimmer)
                            };
                            let sr = 0.65 + fade * 0.75;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(sx, trail_y + y_off), radiusX: sr, radiusY: sr },
                                self.brush(col),
                            );
                        }
                    }

                    let tint_on = ui.cfg.tint_level.is_enabled() && ui.media.connected;
                    let hull_stops = if tint_on {
                        [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1.lerp(crate::palette::Rgb::new(0.06, 0.07, 0.12), 0.78), 0.99) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2.lerp(crate::palette::Rgb::new(0.02, 0.025, 0.05), 0.86), 0.99) },
                        ]
                    } else {
                        [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.082, 0.133, 0.271, 0.99) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.024, 0.035, 0.078, 0.99) },
                        ]
                    };
                    let crimson = if tint_on {
                        rgb_a(c2, 0.98)
                    } else {
                        rgba(0.863, 0.196, 0.282, 0.98)
                    };
                    let ivory_cream = rgba(0.98, 0.94, 0.84, 0.96);
                    let win_glow = if tint_on {
                        rgb_a(c1.lerp(crate::palette::Rgb::new(1.0, 0.98, 0.92), 0.50), 0.95 * shimmer)
                    } else {
                        rgba(1.0, 0.90, 0.56, 0.94 * shimmer)
                    };
                    let rail_win_glow = if tint_on {
                        rgb_a(c1, 0.18 * shimmer)
                    } else {
                        rgba(1.0, 0.88, 0.50, 0.16 * shimmer)
                    };
                    let bogie_dark = rgba(0.05, 0.07, 0.14, 0.95);

                    // 3. Coupled passenger carriages (navy->black gradient, ivory roof, crimson stripe, warm rail glow & double bogies)
                    let mut c_right = loco_left - car_gap;
                    for _ in 0..visible_cars {
                        let c_left = c_right - car_w;
                        // Dark shadow gap + golden coupler bar + roof connector
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(c_right, car_top + 1.4, car_gap, car_h - 2.0)),
                            self.brush(rgba(0.02, 0.03, 0.07, 0.65)),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(c_right, rail_top_y - 2.2),
                            pt(c_right + car_gap, rail_top_y - 2.2),
                            self.brush(rgb_a(c1, 0.90)),
                            1.15,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(c_right + 0.2, car_top + 1.2),
                            pt(c_right + car_gap - 0.2, car_top + 1.2),
                            self.brush(rgb_a(c1, 0.45)),
                            0.8,
                            None,
                        );

                        // Warm window glow spilled onto rail
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(c_left + car_w * 0.5, rail_top_y + 0.2), radiusX: car_w * 0.44, radiusY: 1.5 },
                            self.brush(rail_win_glow),
                        );

                        let crect = RectF::new(c_left, car_top, car_w, car_h);
                        if let Ok(hull) = self.create_linear_brush(pt(c_left, car_top), pt(c_left, car_top + car_h), &hull_stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(crect, 1.3), &hull);
                        } else {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(crect, 1.3), self.brush(rgba(0.06, 0.10, 0.22, 0.98)));
                        }
                        // Ivory-cream roof band + golden hairline trim
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(c_left + 0.8, car_top, car_w - 1.6, 1.35)),
                            self.brush(ivory_cream),
                        );
                        self.d2d_ctx.DrawLine(pt(c_left + 0.8, car_top + 1.4), pt(c_right - 0.8, car_top + 1.4), self.brush(rgb_a(c1, 0.85)), 0.7, None);
                        // Crisp crimson waist stripe
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(c_left + 0.5, car_top + car_h * 0.62, car_w - 1.0, 1.2)),
                            self.brush(crimson),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(crect, 1.3), self.brush(rgb_a(c1, 0.65)), 0.65, None);
                        // 3 warm-amber cabin windows
                        for wi in 0..3 {
                            let wx = c_left + 2.2 + wi as f32 * 4.2;
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(wx, car_top + 2.1, 2.7, 1.9)),
                                self.brush(win_glow),
                            );
                        }
                        // Twin dark-frame double bogies (2 pairs of wheels per car)
                        for b_x in [c_left + 1.8, c_right - 5.8] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(b_x, rail_top_y - 1.1, 4.0, 1.0)), self.brush(bogie_dark));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 0.9, rail_top_y - 0.15), radiusX: 0.82, radiusY: 0.82 }, self.brush(rgb_a(c1, 0.95)));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 3.1, rail_top_y - 0.15), radiusX: 0.82, radiusY: 0.82 }, self.brush(rgb_a(c1, 0.95)));
                        }
                        c_right = c_left - car_gap;
                    }

                    // 4. Refined Two-Tier Astral Express Locomotive
                    let nose_tip_x = (loco_right + 5.8).min(rx + rw + 6.0);
                    let hl_y = body_top + loco_h * 0.56;
                    let beam_end = (nose_tip_x + 20.0).min(rx + rw + 14.0);
                    if beam_end > nose_tip_x + 2.0 {
                        let beam_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.42 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(c1, 0.16 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                        ];
                        if let Ok(beam_br) = self.create_linear_brush(pt(nose_tip_x - 1.0, hl_y), pt(beam_end, hl_y), &beam_stops) {
                            self.fill_triangle(
                                &self.d2d_ctx,
                                pt(nose_tip_x - 0.5, hl_y - 0.6),
                                pt(beam_end, hl_y - 5.2),
                                pt(beam_end, hl_y + 4.4),
                                &beam_br,
                            );
                        }
                    }

                    // Lower aerodynamic front hood + raised rear cab (two-tier silhouette)
                    let hood_top = body_top + 1.5;
                    let lrect = RectF::new(loco_left, hood_top, body_w, loco_h - 1.5);
                    if let Ok(hull) = self.create_linear_brush(pt(loco_left, body_top), pt(loco_left, rail_top_y - 0.8), &hull_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(lrect, 1.4), &hull);
                        if body_w >= 11.0 {
                            let cab_w = (body_w * 0.56).min(13.2);
                            let cab_rect = RectF::new(loco_left, body_top, cab_w, loco_h);
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(cab_rect, 1.5), &hull);
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(loco_left + 0.8, body_top, cab_w - 1.6, 1.35)), self.brush(ivory_cream));
                            self.d2d_ctx.DrawLine(pt(loco_left + 0.8, body_top + 1.4), pt(loco_left + cab_w - 0.4, body_top + 1.4), self.brush(rgb_a(c1, 0.88)), 0.75, None);
                            // Angled panoramic cyan windshield + white specular glint
                            let ws_l = loco_left + cab_w - 3.6;
                            let ws_r = loco_left + cab_w + 1.6;
                            let ws_t = body_top + 1.8;
                            let ws_b = hood_top + 2.4;
                            self.fill_triangle(&self.d2d_ctx, pt(ws_l, ws_t), pt(ws_r, ws_b), pt(ws_l, ws_b), self.brush(rgb_a(c2, 0.96)));
                            self.fill_triangle(&self.d2d_ctx, pt(ws_l, ws_t), pt(ws_l + 2.6, ws_t), pt(ws_r, ws_b), self.brush(rgb_a(c2, 0.96)));
                            self.d2d_ctx.DrawLine(pt(ws_l + 0.5, ws_t + 0.3), pt(ws_l + 2.1, ws_t + 0.3), self.brush(rgba(1.0, 1.0, 1.0, 0.82)), 0.75, None);
                        }
                    }

                    // Aerodynamic ivory-gold nose cone
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(loco_right - 1.2, hood_top + 0.3),
                        pt(nose_tip_x, rail_top_y - 2.3),
                        pt(loco_right - 1.2, rail_top_y - 0.9),
                        self.brush(ivory_cream),
                    );
                    self.d2d_ctx.DrawLine(
                        pt(loco_left + 0.8, hood_top + 0.4),
                        pt(loco_right - 0.4, hood_top + 0.4),
                        self.brush(rgb_a(c1, 0.90)),
                        0.8,
                        None,
                    );
                    // Bold crimson waist stripe across locomotive
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(loco_left + 0.6, rail_top_y - 3.6, body_w - 0.4, 1.3)),
                        self.brush(crimson),
                    );
                    // Golden front cowcatcher / bumper wedge
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(loco_right - 0.8, rail_top_y - 2.4),
                        pt(nose_tip_x + 0.8, rail_top_y - 0.5),
                        pt(loco_right - 0.8, rail_top_y - 0.5),
                        self.brush(rgb_a(c1, 0.96)),
                    );
                    // Tiny golden steam-star funnel & soft floating spark above front hood
                    let fx = (loco_right - 2.4).max(loco_left + 3.0);
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(fx - 1.0, hood_top - 1.2, 2.0, 1.4)), self.brush(rgb_a(c1, 0.90)));
                    let sp_y = hood_top - 2.7 - (if ui.media.playing { (t * 6.0).sin() * 0.5 } else { 0.0 });
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(fx, sp_y), radiusX: 1.25, radiusY: 1.25 }, self.brush(rgb_a(c1, 0.96 * shimmer)));
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(fx - 3.2, sp_y - 0.9), radiusX: 0.75, radiusY: 0.75 }, self.brush(rgb_a(c2, 0.65 * shimmer)));
                    // Twin double bogies on locomotive
                    if body_w >= 14.0 {
                        for b_x in [loco_left + 2.2, loco_right - 6.2] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(b_x, rail_top_y - 1.15, 4.4, 1.05)), self.brush(bogie_dark));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 1.0, rail_top_y - 0.15), radiusX: 0.9, radiusY: 0.9 }, self.brush(rgb_a(c1, 0.96)));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 3.4, rail_top_y - 0.15), radiusX: 0.9, radiusY: 0.9 }, self.brush(rgb_a(c1, 0.96)));
                        }
                    } else {
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(loco_left + 2.8, rail_top_y - 0.15), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgb_a(c1, 0.96)));
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(loco_right - 2.4, rail_top_y - 0.15), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgb_a(c1, 0.96)));
                    }
                }
                ProgressStyle::XpBar => {
                    // Authentic Minecraft Experience (XP) Bar
                    let rail_h = lerp(6.5, 8.0, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRectangle(&d2d_rect(rail_rect), self.brush(track_bg));
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(2.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRectangle(&d2d_rect(fill_rect), self.brush(rgb_a(c1, 0.98)));
                        // Sunlit top highlight & deep bottom shade strips (follows cover tint!)
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(fill_rect.x, fill_rect.y, fill_w, 2.0)),
                            self.brush(rgb_a(c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.42), 0.72)),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(fill_rect.x, fill_rect.bottom() - 1.8, fill_w, 1.8)),
                            self.brush(rgb_a(c1.lerp(crate::palette::Rgb::new(0.04, 0.06, 0.05), 0.58), 0.82)),
                        );
                    }
                    // 18 crisp 1px dark vertical segment notches
                    let tick_br = self.brush(rgba(0.04, 0.06, 0.04, 0.68));
                    for i in 1..18 {
                        let tx = rail_rect.x + rail_rect.w * (i as f32 / 18.0);
                        self.d2d_ctx.DrawLine(pt(tx, rail_rect.y), pt(tx, rail_rect.bottom()), tick_br, 1.0, None);
                    }
                    self.d2d_ctx.DrawRectangle(&d2d_rect(rail_rect), self.brush(rgba(0.05, 0.07, 0.06, 0.88)), 1.15, None);
                    // Glowing pixel XP Orb square at progress tip
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let orb = RectF::new(tx - 2.5, cy - 2.5, 5.0, 5.0);
                    self.d2d_ctx.FillRectangle(&d2d_rect(orb), self.brush(rgb_a(c1, 1.0)));
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(orb.x + 1.0, orb.y + 1.0, 2.0, 2.0)),
                        self.brush(rgba(0.95, 1.0, 0.86, 0.96)),
                    );
                    self.d2d_ctx.DrawRectangle(&d2d_rect(orb), self.brush(rgba(0.05, 0.07, 0.06, 0.90)), 1.0, None);
                }
                ProgressStyle::ArmorPlates => {
                    let rail_h = lerp(5.0, 6.8, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let gap = 4.0f32;
                    let seg_w = (layout.progress_rail.w - gap * 2.0) / 3.0;
                    for i in 0..3 {
                        let sx = layout.progress_rail.x + i as f32 * (seg_w + gap);
                        let srect = RectF::new(sx, cy - rail_h * 0.5, seg_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(srect, 1.5), self.brush(track_bg));
                        let seg_frac = ((ratio * 3.0) - i as f32).clamp(0.0, 1.0);
                        if seg_frac > 0.005 {
                            let frect = RectF::new(sx, srect.y, seg_w * seg_frac, rail_h);
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(frect, 1.5), self.brush(rgb_a(c1, 0.98)));
                        }
                    }
                    let tx = layout.progress_rail.x + layout.progress_rail.w * ratio;
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(tx - 1.3, cy - 5.5, 2.6, 11.0)),
                        self.brush(rgb_a(c2, 0.98)),
                    );
                }
                ProgressStyle::MoodBar => {
                    let rail_h = lerp(6.0, 7.6, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(layout.progress_rail.x, cy - rail_h * 0.5, layout.progress_rail.w, rail_h);
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, rail_h * 0.5), self.brush(track_bg));
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(rail_rect, rail_h * 0.5), self.brush(rgb_a(c2, 0.28)), 0.9, None);
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.98) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(fill_rect.x, fill_rect.y), pt(fill_rect.right(), fill_rect.y), &stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), &lin);
                        }
                        // Glossy top-half highlight
                        let gloss = RectF::new(fill_rect.x + 1.5, fill_rect.y + 0.8, (fill_w - 3.0).max(1.0), rail_h * 0.42);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(gloss, gloss.h * 0.5), self.brush(rgba(1.0, 1.0, 1.0, 0.40)));
                    }
                    // 3 subtle quarter-tick dividers
                    for qi in 1..4 {
                        let qx = rail_rect.x + rail_rect.w * (qi as f32 * 0.25);
                        self.d2d_ctx.DrawLine(pt(qx, rail_rect.y + 0.8), pt(qx, rail_rect.bottom() - 0.8), self.brush(rgba(1.0, 1.0, 1.0, 0.55)), 0.9, None);
                    }
                    // Faceted crystal diamond thumb (follows cover tint!)
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dh = lerp(6.6, 8.2, ph);
                    let dw = dh * 0.58;
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx - dw, cy), pt(tx, cy + dh), self.brush(rgb_a(c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.22), 1.0)));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx, cy + dh), pt(tx + dw, cy), self.brush(rgb_a(c2.lerp(crate::palette::Rgb::new(0.05, 0.08, 0.10), 0.28), 1.0)));
                    self.d2d_ctx.DrawLine(pt(tx, cy - dh), pt(tx - dw, cy), self.brush(rgba(1.0, 1.0, 1.0, 0.85)), 0.9, None);
                }
                ProgressStyle::ManaBar => {
                    // MLBB 5-Tier Mythic / Kill-Streak Progress Bar (Royal Violet -> Crimson-Magenta -> Blazing Gold)
                    let rail_h = lerp(5.4, 6.8, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5 - 0.8;
                    let rail_rect = RectF::new(layout.progress_rail.x, cy - rail_h * 0.5, layout.progress_rail.w, rail_h);
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, 2.2), self.brush(track_bg));
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(rail_rect, 2.2), self.brush(rgb_a(c1, 0.54)), 0.9, None);
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(4.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2.lerp(c1, 0.25), 0.98) },
                            D2D1_GRADIENT_STOP { position: 0.54, color: rgb_a(c2, 0.98) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(fill_rect.x, fill_rect.y), pt(fill_rect.right(), fill_rect.y), &stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, 2.0), &lin);
                        }
                        let gloss = RectF::new(fill_rect.x + 1.0, fill_rect.y + 0.7, (fill_w - 2.0).max(1.0), rail_h * 0.35);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(gloss, 0.9), self.brush(rgba(1.0, 0.96, 0.86, 0.36)));
                    }
                    // 4 golden milestone ticks (First Blood / Double / Triple / Maniac / SAVAGE)
                    for si in 1..5 {
                        let sx = rail_rect.x + rail_rect.w * (si as f32 * 0.20);
                        self.d2d_ctx.DrawLine(pt(sx, rail_rect.y + 0.6), pt(sx, rail_rect.bottom() - 0.6), self.brush(rgba(1.0, 0.85, 0.45, 0.55)), 0.9, None);
                    }
                    // Thin blazing gold rank-glow underline
                    self.d2d_ctx.DrawLine(
                        pt(rail_rect.x + 1.0, rail_rect.bottom() + 1.8),
                        pt(rail_rect.x + rail_rect.w * ratio.max(0.08), rail_rect.bottom() + 1.8),
                        self.brush(rgb_a(c1, 0.62)),
                        1.0,
                        None,
                    );
                    // Winged Mythical Glory crest cursor
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dh = lerp(7.0, 8.6, ph);
                    let dw = dh * 0.64;
                    let gbr = self.brush(rgb_a(c1, 1.0));
                    self.fill_triangle(&self.d2d_ctx, pt(tx - dw - 3.2, cy - 0.6), pt(tx - dw + 0.2, cy - 2.2), pt(tx - dw + 0.2, cy + 1.8), gbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx + dw + 3.2, cy - 0.6), pt(tx + dw - 0.2, cy - 2.2), pt(tx + dw - 0.2, cy + 1.8), gbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx - dw, cy), pt(tx, cy + dh), gbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx, cy + dh), pt(tx + dw, cy), gbr);
                    let idh = dh * 0.54;
                    let idw = dw * 0.54;
                    let cbr = self.brush(rgb_a(c2, 0.98));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idh), pt(tx - idw, cy), pt(tx, cy + idh), cbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idh), pt(tx, cy + idh), pt(tx + idw, cy), cbr);
                    self.d2d_ctx.DrawLine(pt(tx, cy - dh), pt(tx - dw, cy), self.brush(rgba(1.0, 0.96, 0.84, 0.92)), 0.9, None);
                }
                ProgressStyle::VocaloidPitch => {
                    // Upgraded Hatsune Miku Vocaloid DAW / Piano-Roll Pitch-Bend Synthesizer Track
                    let rail_h = lerp(6.2, 8.0, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let rx_b = ui.audio_beat * ui.reactive_intensity();

                    // 1. Recessed Vocaloid synthesizer lane with beat-measure dividers
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    // Subtle center pitch guideline + 8 measure ticks
                    self.d2d_ctx.DrawLine(
                        pt(rail_rect.x + 4.0, cy),
                        pt(rail_rect.right() - 4.0, cy),
                        self.brush(rgb_a(c1, 0.16)),
                        0.65,
                        None,
                    );
                    let tick_br = self.brush(rgb_a(c1, 0.24));
                    for mi in 1..8 {
                        let mx = rail_rect.x + rail_rect.w * (mi as f32 / 8.0);
                        self.d2d_ctx.DrawLine(
                            pt(mx, rail_rect.y + 1.0),
                            pt(mx, rail_rect.bottom() - 1.0),
                            tick_br,
                            0.7,
                            None,
                        );
                    }
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(rgb_a(c1, 0.42)),
                        0.9,
                        None,
                    );

                    // 2. Played DAW ribbon: teal->aqua->magenta gradient + piano-roll MIDI note blocks + live pitch curve
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.96) },
                            D2D1_GRADIENT_STOP { position: 0.62, color: rgb_a(c1.lerp(c2, 0.38), 0.98) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, fill_rect.y),
                            pt(fill_rect.right(), fill_rect.y),
                            &stops,
                        ) {
                            self.d2d_ctx
                                .FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), &lin);
                        }

                        // Glowing piano-roll MIDI note segments stepped cleanly inside the played ribbon
                        let note_h = (rail_h * 0.36).max(1.8);
                        let step = 12.5f32;
                        let mut ni = 0usize;
                        let mut nx = fill_rect.x + 3.5;
                        while nx + 5.0 < fill_rect.right() - 2.0 {
                            let nw = (step - 3.2).min(fill_rect.right() - nx - 2.0);
                            let lane_hi = ni.is_multiple_of(3) || (ni % 5 == 2);
                            let ny = if lane_hi {
                                fill_rect.y + 1.0
                            } else {
                                fill_rect.bottom() - note_h - 1.0
                            };
                            let n_col = if ni % 4 == 3 {
                                rgba(1.0, 0.88, 0.96, 0.52)
                            } else {
                                rgba(0.92, 1.0, 1.0, 0.42)
                            };
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(nx, ny, nw, note_h), note_h * 0.5),
                                self.brush(n_col),
                            );
                            nx += step;
                            ni += 1;
                        }

                        // Delicate animated Vocaloid pitch-bend glow curve threading across played fill
                        if fill_w > 12.0 {
                            let phase = if ui.media.playing { t_now * 4.2 } else { 0.6 };
                            let amp = (rail_h * 0.24).min(2.0);
                            let p_br = self.brush(rgba(0.96, 1.0, 1.0, 0.68));
                            let segs = ((fill_w / 7.0).ceil() as usize).clamp(4, 36);
                            let mut prev = pt(fill_rect.x + 2.5, cy);
                            for si in 1..=segs {
                                let u = si as f32 / segs as f32;
                                let px = fill_rect.x + 2.5 + u * (fill_w - 5.0).max(1.0);
                                let py = cy + (u * 10.0 - phase).sin() * amp;
                                let cur = pt(px, py);
                                self.d2d_ctx.DrawLine(prev, cur, p_br, 0.9, Some(&self.round_stroke));
                                prev = cur;
                            }
                        }
                    }

                    // 3. Holographic Vocaloid double-diamond playhead with dual aura & 4-point starburst
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dr = lerp(5.2, 6.6, ph) + (1.3 * rx_b).min(1.8);
                    // Soft trailing laser tail behind playhead
                    if tx > rail_rect.x + 6.0 {
                        let tail_l = (tx - 16.0).max(rail_rect.x);
                        let tl_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.0) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.55) },
                        ];
                        if let Ok(tl_br) = self.create_linear_brush(pt(tail_l, cy), pt(tx, cy), &tl_stops) {
                            self.d2d_ctx.DrawLine(pt(tail_l, cy), pt(tx, cy), &tl_br, 2.4, Some(&self.round_stroke));
                        }
                    }
                    // Outer magenta + inner teal glow rings
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: dr + 4.0 + 2.0 * rx_b, radiusY: dr + 4.0 + 2.0 * rx_b },
                        self.brush(rgb_a(c2, (0.28 + 0.28 * rx_b).min(0.62))),
                    );
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: dr + 1.6, radiusY: dr + 1.6 },
                        self.brush(rgb_a(c1, 0.34)),
                    );
                    // Outer magenta diamond
                    let mbr = self.brush(rgb_a(c2, 0.99));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dr), pt(tx + dr, cy), pt(tx, cy + dr), mbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dr), pt(tx, cy + dr), pt(tx - dr, cy), mbr);
                    // Inner teal facet
                    let idr = dr * 0.62;
                    let tbr = self.brush(rgb_a(c1, 0.98));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idr), pt(tx + idr, cy), pt(tx, cy + idr), tbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idr), pt(tx, cy + idr), pt(tx - idr, cy), tbr);
                    // Crisp white-cyan 4-point holographic starburst core
                    let gbr = self.brush(rgba(0.96, 1.0, 1.0, 0.96));
                    let glint_r = dr * 0.86;
                    self.d2d_ctx.DrawLine(pt(tx - glint_r, cy), pt(tx + glint_r, cy), gbr, 0.95, None);
                    self.d2d_ctx.DrawLine(pt(tx, cy - glint_r), pt(tx, cy + glint_r), gbr, 0.95, None);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.75, radiusY: 1.75 },
                        gbr,
                    );
                }
                ProgressStyle::UtauWave => {
                    // Kasane Teto: Brass-Framed Velvet Ribbon with Spiral Threading + Pointed Drill-Cone Playhead
                    let rail_h = lerp(6.0, 7.6, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let rx_b = ui.audio_beat * ui.reactive_intensity();

                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    // Brass-gold outer rail frame with delicate stitch ticks
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(rgb_a(c2, 0.52)),
                        1.0,
                        None,
                    );

                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.98) },
                            D2D1_GRADIENT_STOP { position: 0.75, color: rgb_a(c1.lerp(c2, 0.25), 0.98) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, fill_rect.y),
                            pt(fill_rect.right(), fill_rect.y),
                            &stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), &lin);
                        }
                        // Animated diagonal corkscrew thread lines scrolling gently along the played crimson ribbon
                        let step = 9.5f32;
                        let scroll = if ui.media.playing { (t_now * 26.0) % step } else { 0.0 };
                        let th_br = self.brush(rgba(1.0, 0.92, 0.78, 0.36));
                        let mut sx = fill_rect.x + 2.0 + scroll;
                        while sx + 3.0 < fill_rect.right() - 2.0 {
                            self.d2d_ctx.DrawLine(
                                pt(sx, fill_rect.bottom() - 1.0),
                                pt(sx + 3.2, fill_rect.y + 1.0),
                                th_br,
                                1.1,
                                None,
                            );
                            sx += step;
                        }
                    }

                    // Iconic pointed conical Drill-Bit Playhead pointing right (crimson cone + diagonal gold spiral threads!)
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dr = lerp(5.0, 6.2, ph) + (1.1 * rx_b).min(1.6);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: dr + 3.2 + 1.6 * rx_b, radiusY: dr + 2.8 + 1.4 * rx_b },
                        self.brush(rgb_a(c2, (0.24 + 0.24 * rx_b).min(0.54))),
                    );
                    let tip_x = tx + dr * 1.45;
                    let base_x = tx - dr * 0.85;
                    // Crimson drill cone body
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(base_x, cy - dr * 0.88),
                        pt(tip_x, cy),
                        pt(base_x, cy + dr * 0.88),
                        self.brush(rgb_a(c1, 0.99)),
                    );
                    // Diagonal gold spiral grooves wrapped across the drill cone
                    let gbr = self.brush(rgb_a(c2, 0.98));
                    self.d2d_ctx.DrawLine(pt(base_x + 0.4, cy - dr * 0.72), pt(base_x + 0.4, cy + dr * 0.72), gbr, 1.35, Some(&self.round_stroke));
                    self.d2d_ctx.DrawLine(pt(tx - dr * 0.25, cy - dr * 0.56), pt(tx + dr * 0.15, cy + dr * 0.50), gbr, 1.25, Some(&self.round_stroke));
                    self.d2d_ctx.DrawLine(pt(tx + dr * 0.40, cy - dr * 0.34), pt(tx + dr * 0.72, cy + dr * 0.28), gbr, 1.15, Some(&self.round_stroke));
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tip_x - 0.8, cy), radiusX: 1.2, radiusY: 1.2 },
                        self.brush(rgba(1.0, 0.96, 0.88, 0.98)),
                    );
                }
                ProgressStyle::NeruBeep => {
                    // Akita Neru: Discrete 18-Cell Retro Keitai LCD Progress Meter (sharp blocks, pulsing amber cursor)
                    let rail_h = lerp(7.0, 8.8, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let rx_b = ui.audio_beat * ui.reactive_intensity();

                    // Sharp dark Keitai LCD bezel frame
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, 2.0),
                        self.brush(rgba(0.04, 0.05, 0.04, 0.88)),
                    );
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(rail_rect, 2.0),
                        self.brush(rgb_a(c1, 0.58)),
                        1.0,
                        None,
                    );

                    // 18 discrete LCD blocks
                    let cells = 18usize;
                    let pad = 2.0f32;
                    let gap = 2.0f32;
                    let inner_w = (rail_rect.w - pad * 2.0).max(20.0);
                    let cell_w = ((inner_w - gap * (cells as f32 - 1.0)) / cells as f32).max(2.0);
                    let cell_h = (rail_h - pad * 2.0).max(2.5);
                    let exact_pos = ratio * cells as f32;
                    let active_idx = (exact_pos.floor() as usize).min(cells - 1);
                    let blink = if ui.media.playing {
                        0.72 + 0.28 * (t_now * 6.0).sin().abs()
                    } else {
                        0.95
                    };

                    for i in 0..cells {
                        let cx_cell = rail_rect.x + pad + i as f32 * (cell_w + gap);
                        let cr = RectF::new(cx_cell, rail_rect.y + pad, cell_w, cell_h);
                        let col = if (i as f32) + 1.0 <= exact_pos {
                            rgb_a(c1, 0.96)
                        } else if i == active_idx && ratio > 0.002 {
                            rgb_a(c2, (blink + rx_b * 0.25).min(1.0))
                        } else {
                            rgb_a(c1, 0.12)
                        };
                        self.d2d_ctx.FillRectangle(&d2d_rect(cr), self.brush(col));
                    }

                    // Crisp glowing amber cursor bracket over the active LCD cell
                    let tx = (rail_rect.x + rail_rect.w * ratio)
                        .clamp(rail_rect.x + 2.0, rail_rect.right() - 2.0);
                    let ch = rail_h * 0.5 + 2.4 + (1.2 * rx_b).min(1.8);
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(tx - 1.6, cy - ch, 3.2, ch * 2.0)),
                        self.brush(rgb_a(c2, 0.98)),
                    );
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(tx - 0.7, cy - ch + 1.2, 1.4, (ch * 2.0 - 2.4).max(2.0))),
                        self.brush(rgba(1.0, 0.99, 0.90, 0.98)),
                    );
                }
                ProgressStyle::JudgmentCut => {
                    // DMC5 Vergil: Unsheathing Yamato Katana Bar (Gold Tsuba Guard + Habaki -> 3D Forged Blade w/ Hamon -> Saya Scabbard w/ Sageo -> Dimensional Judgment Cut Playhead)
                    let rail_h = lerp(6.0, 7.6, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let rx_b = ui.audio_beat * ui.reactive_intensity();
                    let gold_br = self.brush(rgba(0.94, 0.81, 0.44, 0.96));

                    // Lacquered dark indigo Saya scabbard channel
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, 2.0), self.brush(track_bg));
                    // 3 subtle Concentration-tier graduation ticks along scabbard track (25% / 50% / 75%)
                    let tick_br = self.brush(rgba(0.84, 0.94, 1.0, 0.28));
                    for &tf in &[0.25f32, 0.50, 0.75] {
                        let gx_t = rail_rect.x + rail_rect.w * tf;
                        self.d2d_ctx.DrawLine(pt(gx_t, rail_rect.y + 0.8), pt(gx_t, rail_rect.bottom() - 0.8), tick_br, 0.85, None);
                    }
                    // Subtle antique-gold Kojiri end-cap at right tip of scabbard
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(rail_rect.right() - 4.0, rail_rect.y + 0.3, 4.0, rail_h - 0.6), 1.0),
                        self.brush(rgba(0.93, 0.80, 0.44, 0.55)),
                    );
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(rail_rect, 2.0), self.brush(rgb_a(c1, 0.60)), 1.0, None);

                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.98) },
                            D2D1_GRADIENT_STOP { position: 0.50, color: rgba(0.86, 0.96, 1.0, 0.99) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(fill_rect.x, fill_rect.y), pt(fill_rect.right(), fill_rect.y), &stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, 2.0), &lin);
                        }
                        // Lower katana ha shadow + subtle hamon temper wave shimmer + mirror-steel shinogi ridge
                        self.d2d_ctx.DrawLine(
                            pt(fill_rect.x + 3.0, fill_rect.bottom() - 1.0),
                            pt(fill_rect.right() - 1.5, fill_rect.bottom() - 1.0),
                            self.brush(rgba(0.04, 0.10, 0.24, 0.58)),
                            1.2,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(fill_rect.x + 4.0, fill_rect.y + 1.2),
                            pt(fill_rect.right() - 1.5, fill_rect.y + 1.2),
                            self.brush(rgba(0.98, 0.99, 1.0, 0.94)),
                            1.2,
                            None,
                        );
                        if fill_w > 22.0 {
                            let hamon_br = self.brush(rgba(0.96, 0.99, 1.0, 0.42));
                            let mut hx = fill_rect.x + 12.0;
                            while hx < fill_rect.right() - 6.0 {
                                self.d2d_ctx.DrawLine(pt(hx, cy + 0.6), pt(hx + 4.0, cy - 0.6), hamon_br, 0.75, None);
                                hx += 12.0;
                            }
                        }
                        if ui.media.playing && fill_w > 16.0 {
                            let glint_x = fill_rect.x + ((t_now * 78.0) % fill_w);
                            self.d2d_ctx.DrawLine(
                                pt((glint_x - 5.5).max(fill_rect.x), fill_rect.bottom() - 0.7),
                                pt((glint_x + 5.5).min(fill_rect.right()), fill_rect.y + 0.7),
                                self.brush(rgba(0.97, 0.99, 1.0, 0.78)),
                                1.4,
                                None,
                            );
                        }
                    }

                    // Ornate Antique-Gold Yamato Tsuba Crossguard + Habaki Collar at left blade origin
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(rail_rect.x - 1.6, cy - rail_h * 0.88, 2.4, rail_h * 1.76), 1.0),
                        gold_br,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(rail_rect.x + 1.0, rail_rect.y - 0.4, 3.4, rail_h + 0.8), 0.9),
                        self.brush(rgba(0.93, 0.80, 0.44, 0.88)),
                    );

                    // Dimensional Judgment Cut Slash + 4-Point Katana Glint Star Playhead
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let sr = lerp(6.6, 8.2, ph) + (1.8 * rx_b).min(2.6);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: sr + 2.8, radiusY: sr + 2.8 },
                        self.brush(rgb_a(c1, (0.30 + 0.28 * rx_b).min(0.62))),
                    );
                    // Primary tapered diagonal slash "/" in spectral cyan + secondary "\" SDT violet counter-cut + dark void core + white glare
                    self.d2d_ctx.DrawLine(pt(tx - sr * 0.76, cy + sr * 0.92), pt(tx + sr * 0.76, cy - sr * 0.92), self.brush(rgb_a(c1, 0.99)), 2.7, Some(&self.round_stroke));
                    self.d2d_ctx.DrawLine(pt(tx - sr * 0.58, cy - sr * 0.50), pt(tx + sr * 0.58, cy + sr * 0.50), self.brush(rgb_a(c2, 0.95)), 1.5, Some(&self.round_stroke));
                    self.d2d_ctx.DrawLine(pt(tx - sr * 0.64, cy + sr * 0.78), pt(tx + sr * 0.64, cy - sr * 0.78), self.brush(rgba(0.98, 0.99, 1.0, 0.99)), 1.1, Some(&self.round_stroke));
                    // 4-point crisp white katana sparkle star at playhead center
                    let star = sr * 0.52;
                    let wbr = self.brush(rgba(0.98, 0.99, 1.0, 0.99));
                    self.d2d_ctx.DrawLine(pt(tx - star, cy), pt(tx + star, cy), wbr, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(tx, cy - star), pt(tx, cy + star), wbr, 1.0, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.9, radiusY: 1.9 }, wbr);
                }
                ProgressStyle::StyleGauge => {
                    // DMC5 Dante: Gunmetal-framed DSD Split-Blade Flame Gauge + Crossguard Hilt + Winged Fiery Diamond Playhead
                    let rail_h = lerp(6.4, 8.2, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let rx_b = if ui.media.playing { ui.reactive_fx(ui.audio_beat) * ui.reactive_intensity() } else { 0.0 };

                    // Dark obsidian scabbard rail with gunmetal-crimson bevel
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, 2.5), self.brush(track_bg));
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(rail_rect, 2.5), self.brush(rgba(0.76, 0.78, 0.83, 0.44)), 1.0, None);

                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.98) },
                            D2D1_GRADIENT_STOP { position: 0.65, color: rgb_a(c1.lerp(c2, 0.52), 0.99) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2.lerp(crate::ui_layout::Rgb::new(1.0, 0.88, 0.40), 0.35), 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(fill_rect.x, fill_rect.y), pt(fill_rect.right(), fill_rect.y), &stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, 2.5), &lin);
                        }
                        // Bright white-gold split-blade center spine inside filled gauge
                        self.d2d_ctx.DrawLine(
                            pt(fill_rect.x + 2.0, cy),
                            pt(fill_rect.right() - 2.0, cy),
                            self.brush(rgba(1.0, 0.95, 0.78, 0.52)),
                            1.0,
                            None,
                        );
                        // Drifting molten magma energy pulses along the blade
                        let step = 14.0f32;
                        let scroll = if ui.media.playing { (t_now * 32.0) % step } else { 0.0 };
                        let em_br = self.brush(rgba(1.0, 0.96, 0.80, 0.54));
                        let mut ex = fill_rect.x + 2.0 + scroll;
                        while ex + 4.0 < fill_rect.right() - 2.0 {
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(ex, cy - 0.85, 4.0, 1.7), 0.85),
                                em_br,
                            );
                            ex += step;
                        }
                    }

                    // 33% / 66% Style rank tier notches across rail
                    let notch_br = self.brush(rgba(0.05, 0.02, 0.03, 0.78));
                    for frac in [0.333f32, 0.666f32] {
                        let nx = rail_rect.x + rail_rect.w * frac;
                        self.d2d_ctx.DrawLine(pt(nx, rail_rect.y + 0.6), pt(nx, rail_rect.bottom() - 0.6), notch_br, 1.1, None);
                    }

                    // Sculpted DSD Crossguard Hilt cap at the left end of the rail
                    let hx = rail_rect.x + 0.5;
                    let gm_br = self.brush(rgba(0.80, 0.82, 0.87, 0.92));
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(hx - 1.5, cy - rail_h * 0.78, 2.8, rail_h * 1.56)), gm_br);
                    self.fill_triangle(&self.d2d_ctx, pt(hx - 1.5, cy - rail_h * 0.78), pt(hx + 2.6, cy - rail_h * 0.98), pt(hx + 1.3, cy - rail_h * 0.48), self.brush(rgb_a(c1, 0.96)));
                    self.fill_triangle(&self.d2d_ctx, pt(hx - 1.5, cy + rail_h * 0.78), pt(hx + 2.6, cy + rail_h * 0.98), pt(hx + 1.3, cy + rail_h * 0.48), self.brush(rgb_a(c1, 0.96)));

                    // Winged DSD Fiery Diamond Playhead
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dr = lerp(5.2, 6.6, ph) + (1.4 * rx_b).min(2.0);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: dr + 3.4 + 1.6 * rx_b, radiusY: dr + 3.4 + 1.6 * rx_b },
                        self.brush(rgb_a(c1, (0.26 + 0.24 * rx_b).min(0.56))),
                    );
                    // Side metallic wing fins behind diamond
                    self.fill_triangle(&self.d2d_ctx, pt(tx - dr * 1.45, cy - 2.6), pt(tx - 1.5, cy), pt(tx - dr * 1.45, cy + 2.6), gm_br);
                    self.fill_triangle(&self.d2d_ctx, pt(tx + dr * 1.45, cy - 2.6), pt(tx + 1.5, cy), pt(tx + dr * 1.45, cy + 2.6), gm_br);
                    let obr = self.brush(rgb_a(c2, 0.99));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dr), pt(tx + dr * 1.12, cy), pt(tx, cy + dr), obr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dr), pt(tx, cy + dr), pt(tx - dr * 1.12, cy), obr);
                    let idr = dr * 0.56;
                    let cbr = self.brush(rgb_a(c1, 0.99));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idr), pt(tx + idr, cy), pt(tx, cy + idr), cbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idr), pt(tx, cy + idr), pt(tx - idr, cy), cbr);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.55, radiusY: 1.55 }, self.brush(rgba(1.0, 0.97, 0.88, 0.99)));
                }
            _ => {}
        }
    }
}
