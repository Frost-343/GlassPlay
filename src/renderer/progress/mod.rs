mod spectrum;
mod themed;

use super::primitives::{d2d_rect, pt, rgb_a, rgba, rgba_arr, rounded_rect};
use super::GlassRenderer;
use crate::theme::ProgressStyle;
use crate::ui_layout::{format_time, lerp, Layout, RectF, Rgb, UiState};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D1_GRADIENT_STOP};
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;

#[derive(Clone, Copy)]
pub(super) struct ProgCtx {
    pub ratio: f32,
    pub ph: f32,
    pub c1: Rgb,
    pub c2: Rgb,
    pub track_bg: D2D1_COLOR_F,
}

impl GlassRenderer {
    pub(super) fn draw_card_row2(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.effective_theme_palette();
        let design = ui.active_design();
        let text_muted = rgba_arr(pal.text_muted);

        // Progress Bar + Timestamps (styled per theme design)
        let pos_ms = ui.extrapolated_position_ms();
        let dur_ms = ui.media.duration_ms;
        let ratio = if dur_ms > 0 {
            (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let ph = ui.prog_hover_t;
        let (c1, c2) = ui.effective_palette();
        let track_bg = rgba_arr(pal.rail_bg);

        unsafe {
            match design.progress {
                ProgressStyle::LedSegments => {
                    let count = 24usize;
                    let gap = 2.6f32;
                    let seg_w = (layout.progress_rail.w - gap * (count as f32 - 1.0)) / count as f32;
                    let seg_h = lerp(5.5, 7.5, ph);
                    let sy = layout.progress_hit.y + (layout.progress_hit.h - seg_h) * 0.5;
                    let lit = (ratio * count as f32).round() as usize;
                    for i in 0..count {
                        let sx = layout.progress_rail.x + i as f32 * (seg_w + gap);
                        let sr = rounded_rect(RectF::new(sx, sy, seg_w, seg_h), 1.5);
                        if i < lit {
                            let frac = i as f32 / (count as f32 - 1.0);
                            let col = c1.lerp(c2, frac);
                            if i + 1 == lit {
                                let glow_ell = D2D1_ELLIPSE {
                                    point: pt(sx + seg_w * 0.5, sy + seg_h * 0.5),
                                    radiusX: seg_w * 1.45,
                                    radiusY: seg_h * 1.15,
                                };
                                self.d2d_ctx
                                    .FillEllipse(&glow_ell, self.brush(rgb_a(col, 0.28)));
                            }
                            self.d2d_ctx
                                .FillRoundedRectangle(&sr, self.brush(rgb_a(col, 0.96)));
                        } else {
                            self.d2d_ctx.FillRoundedRectangle(&sr, self.brush(track_bg));
                        }
                    }
                }
                ProgressStyle::HairlineTick => {
                    let rail_h = lerp(2.0, 3.0, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx
                        .FillRectangle(&d2d_rect(rail_rect), self.brush(track_bg));
                    // 7 subtle precision graduation ticks beneath hairline
                    let sub_br = self.brush(rgba(1.0, 1.0, 1.0, 0.16));
                    for i in 1..8 {
                        let tx = rail_rect.x + rail_rect.w * (i as f32 / 8.0);
                        self.d2d_ctx.DrawLine(
                            pt(tx, rail_rect.bottom() + 1.5),
                            pt(tx, rail_rect.bottom() + 3.8),
                            sub_br,
                            0.8,
                            None,
                        );
                    }
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(2.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(fill_rect), self.brush(rgb_a(c1, 0.98)));
                        // Soft white halo behind crisp vertical laser cursor tick
                        let tick_h = lerp(9.0, 12.0, ph);
                        let halo = RectF::new(
                            fill_rect.right() - 2.6,
                            cy - (tick_h + 2.0) * 0.5,
                            5.2,
                            tick_h + 2.0,
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(halo, 2.6),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.22)),
                        );
                        let tick = RectF::new(fill_rect.right() - 1.0, cy - tick_h * 0.5, 2.0, tick_h);
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(tick), self.brush(rgba(1.0, 1.0, 1.0, 0.98)));
                    }
                }
                ProgressStyle::Ticked => {
                    let rail_h = lerp(4.2, 6.0, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, 2.0),
                        self.brush(track_bg),
                    );
                    // Subtle architectural tick marks
                    let tick_br = self.brush(rgba(1.0, 1.0, 1.0, 0.18));
                    for i in 1..8 {
                        let tx = rail_rect.x + rail_rect.w * (i as f32 / 8.0);
                        self.d2d_ctx.DrawLine(
                            pt(tx, cy - 4.5),
                            pt(tx, cy + 4.5),
                            tick_br,
                            1.0,
                            None,
                        );
                    }
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.94) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.98) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, fill_rect.y),
                            pt(fill_rect.right(), fill_rect.y),
                            &stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, 2.0), &lin);
                        }
                        // Ice-diamond head marker (subtle at rest, prominent on hover)
                        let tx = fill_rect.right();
                        let dh = lerp(4.2, 6.2, ph);
                        let dw = dh * 0.72;
                        let dbr = self.brush(rgba_arr(pal.thumb));
                        self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx + dw, cy), pt(tx, cy + dh), dbr);
                        self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx, cy + dh), pt(tx - dw, cy), dbr);
                    }
                }
                ProgressStyle::SolidSpotify => {
                    let rail_h = lerp(4.0, 6.0, ph);
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        layout.progress_hit.y + (layout.progress_hit.h - rail_h) * 0.5,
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
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.95) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.98) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, fill_rect.y),
                            pt(fill_rect.right(), fill_rect.y),
                            &stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(fill_rect, rail_h * 0.5),
                                &lin,
                            );
                        }
                        let gloss = RectF::new(
                            fill_rect.x + 1.5,
                            fill_rect.y + 0.7,
                            (fill_w - 3.0).max(1.0),
                            (rail_h * 0.36).max(1.0),
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(gloss, gloss.h * 0.5),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.24)),
                        );
                        let dr = lerp(2.4, 5.5, ph);
                        let ell = D2D1_ELLIPSE {
                            point: pt(fill_rect.right(), rail_rect.y + rail_h * 0.5),
                            radiusX: dr,
                            radiusY: dr,
                        };
                        self.d2d_ctx.FillEllipse(
                            &ell,
                            self.brush(rgba(1.0, 1.0, 1.0, lerp(0.84, 0.98, ph))),
                        );
                    }
                }
                ProgressStyle::HyperWave => {
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_h = lerp(3.4, 4.6, ph);
                    let fill_x = layout.progress_rail.x + layout.progress_rail.w * ratio;

                    // Unplayed straight track from playhead to right edge
                    if fill_x < layout.progress_rail.right() - 1.0 {
                        let rem = RectF::new(
                            fill_x,
                            cy - rail_h * 0.5,
                            layout.progress_rail.right() - fill_x,
                            rail_h,
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(rem, rail_h * 0.5),
                            self.brush(track_bg),
                        );
                    }

                    // Played HyperOS squiggly sine wave (amplitude pulses with real WASAPI bass/beat)
                    let played_w = (fill_x - layout.progress_rail.x).max(0.0);
                    if played_w > 1.5 {
                        let rx_int = ui.reactive_intensity();
                        let amp = if ui.media.playing {
                            if rx_int > 0.0 {
                                lerp(2.6, 3.3, ph)
                                    * (0.30 + (0.70 * ui.audio_peak + 0.55 * ui.audio_beat) * rx_int)
                                        .min(1.65)
                            } else {
                                lerp(2.6, 3.2, ph) * (0.35 + 0.95 * ui.audio_peak)
                            }
                        } else {
                            0.0
                        };
                        let phase = ui.anim_epoch.elapsed().as_secs_f32() * 6.0;
                        let step = 3.0f32;
                        let stroke_w = lerp(2.8, 3.6, ph);
                        let br = self.brush(rgb_a(c1, 0.98));
                        let mut x = layout.progress_rail.x;
                        let mut prev_y = cy + amp * ((x - layout.progress_rail.x) * 0.24 - phase).sin();
                        while x < fill_x {
                            let nx = (x + step).min(fill_x);
                            let ny = cy + amp * ((nx - layout.progress_rail.x) * 0.24 - phase).sin();
                            self.d2d_ctx.DrawLine(
                                pt(x, prev_y),
                                pt(nx, ny),
                                br,
                                stroke_w,
                                Some(&self.round_stroke),
                            );
                            x = nx;
                            prev_y = ny;
                        }
                    }

                    // Signature HyperOS vertical capsule thumb
                    let cap_w = lerp(4.2, 5.2, ph);
                    let cap_h = lerp(11.0, 14.0, ph);
                    let cap = RectF::new(
                        fill_x - cap_w * 0.5,
                        cy - cap_h * 0.5,
                        cap_w,
                        cap_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(cap, cap_w * 0.5),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.99)),
                    );
                }
                ProgressStyle::AnalogScale => {
                    // Retro AM/FM radio tuning dial scale with brass ticks & red needle
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_h = lerp(3.6, 4.8, ph);
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    // Recessed dark trough
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, 1.8),
                        self.brush(track_bg),
                    );
                    // 15 alternating tall/short brass calibration tick marks
                    let ticks = 14usize;
                    let tick_br = self.brush(rgba(0.91, 0.72, 0.40, 0.40));
                    for i in 0..=ticks {
                        let tx = rail_rect.x + rail_rect.w * (i as f32 / ticks as f32);
                        let half = if i % 2 == 0 { 5.5 } else { 3.2 };
                        self.d2d_ctx.DrawLine(
                            pt(tx, cy - half),
                            pt(tx, cy + half),
                            tick_br,
                            0.9,
                            None,
                        );
                    }
                    // Warm amber elapsed glow bar
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(2.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, 1.8),
                            self.brush(rgb_a(c1, 0.94)),
                        );
                    }
                    // Classic vintage red-orange tuning needle
                    let nx = rail_rect.x + rail_rect.w * ratio;
                    let nh = lerp(12.5, 15.0, ph);
                    let needle = RectF::new(nx - 1.2, cy - nh * 0.5, 2.4, nh);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(needle, 1.0),
                        self.brush(rgba(0.92, 0.27, 0.16, 0.98)),
                    );
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(needle, 1.0),
                        self.brush(rgba(1.0, 0.85, 0.65, 0.55)),
                        0.6,
                        None,
                    );
                }
                ProgressStyle::AeroGloss => {
                    // Classic Windows 7 3D split-gloss cylindrical glass progress bar
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_h = lerp(5.5, 7.2, ph);
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let rr = rounded_rect(rail_rect, rail_h * 0.5);
                    self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(track_bg));
                    self.d2d_ctx
                        .DrawRoundedRectangle(&rr, self.brush(rgba(1.0, 1.0, 1.0, 0.36)), 0.8, None);
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        // Full deep cobalt bottom half
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, rail_h * 0.5),
                            self.brush(rgb_a(c2, 0.95)),
                        );
                        // Bright sky-cyan top half for 3D split-gloss depth
                        let top_rect =
                            RectF::new(fill_rect.x, fill_rect.y, fill_rect.w, rail_h * 0.48);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(top_rect, rail_h * 0.24),
                            self.brush(rgb_a(c1, 0.95)),
                        );
                        if fill_rect.w > rail_h {
                            self.d2d_ctx.DrawLine(
                                pt(fill_rect.x + rail_h * 0.4, fill_rect.y + 0.9),
                                pt(fill_rect.right() - rail_h * 0.4, fill_rect.y + 0.9),
                                self.brush(rgba(1.0, 1.0, 1.0, 0.45)),
                                0.8,
                                None,
                            );
                        }
                        if ph > 0.02 {
                            let tx = fill_rect.right();
                            let glow_r = 7.0 * ph;
                            let glow = D2D1_ELLIPSE {
                                point: pt(tx, cy),
                                radiusX: glow_r,
                                radiusY: glow_r,
                            };
                            self.d2d_ctx
                                .FillEllipse(&glow, self.brush(rgb_a(c1, 0.38 * ph)));
                            let core_r = 5.0 * ph;
                            let core = D2D1_ELLIPSE {
                                point: pt(tx, cy),
                                radiusX: core_r,
                                radiusY: core_r,
                            };
                            self.d2d_ctx
                                .FillEllipse(&core, self.brush(rgba_arr(pal.thumb)));
                            let spec = D2D1_ELLIPSE {
                                point: pt(tx, cy - core_r * 0.35),
                                radiusX: core_r * 0.52,
                                radiusY: core_r * 0.28,
                            };
                            self.d2d_ctx
                                .FillEllipse(&spec, self.brush(rgba(1.0, 1.0, 1.0, 0.92 * ph)));
                        }
                    }
                }
                ProgressStyle::WaVoiceWave => {
                    // Iconic WhatsApp Voice Note waveform scrubber with blue circular thumb
                    const WA_WAVE: [f32; 28] = [
                        0.30, 0.52, 0.85, 0.45, 0.68, 0.95, 0.72, 0.38, 0.60, 0.88, 1.00, 0.64,
                        0.42, 0.78, 0.92, 0.55, 0.35, 0.70, 0.86, 0.50, 0.94, 0.76, 0.40, 0.62,
                        0.84, 0.58, 0.36, 0.26,
                    ];
                    let count = WA_WAVE.len();
                    let gap = 2.6f32;
                    let bar_w =
                        ((layout.progress_rail.w - gap * (count as f32 - 1.0)) / count as f32)
                            .max(1.5);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rx_int = ui.reactive_intensity();
                    for (i, &h_frac) in WA_WAVE.iter().enumerate() {
                        let frac = i as f32 / (count as f32 - 1.0);
                        let bx = layout.progress_rail.x + i as f32 * (bar_w + gap);
                        let eff_frac = if rx_int > 0.0 && ui.media.playing && frac <= ratio {
                            let band_pos = frac * 7.0;
                            let bi = (band_pos.floor() as usize).min(6);
                            let bf = band_pos - bi as f32;
                            let live = lerp(ui.spec_bands[bi], ui.spec_bands[bi + 1], bf);
                            (h_frac * 0.52 + live * 0.72 * rx_int.min(1.25)).clamp(0.12, 1.15)
                        } else {
                            h_frac
                        };
                        let bh = 3.0 + 10.5 * eff_frac;
                        let brr = rounded_rect(RectF::new(bx, cy - bh * 0.5, bar_w, bh), bar_w * 0.5);
                        let col = if frac <= ratio {
                            rgb_a(c1, 0.96)
                        } else {
                            track_bg
                        };
                        self.d2d_ctx.FillRoundedRectangle(&brr, self.brush(col));
                    }
                    // Signature WhatsApp blue read-receipt scrubber dot
                    let tx = layout.progress_rail.x + layout.progress_rail.w * ratio;
                    let tr = lerp(4.6, 6.0, ph);
                    let thumb_ell = D2D1_ELLIPSE {
                        point: pt(tx, cy),
                        radiusX: tr,
                        radiusY: tr,
                    };
                    self.d2d_ctx
                        .FillEllipse(&thumb_ell, self.brush(rgb_a(c2, 0.99)));
                    self.d2d_ctx.DrawEllipse(
                        &thumb_ell,
                        self.brush(rgba(0.04, 0.08, 0.10, 0.65)),
                        1.0,
                        None,
                    );
                }
                ProgressStyle::YtRedBar => {
                    // Signature YouTube Music thin red progress bar + always-visible red scrub dot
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
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, rail_h * 0.5),
                            self.brush(rgb_a(c1, 0.98)),
                        );
                    }
                    let fill_x = rail_rect.x + rail_rect.w * ratio;
                    if ph > 0.01 {
                        let halo = D2D1_ELLIPSE {
                            point: pt(fill_x, cy),
                            radiusX: 9.0 * ph,
                            radiusY: 9.0 * ph,
                        };
                        self.d2d_ctx
                            .FillEllipse(&halo, self.brush(rgb_a(c1, 0.28 * ph)));
                    }
                    let dot_r = lerp(4.4, 6.2, ph);
                    let dot = D2D1_ELLIPSE {
                        point: pt(fill_x, cy),
                        radiusX: dot_r,
                        radiusY: dot_r,
                    };
                    self.d2d_ctx.FillEllipse(&dot, self.brush(rgb_a(c1, 0.99)));
                }
                ProgressStyle::DiscordBar => {
                    let rail_h = lerp(4.0, 5.6, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, rail_h * 0.5), self.brush(track_bg));
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), self.brush(rgb_a(c1, 0.98)));
                    }
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dot_r = lerp(4.2, 5.8, ph);
                    let dot = D2D1_ELLIPSE { point: pt(tx, cy), radiusX: dot_r, radiusY: dot_r };
                    self.d2d_ctx.FillEllipse(&dot, self.brush(rgba(1.0, 1.0, 1.0, 0.99)));
                }
                ProgressStyle::ThickPill | ProgressStyle::SmoothGradient => {
                    let rail_h = if design.progress == ProgressStyle::ThickPill {
                        lerp(6.5, 8.5, ph)
                    } else {
                        lerp(4.5, 6.5, ph)
                    };
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        layout.progress_hit.y + (layout.progress_hit.h - rail_h) * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    if design.progress == ProgressStyle::SmoothGradient {
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(rail_rect, rail_h * 0.5),
                            self.brush(rgba(1.0, 1.0, 1.0, if pal.is_light { 0.35 } else { 0.14 })),
                            0.75,
                            None,
                        );
                    }
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let is_thick = design.progress == ProgressStyle::ThickPill;
                        if is_thick {
                            let peak = c1.lerp(Rgb::from_u8(245, 194, 231), 0.5);
                            let stops = [
                                D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.94) },
                                D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(c1, 0.98) },
                                D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(peak, 0.99) },
                            ];
                            if let Ok(lin) = self.create_linear_brush(
                                pt(fill_rect.x, fill_rect.y),
                                pt(fill_rect.right(), fill_rect.y),
                                &stops,
                            ) {
                                self.d2d_ctx.FillRoundedRectangle(
                                    &rounded_rect(fill_rect, rail_h * 0.5),
                                    &lin,
                                );
                            }
                            let gloss = RectF::new(
                                fill_rect.x + 2.0,
                                fill_rect.y + 0.9,
                                (fill_w - 4.0).max(1.0),
                                (rail_h * 0.36).max(1.0),
                            );
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(gloss, gloss.h * 0.5),
                                self.brush(rgba(1.0, 1.0, 1.0, 0.30)),
                            );
                            let dr = lerp(3.2, 5.8, ph);
                            let cy_r = rail_rect.y + rail_h * 0.5;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(fill_rect.right(), cy_r), radiusX: dr + 1.8, radiusY: dr + 1.8 },
                                self.brush(rgb_a(peak, 0.28)),
                            );
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(fill_rect.right(), cy_r), radiusX: dr, radiusY: dr },
                                self.brush(rgba(1.0, 0.96, 1.0, 0.98)),
                            );
                        } else {
                            let stops = [
                                D2D1_GRADIENT_STOP {
                                    position: 0.0,
                                    color: rgba(1.0, 1.0, 1.0, 0.90),
                                },
                                D2D1_GRADIENT_STOP {
                                    position: 1.0,
                                    color: rgb_a(c1, 0.98),
                                },
                            ];
                            if let Ok(lin) = self.create_linear_brush(
                                pt(fill_rect.x, fill_rect.y),
                                pt(fill_rect.right(), fill_rect.y),
                                &stops,
                            ) {
                                self.d2d_ctx.FillRoundedRectangle(
                                    &rounded_rect(fill_rect, rail_h * 0.5),
                                    &lin,
                                );
                            }
                            let gloss = RectF::new(
                                fill_rect.x + 1.5,
                                fill_rect.y + 0.7,
                                (fill_w - 3.0).max(1.0),
                                (rail_h * 0.38).max(1.0),
                            );
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(gloss, gloss.h * 0.5),
                                self.brush(rgba(1.0, 1.0, 1.0, 0.32)),
                            );
                            let rx_beat = ui.audio_beat * ui.reactive_intensity();
                            let dr = lerp(2.6, 5.5, ph) + (1.4 * rx_beat).min(1.8);
                            let cy_r = rail_rect.y + rail_h * 0.5;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(fill_rect.right(), cy_r), radiusX: dr + 1.8 + 1.6 * rx_beat, radiusY: dr + 1.8 + 1.6 * rx_beat },
                                self.brush(rgb_a(c1, (0.28 + 0.34 * rx_beat).min(0.68))),
                            );
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(fill_rect.right(), cy_r), radiusX: dr, radiusY: dr },
                                self.brush(rgba(1.0, 1.0, 1.0, lerp(0.86, 0.98, ph))),
                            );
                        }
                    }
                }
                ProgressStyle::OrnateRail
                | ProgressStyle::ZzzHazard
                | ProgressStyle::WarpTrail
                | ProgressStyle::XpBar
                | ProgressStyle::ArmorPlates
                | ProgressStyle::MoodBar
                | ProgressStyle::ManaBar
                | ProgressStyle::VocaloidPitch
                | ProgressStyle::UtauWave
                | ProgressStyle::NeruBeep
                | ProgressStyle::JudgmentCut
                | ProgressStyle::StyleGauge => {
                    self.draw_themed_progress(layout, ui, ProgCtx { ratio, ph, c1, c2, track_bg });
                }
            }
        }
        let fmts = self.fmts(ui);
        self.draw_text(
            &format_time(pos_ms),
            layout.time_elapsed,
            &fmts.small_left,
            text_muted,
            false,
        );
        self.draw_text(
            &format_time(dur_ms),
            layout.time_total,
            &fmts.small_right,
            text_muted,
            false,
        );

        // Live 13-bar FFT micro-spectrum styled to match the active theme
        self.draw_card_spectrum(layout, ui, &pal, c1, c2);
    }

}
