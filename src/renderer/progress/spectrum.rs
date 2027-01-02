use super::super::primitives::{d2d_rect, pt, rgb_a, rgba, rounded_rect};
use super::super::GlassRenderer;
use crate::theme::{EqStyle, ThemePalette};
use crate::ui_layout::{lerp, Layout, RectF, Rgb, UiState};
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;

impl GlassRenderer {
    /// Draws a theme-matched 13-bar live FFT micro-spectrum centered between the Card timestamps.
    pub(super) fn draw_card_spectrum(
        &self,
        layout: &Layout,
        ui: &UiState,
        pal: &ThemePalette,
        c1: Rgb,
        c2: Rgb,
    ) {
        if !ui.cfg.reactive_level.is_enabled()
            || (!ui.media.playing && !ui.spec_bands.iter().any(|&v| v > 0.015))
        {
            return;
        }

        const BARS: usize = 13;
        let eq_style = ui.active_design().eq;
        let bar_w = match eq_style {
            EqStyle::ThinLines | EqStyle::StarlightSpikes => 2.0f32,
            EqStyle::PixelBars | EqStyle::ZzzBlocks => 4.2f32,
            EqStyle::SilverChimes => 2.4f32,
            _ => 3.2f32,
        };
        let w_extra = ((layout.width - 344.0) / 176.0).clamp(0.0, 1.0);
        let gap = match eq_style {
            EqStyle::ThinLines | EqStyle::StarlightSpikes => 6.4 + 3.2 * w_extra,
            EqStyle::PixelBars | EqStyle::ZzzBlocks => 4.2 + 2.6 * w_extra,
            EqStyle::SilverChimes => 6.0 + 3.0 * w_extra,
            _ => 5.2 + 2.8 * w_extra,
        };
        let total_w = BARS as f32 * bar_w + (BARS - 1) as f32 * gap;
        let x0 = (layout.width - total_w) * 0.5;
        let bottom_y = layout.time_elapsed.bottom() - 1.0;
        let mid_y = (layout.time_elapsed.y + bottom_y) * 0.5;
        let max_h = (13.5 + (ui.card_h() - 180.0).max(0.0) * 0.075).clamp(13.5, 19.5);
        let cap_col = if pal.is_light {
            rgba(0.10, 0.14, 0.22, 0.78)
        } else {
            rgba(1.0, 1.0, 1.0, 0.90)
        };

        let sample = |i: usize| -> (f32, f32, f32) {
            let frac = i as f32 / (BARS - 1) as f32;
            let band_f = frac * 7.0;
            let b0 = (band_f.floor() as usize).min(6);
            let bf = band_f - b0 as f32;
            let lvl = lerp(ui.spec_bands[b0], ui.spec_bands[b0 + 1], bf).clamp(0.0, 1.0);
            let pk = lerp(ui.spec_peaks[b0], ui.spec_peaks[b0 + 1], bf).clamp(0.0, 1.0);
            (frac, lvl, pk)
        };

        unsafe {
            match eq_style {
                EqStyle::PixelBars => {
                    // Blocky Minecraft XP Lime -> Emerald -> Diamond Cyan LED columns
                    let segs = 5usize;
                    let seg_h = 2.0f32;
                    let seg_gap = 0.8f32;
                    let off_col = rgba(0.16, 0.22, 0.20, 0.26);
                    let emer = rgba(0.24, 0.84, 0.56, 0.96);
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let lit = (lvl * segs as f32).round().clamp(0.0, segs as f32) as usize;
                        let pk_idx = ((pk * segs as f32).ceil() as usize).min(segs);
                        for s in 0..segs {
                            let sy = bottom_y - (s as f32 + 1.0) * (seg_h + seg_gap) + seg_gap;
                            let col = if s < lit {
                                if s >= 3 {
                                    rgb_a(c2, 0.98)
                                } else if s == 2 {
                                    emer
                                } else {
                                    rgb_a(c1, 0.96)
                                }
                            } else if pk > lvl + 0.08 && s + 1 == pk_idx && pk_idx > 0 {
                                rgba(1.0, 1.0, 1.0, 0.78)
                            } else {
                                off_col
                            };
                            self.d2d_ctx
                                .FillRectangle(&d2d_rect(RectF::new(bx, sy, bar_w, seg_h)), self.brush(col));
                        }
                    }
                }
                EqStyle::VuMeter => {
                    // Classic warm amber -> gold -> peak red segmented Hi-Fi LED columns
                    let segs = 5usize;
                    let seg_h = 1.9f32;
                    let seg_gap = 0.9f32;
                    let off_col = rgba(0.91, 0.66, 0.28, 0.14);
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let lit = (lvl * segs as f32).round().clamp(0.0, segs as f32) as usize;
                        let pk_idx = ((pk * segs as f32).ceil() as usize).min(segs);
                        for s in 0..segs {
                            let sy = bottom_y - (s as f32 + 1.0) * (seg_h + seg_gap) + seg_gap;
                            let col = if s < lit || (pk > lvl + 0.07 && s + 1 == pk_idx && pk_idx > 0) {
                                if s == segs - 1 {
                                    rgba(0.94, 0.28, 0.18, 0.98)
                                } else if s == segs - 2 {
                                    rgba(0.98, 0.78, 0.34, 0.98)
                                } else {
                                    rgb_a(c1, 0.96)
                                }
                            } else {
                                off_col
                            };
                            self.d2d_ctx
                                .FillRectangle(&d2d_rect(RectF::new(bx, sy, bar_w, seg_h)), self.brush(col));
                        }
                    }
                }
                EqStyle::Bars4Flat | EqStyle::RadarPing => {
                    // Sharp HUD / Cyberpunk / Tactical bars with baseline & bright top pips
                    let is_radar = eq_style == EqStyle::RadarPing;
                    self.d2d_ctx.DrawLine(
                        pt(x0 - 3.0, bottom_y + 0.5),
                        pt(x0 + total_w + 3.0, bottom_y + 0.5),
                        self.brush(rgb_a(if is_radar { c2 } else { c1 }, 0.38)),
                        0.9,
                        None,
                    );
                    for i in 0..BARS {
                        let (frac, lvl, pk) = sample(i);
                        let h = 1.6 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let by = bottom_y - h;
                        let body = if is_radar {
                            rgb_a(c2, 0.78 + 0.20 * lvl)
                        } else {
                            rgb_a(c1.lerp(c2, frac), 0.80 + 0.18 * lvl)
                        };
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(bx, by, bar_w, h)), self.brush(body));
                        let pip_y = if pk > lvl + 0.05 {
                            (bottom_y - (1.6 + max_h * pk) - 1.6).max(layout.time_elapsed.y - 1.0)
                        } else {
                            by
                        };
                        let pip_col = if is_radar { rgb_a(c1, 0.98) } else { cap_col };
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(bx, pip_y, bar_w, 1.5)), self.brush(pip_col));
                    }
                }
                EqStyle::ZzzBlocks => {
                    // Stacked segmented Decibel LED blocks with floating orange peak cap
                    let body_br = self.brush(rgb_a(c1, 0.94));
                    let cap_br = self.brush(rgb_a(c2, 0.98));
                    let seg_h = 2.0f32;
                    let seg_step = 3.0f32;
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 2.0 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let segs = ((h / seg_step).ceil() as usize).max(1);
                        for s in 0..segs {
                            let sy = bottom_y - (s as f32 + 1.0) * seg_step + 1.0;
                            if sy < layout.time_elapsed.y - 1.0 {
                                break;
                            }
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(bx, sy, bar_w, seg_h)),
                                body_br,
                            );
                        }
                        if pk > lvl + 0.04 || lvl > 0.62 {
                            let py = (bottom_y - (2.0 + max_h * pk.max(lvl)) - 1.8)
                                .max(layout.time_elapsed.y - 1.0);
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(bx, py, bar_w, seg_h)),
                                cap_br,
                            );
                        }
                    }
                }
                EqStyle::ThinLines => {
                    // Ultra-thin OLED laser needles with crisp white spark caps
                    for i in 0..BARS {
                        let (frac, lvl, pk) = sample(i);
                        let h = 1.6 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let by = bottom_y - h;
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(bx, by, bar_w, h)),
                            self.brush(rgb_a(c1.lerp(c2, frac), 0.72 + 0.26 * lvl)),
                        );
                        let py = (bottom_y - (1.6 + max_h * pk.max(lvl)) - 1.2)
                            .max(layout.time_elapsed.y - 1.0);
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(bx, py, bar_w, 1.4)), self.brush(cap_col));
                    }
                }
                EqStyle::StarlightSpikes => {
                    // Centered alternating gold/cyan Astral starlight needles + twinkling center sparks
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 2.0 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let col = if i % 2 == 0 {
                            rgb_a(c1, 0.85 + 0.14 * lvl)
                        } else {
                            rgb_a(c2, 0.82 + 0.16 * lvl)
                        };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(bx, mid_y - h * 0.5, bar_w, h), bar_w * 0.5),
                            self.brush(col),
                        );
                        if pk > 0.62 {
                            let sr = 0.8 + 0.7 * ui.audio_beat;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: pt(bx + bar_w * 0.5, mid_y - h * 0.5 - 1.2),
                                    radiusX: sr,
                                    radiusY: sr,
                                },
                                self.brush(rgba(1.0, 0.98, 0.88, 0.88)),
                            );
                        }
                    }
                }
                EqStyle::MythicBlades => {
                    // Symmetrical diamond wing-blades (Gold / Crimson-Magenta / Royal Violet / Amber)
                    let palette = [
                        c1,
                        c2,
                        Rgb::from_u8(156, 62, 255),
                        Rgb::from_u8(255, 120, 42),
                    ];
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 3.0 + (max_h - 0.5) * lvl;
                        let half = h * 0.5;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let mid = bx + bar_w * 0.5;
                        let col = palette[i % palette.len()];
                        let br = self.brush(rgb_a(col, 0.86 + 0.12 * lvl));
                        self.fill_triangle(&self.d2d_ctx, pt(mid, mid_y - half), pt(bx, mid_y), pt(mid, mid_y + half), br);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, mid_y - half), pt(mid, mid_y + half), pt(bx + bar_w, mid_y), br);
                        if pk > 0.55 {
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(mid, mid_y), radiusX: 0.9, radiusY: 0.9 },
                                self.brush(rgba(1.0, 0.97, 0.88, 0.92)),
                            );
                        }
                    }
                }
                EqStyle::SilverChimes => {
                    // Slender silver stems crowned with floating golden finial dots
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 1.6 + (max_h - 2.4) * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let by = bottom_y - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(bx, by, bar_w, h), bar_w * 0.5),
                            self.brush(rgb_a(c1, 0.78 + 0.20 * lvl)),
                        );
                        let dot_y = (bottom_y - (1.6 + (max_h - 2.4) * pk.max(lvl)) - 2.0)
                            .max(layout.time_elapsed.y);
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(bx + bar_w * 0.5, dot_y), radiusX: 1.5, radiusY: 1.5 },
                            self.brush(rgb_a(c2, 0.95)),
                        );
                    }
                }
                EqStyle::Dots3 => {
                    // Floating ambient bokeh dots rising with spectrum energy (Nord / Sunset / Mocha)
                    for i in 0..BARS {
                        let (frac, lvl, pk) = sample(i);
                        let cx = x0 + bar_w * 0.5 + i as f32 * (bar_w + gap);
                        let cy = bottom_y - 2.2 - (max_h - 2.4) * lvl;
                        let col = c1.lerp(c2, frac);
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(cx, cy), radiusX: 3.1, radiusY: 3.1 },
                            self.brush(rgb_a(col, 0.22 + 0.14 * lvl)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(cx, cy), radiusX: 1.85, radiusY: 1.85 },
                            self.brush(rgb_a(col, 0.88 + 0.10 * lvl)),
                        );
                        if pk > lvl + 0.08 {
                            let py = (bottom_y - 2.2 - (max_h - 2.4) * pk).max(layout.time_elapsed.y);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(cx, py), radiusX: 1.0, radiusY: 1.0 },
                                self.brush(cap_col),
                            );
                        }
                    }
                }
                EqStyle::WaWave | EqStyle::HyperCapsules | EqStyle::DiscordVoice | EqStyle::MoodBars => {
                    // Vertically centered symmetric capsules matching Chat / Pulse / Lounge / Prism
                    for i in 0..BARS {
                        let (frac, lvl, pk) = sample(i);
                        let h = 2.4 + (max_h - 0.6) * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let by = mid_y - h * 0.5;
                        let col = match eq_style {
                            EqStyle::DiscordVoice => rgb_a(c2, 0.78 + 0.20 * lvl),
                            EqStyle::MoodBars if i % 2 == 1 => rgb_a(c2, 0.82 + 0.16 * lvl),
                            _ => rgb_a(c1.lerp(c2, frac), 0.78 + 0.20 * lvl),
                        };
                        let rr = rounded_rect(RectF::new(bx, by, bar_w, h), bar_w * 0.5);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(col));
                        if pk > lvl + 0.08 {
                            let py = (mid_y - (2.4 + (max_h - 0.6) * pk) * 0.5 - 1.3)
                                .max(layout.time_elapsed.y - 1.0);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(bx + bar_w * 0.5, py), radiusX: 1.1, radiusY: 1.1 },
                                self.brush(cap_col),
                            );
                        }
                    }
                }
                EqStyle::AeroBars | EqStyle::YtBars => {
                    // Glossy Aero / YouTube bars with crisp bright specular caps
                    for i in 0..BARS {
                        let (frac, lvl, pk) = sample(i);
                        let h = 2.0 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let by = bottom_y - h;
                        let col = if eq_style == EqStyle::YtBars {
                            rgb_a(c1, 0.86 + 0.12 * lvl)
                        } else {
                            rgb_a(c1.lerp(c2, frac), 0.80 + 0.18 * lvl)
                        };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(bx, by, bar_w, h), 0.9),
                            self.brush(col),
                        );
                        let py = (bottom_y - (2.0 + max_h * pk.max(lvl)) - 1.4)
                            .max(layout.time_elapsed.y - 1.0);
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(bx, py, bar_w, 1.5)), self.brush(cap_col));
                    }
                }
                EqStyle::MikuBars => {
                    // Hatsune Miku Teal synth bars with vivid magenta floating peak caps
                    let cap_m = rgb_a(c2, 0.98);
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 2.0 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let by = bottom_y - h;
                        let rr = rounded_rect(RectF::new(bx, by, bar_w, h), bar_w * 0.5);
                        self.d2d_ctx
                            .FillRoundedRectangle(&rr, self.brush(rgb_a(c1, 0.80 + 0.18 * lvl)));
                        let py = (bottom_y - (2.0 + max_h * pk.max(lvl)) - 1.6)
                            .max(layout.time_elapsed.y - 1.0);
                        let crr = rounded_rect(RectF::new(bx, py, bar_w, 1.6), 0.8);
                        self.d2d_ctx.FillRoundedRectangle(&crr, self.brush(cap_m));
                    }
                }
                EqStyle::TetoDrills => {
                    // Kasane Teto tapered drill-cone crimson spires with warm golden diamond peak sparks
                    let cap_g = self.brush(rgb_a(c2, 0.98));
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 2.5 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let mid = bx + bar_w * 0.5;
                        let tip_y = bottom_y - h;
                        // Tapered spire triangle
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(bx, bottom_y),
                            pt(mid, tip_y),
                            pt(bx + bar_w, bottom_y),
                            self.brush(rgb_a(c1, 0.84 + 0.16 * lvl)),
                        );
                        // Floating golden diamond spark above peak
                        let py = (bottom_y - (2.5 + max_h * pk.max(lvl)) - 1.6)
                            .max(layout.time_elapsed.y - 0.5);
                        let d = (bar_w * 0.45).clamp(1.1, 1.7);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - d), pt(mid + d, py), pt(mid, py + d), cap_g);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - d), pt(mid, py + d), pt(mid - d, py), cap_g);
                    }
                }
                EqStyle::NeruSignal => {
                    // Akita Neru crisp retro Keitai LCD pixel-block signal towers with amber peak block
                    let cap_a = rgb_a(c2, 0.98);
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let segs = ((lvl * 5.0).ceil() as usize).clamp(1, 5);
                        let seg_h = ((max_h - 4.0) / 5.0).max(1.4);
                        for s in 0..segs {
                            let sy = bottom_y - (s as f32 + 1.0) * (seg_h + 0.9);
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(bx, sy, bar_w, seg_h)),
                                self.brush(rgb_a(c1, 0.72 + 0.06 * s as f32)),
                            );
                        }
                        let py = (bottom_y - (2.0 + max_h * pk.max(lvl)) - 1.7)
                            .max(layout.time_elapsed.y - 1.0);
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(bx, py, bar_w, 1.6)),
                            self.brush(cap_a),
                        );
                    }
                }
                EqStyle::MirageBlades => {
                    // DMC5 Vergil: Summoned Mirage Swords with spectral cross-guards, mirror spines & diamond peak glints
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 3.2 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let mid = bx + bar_w * 0.5;
                        let tip_y = bottom_y - h;
                        let hilt_y = bottom_y - 1.8;
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(bx + 0.35, hilt_y),
                            pt(mid, tip_y),
                            pt(bx + bar_w - 0.35, hilt_y),
                            self.brush(rgb_a(c1, 0.86 + 0.14 * lvl)),
                        );
                        // Tiny spectral Mirage Sword cross-guard & pommel
                        self.d2d_ctx.DrawLine(
                            pt(bx - 0.2, hilt_y),
                            pt(bx + bar_w + 0.2, hilt_y),
                            self.brush(rgba(0.93, 0.80, 0.44, 0.78)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(mid, bottom_y),
                            pt(mid, tip_y + 0.4),
                            self.brush(rgba(0.96, 0.99, 1.0, 0.84)),
                            0.75,
                            None,
                        );
                        let py = (bottom_y - (3.2 + max_h * pk.max(lvl)) - 1.8).max(layout.time_elapsed.y - 0.5);
                        let pd = 1.45;
                        let pbr = self.brush(rgb_a(c2, 0.98));
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid + pd * 0.7, py), pt(mid, py + pd), pbr);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid, py + pd), pt(mid - pd * 0.7, py), pbr);
                    }
                }
                EqStyle::HellfireBars => {
                    // DMC5 Dante: dual-layered crimson->magma hellfire flame spears with bright gold core & diamond ember peaks
                    for i in 0..BARS {
                        let (_, lvl, pk) = sample(i);
                        let h = 2.6 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let mid = bx + bar_w * 0.5;
                        let tip_y = bottom_y - h;
                        let col = c1.lerp(c2, (lvl * 0.85).clamp(0.0, 1.0));
                        // Outer crimson-magma flame spear
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(bx, bottom_y),
                            pt(mid, tip_y),
                            pt(bx + bar_w, bottom_y),
                            self.brush(rgb_a(col, 0.88 + 0.12 * lvl)),
                        );
                        // Bright gold inner flame core
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(bx + bar_w * 0.24, bottom_y),
                            pt(mid, bottom_y - h * 0.58),
                            pt(bx + bar_w * 0.76, bottom_y),
                            self.brush(rgba(1.0, 0.90, 0.56, 0.72 + 0.24 * lvl)),
                        );
                        // Glowing diamond ember peak cap
                        let py = (bottom_y - (2.6 + max_h * pk.max(lvl)) - 1.6).max(layout.time_elapsed.y - 0.5);
                        let pd = (bar_w * 0.55).clamp(1.2, 2.0);
                        let pbr = self.brush(rgba(1.0, 0.95, 0.78, 0.98));
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid + pd * 0.8, py), pt(mid, py + pd), pbr);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid, py + pd), pt(mid - pd * 0.8, py), pbr);
                    }
                }
                EqStyle::Bars3 | EqStyle::Bars5 => {
                    // Classic Liquid Glass / Vinyl rounded pills with floating peak caps
                    for i in 0..BARS {
                        let (frac, lvl, pk) = sample(i);
                        let h = 1.8 + max_h * lvl;
                        let bx = x0 + i as f32 * (bar_w + gap);
                        let by = bottom_y - h;
                        let bar_col = rgb_a(c1.lerp(c2, frac), 0.76 + 0.22 * lvl);
                        let rr = rounded_rect(RectF::new(bx, by, bar_w, h), bar_w * 0.5);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bar_col));

                        if pk > lvl + 0.05 && pk > 0.08 {
                            let py = (bottom_y - (1.8 + max_h * pk) - 1.8)
                                .max(layout.time_elapsed.y - 1.0);
                            let cap_rr = rounded_rect(RectF::new(bx, py, bar_w, 1.4), 0.7);
                            self.d2d_ctx.FillRoundedRectangle(&cap_rr, self.brush(cap_col));
                        }
                    }
                }
            }
        }
    }
}
