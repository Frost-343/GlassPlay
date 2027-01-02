use super::super::primitives::{d2d_rect, pt, rgb_a, rgba, rgba_arr, rounded_rect};
use super::super::{FrameCtx, GlassRenderer};
use crate::theme::BgStyle;
use crate::ui_layout::{lerp, RectF, ResizeEdge, UiState};
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;

impl GlassRenderer {
    pub(in super::super) unsafe fn draw_rim_and_effects(&self, f: &FrameCtx, ui: &UiState) {
        let gx = f.gx;
        let gw = f.gw;
        let gh = f.gh;
        let pal = f.pal;
        let design = f.design;
        let tint_on = f.tint_on;
        let c1 = f.c1;
        let c2 = f.c2;
        let ts = f.ts;
        let corner_r = f.corner_r;
        let outer_rr = f.outer_rr;

        // 5. Authentic iPhone iOS 26 Dual-Corner Specular Glass Rim (PERIMETER ONLY)
        let inner_rect = RectF::new(gx + 1.8, 1.8, (gw - 3.6).max(2.0), (gh - 3.6).max(2.0));
        let inner_rr = rounded_rect(inner_rect, (outer_rr.radiusX - 0.8).max(2.0));
        let bevel_boost = 0.06 * ui.pre_hover_t;
        let bevel_col = rgba(
            pal.rim_bevel[0],
            pal.rim_bevel[1],
            pal.rim_bevel[2],
            pal.rim_bevel[3] + bevel_boost,
        );
        self.d2d_ctx
            .DrawRoundedRectangle(&inner_rr, self.brush(bevel_col), 0.8, None);

        let rim_stops = if tint_on || ts > 0.5 {
            [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: rgba(1.0, 1.0, 1.0, lerp(0.92, 0.99, ui.glint_alpha)),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.18,
                    color: rgb_a(c1, 0.72),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.44,
                    color: rgba(1.0, 1.0, 1.0, 0.10),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.74,
                    color: rgb_a(c2, 0.54),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: rgba(1.0, 1.0, 1.0, 0.84),
                },
            ]
        } else {
            [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: rgba(1.0, 1.0, 1.0, lerp(0.92, 0.99, ui.glint_alpha)),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.18,
                    color: rgba_arr(pal.rim_mid_hi),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.44,
                    color: rgba(1.0, 1.0, 1.0, 0.08),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.74,
                    color: rgba_arr(pal.rim_mid_lo),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: rgba(1.0, 1.0, 1.0, 0.82),
                },
            ]
        };
        if let Ok(rim_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &rim_stops) {
            let rim_w = if design.bg == BgStyle::Stealth {
                1.0
            } else {
                1.35
            };
            self.d2d_ctx
                .DrawRoundedRectangle(&outer_rr, &rim_br, rim_w, None);
        }

        // 5a. Extra Prismatic Liquid Glass Inner Refraction Ring (all themes when Cristal FX != OFF)
        if f.refract_active {
            let refr_rect = RectF::new(gx + 2.4, 2.4, (gw - 4.8).max(4.0), (gh - 4.8).max(4.0));
            let refr_rr = rounded_rect(refr_rect, (corner_r - 1.9).max(2.0));
            let prism_stops = if design.bg == BgStyle::Aurora {
                [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: rgba(1.0, 1.0, 1.0, if f.light { 0.72 } else { 0.42 }),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.28,
                        color: rgba(0.42, 0.86, 1.0, if f.light { 0.28 } else { 0.22 }),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.55,
                        color: rgba(1.0, 1.0, 1.0, 0.05),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.82,
                        color: rgba(0.96, 0.56, 0.94, if f.light { 0.24 } else { 0.20 }),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: rgba(1.0, 1.0, 1.0, if f.light { 0.64 } else { 0.36 }),
                    },
                ]
            } else {
                [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: rgba(1.0, 1.0, 1.0, if f.light { 0.56 } else { 0.34 }),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.28,
                        color: rgb_a(c1, if f.light { 0.24 } else { 0.22 }),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.55,
                        color: rgba(1.0, 1.0, 1.0, 0.04),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.82,
                        color: rgb_a(c2, if f.light { 0.22 } else { 0.20 }),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: rgba(1.0, 1.0, 1.0, if f.light { 0.48 } else { 0.28 }),
                    },
                ]
            };
            if let Ok(pr_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &prism_stops) {
                self.d2d_ctx
                    .DrawRoundedRectangle(&refr_rr, &pr_br, 1.10, None);
            }
        }

        // 5b. Cyberpunk HUD Corner L-Brackets (Tokyo theme — corner-radius-safe & stretches on beats)
        if design.bg == BgStyle::CyberHud {
            let rx_b = if ui.media.playing { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
            let arm = 12.0f32 + (7.0 * rx_b).min(9.0);
            let pad = (corner_r * 0.34).max(3.0);
            let lw = 2.0 + (1.2 * rx_b).min(1.5);
            let x0 = gx + pad;
            let y0 = pad;
            let x1 = gx + gw - pad;
            let y1 = gh - pad;
            let br1 = self.brush(rgb_a(c1, 0.96));
            self.d2d_ctx.DrawLine(pt(x0, y0 + arm), pt(x0, y0), br1, lw, None);
            self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + arm, y0), br1, lw, None);
            self.d2d_ctx.DrawLine(pt(x1 - arm, y1), pt(x1, y1), br1, lw, None);
            self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1, y1 - arm), br1, lw, None);
            let br2 = self.brush(rgb_a(c2, 0.96));
            self.d2d_ctx.DrawLine(pt(x1 - arm, y0), pt(x1, y0), br2, lw, None);
            self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + arm), br2, lw, None);
            self.d2d_ctx.DrawLine(pt(x0, y1 - arm), pt(x0, y1), br2, lw, None);
            self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + arm, y1), br2, lw, None);
        }

        // 5c. DMC5 Vergil Aristocratic Yamato Corner Blade Cuts + Katana Glint Stars + Gold Clasps (always visible at rest)
        if design.bg == BgStyle::YamatoRift {
            let pad = (corner_r * 0.40).max(5.0);
            let sl = 9.5f32;
            let x0 = gx + pad;
            let y0 = pad;
            let x1 = gx + gw - pad;
            let y1 = gh - pad;
            let br_c1 = self.brush(rgb_a(c1, 0.86));
            let br_c2 = self.brush(rgb_a(c2, 0.84));
            let br_w = self.brush(rgba(0.96, 0.99, 1.0, 0.88));
            let br_g = self.brush(rgba(0.94, 0.81, 0.44, 0.82));
            // Top-left Yamato diagonal cyan slash + white core + tiny 4-pt glint
            self.d2d_ctx.DrawLine(pt(x0, y0 + sl), pt(x0 + sl, y0), br_c1, 1.85, None);
            self.d2d_ctx.DrawLine(pt(x0 + 0.8, y0 + sl * 0.82), pt(x0 + sl * 0.82, y0 + 0.8), br_w, 0.8, None);
            let sx0 = x0 + sl * 0.45;
            let sy0 = y0 + sl * 0.45;
            self.d2d_ctx.DrawLine(pt(sx0 - 2.6, sy0), pt(sx0 + 2.6, sy0), br_w, 0.75, None);
            self.d2d_ctx.DrawLine(pt(sx0, sy0 - 2.6), pt(sx0, sy0 + 2.6), br_w, 0.75, None);
            // Bottom-right SDT violet diagonal counter-slash + white core + 4-pt glint
            self.d2d_ctx.DrawLine(pt(x1 - sl, y1), pt(x1, y1 - sl), br_c2, 1.85, None);
            self.d2d_ctx.DrawLine(pt(x1 - sl * 0.82, y1 - 0.8), pt(x1 - 0.8, y1 - sl * 0.82), br_w, 0.8, None);
            let sx1 = x1 - sl * 0.45;
            let sy1 = y1 - sl * 0.45;
            self.d2d_ctx.DrawLine(pt(sx1 - 2.4, sy1), pt(sx1 + 2.4, sy1), br_w, 0.75, None);
            self.d2d_ctx.DrawLine(pt(sx1, sy1 - 2.4), pt(sx1, sy1 + 2.4), br_w, 0.75, None);
            // Antique gold Yamato corner clasps at top-right & bottom-left
            self.d2d_ctx.DrawLine(pt(x1 - 6.5, y0), pt(x1, y0), br_g, 1.35, None);
            self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + 6.5), br_g, 1.35, None);
            self.d2d_ctx.DrawLine(pt(x0, y1 - 6.5), pt(x0, y1), br_g, 1.35, None);
            self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + 6.5, y1), br_g, 1.35, None);
        }

        // 5d. DMC5 Dante Gothic Corner Claws + Gunmetal Brackets & Molten Diamonds (always visible at rest)
        if design.bg == BgStyle::RebellionHell {
            let pad = (corner_r * 0.40).max(5.0);
            let arm = 8.5f32;
            let x0 = gx + pad;
            let y0 = pad;
            let x1 = gx + gw - pad;
            let y1 = gh - pad;
            let gm_br = self.brush(rgba(0.80, 0.82, 0.87, 0.72));
            let c1_br = self.brush(rgb_a(c1, 0.88));
            let c2_br = self.brush(rgb_a(c2, 0.92));
            // Angular brushed-gunmetal corner brackets
            self.d2d_ctx.DrawLine(pt(x0, y0 + arm), pt(x0, y0), gm_br, 1.4, None);
            self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + arm, y0), gm_br, 1.4, None);
            self.d2d_ctx.DrawLine(pt(x1 - arm, y0), pt(x1, y0), gm_br, 1.4, None);
            self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + arm), gm_br, 1.4, None);
            self.d2d_ctx.DrawLine(pt(x0, y1 - arm), pt(x0, y1), gm_br, 1.4, None);
            self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + arm, y1), gm_br, 1.4, None);
            self.d2d_ctx.DrawLine(pt(x1 - arm, y1), pt(x1, y1), gm_br, 1.4, None);
            self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1, y1 - arm), gm_br, 1.4, None);
            // Inner crimson claws on top-left / bottom-right + molten corner diamonds on top-right / bottom-left
            self.fill_triangle(&self.d2d_ctx, pt(x0 + 1.0, y0 + 1.0), pt(x0 + 6.8, y0 + 1.0), pt(x0 + 1.0, y0 + 6.8), c1_br);
            self.fill_triangle(&self.d2d_ctx, pt(x1 - 1.0, y1 - 1.0), pt(x1 - 6.8, y1 - 1.0), pt(x1 - 1.0, y1 - 6.8), c1_br);
            for &(dx_d, dy_d) in &[(x1 - 1.5, y0 + 1.5), (x0 + 1.5, y1 - 1.5)] {
                let d = 2.0f32;
                self.fill_triangle(&self.d2d_ctx, pt(dx_d, dy_d - d), pt(dx_d + d, dy_d), pt(dx_d, dy_d + d), c2_br);
                self.fill_triangle(&self.d2d_ctx, pt(dx_d, dy_d - d), pt(dx_d, dy_d + d), pt(dx_d - d, dy_d), c2_br);
            }
        }

        // 6. Theme-Aware Audio-Reactive Perimeter Effect (soft-knee shaped so `Alto` pulses cleanly without pinning)
        let rx_int = ui.reactive_intensity();
        if rx_int > 0.0 {
            let bass_glow = ui.reactive_fx(ui.audio_bass * 0.46 + ui.audio_beat * 0.82);
            let treb_glow = ui.reactive_fx(ui.audio_treble * 0.52 + ui.audio_beat * 0.56);
            let max_glow = bass_glow.max(treb_glow);
            if max_glow > 0.025 {
                match design.bg {
                    BgStyle::MinecraftGui => {
                        let p = 1.5f32;
                        let w_line = 1.4 + 1.2 * max_glow.min(1.0);
                        let fr_col = if bass_glow > 0.72 {
                            rgb_a(c2, (0.85 * max_glow).min(0.95))
                        } else {
                            rgb_a(c1, (0.82 * bass_glow).min(0.92))
                        };
                        self.d2d_ctx.DrawRectangle(
                            &d2d_rect(RectF::new(
                                gx + p,
                                p,
                                (gw - p * 2.0).max(2.0),
                                (gh - p * 2.0).max(2.0),
                            )),
                            self.brush(fr_col),
                            w_line,
                            None,
                        );
                    }
                    BgStyle::TacticalHud => {
                        let pad = (corner_r * 0.34).max(3.0);
                        let arm = 9.0 + 5.0 * bass_glow.min(1.0);
                        let x0 = gx + pad;
                        let y0 = pad;
                        let x1 = gx + gw - pad;
                        let y1 = gh - pad;
                        let tbr = self.brush(rgb_a(c2, (0.78 * max_glow).min(0.96)));
                        let lw = 1.5 + 0.9 * max_glow.min(1.0);
                        self.d2d_ctx.DrawLine(pt(x0, y0 + arm), pt(x0, y0), tbr, lw, None);
                        self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + arm, y0), tbr, lw, None);
                        self.d2d_ctx.DrawLine(pt(x1 - arm, y0), pt(x1, y0), tbr, lw, None);
                        self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + arm), tbr, lw, None);
                        self.d2d_ctx.DrawLine(pt(x0, y1 - arm), pt(x0, y1), tbr, lw, None);
                        self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + arm, y1), tbr, lw, None);
                        self.d2d_ctx.DrawLine(pt(x1 - arm, y1), pt(x1, y1), tbr, lw, None);
                        self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1, y1 - arm), tbr, lw, None);
                    }
                    BgStyle::MythicCrest => {
                        let m_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.94 * bass_glow).min(0.99)) },
                            D2D1_GRADIENT_STOP { position: 0.35, color: rgb_a(c2, (0.68 * max_glow).min(0.90)) },
                            D2D1_GRADIENT_STOP { position: 0.65, color: rgba(0.61, 0.24, 1.0, (0.62 * treb_glow).min(0.86)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, (0.92 * bass_glow).min(0.98)) },
                        ];
                        if let Ok(m_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &m_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(
                                &outer_rr,
                                &m_br,
                                1.65 + 1.55 * max_glow.min(1.0),
                                None,
                            );
                        }
                    }
                    BgStyle::VocaloidStage => {
                        // Hatsune Miku vivid Teal (#39C5BB) <-> Magenta (#E12885) concert perimeter glow
                        let mk_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.96 * bass_glow).min(0.99)) },
                            D2D1_GRADIENT_STOP { position: 0.36, color: rgb_a(c1, (0.52 * bass_glow).min(0.70)) },
                            D2D1_GRADIENT_STOP { position: 0.54, color: rgba(0.95, 0.99, 1.0, (0.28 * max_glow).min(0.44)) },
                            D2D1_GRADIENT_STOP { position: 0.78, color: rgb_a(c2, (0.68 * treb_glow).min(0.88)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, (0.95 * max_glow).min(0.99)) },
                        ];
                        if let Ok(mk_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &mk_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(
                                &outer_rr,
                                &mk_br,
                                1.60 + 1.55 * max_glow.min(1.0),
                                None,
                            );
                        }
                    }
                    BgStyle::ChimeraStage => {
                        // Kasane Teto brushed-brass outer bezel + pulsing crimson-gold corner filigree flares
                        let tt_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, (0.92 * bass_glow).min(0.98)) },
                            D2D1_GRADIENT_STOP { position: 0.50, color: rgb_a(c1, (0.86 * max_glow).min(0.96)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, (0.92 * treb_glow).min(0.98)) },
                        ];
                        if let Ok(tt_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &tt_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(
                                &outer_rr,
                                &tt_br,
                                1.65 + 1.25 * max_glow.min(1.0),
                                None,
                            );
                        }
                        // 4 corner champagne-gold diamond studs blooming on beat/treble
                        let pad = (corner_r * 0.42).max(6.0);
                        let sd = 2.0 + 1.8 * treb_glow.min(1.0);
                        let sbr = self.brush(rgb_a(c2, (0.88 * max_glow).min(0.98)));
                        for &(sx, sy) in &[
                            (gx + pad, pad),
                            (gx + gw - pad, pad),
                            (gx + pad, gh - pad),
                            (gx + gw - pad, gh - pad),
                        ] {
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sd), pt(sx + sd, sy), pt(sx, sy + sd), sbr);
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sd), pt(sx, sy + sd), pt(sx - sd, sy), sbr);
                        }
                    }
                    BgStyle::NeruPhone => {
                        // Akita Neru crisp high-contrast yellow Keitai chassis bezel + high-voltage corner strobes
                        let nr_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.98 * bass_glow).min(0.99)) },
                            D2D1_GRADIENT_STOP { position: 0.72, color: rgb_a(c1, (0.64 * max_glow).min(0.84)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, (0.95 * treb_glow).min(0.99)) },
                        ];
                        if let Ok(nr_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, 0.0), &nr_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(
                                &outer_rr,
                                &nr_br,
                                1.55 + 1.35 * max_glow.min(1.0),
                                None,
                            );
                        }
                        // Electric amber corner strobe bars snapping outward on beats
                        let arm = 8.0 + 6.0 * bass_glow.min(1.0);
                        let pad = (corner_r * 0.36).max(4.5);
                        let st_br = self.brush(rgb_a(c2, (0.92 * max_glow).min(0.99)));
                        let x0 = gx + pad;
                        let x1 = gx + gw - pad;
                        let y0 = pad;
                        let y1 = gh - pad;
                        self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + arm, y0), st_br, 2.0, None);
                        self.d2d_ctx.DrawLine(pt(x1 - arm, y0), pt(x1, y0), st_br, 2.0, None);
                        self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + arm, y1), st_br, 2.0, None);
                        self.d2d_ctx.DrawLine(pt(x1 - arm, y1), pt(x1, y1), st_br, 2.0, None);
                    }
                    BgStyle::YamatoRift => {
                        // DMC5 Vergil cold ice-blue <-> royal-violet rift border + Judgment Cut diagonal corner slashes
                        let vg_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.96 * bass_glow).min(0.99)) },
                            D2D1_GRADIENT_STOP { position: 0.50, color: rgba(0.92, 0.98, 1.0, (0.58 * max_glow).min(0.84)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, (0.95 * treb_glow).min(0.99)) },
                        ];
                        if let Ok(vbr) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &vg_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(&outer_rr, &vbr, 1.65 + 1.45 * max_glow.min(1.0), None);
                        }
                        let pad = (corner_r * 0.42).max(5.5);
                        let sl = 8.0 + 6.0 * treb_glow.min(1.0);
                        let cbr = self.brush(rgb_a(c1, (0.86 * max_glow).min(0.96)));
                        let sbr = self.brush(rgba(0.94, 0.99, 1.0, (0.92 * max_glow).min(0.98)));
                        self.d2d_ctx.DrawLine(pt(gx + pad, pad + sl), pt(gx + pad + sl, pad), cbr, 2.2, None);
                        self.d2d_ctx.DrawLine(pt(gx + pad, pad + sl), pt(gx + pad + sl, pad), sbr, 0.9, None);
                        self.d2d_ctx.DrawLine(pt(gx + gw - pad - sl, gh - pad), pt(gx + gw - pad, gh - pad - sl), cbr, 2.2, None);
                        self.d2d_ctx.DrawLine(pt(gx + gw - pad - sl, gh - pad), pt(gx + gw - pad, gh - pad - sl), sbr, 0.9, None);
                    }
                    BgStyle::RebellionHell => {
                        // DMC5 Dante calibrated molten crimson <-> magma-orange Devil Trigger blaze + crisp corner diamond flares
                        let dn_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.94 * bass_glow).min(0.96)) },
                            D2D1_GRADIENT_STOP { position: 0.52, color: rgb_a(c2, (0.90 * max_glow).min(0.95)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, (0.92 * treb_glow).min(0.95)) },
                        ];
                        if let Ok(dbr) = self.create_linear_brush(pt(gx, gh), pt(gx + gw, 0.0), &dn_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(&outer_rr, &dbr, 1.55 + 1.35 * max_glow.min(1.0), None);
                        }
                        let pad = (corner_r * 0.42).max(5.5);
                        let rad = 2.0 + 1.6 * bass_glow.min(1.0);
                        let ebr = self.brush(rgb_a(c2, (0.90 * max_glow).min(0.96)));
                        let wbr = self.brush(rgba(1.0, 0.95, 0.80, (0.86 * max_glow).min(0.95)));
                        for &(ex, ey) in &[
                            (gx + pad, pad),
                            (gx + gw - pad, pad),
                            (gx + pad, gh - pad),
                            (gx + gw - pad, gh - pad),
                        ] {
                            self.fill_triangle(&self.d2d_ctx, pt(ex, ey - rad), pt(ex + rad, ey), pt(ex, ey + rad), ebr);
                            self.fill_triangle(&self.d2d_ctx, pt(ex, ey - rad), pt(ex, ey + rad), pt(ex - rad, ey), ebr);
                            let ir = rad * 0.45;
                            self.fill_triangle(&self.d2d_ctx, pt(ex, ey - ir), pt(ex + ir, ey), pt(ex, ey + ir), wbr);
                            self.fill_triangle(&self.d2d_ctx, pt(ex, ey - ir), pt(ex, ey + ir), pt(ex - ir, ey), wbr);
                        }
                    }
                    BgStyle::VintageDeck => {
                        let v_col = rgba(0.96, 0.68, 0.28, (0.68 * bass_glow).min(0.82));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &outer_rr,
                            self.brush(v_col),
                            1.35 + 1.0 * bass_glow.min(1.0),
                            None,
                        );
                    }
                    BgStyle::Stealth => {
                        let s_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.92 * bass_glow).min(0.98)) },
                            D2D1_GRADIENT_STOP { position: 0.5, color: rgba(1.0, 1.0, 1.0, (0.35 * max_glow).min(0.55)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, (0.88 * treb_glow).min(0.95)) },
                        ];
                        if let Ok(s_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &s_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(
                                &outer_rr,
                                &s_br,
                                0.95 + 0.85 * max_glow.min(1.0),
                                None,
                            );
                        }
                    }
                    _ => {
                        let rx_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.92 * bass_glow).min(0.98)) },
                            D2D1_GRADIENT_STOP { position: 0.28, color: rgb_a(c1, (0.44 * bass_glow).min(0.58)) },
                            D2D1_GRADIENT_STOP { position: 0.50, color: rgba(1.0, 1.0, 1.0, (0.20 * max_glow).min(0.32)) },
                            D2D1_GRADIENT_STOP { position: 0.74, color: rgb_a(c2, (0.44 * treb_glow).min(0.58)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, (0.90 * treb_glow).min(0.96)) },
                        ];
                        if let Ok(rx_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &rx_stops) {
                            self.d2d_ctx.DrawRoundedRectangle(
                                &outer_rr,
                                &rx_br,
                                1.45 + 1.45 * max_glow.min(1.0),
                                None,
                            );
                        }
                    }
                }
            }
        }

        // 6b. Interactive Cursor-Following Rim Glint (smooth fade in/out)
        if ui.glint_alpha > 0.01 {
            let ga = ui.glint_alpha;
            let glint_stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: rgba(1.0, 1.0, 1.0, 0.98 * ga),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.42,
                    color: if tint_on {
                        rgb_a(c1, 0.65 * ga)
                    } else {
                        rgba(0.86, 0.94, 1.0, 0.45 * ga)
                    },
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: rgba(1.0, 1.0, 1.0, 0.0),
                },
            ];
            if let Ok(glint_br) = self.create_radial_brush(
                pt(ui.smooth_mouse_x, ui.smooth_mouse_y),
                135.0,
                135.0,
                &glint_stops,
            ) {
                self.d2d_ctx
                    .DrawRoundedRectangle(&outer_rr, &glint_br, 1.7, None);
            }
        }

        // 7. Diagonal Perimeter Sheen Sweep on Expand
        if let Some(st) = ui.sheen_start {
            let t = (st.elapsed().as_secs_f32() / 0.54).clamp(0.0, 1.0);
            let sx = gx - gw * 0.4 + t * gw * 1.8;
            let sweep_stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: rgba(1.0, 1.0, 1.0, 0.0),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.5,
                    color: rgba(1.0, 1.0, 1.0, (1.0 - t * 0.4) * 0.95),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: rgba(1.0, 1.0, 1.0, 0.0),
                },
            ];
            if let Ok(sw_br) = self.create_linear_brush(
                pt(sx - 60.0, 0.0),
                pt(sx + 60.0, gh * 0.7),
                &sweep_stops,
            ) {
                self.d2d_ctx
                    .DrawRoundedRectangle(&outer_rr, &sw_br, 1.65, None);
            }
        }

        // 7b. Subtle edge/corner resize grip cue when hovering any resize border/corner while expanded
        if ui.expand_t > 0.85 {
            if let Some(edge) = ui.hover_target.resize_edge() {
                let gbr = self.brush(rgb_a(c1, 0.88));
                match edge {
                    ResizeEdge::Left => {
                        let hh = 30.0f32.min(gh * 0.4);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(gx + 2.8, (gh - hh) * 0.5, 2.4, hh), 1.2),
                            gbr,
                        );
                    }
                    ResizeEdge::Right => {
                        let hh = 30.0f32.min(gh * 0.4);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(gx + gw - 5.2, (gh - hh) * 0.5, 2.4, hh), 1.2),
                            gbr,
                        );
                    }
                    ResizeEdge::Top => {
                        let hw = 36.0f32.min(gw * 0.35);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(gx + (gw - hw) * 0.5, 2.8, hw, 2.4), 1.2),
                            gbr,
                        );
                    }
                    ResizeEdge::Bottom => {
                        let hw = 36.0f32.min(gw * 0.35);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(gx + (gw - hw) * 0.5, gh - 5.2, hw, 2.4), 1.2),
                            gbr,
                        );
                    }
                    ResizeEdge::TopLeft
                    | ResizeEdge::TopRight
                    | ResizeEdge::BottomLeft
                    | ResizeEdge::BottomRight => {
                        let (cx, cy, sx, sy) = match edge {
                            ResizeEdge::TopLeft => (gx + 5.0, 5.0, 1.0, 1.0),
                            ResizeEdge::TopRight => (gx + gw - 5.0, 5.0, -1.0, 1.0),
                            ResizeEdge::BottomLeft => (gx + 5.0, gh - 5.0, 1.0, -1.0),
                            _ => (gx + gw - 5.0, gh - 5.0, -1.0, -1.0),
                        };
                        let arm = 10.0f32;
                        self.d2d_ctx.DrawLine(
                            pt(cx, cy),
                            pt(cx + sx * arm, cy),
                            gbr,
                            2.2,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(cx, cy),
                            pt(cx, cy + sy * arm),
                            gbr,
                            2.2,
                            Some(&self.round_stroke),
                        );
                    }
                }
            }
        }
    }
}
