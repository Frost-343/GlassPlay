use super::super::primitives::{d2d_rect, pt, rgb_a, rgba, rounded_rect};
use super::super::{FrameCtx, GlassRenderer};
use super::BgCtx;
use crate::theme::BgStyle;
use crate::ui_layout::{smoothstep, RectF, UiState};
use std::f32::consts::PI;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;

impl GlassRenderer {
    pub(super) unsafe fn draw_bg_vocaloid(&self, f: &FrameCtx, ui: &UiState, b: BgCtx) {
        let (gx, gw, gh, card_ox) = (f.gx, f.gw, f.gh, f.card_ox);
        let card_gh = gh.min(f.card_h);
        let (design, tint_on) = (f.design, f.tint_on);
        let (c1, c2, outer_rr) = (f.c1, f.c2, f.outer_rr);
        let (breath, wash_op, glow_op, panel_op, tex_op) =
            (b.breath, b.wash_op, b.glow_op, b.panel_op, b.tex_op);
        match design.bg {
                BgStyle::VocaloidStage => {
                    // Hatsune Miku Vocaloid 01 holographic concert stage
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: if tint_on {
                                rgb_a(c1.lerp(f.pal.base_rgb, 0.74), (0.48 * wash_op).min(0.95))
                            } else {
                                rgba(0.05, 0.11, 0.18, (0.46 * wash_op).min(0.95))
                            },
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(f.pal.base_rgb, (0.54 * wash_op).min(0.96)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Iconic dual concert spotlights: Miku Teal top-left + Hairtie Magenta bottom-right
                    let teal_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.36 * breath * glow_op).min(0.94)),
                        },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(
                        pt(gx + gw * 0.16, card_gh * 0.28),
                        gw * 0.52,
                        card_gh * 0.88,
                        &teal_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    let mag_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, (0.28 * breath * glow_op).min(0.90)),
                        },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(
                        pt(gx + gw * 0.88, card_gh * 0.80),
                        gw * 0.48,
                        card_gh * 0.82,
                        &mag_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    // Diagonal holographic stage light beams crossing gently behind Card
                    let beam_a = (0.075 * breath * glow_op).min(0.18);
                    let b1_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, beam_a * 1.4) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(b1) = self.create_linear_brush(pt(gx + gw * 0.24, 0.0), pt(gx + gw * 0.72, card_gh), &b1_stops) {
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(gx + gw * 0.18, 0.0),
                            pt(gx + gw * 0.34, 0.0),
                            pt(gx + gw * 0.76, card_gh),
                            &b1,
                        );
                    }
                    let b2_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, beam_a * 1.2) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(b2) = self.create_linear_brush(pt(gx + gw * 0.80, 0.0), pt(gx + gw * 0.38, card_gh), &b2_stops) {
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(gx + gw * 0.72, 0.0),
                            pt(gx + gw * 0.86, 0.0),
                            pt(gx + gw * 0.36, card_gh),
                            &b2,
                        );
                    }
                    // Subtle Vocaloid piano-roll synthesizer micro-grid
                    let grid_br = self.brush(rgb_a(c1, 0.045 * tex_op));
                    let mut gy = 14.0f32;
                    while gy < gh {
                        self.d2d_ctx.DrawLine(pt(gx + 6.0, gy), pt(gx + gw - 6.0, gy), grid_br, 0.6, None);
                        gy += 14.0;
                    }
                    let mut gx_l = gx + 28.0;
                    while gx_l < gx + gw - 12.0 {
                        self.d2d_ctx.DrawLine(pt(gx_l, 4.0), pt(gx_l, gh - 4.0), grid_br, 0.55, None);
                        gx_l += 28.0;
                    }
                    // Animated translucent Vocaloid synthesizer pitch waveform drifting across stage
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let wave_phase = if ui.media.playing { t_now * 2.4 } else { 0.4 };
                    let wave_amp = if ui.media.playing {
                        (3.6 + 5.5 * ui.audio_bass * ui.reactive_intensity()).min(10.5)
                    } else {
                        2.2
                    };
                    let wave_cy = card_gh * 0.54;
                    let w_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.0) },
                        D2D1_GRADIENT_STOP { position: 0.25, color: rgb_a(c1, 0.24 * tex_op) },
                        D2D1_GRADIENT_STOP { position: 0.72, color: rgb_a(c2, 0.22 * tex_op) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(wbr) = self.create_linear_brush(pt(gx + 10.0, wave_cy), pt(gx + gw - 10.0, wave_cy), &w_stops) {
                        let steps = 22usize;
                        let x_start = gx + 12.0;
                        let x_span = (gw - 24.0).max(20.0);
                        let mut prev = pt(
                            x_start,
                            wave_cy + (wave_phase).sin() * wave_amp * 0.35,
                        );
                        for i in 1..=steps {
                            let u = i as f32 / steps as f32;
                            let env = (u * PI).sin();
                            let yy = wave_cy
                                + ((u * 8.5 + wave_phase).sin() * 0.7 + (u * 15.0 - wave_phase * 1.3).sin() * 0.3)
                                    * wave_amp
                                    * env;
                            let cur = pt(x_start + u * x_span, yy);
                            self.d2d_ctx.DrawLine(prev, cur, &wbr, 1.15, Some(&self.round_stroke));
                            prev = cur;
                        }
                    }
                    // Delicate 4-point holographic concert sparkles (anchored to Card height)
                    for (sx, sy, len, col) in [
                        (gx + gw * 0.78, (card_gh * 0.20).max(10.0), 4.2f32, c1),
                        (gx + gw * 0.90, (card_gh * 0.56).max(18.0), 3.4f32, c2),
                    ] {
                        let sbr = self.brush(rgb_a(col, 0.72));
                        let tw = len * 0.26;
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx + tw, sy), pt(sx, sy + len), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx, sy + len), pt(sx - tw, sy), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx, sy - tw), pt(sx + len, sy), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx + len, sy), pt(sx, sy + tw), sbr);
                    }
                    // Miku Unique Audio-Reactive Effect (ONLY when Reactivo is ON):
                    // Sweeping holographic concert laser fans + live 8-band stage horizon + rising penlight diamonds
                    let rx = ui.reactive_intensity();
                    if rx > 0.0 && ui.media.playing {
                        let bass_r = ui.reactive_fx(ui.audio_bass);
                        let beat_r = ui.reactive_fx(ui.audio_beat);
                        let treb_r = ui.reactive_fx(ui.audio_treble);
                        // 1. Dynamic sweeping concert laser beams synced to bass/treble
                        let sway1 = (t_now * 2.1).sin() * gw * 0.22;
                        let sway2 = (t_now * 1.7 + 1.4).cos() * gw * 0.22;
                        let laser_a = ((0.06 + 0.14 * beat_r + 0.08 * bass_r) * glow_op).min(0.26);
                        let l1_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, laser_a * 1.35) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                        ];
                        if let Ok(lb1) = self.create_linear_brush(
                            pt(gx + gw * 0.20, 0.0),
                            pt(gx + gw * 0.55 + sway1, card_gh),
                            &l1_stops,
                        ) {
                            self.fill_triangle(
                                &self.d2d_ctx,
                                pt(gx + gw * 0.16, 0.0),
                                pt(gx + gw * 0.24, 0.0),
                                pt(gx + gw * 0.58 + sway1, card_gh),
                                &lb1,
                            );
                        }
                        let l2_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, laser_a * 1.25) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                        ];
                        if let Ok(lb2) = self.create_linear_brush(
                            pt(gx + gw * 0.80, 0.0),
                            pt(gx + gw * 0.45 + sway2, card_gh),
                            &l2_stops,
                        ) {
                            self.fill_triangle(
                                &self.d2d_ctx,
                                pt(gx + gw * 0.76, 0.0),
                                pt(gx + gw * 0.84, 0.0),
                                pt(gx + gw * 0.42 + sway2, card_gh),
                                &lb2,
                            );
                        }
                        // 2. Live 8-band Vocaloid concert floor reflection columns along bottom edge
                        let col_w = ((gw - 32.0) / 8.0).max(8.0);
                        for (bi, &band) in ui.spec_bands.iter().enumerate() {
                            let lvl = ui.reactive_fx(band);
                            if lvl > 0.05 {
                                let bh = (card_gh * 0.26 * lvl).min(card_gh * 0.34);
                                let bx = gx + 16.0 + bi as f32 * col_w;
                                let bc = c1.lerp(c2, bi as f32 / 7.0);
                                self.d2d_ctx.FillRoundedRectangle(
                                    &rounded_rect(RectF::new(bx + 2.0, card_gh - bh - 2.0, (col_w - 4.0).max(3.0), bh), 2.5),
                                    self.brush(rgb_a(bc, (0.08 + 0.14 * lvl).min(0.24) * glow_op)),
                                );
                            }
                        }
                        // 3. Rising holographic penlight cheer diamonds flaring on treble/beats
                        for pi in 0..6usize {
                            let pf = pi as f32;
                            let phase = (t_now * (0.45 + 0.12 * (pi % 3) as f32) + pf * 0.37).fract();
                            let px = gx + gw * (0.14 + 0.145 * pf) + (t_now * 2.2 + pf).sin() * 5.0;
                            let py = card_gh * (1.0 - phase);
                            let d = (1.6 + 2.4 * treb_r + 1.4 * beat_r).min(4.8) * (phase * PI).sin();
                            if d > 0.5 {
                                let pc = if pi % 2 == 0 { c1 } else { c2 };
                                let pbr = self.brush(rgb_a(pc, ((0.28 + 0.45 * treb_r) * (phase * PI).sin()).min(0.75)));
                                self.fill_triangle(&self.d2d_ctx, pt(px, py - d), pt(px + d * 0.72, py), pt(px, py + d), pbr);
                                self.fill_triangle(&self.d2d_ctx, pt(px, py - d), pt(px, py + d), pt(px - d * 0.72, py), pbr);
                            }
                        }
                    }
                    // Sleek top teal-to-magenta neon equalizer bar strip (corner-radius-safe)
                    let top_pad = (f.corner_r + 2.0).max(18.0);
                    let top_w = (gw - top_pad * 2.0).max(12.0);
                    let top_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.0) },
                        D2D1_GRADIENT_STOP { position: 0.16, color: rgb_a(c1, 0.92) },
                        D2D1_GRADIENT_STOP { position: 0.70, color: rgb_a(c1.lerp(c2, 0.45), 0.75) },
                        D2D1_GRADIENT_STOP { position: 0.88, color: rgb_a(c2, 0.94) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(top_br) = self.create_linear_brush(pt(gx + top_pad, 0.0), pt(gx + top_pad + top_w, 0.0), &top_stops) {
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx + top_pad, 1.5, top_w, 1.9)), &top_br);
                    }
                    // Iconic geometric "01" LED shoulder-tattoo badge & Vocaloid synth console when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 13.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.05, 0.09, 0.15, (0.64 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.40 * va)),
                            1.0,
                            None,
                        );
                        // Teal-to-magenta vertical concert accent bar on left edge of plaque
                        let pl_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.96 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.92 * va) },
                        ];
                        if let Ok(pl_br) = self.create_linear_brush(
                            pt(plaque.x, plaque.y + 6.0),
                            pt(plaque.x, plaque.bottom() - 6.0),
                            &pl_stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(plaque.x + 1.2, plaque.y + 6.0, 2.5, (plaque.h - 12.0).max(8.0)), 1.25),
                                &pl_br,
                            );
                        }
                        // Clean glowing vector "01" LED emblem + subtle halo & underline inside top-right of plaque
                        let ox = plaque.right() - 23.0;
                        let oy = plaque.y + 6.0;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(ox - 3.0, oy - 2.0, 19.5, 13.5), 3.0),
                            self.brush(rgb_a(c2, 0.14 * va)),
                        );
                        let led_br = self.brush(rgb_a(c2, 0.92 * va));
                        // Digit '0'
                        self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(RectF::new(ox, oy, 6.2, 9.4), 1.4), led_br, 1.35, None);
                        // Digit '1'
                        self.d2d_ctx.DrawLine(pt(ox + 11.4, oy + 0.5), pt(ox + 11.4, oy + 9.2), led_br, 1.45, None);
                        self.d2d_ctx.DrawLine(pt(ox + 9.4, oy + 2.3), pt(ox + 11.4, oy + 0.5), led_br, 1.25, None);
                        self.d2d_ctx.DrawLine(pt(ox + 9.6, oy + 9.2), pt(ox + 13.2, oy + 9.2), led_br, 1.15, None);
                        // Tiny teal telemetry underline below "01"
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(ox, oy + 11.4, 13.4, 1.3), 0.65),
                            self.brush(rgb_a(c1, 0.72 * va)),
                        );

                        // Iconic miniature Hatsune Miku Leek (Puerro) tucked in bottom-right of plaque!
                        // Spins/sways playfully ("Leek Spin"), hops, glows lime-teal & sparkles when Reactivo is ON!
                        let rx_lk = if rx > 0.0 && ui.media.playing { rx } else { 0.0 };
                        let lk_beat = if rx_lk > 0.0 { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
                        let lk_bass = if rx_lk > 0.0 { ui.reactive_fx(ui.audio_bass) } else { 0.0 };
                        let lk_treb = if rx_lk > 0.0 { ui.reactive_fx(ui.audio_treble) } else { 0.0 };
                        let lk_hop = -(lk_beat * 2.4 + lk_bass * 1.1).min(3.4);
                        let lk_sway = if rx_lk > 0.0 {
                            (t_now * 9.5).sin() * (10.0 * lk_bass + 18.0 * lk_beat).min(28.0)
                        } else {
                            0.0
                        };
                        let lk_s = 1.0 + (0.18 * lk_beat + 0.08 * lk_bass).min(0.28);
                        let lk_x = plaque.right() - 13.0;
                        let lk_y = plaque.bottom() - 9.0 + lk_hop;
                        let rot_lk = Matrix3x2::rotation(-34.0 + lk_sway, lk_x, lk_y);
                        self.d2d_ctx.SetTransform(&rot_lk);
                        if rx_lk > 0.0 && (lk_beat + lk_bass) > 0.08 {
                            // Fresh lime-teal reactive aura behind the dancing leek
                            let aura_col = c1.lerp(crate::ui_layout::Rgb::new(0.32, 0.95, 0.56), 0.55);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: pt(lk_x + 0.8 * lk_s, lk_y),
                                    radiusX: 9.8 * lk_s + 2.0 * lk_beat,
                                    radiusY: 4.8 * lk_s + 1.4 * lk_beat,
                                },
                                self.brush(rgb_a(aura_col, ((0.16 + 0.28 * lk_beat + 0.12 * lk_bass) * va).min(0.50))),
                            );
                        }
                        // Crisp dark outline silhouette for legibility over dark or tinted plaques
                        let lk_out = self.brush(rgba(0.03, 0.09, 0.06, 0.86 * va));
                        self.d2d_ctx.DrawLine(
                            pt(lk_x - 6.6 * lk_s, lk_y),
                            pt(lk_x + 2.2 * lk_s, lk_y),
                            lk_out,
                            3.9 * lk_s,
                            Some(&self.round_stroke),
                        );
                        // Tiny fine root wisps at the white bulb tip
                        let root_br = self.brush(rgba(0.86, 0.92, 0.84, 0.78 * va));
                        self.d2d_ctx.DrawLine(
                            pt(lk_x - 6.8 * lk_s, lk_y - 0.5 * lk_s),
                            pt(lk_x - 8.2 * lk_s, lk_y - 1.3 * lk_s),
                            root_br,
                            0.7,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(lk_x - 6.8 * lk_s, lk_y + 0.5 * lk_s),
                            pt(lk_x - 8.3 * lk_s, lk_y + 1.1 * lk_s),
                            root_br,
                            0.7,
                            Some(&self.round_stroke),
                        );
                        // White lower leek bulb/stalk
                        self.d2d_ctx.DrawLine(
                            pt(lk_x - 6.3 * lk_s, lk_y),
                            pt(lk_x - 1.0 * lk_s, lk_y),
                            self.brush(rgba(0.95, 0.99, 0.96, 0.98 * va)),
                            2.6 * lk_s,
                            Some(&self.round_stroke),
                        );
                        // Pale-green midsection transition
                        self.d2d_ctx.DrawLine(
                            pt(lk_x - 1.4 * lk_s, lk_y),
                            pt(lk_x + 2.2 * lk_s, lk_y),
                            self.brush(rgba(0.62, 0.92, 0.46, 0.98 * va)),
                            2.45 * lk_s,
                            Some(&self.round_stroke),
                        );
                        // Vivid emerald-green V-shaped twin leek leaves + outline
                        let leaf_dk = self.brush(rgba(0.08, 0.48, 0.24, 0.95 * va));
                        let leaf_br = self.brush(rgba(0.18, 0.80, 0.40, 0.98 * va));
                        let leaf_hi = self.brush(rgba(0.70, 0.98, 0.72, 0.90 * va));
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(lk_x + 1.2 * lk_s, lk_y - 1.4 * lk_s),
                            pt(lk_x + 8.1 * lk_s, lk_y - 2.9 * lk_s),
                            pt(lk_x + 2.6 * lk_s, lk_y + 0.5 * lk_s),
                            leaf_dk,
                        );
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(lk_x + 1.5 * lk_s, lk_y - 1.0 * lk_s),
                            pt(lk_x + 7.8 * lk_s, lk_y - 2.5 * lk_s),
                            pt(lk_x + 2.5 * lk_s, lk_y + 0.2 * lk_s),
                            leaf_br,
                        );
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(lk_x + 1.4 * lk_s, lk_y - 0.1 * lk_s),
                            pt(lk_x + 8.4 * lk_s, lk_y + 2.1 * lk_s),
                            pt(lk_x + 1.6 * lk_s, lk_y + 1.7 * lk_s),
                            leaf_dk,
                        );
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(lk_x + 1.7 * lk_s, lk_y + 0.1 * lk_s),
                            pt(lk_x + 8.2 * lk_s, lk_y + 1.8 * lk_s),
                            pt(lk_x + 1.9 * lk_s, lk_y + 1.3 * lk_s),
                            leaf_br,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(lk_x + 1.8 * lk_s, lk_y - 0.6 * lk_s),
                            pt(lk_x + 6.4 * lk_s, lk_y - 2.0 * lk_s),
                            leaf_hi,
                            0.75,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                        // Reactive "Leek Spin" kinetic motion arcs + 4-pt cyan/magenta sparkles
                        if rx_lk > 0.0 && (lk_treb + lk_beat) > 0.16 {
                            let sp_a = ((0.36 + 0.54 * (lk_treb + lk_beat * 0.55)) * va).min(0.92);
                            let arc_br = self.brush(rgb_a(c1, sp_a * 0.72));
                            self.d2d_ctx.DrawLine(
                                pt(lk_x + 5.8, lk_y - 7.4),
                                pt(lk_x + 8.8, lk_y - 5.2),
                                arc_br,
                                1.0,
                                Some(&self.round_stroke),
                            );
                            self.d2d_ctx.DrawLine(
                                pt(lk_x - 8.2, lk_y + 2.4),
                                pt(lk_x - 6.0, lk_y + 4.8),
                                arc_br,
                                0.95,
                                Some(&self.round_stroke),
                            );
                            let drift = (t_now * 6.0).sin() * 1.4;
                            for (dx, dy, rad, col) in [
                                (-5.0 + drift, -6.4 - lk_beat * 1.6, 2.0f32, c1),
                                (4.6 - drift, -8.0 - lk_treb * 1.5, 1.7, c2),
                                (0.6 + drift * 0.5, -9.6 - lk_beat * 1.2, 1.35, c1),
                            ] {
                                let sbr = self.brush(rgb_a(col, sp_a));
                                let sx = lk_x + dx;
                                let sy = lk_y + dy;
                                self.d2d_ctx.DrawLine(pt(sx - rad, sy), pt(sx + rad, sy), sbr, 0.9, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(sx, sy - rad), pt(sx, sy + rad), sbr, 0.9, Some(&self.round_stroke));
                            }
                        }

                        // Vocaloid synthesizer Row 3 console dock with subtle piano-key motif
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 16.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.05, 0.09, 0.15, (0.68 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c1, 0.44 * va)),
                            1.05,
                            None,
                        );
                        // Top teal-to-magenta glowing rim on synthesizer dock
                        let dk_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.72 * va) },
                            D2D1_GRADIENT_STOP { position: 0.68, color: rgb_a(c1.lerp(c2, 0.4), 0.55 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.78 * va) },
                        ];
                        if let Ok(dk_br) = self.create_linear_brush(
                            pt(dock.x + 12.0, dock.y),
                            pt(dock.right() - 12.0, dock.y),
                            &dk_stops,
                        ) {
                            self.d2d_ctx.DrawLine(
                                pt(dock.x + 12.0, dock.y + 0.9),
                                pt(dock.right() - 12.0, dock.y + 0.9),
                                &dk_br,
                                1.15,
                                None,
                            );
                        }
                        // Minimalist synthesizer piano-roll key ticks tucked along bottom edge of dock
                        let key_br = self.brush(rgb_a(c1, 0.18 * va));
                        let key_hi = self.brush(rgb_a(c2, 0.52 * va));
                        let mut kx = dock.x + 16.0;
                        let mut ki = 0usize;
                        while kx < dock.right() - 34.0 {
                            let is_sharp = matches!(ki % 7, 1 | 2 | 4 | 5 | 6);
                            let kh = if is_sharp { 4.2 } else { 2.4 };
                            let br = if is_sharp && ki % 5 == 1 { key_hi } else { key_br };
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(kx, dock.bottom() - kh - 1.4, 3.2, kh), 0.8),
                                br,
                            );
                            kx += 7.0;
                            ki += 1;
                        }
                        // Twin magenta/teal hairtie accent dashes on dock bottom-right
                        self.d2d_ctx.DrawLine(pt(dock.right() - 24.0, dock.bottom() - 4.0), pt(dock.right() - 16.0, dock.bottom() - 4.0), self.brush(rgb_a(c2, 0.90 * va)), 2.0, Some(&self.round_stroke));
                        self.d2d_ctx.DrawLine(pt(dock.right() - 13.0, dock.bottom() - 4.0), pt(dock.right() - 7.5, dock.bottom() - 4.0), self.brush(rgb_a(c1, 0.90 * va)), 2.0, Some(&self.round_stroke));
                    }
                }
                BgStyle::ChimeraStage => {
                    // Kasane Teto: Warm Parisian Velvet x Synthesizer V Military-Chic Brass & Cream Studio
                    // (Distinct warm tailored architecture — no cyber laser beams or neon bars!)
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: if tint_on {
                                rgb_a(c1.lerp(f.pal.base_rgb, 0.72), (0.54 * wash_op).min(0.96))
                            } else {
                                rgba(0.20, 0.06, 0.10, (0.56 * wash_op).min(0.96))
                            },
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(f.pal.base_rgb, (0.58 * wash_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: if tint_on {
                                rgb_a(c2.lerp(f.pal.base_rgb, 0.84), (0.56 * wash_op).min(0.96))
                            } else {
                                rgba(0.11, 0.04, 0.06, (0.60 * wash_op).min(0.97))
                            },
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw * 0.25, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Soft warm velvet theater crown glow from upper center (crimson) + warm champagne gold sheen
                    let crown_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.30 * breath * glow_op).min(0.82)),
                        },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(
                        pt(gx + gw * 0.50, 0.0),
                        gw * 0.62,
                        card_gh * 0.72,
                        &crown_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    let brass_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, (0.20 * breath * glow_op).min(0.72)),
                        },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(
                        pt(gx + gw * 0.86, card_gh * 0.24),
                        gw * 0.42,
                        card_gh * 0.62,
                        &brass_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    // Fine tailored crimson/gold coat pinstripe diagonal weave
                    let stripe_br = self.brush(rgb_a(c2, 0.036 * tex_op));
                    let mut sx = -gh;
                    while sx < gw + gh {
                        self.d2d_ctx.DrawLine(pt(gx + sx, 0.0), pt(gx + sx + gh * 0.48, gh), stripe_br, 0.65, None);
                        sx += 15.0;
                    }
                    // Tailored double-stitched brass military-coat piping along top edge (corner-radius safe)
                    let trim_pad = (f.corner_r + 3.0).max(18.0);
                    let trim_w = (gw - trim_pad * 2.0).max(12.0);
                    self.d2d_ctx.DrawLine(
                        pt(gx + trim_pad, 3.6),
                        pt(gx + trim_pad + trim_w, 3.6),
                        self.brush(rgb_a(c2, 0.56)),
                        0.95,
                        None,
                    );
                    let stitch_br = self.brush(rgb_a(c2, 0.36));
                    let mut stx = gx + trim_pad + 3.0;
                    while stx + 4.0 < gx + trim_pad + trim_w {
                        self.d2d_ctx.DrawLine(pt(stx, 5.6), pt(stx + 4.2, 5.6), stitch_br, 0.7, None);
                        stx += 8.5;
                    }
                    // Kasane Teto Unique Audio-Reactive Effect (ONLY when Reactivo is ON):
                    // Twin counter-rotating crimson/gold drill shockwaves + live 8-band SynthV formant ribbon + golden sparks
                    let rx = ui.reactive_intensity();
                    if rx > 0.0 && ui.media.playing {
                        let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                        let bass_r = ui.reactive_fx(ui.audio_bass);
                        let beat_r = ui.reactive_fx(ui.audio_beat);
                        let treb_r = ui.reactive_fx(ui.audio_treble);

                        // 1. Expanding twin helical resonance rings pulsing from stage flanks on beats
                        let ring_a = ((0.12 + 0.26 * beat_r + 0.10 * bass_r) * glow_op).min(0.42);
                        for (side_x, col, dir) in [
                            (gx + gw * 0.14, c1, 1.0f32),
                            (gx + gw * 0.88, c2, -1.0f32),
                        ] {
                            let cy_r = card_gh * 0.50;
                            for k in 0..2usize {
                                let pulse = ((t_now * 1.15 + k as f32 * 0.5).fract()) * (0.65 + 0.55 * beat_r);
                                let rad_x = 14.0 + pulse * (gw * 0.20);
                                let rad_y = 10.0 + pulse * (card_gh * 0.34);
                                let fade = (1.0 - (pulse / 1.2).min(1.0)).max(0.0);
                                let ang = dir * (t_now * 42.0 + k as f32 * 60.0);
                                self.d2d_ctx.SetTransform(&Matrix3x2::rotation(ang, side_x, cy_r));
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(side_x, cy_r), radiusX: rad_x, radiusY: rad_y },
                                    self.brush(rgb_a(col, ring_a * fade)),
                                    1.2 + 0.8 * beat_r,
                                    None,
                                );
                                self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                            }
                        }

                        // 2. Live 8-band SynthV symmetric vocal-formant spectrogram wave across stage center
                        let wave_cy = card_gh * 0.52;
                        let x_start = gx + 14.0;
                        let x_span = (gw - 28.0).max(20.0);
                        let step_x = x_span / 15.0;
                        let f_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.0) },
                            D2D1_GRADIENT_STOP { position: 0.22, color: rgb_a(c1, (0.28 + 0.24 * bass_r).min(0.54) * glow_op) },
                            D2D1_GRADIENT_STOP { position: 0.78, color: rgb_a(c2, (0.28 + 0.24 * treb_r).min(0.54) * glow_op) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                        ];
                        if let Ok(fbr) = self.create_linear_brush(pt(x_start, wave_cy), pt(x_start + x_span, wave_cy), &f_stops) {
                            let mut prev_hi = pt(x_start, wave_cy);
                            let mut prev_lo = pt(x_start, wave_cy);
                            for si in 0..16usize {
                                let u = si as f32 / 15.0;
                                let env = (u * PI).sin();
                                let bi = (si / 2).min(7);
                                let amp = (2.0 + 18.0 * ui.spec_bands[bi] * rx).min(card_gh * 0.24) * env;
                                let ripple = (u * 12.0 - t_now * 5.2).sin() * 2.2 * env;
                                let px = x_start + si as f32 * step_x;
                                let cur_hi = pt(px, wave_cy - amp + ripple);
                                let cur_lo = pt(px, wave_cy + amp + ripple);
                                if si > 0 {
                                    self.d2d_ctx.DrawLine(prev_hi, cur_hi, &fbr, 1.35, Some(&self.round_stroke));
                                    self.d2d_ctx.DrawLine(prev_lo, cur_lo, &fbr, 1.05, Some(&self.round_stroke));
                                }
                                prev_hi = cur_hi;
                                prev_lo = cur_lo;
                            }
                        }

                        // 3. Champagne-gold Chimera starlight flurry bursting gently on vocal highs/trebles
                        if treb_r + beat_r > 0.14 {
                            for gi in 0..5usize {
                                let gf = gi as f32;
                                let life = (t_now * (0.62 + 0.10 * (gi % 3) as f32) + gf * 0.29).fract();
                                let sx = gx + gw * (0.22 + 0.155 * gf) + (t_now * 1.9 + gf).cos() * 4.5;
                                let sy = card_gh * (0.90 - life * 0.78);
                                let len = (1.8 + 3.2 * treb_r + 1.4 * beat_r).min(5.6) * (life * PI).sin();
                                if len > 0.7 {
                                    let sbr = self.brush(rgb_a(c2, ((0.35 + 0.50 * treb_r) * (life * PI).sin()).min(0.84)));
                                    let tw = len * 0.28;
                                    self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx + tw, sy), pt(sx, sy + len), sbr);
                                    self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx, sy + len), pt(sx - tw, sy), sbr);
                                    self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx, sy - tw), pt(sx + len, sy), sbr);
                                    self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx + len, sy), pt(sx, sy + tw), sbr);
                                }
                            }
                        }
                    }
                    // Expanded Card: Cream & Brass Coat-Crest Plaque + Woven "0401" Patch + Mini Baguette + Brass Mixing Deck
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.14, 0.05, 0.08, (0.72 * panel_op * va).min(0.95))),
                        );
                        // Double tailored brass-gold outer + cream inner hairline border
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c2, 0.48 * va)),
                            1.05,
                            None,
                        );
                        let inner_p = RectF::new(plaque.x + 2.5, plaque.y + 2.5, (plaque.w - 5.0).max(8.0), (plaque.h - 5.0).max(8.0));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(inner_p, 6.0),
                            self.brush(rgba(1.0, 0.94, 0.84, 0.14 * va)),
                            0.7,
                            None,
                        );
                        // 4 corner brass military-crest brackets (distinct from Miku's neon left bar)
                        let brk_br = self.brush(rgb_a(c2, 0.90 * va));
                        let bl = 6.0f32;
                        for &(bx, by, dx, dy) in &[
                            (plaque.x + 1.0, plaque.y + 1.0, 1.0f32, 1.0f32),
                            (plaque.right() - 1.0, plaque.y + 1.0, -1.0, 1.0),
                            (plaque.x + 1.0, plaque.bottom() - 1.0, 1.0, -1.0),
                            (plaque.right() - 1.0, plaque.bottom() - 1.0, -1.0, -1.0),
                        ] {
                            self.d2d_ctx.DrawLine(pt(bx, by), pt(bx + dx * bl, by), brk_br, 1.35, None);
                            self.d2d_ctx.DrawLine(pt(bx, by), pt(bx, by + dy * bl), brk_br, 1.35, None);
                        }
                        // Woven crimson & gold "0401" SynthV coat-patch stamp in top-right of plaque
                        let ox = plaque.right() - 31.0;
                        let oy = plaque.y + 5.5;
                        let patch_r = rounded_rect(RectF::new(ox - 3.0, oy - 1.8, 28.0, 11.4), 2.5);
                        self.d2d_ctx.FillRoundedRectangle(&patch_r, self.brush(rgb_a(c1, 0.24 * va)));
                        self.d2d_ctx.DrawRoundedRectangle(&patch_r, self.brush(rgb_a(c2, 0.70 * va)), 0.8, None);
                        let led_br = self.brush(rgba(1.0, 0.95, 0.86, 0.96 * va));
                        let dh = 7.4f32;
                        // '0'
                        self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(RectF::new(ox, oy, 4.4, dh), 1.1), led_br, 1.15, None);
                        // '4'
                        let x4 = ox + 6.4;
                        self.d2d_ctx.DrawLine(pt(x4 + 3.4, oy + 0.3), pt(x4, oy + dh * 0.56), led_br, 1.1, None);
                        self.d2d_ctx.DrawLine(pt(x4, oy + dh * 0.56), pt(x4 + 4.4, oy + dh * 0.56), led_br, 1.1, None);
                        self.d2d_ctx.DrawLine(pt(x4 + 3.4, oy + 0.3), pt(x4 + 3.4, oy + dh), led_br, 1.2, None);
                        // '0'
                        let x0 = ox + 12.8;
                        self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(RectF::new(x0, oy, 4.4, dh), 1.1), led_br, 1.15, None);
                        // '1'
                        let x1 = ox + 20.0;
                        self.d2d_ctx.DrawLine(pt(x1, oy + 0.3), pt(x1, oy + dh), led_br, 1.25, None);
                        self.d2d_ctx.DrawLine(pt(x1 - 1.4, oy + 1.8), pt(x1, oy + 0.3), led_br, 1.1, None);
                        self.d2d_ctx.DrawLine(pt(x1 - 1.3, oy + dh), pt(x1 + 1.4, oy + dh), led_br, 1.05, None);

                        // Iconic miniature golden French Baguette emblem tucked in bottom-right of plaque!
                        // Dances, bounces, wiggles, glows & sparkles to the music when Reactivo is ON!
                        let rx_bg = if rx > 0.0 && ui.media.playing { rx } else { 0.0 };
                        let bg_beat = (ui.audio_beat * rx_bg).clamp(0.0, 1.3);
                        let bg_bass = (ui.audio_bass * rx_bg).clamp(0.0, 1.3);
                        let bg_treb = (ui.audio_treble * rx_bg).clamp(0.0, 1.3);
                        let t_bg = ui.anim_epoch.elapsed().as_secs_f32();
                        let bg_hop = -(bg_beat * 2.5 + bg_bass * 1.1).min(3.4);
                        let bg_wiggle = if rx_bg > 0.0 {
                            (t_bg * 7.5).sin() * (7.0 * bg_bass + 11.0 * bg_beat).min(18.0)
                        } else {
                            0.0
                        };
                        let bg_sx = 1.0 + (0.16 * bg_beat + 0.08 * bg_bass).min(0.26);
                        let bg_sy = 1.0 + (0.20 * bg_beat + 0.06 * bg_bass).min(0.30);

                        let bg_x = plaque.right() - 12.5;
                        let bg_y = plaque.bottom() - 8.0 + bg_hop;
                        let rot_bg = Matrix3x2::rotation(-22.0 + bg_wiggle, bg_x, bg_y);
                        self.d2d_ctx.SetTransform(&rot_bg);
                        if rx_bg > 0.0 && (bg_beat + bg_bass) > 0.08 {
                            // Warm golden reactive aura behind the dancing baguette
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: pt(bg_x, bg_y),
                                    radiusX: (6.8 * bg_sx) + 2.8 + 1.8 * bg_beat,
                                    radiusY: (2.7 * bg_sy) + 2.2 + 1.4 * bg_beat,
                                },
                                self.brush(rgb_a(c2, ((0.16 + 0.30 * bg_beat + 0.14 * bg_bass) * va).min(0.55))),
                            );
                        }
                        let loaf = D2D1_ELLIPSE {
                            point: pt(bg_x, bg_y),
                            radiusX: 6.8 * bg_sx,
                            radiusY: 2.7 * bg_sy,
                        };
                        self.d2d_ctx.FillEllipse(&loaf, self.brush(rgb_a(c2, (0.88 + 0.12 * bg_beat).min(1.0) * va)));
                        self.d2d_ctx.DrawEllipse(&loaf, self.brush(rgba(0.32, 0.14, 0.04, 0.84 * va)), 0.85, None);
                        let slash_br = self.brush(rgba(0.45, 0.18, 0.04, 0.88 * va));
                        for s_off in [-3.0f32, 0.0, 3.0] {
                            let sx = s_off * bg_sx;
                            self.d2d_ctx.DrawLine(
                                pt(bg_x + sx - 0.9 * bg_sx, bg_y - 1.6 * bg_sy),
                                pt(bg_x + sx + 0.9 * bg_sx, bg_y + 1.6 * bg_sy),
                                slash_br,
                                0.85,
                                Some(&self.round_stroke),
                            );
                        }
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                        // Tiny golden crumb/glint sparkles popping above baguette on beats & trebles
                        if rx_bg > 0.0 && (bg_treb + bg_beat) > 0.18 {
                            let sp_a = ((0.35 + 0.55 * (bg_treb + bg_beat * 0.6)) * va).min(0.95);
                            let sp_br = self.brush(rgba(1.0, 0.95, 0.78, sp_a));
                            let drift = (t_bg * 5.2).sin() * 1.4;
                            for (dx, dy, r) in [(-4.2 + drift, -5.6 - bg_beat * 1.8, 1.05f32), (3.8 - drift, -6.2 - bg_treb * 1.6, 0.9)] {
                                self.d2d_ctx.FillEllipse(
                                    &D2D1_ELLIPSE { point: pt(bg_x + dx, bg_y + dy), radiusX: r, radiusY: r },
                                    sp_br,
                                );
                            }
                        }

                        // Row 3 Velvet & Brushed-Brass Mixing Deck (distinct double-bordered coat-rivet chassis)
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 10.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.13, 0.05, 0.08, (0.76 * panel_op * va).min(0.95))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c2, 0.56 * va)),
                            1.1,
                            None,
                        );
                        let inner_d = RectF::new(dock.x + 2.5, dock.y + 2.5, (dock.w - 5.0).max(8.0), (dock.h - 5.0).max(8.0));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(inner_d, 8.0),
                            self.brush(rgb_a(c1, 0.28 * va)),
                            0.75,
                            None,
                        );
                        // 4 Brass coat-button rivets in the corners of the dock
                        let riv_br = self.brush(rgb_a(c2, 0.86 * va));
                        let riv_in = self.brush(rgba(0.24, 0.08, 0.10, 0.90 * va));
                        for &(rx, ry) in &[
                            (dock.x + 6.5, dock.y + 6.5),
                            (dock.right() - 6.5, dock.y + 6.5),
                            (dock.x + 6.5, dock.bottom() - 6.5),
                            (dock.right() - 6.5, dock.bottom() - 6.5),
                        ] {
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rx, ry), radiusX: 1.9, radiusY: 1.9 }, riv_br);
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rx, ry), radiusX: 0.7, radiusY: 0.7 }, riv_in);
                        }
                    }
                }
                BgStyle::NeruPhone => {
                    // Akita Neru: 2007 Japanese Keitai Flip-Phone OS x High-Contrast Street Caution-Yellow Chassis
                    // (Sharp angular hardware aesthetic — zero stage spotlights, zero laser beams!)
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(f.pal.base_rgb, (0.72 * wash_op).min(0.97)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: if tint_on {
                                rgb_a(c1.lerp(f.pal.base_rgb, 0.86), (0.68 * wash_op).min(0.96))
                            } else {
                                rgba(0.05, 0.05, 0.06, (0.76 * wash_op).min(0.98))
                            },
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Crisp horizontal retro LCD scanlines across chassis
                    let scan_br = self.brush(rgba(1.0, 0.96, 0.70, 0.032 * tex_op));
                    let mut sy = 4.0f32;
                    while sy < gh - 2.0 {
                        self.d2d_ctx.DrawLine(pt(gx + 3.0, sy), pt(gx + gw - 3.0, sy), scan_br, 0.7, None);
                        sy += 4.0;
                    }
                    // Subtle Akita Neru angled street caution chevrons (///) tucked in bottom-left & top-right corners
                    let rx = ui.reactive_intensity();
                    let rx_live = rx > 0.0 && ui.media.playing;
                    let beat_r = if rx_live { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
                    let bass_r = if rx_live { ui.reactive_fx(ui.audio_bass) } else { 0.0 };
                    let treb_r = if rx_live { ui.reactive_fx(ui.audio_treble) } else { 0.0 };
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let chev_shift = if rx_live { (t_now * (14.0 + 26.0 * bass_r)) % 8.0 } else { 0.0 };
                    let chev_alpha = if rx_live {
                        ((0.16 + 0.34 * beat_r + 0.14 * bass_r) * tex_op).min(0.58)
                    } else {
                        0.14 * tex_op
                    };
                    let chev_br = self.brush(rgb_a(c1, chev_alpha));
                    for i in 0..4 {
                        let cx0 = gx + 10.0 + i as f32 * 8.0 + chev_shift * 0.5;
                        self.d2d_ctx.DrawLine(
                            pt(cx0, card_gh - 12.0),
                            pt(cx0 + 5.0, card_gh - 3.0),
                            chev_br,
                            2.4 + 0.8 * beat_r,
                            None,
                        );
                    }
                    // Akita Neru Unique Audio-Reactive Effect (ONLY when Reactivo is ON):
                    // Furious Keitai 3x3 backlit keypad flashes driven by live FFT bands + stepped DTMF oscilloscope + caution strobe
                    if rx_live {
                        // 1. Right-side angled caution chevrons flashing on beat hits
                        let chev2_br = self.brush(rgb_a(c2, ((0.14 + 0.36 * beat_r) * tex_op).min(0.56)));
                        for i in 0..3 {
                            let cx0 = gx + gw - 32.0 + i as f32 * 7.5 - chev_shift * 0.4;
                            self.d2d_ctx.DrawLine(
                                pt(cx0, card_gh - 12.0),
                                pt(cx0 + 5.0, card_gh - 3.0),
                                chev2_br,
                                2.2 + 0.7 * beat_r,
                                None,
                            );
                        }
                        // 2. Live 3x3 Phantom Flip-Phone Keypad Matrix lighting up per FFT band (Neru texting to the beat!)
                        let kp_w = (gw * 0.11).clamp(18.0, 32.0);
                        let kp_h = (card_gh * 0.12).clamp(6.0, 16.0);
                        let kp_gap = 4.5f32;
                        let kp_x0 = gx + gw * 0.50 - (kp_w * 1.5 + kp_gap);
                        let kp_y0 = card_gh * 0.50 - (kp_h * 1.5 + kp_gap);
                        for cell in 0..9usize {
                            let col_i = cell % 3;
                            let row_i = cell / 3;
                            let band = ui.spec_bands[(cell * 7 / 8).min(7)];
                            let lit = ui.reactive_fx(band);
                            if lit > 0.12 {
                                let kx = kp_x0 + col_i as f32 * (kp_w + kp_gap);
                                let ky = kp_y0 + row_i as f32 * (kp_h + kp_gap);
                                let kcol = if lit > 0.65 { c2 } else { c1 };
                                let ka = ((0.06 + 0.20 * lit) * glow_op).min(0.28);
                                let krr = rounded_rect(RectF::new(kx, ky, kp_w, kp_h), 2.5);
                                self.d2d_ctx.FillRoundedRectangle(&krr, self.brush(rgb_a(kcol, ka)));
                                self.d2d_ctx.DrawRoundedRectangle(&krr, self.brush(rgb_a(kcol, ka * 1.6)), 0.8, None);
                            }
                        }
                        // 3. Stepped DTMF digital pulse wave across stage driven directly by 8 FFT bands
                        let wave_cy = card_gh * 0.54;
                        let x_start = gx + 12.0;
                        let seg_w = ((gw - 24.0).max(20.0)) / 16.0;
                        let dtmf_br = self.brush(rgb_a(c1.lerp(c2, treb_r.min(0.6)), (0.22 + 0.28 * (bass_r + treb_r) * 0.5).min(0.54) * glow_op));
                        let mut prev_y = wave_cy;
                        for si in 0..16usize {
                            let bi = (si / 2).min(7);
                            let dir = if si % 2 == 0 { -1.0 } else { 1.0 };
                            let lvl = (ui.spec_bands[bi] * rx).clamp(0.0, 1.15);
                            let yy = wave_cy + dir * lvl * (card_gh * 0.18).min(24.0);
                            let x0 = x_start + si as f32 * seg_w;
                            let x1 = x0 + seg_w;
                            if si > 0 {
                                self.d2d_ctx.DrawLine(pt(x0, prev_y), pt(x0, yy), dtmf_br, 1.1, None);
                            }
                            self.d2d_ctx.DrawLine(pt(x0, yy), pt(x1, yy), dtmf_br, 1.25, None);
                            prev_y = yy;
                        }
                    }
                    // Authentic Keitai top status bar (Card & expanded): subtle dark rail + 4-bar antenna + battery
                    if ui.expand_t > 0.25 {
                        let va = smoothstep(0.25, 0.88, ui.expand_t);
                        let hdr_x = gx + (f.corner_r + 2.0).max(16.0);
                        let hdr_w = (gw - (hdr_x - gx) * 2.0).max(40.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(hdr_x, 2.5, hdr_w, 7.5), 2.5),
                            self.brush(rgba(0.03, 0.03, 0.04, 0.62 * va)),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(hdr_x + 4.0, 10.2),
                            pt(hdr_x + hdr_w - 4.0, 10.2),
                            self.brush(rgb_a(c1, 0.32 * va)),
                            0.7,
                            None,
                        );
                        // Left status: 4-bar cellular signal tower (bounces live when Reactivo is ON)
                        let sig_br = self.brush(rgb_a(c1, 0.92 * va));
                        let sig_hi = self.brush(rgb_a(c2, 0.96 * va));
                        let peak_boost = if rx_live { (ui.audio_peak * rx * 2.2).min(2.0) } else { 0.0 };
                        for bi in 0..4usize {
                            let bh = (1.8 + bi as f32 * 1.15 + if rx_live { (ui.spec_bands[bi * 2] * rx * 2.0).min(1.8) } else { 0.0 }).min(6.4);
                            let br = if rx_live && (bi as f32) < peak_boost + 1.5 && beat_r > 0.45 { sig_hi } else { sig_br };
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(hdr_x + 6.0 + bi as f32 * 2.4, 8.6 - bh, 1.6, bh)),
                                br,
                            );
                        }
                        // Blinking amber MAIL/BEEP LED next to signal
                        let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                        let mail_a = if ui.media.playing {
                            (0.45 + 0.55 * (t_now * 4.0).sin().abs()) * va
                        } else {
                            0.50 * va
                        };
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(hdr_x + 19.0, 4.7, 4.6, 3.0)),
                            self.brush(rgb_a(c2, mail_a)),
                        );
                        // Right status: 3-cell Keitai battery icon
                        let btx = hdr_x + hdr_w - 19.0;
                        self.d2d_ctx.DrawRectangle(
                            &d2d_rect(RectF::new(btx, 4.1, 10.5, 4.4)),
                            self.brush(rgb_a(c1, 0.88 * va)),
                            0.85,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(btx + 10.7, 5.2, 1.4, 2.2)),
                            self.brush(rgb_a(c1, 0.88 * va)),
                        );
                        for ci in 0..3usize {
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(btx + 1.4 + ci as f32 * 2.8, 5.2, 2.1, 2.2)),
                                self.brush(rgb_a(if ci == 2 { c2 } else { c1 }, 0.92 * va)),
                            );
                        }
                    } else {
                        // Compact Pill mode: crisp electric-yellow top hardware bumper stripe
                        let top_pad = (f.corner_r + 2.0).max(16.0);
                        let top_w = (gw - top_pad * 2.0).max(12.0);
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(gx + top_pad, 1.6, top_w, 2.0)),
                            self.brush(rgb_a(c1, 0.90)),
                        );
                    }

                    // Expanded Card: Backlit Angular Keitai LCD Screen Plaque + Physical Numeric Keypad Tray
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 5.0);
                        // Recessed olive-obsidian retro backlit LCD screen face
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.05, 0.06, 0.05, (0.78 * panel_op * va).min(0.96))),
                        );
                        // Subtle inner yellow LCD backlight wash along top edge of screen
                        let lcd_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.14 * breath * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                        ];
                        if let Ok(lbr) = self.create_linear_brush(pt(plaque.x, plaque.y), pt(plaque.x, plaque.bottom()), &lcd_stops) {
                            self.d2d_ctx.FillRoundedRectangle(&prr, &lbr);
                        }
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.72 * va)),
                            1.2,
                            None,
                        );
                        // Crisp yellow/amber industrial tab on top-left corner of LCD screen
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.x, plaque.y, 16.0, 2.4)),
                            self.brush(rgb_a(c1, 0.96 * va)),
                        );
                        // Tiny amber "BEEP" pulsing TX dot + 3-bar DTMF pip in top-right of LCD
                        let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                        let beep_on = !ui.media.playing || (t_now * 3.5).sin() > -0.2;
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.right() - 18.0, plaque.y + 5.5, 12.0, 3.2)),
                            self.brush(rgb_a(if beep_on { c2 } else { c1 }, 0.86 * va)),
                        );

                        // Iconic miniature Akita Neru Yellow Flip Phone (Keitai) tucked in bottom-right of plaque!
                        // Buzzes, vibrates, lights its LCD screen & radiates call arcs when Reactivo is ON!
                        let rx_ph = if rx > 0.0 && ui.media.playing { rx } else { 0.0 };
                        let ph_beat = if rx_ph > 0.0 { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
                        let ph_bass = if rx_ph > 0.0 { ui.reactive_fx(ui.audio_bass) } else { 0.0 };
                        let ph_treb = if rx_ph > 0.0 { ui.reactive_fx(ui.audio_treble) } else { 0.0 };
                        let buzz_x = if rx_ph > 0.0 {
                            (t_now * 44.0).sin() * (0.75 * ph_bass + 1.45 * ph_beat).min(2.1)
                        } else {
                            0.0
                        };
                        let ph_hop = -(ph_beat * 2.0 + ph_bass * 0.9).min(2.8);
                        let ph_tilt = -14.0 + if rx_ph > 0.0 {
                            (t_now * 36.0).cos() * (5.5 * ph_bass + 9.0 * ph_beat).min(14.0)
                        } else {
                            0.0
                        };
                        let ph_s = 1.0 + (0.14 * ph_beat + 0.06 * ph_bass).min(0.22);
                        let cx_p = plaque.right() - 12.5 + buzz_x;
                        let cy_p = plaque.bottom() - 10.5 + ph_hop;
                        let rot_ph = Matrix3x2::rotation(ph_tilt, cx_p, cy_p);
                        self.d2d_ctx.SetTransform(&rot_ph);
                        if rx_ph > 0.0 && (ph_beat + ph_bass) > 0.08 {
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: pt(cx_p, cy_p),
                                    radiusX: 7.4 * ph_s + 2.4 + 1.6 * ph_beat,
                                    radiusY: 9.8 * ph_s + 2.0 + 1.3 * ph_beat,
                                },
                                self.brush(rgb_a(c1.lerp(c2, 0.45), ((0.14 + 0.28 * ph_beat + 0.12 * ph_bass) * va).min(0.48))),
                            );
                        }
                        let pw = 8.4 * ph_s;
                        let ph = 15.4 * ph_s;
                        let x_p = cx_p - pw * 0.5;
                        let y_p = cy_p - ph * 0.5;
                        let dk_bd = self.brush(rgba(0.08, 0.07, 0.05, 0.94 * va));
                        let yellow_br = self.brush(rgb_a(c1, 0.98 * va));

                        // Protruding antenna stub on upper-right + flashing amber-white LED tip
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x_p + pw - 2.3 * ph_s, y_p - 3.1 * ph_s, 1.4 * ph_s, 3.6 * ph_s), 0.7 * ph_s),
                            dk_bd,
                        );
                        let tip_col = if rx_ph > 0.0 && (ph_treb + ph_beat) > 0.22 {
                            rgba(1.0, 0.98, 0.80, 0.99 * va)
                        } else {
                            rgb_a(c2, 0.92 * va)
                        };
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(x_p + pw - 1.6 * ph_s, y_p - 3.2 * ph_s), radiusX: 1.05 * ph_s, radiusY: 1.05 * ph_s },
                            self.brush(tip_col),
                        );
                        // Cute strap loop at bottom-left corner
                        self.d2d_ctx.DrawEllipse(
                            &D2D1_ELLIPSE { point: pt(x_p - 0.8 * ph_s, y_p + ph - 1.1 * ph_s), radiusX: 1.2 * ph_s, radiusY: 1.6 * ph_s },
                            self.brush(rgb_a(c2, 0.86 * va)),
                            0.85,
                            None,
                        );
                        // Upper lid body
                        let lid_h = ph * 0.52;
                        let lid_r = rounded_rect(RectF::new(x_p, y_p, pw, lid_h), 1.8 * ph_s);
                        self.d2d_ctx.FillRoundedRectangle(&lid_r, yellow_br);
                        self.d2d_ctx.DrawRoundedRectangle(&lid_r, dk_bd, 0.85, None);
                        // Speaker slit above LCD
                        self.d2d_ctx.DrawLine(
                            pt(cx_p - 1.4 * ph_s, y_p + 1.3 * ph_s),
                            pt(cx_p + 1.4 * ph_s, y_p + 1.3 * ph_s),
                            dk_bd,
                            0.75,
                            Some(&self.round_stroke),
                        );
                        // Recessed LCD screen (brightens to glowing amber-yellow on beats!)
                        let scr_r = RectF::new(x_p + 1.2 * ph_s, y_p + 2.2 * ph_s, pw - 2.4 * ph_s, lid_h - 3.3 * ph_s);
                        let scr_col = if rx_ph > 0.0 && ph_beat > 0.25 {
                            rgb_a(c1.lerp(crate::ui_layout::Rgb::new(1.0, 0.96, 0.72), (0.35 + 0.45 * ph_beat).min(0.85)), 0.96 * va)
                        } else {
                            rgba(0.08, 0.12, 0.08, 0.96 * va)
                        };
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(scr_r, 0.8 * ph_s), self.brush(scr_col));
                        let bar_col = if rx_ph > 0.0 && ph_beat > 0.25 {
                            rgba(0.10, 0.08, 0.04, 0.86 * va)
                        } else {
                            rgb_a(c1, 0.86 * va)
                        };
                        let bbr = self.brush(bar_col);
                        self.d2d_ctx.DrawLine(pt(scr_r.x + 0.8 * ph_s, scr_r.y + 1.4 * ph_s), pt(scr_r.right() - 1.2 * ph_s, scr_r.y + 1.4 * ph_s), bbr, 0.7, None);
                        self.d2d_ctx.DrawLine(pt(scr_r.x + 0.8 * ph_s, scr_r.y + 2.7 * ph_s), pt(scr_r.right() - 2.2 * ph_s, scr_r.y + 2.7 * ph_s), bbr, 0.7, None);

                        // Lower keypad body
                        let bot_y = y_p + lid_h + 0.3 * ph_s;
                        let bot_h = ph - lid_h - 0.3 * ph_s;
                        let bot_r = rounded_rect(RectF::new(x_p + 0.2 * ph_s, bot_y, pw - 0.4 * ph_s, bot_h), 1.6 * ph_s);
                        self.d2d_ctx.FillRoundedRectangle(&bot_r, yellow_br);
                        self.d2d_ctx.DrawRoundedRectangle(&bot_r, dk_bd, 0.85, None);
                        // Dark metallic horizontal flip hinge
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(x_p - 0.2 * ph_s, cy_p, pw + 0.4 * ph_s, 1.15 * ph_s)),
                            dk_bd,
                        );
                        // Call keys (green/amber) + 3x3 keypad dot matrix
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(x_p + 1.3 * ph_s, bot_y + 1.3 * ph_s, 1.6 * ph_s, 0.9 * ph_s)),
                            self.brush(rgba(0.18, 0.78, 0.34, 0.92 * va)),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(x_p + pw - 2.9 * ph_s, bot_y + 1.3 * ph_s, 1.6 * ph_s, 0.9 * ph_s)),
                            self.brush(rgb_a(c2, 0.96 * va)),
                        );
                        let key_dark = self.brush(rgba(0.12, 0.11, 0.08, 0.86 * va));
                        for kr in 0..3usize {
                            for kc in 0..3usize {
                                let kx = x_p + 1.5 * ph_s + kc as f32 * 2.0 * ph_s;
                                let ky = bot_y + 2.75 * ph_s + kr as f32 * 1.35 * ph_s;
                                self.d2d_ctx.FillRectangle(
                                    &d2d_rect(RectF::new(kx, ky, 1.25 * ph_s, 0.85 * ph_s)),
                                    key_dark,
                                );
                            }
                        }
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                        // Concentric vibrating call/signal arcs (( [phone] )) & amber antenna sparks
                        if rx_ph > 0.0 && (ph_beat + ph_bass + ph_treb * 0.5) > 0.16 {
                            let arc_a = ((0.34 + 0.56 * (ph_beat * 0.8 + ph_bass * 0.4)) * va).min(0.94);
                            let abr = self.brush(rgb_a(c1, arc_a));
                            let abr2 = self.brush(rgb_a(c2, arc_a * 0.85));
                            let spread = 1.6 + 2.0 * ph_beat;
                            self.d2d_ctx.DrawLine(pt(cx_p - 6.6 - spread * 0.5, cy_p - 3.6), pt(cx_p - 7.4 - spread * 0.5, cy_p), abr, 1.0, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(cx_p - 7.4 - spread * 0.5, cy_p), pt(cx_p - 6.6 - spread * 0.5, cy_p + 3.6), abr, 1.0, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(cx_p + 6.4 + spread * 0.5, cy_p - 3.6), pt(cx_p + 7.2 + spread * 0.5, cy_p), abr, 1.0, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(cx_p + 7.2 + spread * 0.5, cy_p), pt(cx_p + 6.4 + spread * 0.5, cy_p + 3.6), abr, 1.0, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(cx_p + 8.6 + spread * 0.8, cy_p - 5.2), pt(cx_p + 9.6 + spread * 0.8, cy_p), abr2, 0.85, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(cx_p + 9.6 + spread * 0.8, cy_p), pt(cx_p + 8.6 + spread * 0.8, cy_p + 5.2), abr2, 0.85, Some(&self.round_stroke));
                            if ph_treb > 0.22 {
                                let sp_br = self.brush(rgba(1.0, 0.96, 0.72, (0.45 + 0.45 * ph_treb).min(0.95) * va));
                                let drift = (t_now * 7.0).sin() * 1.2;
                                self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(cx_p + 2.8 + drift, y_p - 4.8 - ph_treb * 1.8), radiusX: 1.0, radiusY: 1.0 }, sp_br);
                                self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(cx_p + 6.0 - drift, y_p - 6.0 - ph_beat * 1.5), radiusX: 0.85, radiusY: 0.85 }, sp_br);
                            }
                        }

                        // Row 3 Physical Flip-Phone Numeric Keypad Tray
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 7.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.06, 0.06, 0.08, (0.82 * panel_op * va).min(0.96))),
                        );
                        // Glowing flip-phone hinge seam across top of keypad tray
                        let hinge_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.88 * va) },
                            D2D1_GRADIENT_STOP { position: 0.50, color: rgb_a(c2, 0.80 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.88 * va) },
                        ];
                        if let Ok(hbr) = self.create_linear_brush(pt(dock.x + 6.0, dock.y), pt(dock.right() - 6.0, dock.y), &hinge_stops) {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(dock.x + 6.0, dock.y, (dock.w - 12.0).max(8.0), 2.0)), &hbr);
                        }
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c1, 0.54 * va)),
                            1.1,
                            None,
                        );
                        // Vertical tactile keypad divider grooves (authentic Keitai numeric keypad layout)
                        let grv_br = self.brush(rgb_a(c1, 0.11 * va));
                        for col in 1..6usize {
                            let gx_c = dock.x + dock.w * (col as f32 / 6.0);
                            self.d2d_ctx.DrawLine(
                                pt(gx_c, dock.y + 4.0),
                                pt(gx_c, dock.bottom() - 4.0),
                                grv_br,
                                0.8,
                                None,
                            );
                        }
                    }
                }
            _ => {}
        }
    }
}
