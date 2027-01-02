use super::primitives::{d2d_rect, pt, rgb_a, rgba, rgba_arr, rounded_rect, surface_alpha};
use super::GlassRenderer;
use crate::config::PillSize;
use crate::theme::{EqStyle, ProgressStyle, ThemePalette};
use crate::ui_layout::{lerp, smoothstep, HitTarget, Layout, RectF, UiState};
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::{D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ELLIPSE};

impl GlassRenderer {
    pub(super) fn draw_pill_content(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.effective_theme_palette();
        let light = pal.is_light;
        let text_main = rgba_arr(pal.text_main);
        let text_sub = rgba_arr(pal.text_sub);

        // Title & Artist (album art is rendered as the shared morphing element)
        let title = if ui.media.connected && !ui.media.title.is_empty() {
            if ui.cfg.pill_size == PillSize::Nano {
                self.cached_pill_text.as_str()
            } else {
                ui.media.title.as_str()
            }
        } else {
            "En espera"
        };
        let artist = if ui.media.connected {
            if ui.media.artist.is_empty() {
                "Música"
            } else {
                ui.media.artist.as_str()
            }
        } else {
            "Pasa el cursor"
        };
        if ui.media.connected
            && !ui.media.title.is_empty()
            && self.cached_pill_w > layout.pill_title.w + 2.0
        {
            let text_w = self.cached_pill_w;
            let overflow = (text_w - layout.pill_title.w + 8.0).max(0.0);
            let pause_init = 1.3f32;
            let pause_end = 1.1f32;
            let pause_restart = 10.0f32;
            let travel = (overflow / 28.0).max(1.6);
            let total_cycle = pause_init + travel + pause_end + travel + pause_restart;
            let elapsed = ui.marquee_start.elapsed().as_secs_f32() % total_cycle;
            let frac = if elapsed < pause_init {
                0.0
            } else if elapsed < pause_init + travel {
                smoothstep(0.0, 1.0, (elapsed - pause_init) / travel)
            } else if elapsed < pause_init + travel + pause_end {
                1.0
            } else if elapsed < pause_init + travel + pause_end + travel {
                1.0 - smoothstep(0.0, 1.0, (elapsed - pause_init - travel - pause_end) / travel)
            } else {
                0.0
            };
            unsafe {
                self.d2d_ctx.PushAxisAlignedClip(
                    &d2d_rect(layout.pill_title),
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
            }
            let shifted = RectF::new(
                layout.pill_title.x - overflow * frac,
                layout.pill_title.y,
                text_w + 16.0,
                layout.pill_title.h,
            );
            let fmts = self.fmts(ui);
            self.draw_text(title, shifted, &fmts.pill_title, text_main, !light);
            unsafe {
                self.d2d_ctx.PopAxisAlignedClip();
            }
        } else {
            let fmts = self.fmts(ui);
            self.draw_text(
                title,
                layout.pill_title,
                &fmts.pill_title,
                text_main,
                !light,
            );
        }
        if ui.cfg.pill_size != PillSize::Nano {
            let fmts = self.fmts(ui);
            self.draw_text(
                artist,
                layout.pill_artist,
                &fmts.pill_artist,
                text_sub,
                ui.active_uses_pixel_font(),
            );
        }

        // Optional inline Play/Pause & Next buttons (available on all Pill sizes when enabled)
        if ui.media.connected && layout.pill_play_btn.w > 1.0 {
            let accent = ui.effective_accent();
            let op = ui.cfg.opacity;
            let isc = (layout.pill_play_btn.w / 26.0).clamp(0.74, 1.05);
            let draw_pill_btn = |rect: RectF, hov: f32, primary: bool, draw_icon: &dyn Fn(f32, f32)| unsafe {
                let (cx, cy) = rect.center();
                let r = rect.w * 0.5 * (1.0 + 0.08 * hov);
                let ell = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: r,
                    radiusY: r,
                };
                let bg = if primary {
                    rgb_a(accent, lerp(0.24, 0.46, hov))
                } else {
                    rgba(
                        lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hov),
                        lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hov),
                        lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hov),
                        lerp(surface_alpha(pal.surface_bg[3], op) * 0.72, surface_alpha(pal.surface_bg_hover[3], op), hov),
                    )
                };
                let bd = if primary {
                    rgb_a(accent, lerp(0.62, 0.96, hov))
                } else {
                    rgba(
                        lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hov),
                        lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hov),
                        lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hov),
                        lerp(pal.surface_bd[3] * 0.75, pal.surface_bd_hover[3], hov),
                    )
                };
                self.d2d_ctx.FillEllipse(&ell, self.brush(bg));
                self.d2d_ctx.DrawEllipse(&ell, self.brush(bd), 0.95, None);
                draw_icon(cx, cy);
            };

            let play_hov = ui.hover_amount(HitTarget::PillPlayPauseBtn);
            draw_pill_btn(layout.pill_play_btn, play_hov, true, &|cx, cy| unsafe {
                let ibr = self.brush(text_main);
                if ui.media.playing {
                    let bw = 2.5 * isc;
                    let bh = 8.8 * isc;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(cx - 3.6 * isc, cy - bh * 0.5, bw, bh), 0.85 * isc),
                        ibr,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(cx + 1.1 * isc, cy - bh * 0.5, bw, bh), 0.85 * isc),
                        ibr,
                    );
                } else {
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(cx - 2.8 * isc, cy - 4.5 * isc),
                        pt(cx + 4.4 * isc, cy),
                        pt(cx - 2.8 * isc, cy + 4.5 * isc),
                        ibr,
                    );
                }
            });

            if layout.pill_next_btn.w > 1.0 {
                let next_hov = ui.hover_amount(HitTarget::PillNextBtn);
                draw_pill_btn(layout.pill_next_btn, next_hov, false, &|cx, cy| unsafe {
                    let ibr = self.brush(text_main);
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(cx - 4.0 * isc, cy - 3.8 * isc),
                        pt(cx + 1.8 * isc, cy),
                        pt(cx - 4.0 * isc, cy + 3.8 * isc),
                        ibr,
                    );
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(cx + 2.3 * isc, cy - 3.8 * isc, 1.6 * isc, 7.6 * isc)),
                        ibr,
                    );
                });
            }
        }

        // Click-through amber indicator dot
        if ui.click_through {
            let (cx, cy) = layout.pill_ct_dot.center();
            let ell = D2D1_ELLIPSE {
                point: pt(cx, cy),
                radiusX: 3.0,
                radiusY: 3.0,
            };
            unsafe {
                self.d2d_ctx
                    .FillEllipse(&ell, self.brush(rgba(0.98, 0.75, 0.14, 1.0)));
            }
        }

        // Equalizer (driven by real WASAPI FFT bands + studio peak-hold caps)
        let design = ui.active_design();
        let eq_color = rgb_a(ui.effective_accent(), 0.98);
        let lv = ui.eq_levels;
        let pk = ui.eq_peaks;
        let show_peaks = ui.cfg.reactive_level.is_enabled() && ui.media.playing;
        let cap_soft = rgba(1.0, 1.0, 1.0, 0.86);
        unsafe {
            match design.eq {
                EqStyle::Bars3 => {
                    let bars = [(lv[0], pk[0]), (lv[2], pk[2]), (lv[4], pk[4])];
                    for (i, &(lvl, peak)) in bars.iter().enumerate() {
                        let h = 2.6 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 5.5;
                        let y = layout.pill_eq.bottom() - h;
                        let rr = rounded_rect(RectF::new(x, y, 2.8, h), 1.4);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(eq_color));
                        if show_peaks && peak > lvl + 0.04 {
                            let py = (layout.pill_eq.bottom() - (2.6 + 11.4 * peak) - 1.6)
                                .max(layout.pill_eq.y);
                            let prr = rounded_rect(RectF::new(x, py, 2.8, 1.5), 0.75);
                            self.d2d_ctx.FillRoundedRectangle(&prr, self.brush(cap_soft));
                        }
                    }
                }
                EqStyle::Bars5 => {
                    for i in 0..5 {
                        let lvl = lv[i];
                        let peak = pk[i];
                        let h = 2.2 + 11.8 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let y = layout.pill_eq.bottom() - h;
                        let rr = rounded_rect(RectF::new(x, y, 2.0, h), 1.0);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(eq_color));
                        if show_peaks && peak > lvl + 0.04 {
                            let py = (layout.pill_eq.bottom() - (2.2 + 11.8 * peak) - 1.5)
                                .max(layout.pill_eq.y);
                            let prr = rounded_rect(RectF::new(x, py, 2.0, 1.3), 0.65);
                            self.d2d_ctx.FillRoundedRectangle(&prr, self.brush(cap_soft));
                        }
                    }
                }
                EqStyle::Bars4Flat => {
                    let bars = [(lv[0], pk[0]), (lv[1], pk[1]), (lv[3], pk[3]), (lv[4], pk[4])];
                    for (i, &(lvl, peak)) in bars.iter().enumerate() {
                        let h = 2.4 + 11.2 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 2.4, h)), self.brush(eq_color));
                        if show_peaks && peak > lvl + 0.04 {
                            let py = (layout.pill_eq.bottom() - (2.4 + 11.2 * peak) - 1.6)
                                .max(layout.pill_eq.y);
                            self.d2d_ctx
                                .FillRectangle(&d2d_rect(RectF::new(x, py, 2.4, 1.3)), self.brush(cap_soft));
                        }
                    }
                }
                EqStyle::Dots3 => {
                    let bars = [lv[0], lv[2], lv[4]];
                    let accent = ui.effective_accent();
                    for (i, &lvl) in bars.iter().enumerate() {
                        let lift = 7.5 * lvl;
                        let cx = layout.pill_eq.x + 2.5 + i as f32 * 5.6;
                        let cy = layout.pill_eq.bottom() - 2.8 - lift;
                        // Warm ambient halo
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(cx, cy),
                                radiusX: 3.6,
                                radiusY: 3.6,
                            },
                            self.brush(rgb_a(accent, 0.26)),
                        );
                        // Subtle ghost reflection dot below
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(cx, layout.pill_eq.bottom() - 1.2),
                                radiusX: 1.4,
                                radiusY: 0.9,
                            },
                            self.brush(rgb_a(accent, 0.24)),
                        );
                        let ell = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: 2.2,
                            radiusY: 2.2,
                        };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(eq_color));
                    }
                }
                EqStyle::ThinLines => {
                    let cap_c = rgba(1.0, 1.0, 1.0, 0.94);
                    for (i, &lvl) in lv.iter().enumerate() {
                        let h = 2.4 + 11.6 * lvl;
                        let x = layout.pill_eq.x + 0.8 + i as f32 * 3.4;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 1.3, h)), self.brush(eq_color));
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 1.3, 1.4)), self.brush(cap_c));
                    }
                }
                EqStyle::HyperCapsules => {
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let br = self.brush(eq_color);
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 3.0 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let rr = rounded_rect(RectF::new(x, cy - h * 0.5, 2.6, h), 1.3);
                        self.d2d_ctx.FillRoundedRectangle(&rr, br);
                    }
                }
                EqStyle::VuMeter => {
                    // Classic 3-column segmented amber-to-red analog VU meter (L / Center / R)
                    let segs = 5usize;
                    let seg_h = 1.9f32;
                    let seg_gap = 1.0f32;
                    let cols = [lv[0], lv[2], lv[4]];
                    for (col, &lvl) in cols.iter().enumerate() {
                        let level = if ui.media.playing {
                            (lvl * segs as f32).round().clamp(0.0, segs as f32) as usize
                        } else {
                            0
                        };
                        let x = layout.pill_eq.x + col as f32 * 5.4;
                        for s in 0..segs {
                            let y = layout.pill_eq.bottom() - (s as f32 + 1.0) * (seg_h + seg_gap) + seg_gap;
                            let r = RectF::new(x, y, 3.6, seg_h);
                            let col_c = if s < level {
                                if s == segs - 1 {
                                    rgba(0.92, 0.28, 0.18, 0.98) // Peak red LED
                                } else if s == segs - 2 {
                                    rgba(0.98, 0.78, 0.34, 0.98) // Bright gold
                                } else {
                                    rgb_a(ui.effective_accent(), 0.96) // Warm amber
                                }
                            } else {
                                rgba(0.91, 0.66, 0.28, 0.14)
                            };
                            self.d2d_ctx.FillRectangle(&d2d_rect(r), self.brush(col_c));
                        }
                    }
                }
                EqStyle::AeroBars => {
                    // 4 glossy Aero cyan bars with crisp white specular floating peak cap
                    let bars = [(lv[0], pk[0]), (lv[1], pk[1]), (lv[3], pk[3]), (lv[4], pk[4])];
                    let cap_c = rgba(1.0, 1.0, 1.0, 0.90);
                    for (i, &(lvl, peak)) in bars.iter().enumerate() {
                        let h = 3.0 + 10.8 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 2.6, h), 0.9),
                            self.brush(eq_color),
                        );
                        let cap_y = if show_peaks && peak > lvl + 0.04 {
                            (layout.pill_eq.bottom() - (3.0 + 10.8 * peak) - 1.5).max(layout.pill_eq.y)
                        } else {
                            y
                        };
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(x, cap_y, 2.6, 1.6)),
                            self.brush(cap_c),
                        );
                    }
                }
                EqStyle::WaWave => {
                    // 5 centered symmetric WhatsApp voice-recording waveform pills
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    let br = self.brush(eq_color);
                    for (i, &lvl) in lv.iter().enumerate() {
                        let h = 2.8 + 10.8 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let rr = rounded_rect(RectF::new(x, cy - h * 0.5, 2.0, h), 1.0);
                        self.d2d_ctx.FillRoundedRectangle(&rr, br);
                    }
                }
                EqStyle::YtBars => {
                    // 3 YouTube Red bars with crisp white floating top peak caps
                    let bars = [(lv[0], pk[0]), (lv[2], pk[2]), (lv[4], pk[4])];
                    let cap_c = rgba(1.0, 1.0, 1.0, 0.92);
                    for (i, &(lvl, peak)) in bars.iter().enumerate() {
                        let h = 2.6 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 5.5;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 2.8, h), 1.1),
                            self.brush(eq_color),
                        );
                        let cap_y = if show_peaks && peak > lvl + 0.04 {
                            (layout.pill_eq.bottom() - (2.6 + 11.4 * peak) - 1.5).max(layout.pill_eq.y)
                        } else {
                            y
                        };
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(x, cap_y, 2.8, 1.5)),
                            self.brush(cap_c),
                        );
                    }
                }
                EqStyle::SilverChimes => {
                    // 4 slender silver bars topped with golden dot finials
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let fin_c = rgb_a(c2, 0.95);
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.4 + 9.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 2.0, h), 1.0),
                            self.brush(eq_color),
                        );
                        let ell = D2D1_ELLIPSE {
                            point: pt(x + 1.0, y - 2.0),
                            radiusX: 1.3,
                            radiusY: 1.3,
                        };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(fin_c));
                    }
                }
                EqStyle::ZzzBlocks => {
                    // 4 stacked segmented ZZZ Decibel LED blocks with floating orange peak caps
                    let c2 = ui.effective_palette().1;
                    let bars = [(lv[0], pk[0]), (lv[1], pk[1]), (lv[3], pk[3]), (lv[4], pk[4])];
                    let cap_c = rgb_a(c2, 0.98);
                    let seg_h = 2.0f32;
                    let seg_step = 3.0f32;
                    for (i, &(lvl, peak)) in bars.iter().enumerate() {
                        let h = 2.8 + 11.0 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let segs = ((h / seg_step).ceil() as usize).max(1);
                        for s in 0..segs {
                            let sy = layout.pill_eq.bottom() - (s as f32 + 1.0) * seg_step + 1.0;
                            if sy < layout.pill_eq.y {
                                break;
                            }
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(x, sy, 3.0, seg_h)),
                                self.brush(eq_color),
                            );
                        }
                        if (show_peaks && peak > lvl + 0.04) || lvl > 0.68 {
                            let py = (layout.pill_eq.bottom() - (2.8 + 11.0 * peak.max(lvl)) - 1.6)
                                .max(layout.pill_eq.y);
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(x, py, 3.0, seg_h)),
                                self.brush(cap_c),
                            );
                        }
                    }
                }
                EqStyle::StarlightSpikes => {
                    // 5 vertically-centered alternating gold/cyan starlight needles
                    let c2 = ui.effective_palette().1;
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    for (i, &lvl) in lv.iter().enumerate() {
                        let h = 2.6 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let col = if i % 2 == 0 {
                            eq_color
                        } else {
                            rgb_a(c2, 0.92)
                        };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, cy - h * 0.5, 1.8, h), 0.9),
                            self.brush(col),
                        );
                    }
                }
                EqStyle::DiscordVoice => {
                    // 4 smooth rounded voice-activity capsules in Discord Online Green
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    let vbr = self.brush(rgb_a(c2, 0.96));
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 3.0 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, cy - h * 0.5, 2.4, h), 1.2),
                            vbr,
                        );
                    }
                }
                EqStyle::PixelBars => {
                    // 4 stepped blocky Minecraft XP Lime -> Emerald -> Diamond Cyan pixel columns
                    let c2 = ui.effective_palette().1;
                    let cols = [lv[0], lv[1], lv[3], lv[4]];
                    let segs = 5usize;
                    let block = 2.2f32;
                    let gap = 0.8f32;
                    let off_col = rgba(0.16, 0.22, 0.20, 0.34);
                    let emer_col = rgba(0.24, 0.84, 0.56, 0.96);
                    for (col, &lvl) in cols.iter().enumerate() {
                        let active = if ui.media.playing {
                            (lvl * segs as f32).round().clamp(1.0, segs as f32) as usize
                        } else {
                            1
                        };
                        let x = layout.pill_eq.x + col as f32 * 4.2;
                        for s in 0..segs {
                            let y = layout.pill_eq.bottom() - (s as f32 + 1.0) * (block + gap) + gap;
                            let col_c = if s < active {
                                if s >= 3 {
                                    rgb_a(c2, 0.98)
                                } else if s == 2 {
                                    emer_col
                                } else {
                                    eq_color
                                }
                            } else {
                                off_col
                            };
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(x, y, block + 0.6, block)),
                                self.brush(col_c),
                            );
                        }
                    }
                }
                EqStyle::RadarPing => {
                    // 4 tactical UAV-green bars with floating amber target pips & baseline
                    let c2 = ui.effective_palette().1;
                    let bars = [(lv[0], pk[0]), (lv[1], pk[1]), (lv[3], pk[3]), (lv[4], pk[4])];
                    let base_y = layout.pill_eq.bottom();
                    self.d2d_ctx.DrawLine(
                        pt(layout.pill_eq.x, base_y + 0.5),
                        pt(layout.pill_eq.x + 15.0, base_y + 0.5),
                        self.brush(rgb_a(c2, 0.45)),
                        1.0,
                        None,
                    );
                    let uav_c = rgb_a(c2, 0.94);
                    for (i, &(lvl, peak)) in bars.iter().enumerate() {
                        let h = 2.6 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = base_y - h;
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 2.2, h)), self.brush(uav_c));
                        let py = if show_peaks && peak > lvl + 0.04 {
                            (base_y - (2.6 + 10.6 * peak) - 1.5).max(layout.pill_eq.y)
                        } else {
                            y
                        };
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, py, 2.2, 1.5)), self.brush(eq_color));
                    }
                }
                EqStyle::MoodBars => {
                    // 4 rounded emerald-to-mint vertical mood capsules with top highlight
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 3.2 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let col = if i % 2 == 0 { eq_color } else { rgb_a(c2, 0.90) };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, cy - h * 0.5, 2.6, h), 1.3),
                            self.brush(col),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(x + 1.3, cy - h * 0.5 + 1.2), radiusX: 0.9, radiusY: 0.7 },
                            self.brush(rgba(1.0, 1.0, 1.0, 0.72)),
                        );
                    }
                }
                EqStyle::MythicBlades => {
                    // 4 Mythic Glory Wing-Blades (Blazing Gold, Crimson-Magenta, Royal Violet, Fiery Amber)
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let palette = [eq_color, rgb_a(c2, 0.96), rgba(0.61, 0.24, 1.0, 0.96), rgba(1.0, 0.47, 0.16, 0.96)];
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 4.0 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let br = self.brush(palette[i]);
                        let half = h * 0.5;
                        let mid = x + 1.3;
                        self.fill_triangle(&self.d2d_ctx, pt(mid, cy - half), pt(x, cy), pt(mid, cy + half), br);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, cy - half), pt(mid, cy + half), pt(x + 2.6, cy), br);
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(mid, cy), radiusX: 0.72, radiusY: 0.72 },
                            self.brush(rgba(1.0, 0.98, 0.90, 0.90)),
                        );
                    }
                }
                EqStyle::MikuBars => {
                    // 5 Hatsune Miku teal-cyan LED synth bars with vivid magenta floating peak caps
                    let c2 = ui.effective_palette().1;
                    let cap_c = rgb_a(c2, 0.98);
                    for i in 0..5 {
                        let lvl = lv[i];
                        let peak = pk[i];
                        let h = 2.4 + 11.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 2.1, h), 1.0),
                            self.brush(eq_color),
                        );
                        let py = if show_peaks && peak > lvl + 0.04 {
                            (layout.pill_eq.bottom() - (2.4 + 11.6 * peak) - 1.6).max(layout.pill_eq.y)
                        } else {
                            y
                        };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, py, 2.1, 1.6), 0.75),
                            self.brush(cap_c),
                        );
                    }
                }
                EqStyle::TetoDrills => {
                    // 5 Kasane Teto tapered crimson drill spires with warm gold diamond peak sparks
                    let c2 = ui.effective_palette().1;
                    let cap_br = self.brush(rgb_a(c2, 0.98));
                    for i in 0..5 {
                        let lvl = lv[i];
                        let peak = pk[i];
                        let h = 2.8 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let mid = x + 1.1;
                        let bot = layout.pill_eq.bottom();
                        let tip = bot - h;
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(x, bot),
                            pt(mid, tip),
                            pt(x + 2.2, bot),
                            self.brush(eq_color),
                        );
                        let py = if show_peaks && peak > lvl + 0.04 {
                            (bot - (2.8 + 11.4 * peak) - 1.4).max(layout.pill_eq.y + 1.0)
                        } else {
                            tip
                        };
                        let d = 1.25f32;
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - d), pt(mid + d, py), pt(mid, py + d), cap_br);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - d), pt(mid, py + d), pt(mid - d, py), cap_br);
                    }
                }
                EqStyle::NeruSignal => {
                    // 5 Akita Neru segmented cellular/DTMF signal bars with amber peak caps
                    let c2 = ui.effective_palette().1;
                    let cap_c = rgb_a(c2, 0.98);
                    for i in 0..5 {
                        let lvl = lv[i];
                        let peak = pk[i];
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let segs = ((lvl * 5.0).ceil() as usize).clamp(1, 5);
                        for s in 0..segs {
                            let sy = layout.pill_eq.bottom() - (s as f32 + 1.0) * 2.65;
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(x, sy, 2.1, 1.85), 0.45),
                                self.brush(eq_color),
                            );
                        }
                        let py = if show_peaks && peak > lvl + 0.04 {
                            (layout.pill_eq.bottom() - (2.4 + 11.6 * peak) - 1.6).max(layout.pill_eq.y)
                        } else {
                            layout.pill_eq.bottom() - (segs as f32) * 2.65 - 1.6
                        };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, py.max(layout.pill_eq.y), 2.1, 1.5), 0.45),
                            self.brush(cap_c),
                        );
                    }
                }
                EqStyle::MirageBlades => {
                    // 5 Vergil Summoned Mirage Swords with gold cross-guards & violet diamond tips
                    let c2 = ui.effective_palette().1;
                    for i in 0..5 {
                        let lvl = lv[i];
                        let peak = pk[i];
                        let h = 3.2 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let mid = x + 1.1;
                        let bot = layout.pill_eq.bottom();
                        let hilt_y = bot - 1.5;
                        let tip = bot - h;
                        self.fill_triangle(&self.d2d_ctx, pt(x + 0.2, hilt_y), pt(mid, tip), pt(x + 2.0, hilt_y), self.brush(eq_color));
                        self.d2d_ctx.DrawLine(pt(x - 0.1, hilt_y), pt(x + 2.3, hilt_y), self.brush(rgba(0.93, 0.80, 0.44, 0.82)), 0.8, None);
                        self.d2d_ctx.DrawLine(pt(mid, bot), pt(mid, tip + 0.4), self.brush(rgba(0.96, 0.99, 1.0, 0.85)), 0.65, None);
                        let py = if show_peaks && peak > lvl + 0.04 {
                            (bot - (3.2 + 11.4 * peak) - 1.5).max(layout.pill_eq.y + 1.0)
                        } else {
                            tip
                        };
                        let pd = 1.25;
                        let pbr = self.brush(rgb_a(c2, 0.98));
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid + pd * 0.7, py), pt(mid, py + pd), pbr);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid, py + pd), pt(mid - pd * 0.7, py), pbr);
                    }
                }
                EqStyle::HellfireBars => {
                    // 5 Dante dual-layered crimson->magma hellfire flame spears with diamond ember peaks
                    let c2 = ui.effective_palette().1;
                    for i in 0..5 {
                        let lvl = lv[i];
                        let peak = pk[i];
                        let h = 2.8 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let mid = x + 1.1;
                        let bot = layout.pill_eq.bottom();
                        let tip = bot - h;
                        let col = ui.effective_accent().lerp(c2, (lvl * 0.85).clamp(0.0, 1.0));
                        self.fill_triangle(&self.d2d_ctx, pt(x, bot), pt(mid, tip), pt(x + 2.2, bot), self.brush(rgb_a(col, 0.96)));
                        self.fill_triangle(&self.d2d_ctx, pt(x + 0.55, bot), pt(mid, bot - h * 0.55), pt(x + 1.65, bot), self.brush(rgba(1.0, 0.90, 0.56, 0.82)));
                        let py = if show_peaks && peak > lvl + 0.04 {
                            (bot - (2.8 + 11.4 * peak) - 1.3).max(layout.pill_eq.y + 0.5)
                        } else {
                            tip
                        };
                        let pd = 1.15f32;
                        let pbr = self.brush(rgba(1.0, 0.95, 0.78, 0.98));
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid + pd * 0.8, py), pt(mid, py + pd), pbr);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, py - pd), pt(mid, py + pd), pt(mid - pd * 0.8, py), pbr);
                    }
                }
            }

            // Theme-matched mini progress bar on all 4 Pill sizes (Nano / Mini / Normal / Large)
            if ui.media.connected && ui.media.duration_ms > 0 {
                self.draw_pill_mini_progress(layout, ui, &pal);
            }
        }
    }

    unsafe fn draw_pill_mini_progress(
        &self,
        layout: &Layout,
        ui: &UiState,
        pal: &ThemePalette,
    ) {
        let pos_ms = ui.extrapolated_position_ms();
        let ratio = (pos_ms as f32 / ui.media.duration_ms as f32).clamp(0.0, 1.0);
        let (c1, c2) = ui.effective_palette();
        let (pad_x, bar_h, bar_y) = match ui.cfg.pill_size {
            PillSize::Nano => (17.0f32, 2.0f32, layout.height - 4.2),
            PillSize::Mini => (19.0f32, 2.2f32, layout.height - 4.8),
            PillSize::Normal | PillSize::Large => (22.0f32, 2.6f32, layout.height - 5.8),
        };
        let bar_w = (layout.width - pad_x * 2.0).max(52.0);
        let track = RectF::new(pad_x, bar_y, bar_w, bar_h);
        let cy = track.y + bar_h * 0.5;
        let tx = track.x + bar_w * ratio;
        let tr_col = rgba(
            pal.rail_bg[0],
            pal.rail_bg[1],
            pal.rail_bg[2],
            (pal.rail_bg[3] * 0.85).clamp(0.10, 0.45),
        );
        let design = ui.active_design();
        let t_now = ui.anim_epoch.elapsed().as_secs_f32();

        match design.progress {
            ProgressStyle::SolidSpotify => {
                self.d2d_ctx
                    .FillRoundedRectangle(&rounded_rect(track, bar_h * 0.5), self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(fill, bar_h * 0.5),
                        self.brush(rgb_a(c1, 0.96)),
                    );
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.6, radiusY: 1.6 },
                        self.brush(rgba(1.0, 1.0, 1.0, 0.96)),
                    );
                }
            }
            ProgressStyle::Ticked => {
                self.d2d_ctx
                    .FillRoundedRectangle(&rounded_rect(track, bar_h * 0.5), self.brush(tr_col));
                let tk_br = self.brush(rgb_a(c1, 0.28));
                for i in 1..7 {
                    let x = track.x + bar_w * (i as f32 / 7.0);
                    self.d2d_ctx.DrawLine(pt(x, track.y - 0.5), pt(x, track.bottom() + 0.5), tk_br, 0.7, None);
                }
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(fill, bar_h * 0.5),
                        self.brush(rgb_a(c1, 0.94)),
                    );
                    let d = 2.0f32;
                    let dbr = self.brush(rgb_a(c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.35), 0.98));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx + d, cy), pt(tx, cy + d), dbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx, cy + d), pt(tx - d, cy), dbr);
                }
            }
            ProgressStyle::ThickPill => {
                let th = bar_h + 0.5;
                let r = RectF::new(track.x, cy - th * 0.5, bar_w, th);
                self.d2d_ctx
                    .FillRoundedRectangle(&rounded_rect(r, th * 0.5), self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(r.x, r.y, (bar_w * ratio).max(th), th);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.96) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.96) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, th * 0.5), &lin);
                    }
                    self.d2d_ctx.DrawLine(
                        pt(fill.x + 1.5, fill.y + 0.6),
                        pt((fill.right() - 1.5).max(fill.x + 1.5), fill.y + 0.6),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.30)),
                        0.7,
                        None,
                    );
                }
            }
            ProgressStyle::LedSegments => {
                let count = match ui.cfg.pill_size {
                    PillSize::Nano => 14usize,
                    PillSize::Mini => 18usize,
                    PillSize::Normal => 20usize,
                    PillSize::Large => 26usize,
                };
                let gap = 1.8f32;
                let seg_w = (bar_w - gap * (count as f32 - 1.0)) / count as f32;
                let lit = (ratio * count as f32).round() as usize;
                for i in 0..count {
                    let sx = track.x + i as f32 * (seg_w + gap);
                    let sr = rounded_rect(RectF::new(sx, track.y, seg_w, bar_h), 0.7);
                    if i < lit {
                        let frac = i as f32 / (count as f32 - 1.0);
                        let col = c1.lerp(c2, frac);
                        self.d2d_ctx.FillRoundedRectangle(&sr, self.brush(rgb_a(col, 0.96)));
                    } else {
                        self.d2d_ctx.FillRoundedRectangle(&sr, self.brush(tr_col));
                    }
                }
            }
            ProgressStyle::HairlineTick => {
                let lh = 1.2f32;
                let r = RectF::new(track.x, cy - lh * 0.5, bar_w, lh);
                self.d2d_ctx.FillRectangle(&d2d_rect(r), self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(r.x, r.y, (bar_w * ratio).max(1.5), lh);
                    self.d2d_ctx.FillRectangle(&d2d_rect(fill), self.brush(rgb_a(c1, 0.98)));
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(tx - 0.7, cy - 2.3, 1.4, 4.6)),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.98)),
                    );
                }
            }
            ProgressStyle::HyperWave => {
                // Remaining flat track + animated HyperOS squiggly played wave
                if ratio < 0.995 {
                    let rem_x = tx + 1.5;
                    if rem_x < track.right() {
                        self.d2d_ctx.DrawLine(
                            pt(rem_x, cy),
                            pt(track.right(), cy),
                            self.brush(tr_col),
                            bar_h * 0.75,
                            Some(&self.round_stroke),
                        );
                    }
                }
                let played_w = (bar_w * ratio).max(0.0);
                if played_w > 2.5 {
                    let phase = if ui.media.playing { t_now * 6.5 } else { 0.0 };
                    let amp = (bar_h * 0.55).clamp(1.0, 1.5);
                    let segs = ((played_w / 3.8).ceil() as usize).clamp(3, 44);
                    let wbr = self.brush(rgb_a(c1, 0.98));
                    let mut prev = pt(track.x, cy + phase.sin() * amp);
                    for i in 1..=segs {
                        let u = i as f32 / segs as f32;
                        let px = track.x + u * played_w;
                        let py = cy + (px * 0.42 - phase).sin() * amp;
                        let cur = pt(px, py);
                        self.d2d_ctx.DrawLine(prev, cur, wbr, 1.4, Some(&self.round_stroke));
                        prev = cur;
                    }
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(tx - 0.9, cy - 2.2, 1.8, 4.4), 0.9),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.98)),
                    );
                }
            }
            ProgressStyle::AnalogScale => {
                self.d2d_ctx.DrawLine(
                    pt(track.x, cy),
                    pt(track.right(), cy),
                    self.brush(tr_col),
                    1.1,
                    None,
                );
                let tk_br = self.brush(rgb_a(c1, 0.36));
                let ticks = 12usize;
                for i in 0..=ticks {
                    let x = track.x + bar_w * (i as f32 / ticks as f32);
                    let th = if i % 3 == 0 { 2.2 } else { 1.3 };
                    self.d2d_ctx.DrawLine(pt(x, cy - th), pt(x, cy + th), tk_br, 0.75, None);
                }
                if ratio > 0.002 {
                    self.d2d_ctx.DrawLine(
                        pt(track.x, cy),
                        pt(tx, cy),
                        self.brush(rgb_a(c1, 0.92)),
                        1.5,
                        None,
                    );
                }
                // Retro radio tuning needle
                self.d2d_ctx.FillRectangle(
                    &d2d_rect(RectF::new(tx - 0.85, cy - 2.6, 1.7, 5.2)),
                    self.brush(rgb_a(c2, 0.98)),
                );
            }
            ProgressStyle::AeroGloss => {
                let rr = rounded_rect(track, bar_h * 0.5);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.95) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.98) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, bar_h * 0.5), &lin);
                    }
                    // Signature Aero top-half white gloss highlight
                    let gloss = RectF::new(fill.x + 0.8, fill.y + 0.3, (fill.w - 1.6).max(1.0), bar_h * 0.45);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(gloss, gloss.h * 0.5),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.55)),
                    );
                }
                self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgba(1.0, 1.0, 1.0, 0.36)), 0.6, None);
            }
            ProgressStyle::WaVoiceWave => {
                // Iconic mini WhatsApp voice-note waveform bars
                let count = match ui.cfg.pill_size {
                    PillSize::Nano => 22usize,
                    PillSize::Mini => 28usize,
                    PillSize::Normal => 32usize,
                    PillSize::Large => 40usize,
                };
                let step = bar_w / count as f32;
                let bw = (step * 0.52).clamp(1.2, 2.0);
                let played_br = self.brush(rgb_a(c1, 0.95));
                let unplayed_br = self.brush(tr_col);
                for i in 0..count {
                    let u = i as f32 / (count as f32 - 1.0);
                    let pat = (0.38
                        + 0.42 * ((i as f32 * 1.7 + 0.5).sin().abs())
                        + 0.20 * ((i as f32 * 3.1).cos().abs()))
                    .clamp(0.32, 1.0);
                    let bh = (bar_h * 1.55 * pat).clamp(1.4, 4.2);
                    let bx = track.x + i as f32 * step;
                    let br = if u <= ratio { played_br } else { unplayed_br };
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(bx, cy - bh * 0.5, bw, bh), bw * 0.5),
                        br,
                    );
                }
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.9, radiusY: 1.9 },
                    self.brush(rgb_a(c2, 0.98)),
                );
            }
            ProgressStyle::YtRedBar => {
                self.d2d_ctx.FillRectangle(&d2d_rect(track), self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(1.5), bar_h);
                    self.d2d_ctx.FillRectangle(&d2d_rect(fill), self.brush(rgb_a(c1, 0.98)));
                }
                // Always-visible YouTube Music circular scrub dot
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 2.1, radiusY: 2.1 },
                    self.brush(rgb_a(c1, 1.0)),
                );
            }
            ProgressStyle::OrnateRail => {
                self.d2d_ctx
                    .FillRoundedRectangle(&rounded_rect(track, bar_h * 0.5), self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.95) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.98) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, bar_h * 0.5), &lin);
                    }
                }
                let cap_br = self.brush(rgb_a(c1, 0.78));
                for ex in [track.x, track.right()] {
                    self.fill_triangle(&self.d2d_ctx, pt(ex, cy - 1.5), pt(ex + 1.5, cy), pt(ex, cy + 1.5), cap_br);
                    self.fill_triangle(&self.d2d_ctx, pt(ex, cy - 1.5), pt(ex, cy + 1.5), pt(ex - 1.5, cy), cap_br);
                }
                let d = 2.4f32;
                let gbr = self.brush(rgb_a(c2, 0.99));
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx + d, cy), pt(tx, cy + d), gbr);
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx, cy + d), pt(tx - d, cy), gbr);
            }
            ProgressStyle::ZzzHazard => {
                // Mini ZZZ Combat Decibel Gauge for Pill
                let rr = rounded_rect(track, 1.0);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                // Subtle 33%/66% Decibel tier ticks
                let div_br = self.brush(rgba(1.0, 1.0, 1.0, 0.28));
                for frac in [1.0f32 / 3.0, 2.0f32 / 3.0] {
                    let dx = track.x + bar_w * frac;
                    self.d2d_ctx.DrawLine(pt(dx, track.y + 0.3), pt(dx, track.bottom() - 0.3), div_br, 0.7, None);
                }
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.99) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, 0.8), &lin);
                    } else {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, 0.8), self.brush(rgb_a(c1, 0.98)));
                    }
                    let slant = 2.0f32;
                    let notch_br = self.brush(rgba(0.06, 0.06, 0.07, 0.56));
                    let mut nx = fill.x + 3.0;
                    while nx < fill.right() + slant {
                        let u_lo = ((nx - fill.right()) / slant).max(0.0);
                        let u_hi = ((nx - fill.x) / slant).min(1.0);
                        if u_hi > u_lo + 0.05 {
                            self.d2d_ctx.DrawLine(
                                pt(nx - slant * u_lo, fill.y + bar_h * u_lo),
                                pt(nx - slant * u_hi, fill.y + bar_h * u_hi),
                                notch_br,
                                1.15,
                                None,
                            );
                        }
                        nx += 6.5;
                    }
                }
                self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgba(0.0, 0.0, 0.0, 0.88)), 0.85, None);
                // Slanted kinetic c2 + white core spark tip
                let sl = 1.3f32;
                let pw = 1.5f32;
                let hy = 2.8f32;
                let c2_br = self.brush(rgb_a(c2, 0.99));
                let tl = pt(tx - pw + sl, cy - hy);
                let tr = pt(tx + pw + sl, cy - hy);
                let br = pt(tx + pw - sl, cy + hy);
                let bl = pt(tx - pw - sl, cy + hy);
                self.fill_triangle(&self.d2d_ctx, tl, tr, br, c2_br);
                self.fill_triangle(&self.d2d_ctx, tl, br, bl, c2_br);
                self.d2d_ctx.DrawLine(
                    pt(tx + sl * 0.75, cy - hy + 0.7),
                    pt(tx - sl * 0.75, cy + hy - 0.7),
                    self.brush(rgba(1.0, 1.0, 1.0, 0.92)),
                    0.85,
                    None,
                );
            }
            ProgressStyle::WarpTrail => {
                self.d2d_ctx.DrawLine(
                    pt(track.x, cy + 0.4),
                    pt(track.right(), cy + 0.4),
                    self.brush(rgb_a(c1, 0.34)),
                    0.8,
                    None,
                );
                if ratio > 0.004 {
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.15) },
                        D2D1_GRADIENT_STOP { position: 0.6, color: rgb_a(c2, 0.82) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(track.x, cy), pt(tx, cy), &stops) {
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(track.x, cy),
                            pt(tx, cy - bar_h * 0.6),
                            pt(tx, cy + bar_h * 0.6),
                            &lin,
                        );
                    }
                }
                // Mini Astral 4-point starburst comet head
                let sl = 2.8f32;
                let sbr = self.brush(rgb_a(c1, 0.98));
                self.d2d_ctx.DrawLine(pt(tx - sl, cy), pt(tx + sl, cy), sbr, 1.0, None);
                self.d2d_ctx.DrawLine(pt(tx, cy - sl), pt(tx, cy + sl), sbr, 1.0, None);
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.25, radiusY: 1.25 },
                    self.brush(rgba(1.0, 0.98, 0.92, 0.98)),
                );
            }
            ProgressStyle::DiscordBar => {
                self.d2d_ctx
                    .FillRoundedRectangle(&rounded_rect(track, bar_h * 0.5), self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(fill, bar_h * 0.5),
                        self.brush(rgb_a(c1, 0.96)),
                    );
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.7, radiusY: 1.7 },
                        self.brush(rgba(1.0, 1.0, 1.0, 0.98)),
                    );
                }
            }
            ProgressStyle::XpBar => {
                // Authentic blocky mini Minecraft XP bar
                let xh = bar_h + 0.5;
                let r = RectF::new(track.x, cy - xh * 0.5, bar_w, xh);
                self.d2d_ctx.FillRectangle(&d2d_rect(r), self.brush(tr_col));
                if ratio > 0.002 {
                    let fw = (bar_w * ratio).max(2.0);
                    let fill = RectF::new(r.x, r.y, fw, xh);
                    self.d2d_ctx.FillRectangle(&d2d_rect(fill), self.brush(rgb_a(c1, 0.98)));
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(fill.x, fill.y, fw, 0.9)),
                        self.brush(rgb_a(c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.42), 0.72)),
                    );
                }
                let tick_br = self.brush(rgba(0.04, 0.06, 0.04, 0.65));
                for i in 1..12 {
                    let x = r.x + bar_w * (i as f32 / 12.0);
                    self.d2d_ctx.DrawLine(pt(x, r.y), pt(x, r.bottom()), tick_br, 0.75, None);
                }
                self.d2d_ctx.DrawRectangle(&d2d_rect(r), self.brush(rgba(0.04, 0.06, 0.05, 0.88)), 0.85, None);
                let orb = RectF::new(tx - 1.6, cy - 1.6, 3.2, 3.2);
                self.d2d_ctx.FillRectangle(&d2d_rect(orb), self.brush(rgb_a(c1, 1.0)));
                self.d2d_ctx.DrawRectangle(&d2d_rect(orb), self.brush(rgba(0.04, 0.06, 0.05, 0.90)), 0.7, None);
            }
            ProgressStyle::ArmorPlates => {
                // 3 tactical Warzone armor-plate segments
                let gap = 3.0f32;
                let seg_w = (bar_w - gap * 2.0) / 3.0;
                for i in 0..3 {
                    let sx = track.x + i as f32 * (seg_w + gap);
                    let sr = RectF::new(sx, track.y, seg_w, bar_h);
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(sr, 0.8), self.brush(tr_col));
                    let sf = ((ratio * 3.0) - i as f32).clamp(0.0, 1.0);
                    if sf > 0.005 {
                        let fr = RectF::new(sx, sr.y, seg_w * sf, bar_h);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fr, 0.8), self.brush(rgb_a(c1, 0.98)));
                    }
                }
                self.d2d_ctx.FillRectangle(
                    &d2d_rect(RectF::new(tx - 0.85, cy - 2.3, 1.7, 4.6)),
                    self.brush(rgb_a(c2, 0.98)),
                );
            }
            ProgressStyle::MoodBar => {
                let rr = rounded_rect(track, bar_h * 0.5);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.96) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, bar_h * 0.5), &lin);
                    }
                }
                let dh = 2.6f32;
                let dw = 1.6f32;
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx - dw, cy), pt(tx, cy + dh), self.brush(rgb_a(c1, 1.0)));
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx, cy + dh), pt(tx + dw, cy), self.brush(rgb_a(c2, 1.0)));
            }
            ProgressStyle::ManaBar => {
                let rr = rounded_rect(track, 1.0);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgb_a(c1, 0.48)), 0.65, None);
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.96) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, 0.9), &lin);
                    }
                }
                // Mini golden Mythic winged diamond head
                let d = 2.5f32;
                let gbr = self.brush(rgb_a(c1, 0.99));
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx - d * 0.85, cy), pt(tx, cy + d), gbr);
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx, cy + d), pt(tx + d * 0.85, cy), gbr);
                let id = d * 0.5;
                let cbr = self.brush(rgb_a(c2, 0.98));
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - id), pt(tx - id * 0.8, cy), pt(tx, cy + id), cbr);
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - id), pt(tx, cy + id), pt(tx + id * 0.8, cy), cbr);
            }
            ProgressStyle::VocaloidPitch => {
                // Mini Hatsune Miku Vocaloid piano-roll ribbon + double-diamond playhead
                let rr = rounded_rect(track, bar_h * 0.5);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgb_a(c1, 0.40)), 0.65, None);
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.96) },
                        D2D1_GRADIENT_STOP { position: 0.65, color: rgb_a(c1.lerp(c2, 0.38), 0.98) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, bar_h * 0.5), &lin);
                    }
                    // Tiny piano-roll note highlights along played ribbon
                    let nh = (bar_h * 0.45).max(0.9);
                    let mut nx = fill.x + 2.5;
                    let mut ni = 0usize;
                    while nx + 3.5 < fill.right() - 1.5 {
                        let ny = if ni.is_multiple_of(2) { fill.y + 0.35 } else { fill.bottom() - nh - 0.35 };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(nx, ny, 4.5, nh), nh * 0.5),
                            self.brush(rgba(0.94, 1.0, 1.0, 0.44)),
                        );
                        nx += 8.5;
                        ni += 1;
                    }
                }
                let d = 2.6f32;
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: d + 1.4, radiusY: d + 1.4 },
                    self.brush(rgb_a(c2, 0.32)),
                );
                let mbr = self.brush(rgb_a(c2, 0.99));
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx + d, cy), pt(tx, cy + d), mbr);
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx, cy + d), pt(tx - d, cy), mbr);
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.05, radiusY: 1.05 },
                    self.brush(rgba(0.96, 1.0, 1.0, 0.98)),
                );
            }
            ProgressStyle::UtauWave => {
                // Mini Kasane Teto brass-framed crimson ribbon + pointed drill-cone playhead
                let rr = rounded_rect(track, bar_h * 0.5);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgb_a(c2, 0.52)), 0.75, None);
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.98) },
                        D2D1_GRADIENT_STOP { position: 0.72, color: rgb_a(c1.lerp(c2, 0.28), 0.98) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, bar_h * 0.5), &lin);
                    }
                }
                let d = 2.6f32;
                let base_x = tx - d * 0.8;
                let tip_x = tx + d * 1.4;
                self.fill_triangle(&self.d2d_ctx, pt(base_x, cy - d * 0.9), pt(tip_x, cy), pt(base_x, cy + d * 0.9), self.brush(rgb_a(c1, 0.99)));
                self.d2d_ctx.DrawLine(pt(base_x + 0.3, cy - d * 0.75), pt(base_x + 0.3, cy + d * 0.75), self.brush(rgb_a(c2, 0.98)), 1.0, None);
                self.d2d_ctx.DrawLine(pt(tx, cy - d * 0.5), pt(tx + d * 0.35, cy + d * 0.4), self.brush(rgb_a(c2, 0.98)), 0.95, None);
            }
            ProgressStyle::NeruBeep => {
                // Mini Akita Neru discrete Keitai LCD cell progress meter + amber block cursor
                self.d2d_ctx.FillRectangle(&d2d_rect(track), self.brush(rgba(0.04, 0.05, 0.04, 0.84)));
                self.d2d_ctx.DrawRectangle(&d2d_rect(track), self.brush(rgb_a(c1, 0.52)), 0.7, None);
                let cells = 14usize;
                let gap = 1.4f32;
                let cw = ((bar_w - 2.0 - gap * (cells as f32 - 1.0)) / cells as f32).max(1.5);
                let exact = ratio * cells as f32;
                let act = (exact.floor() as usize).min(cells - 1);
                for i in 0..cells {
                    let cx_c = track.x + 1.0 + i as f32 * (cw + gap);
                    let col = if (i as f32) + 1.0 <= exact {
                        rgb_a(c1, 0.98)
                    } else if i == act && ratio > 0.002 {
                        rgb_a(c2, 0.98)
                    } else {
                        rgb_a(c1, 0.14)
                    };
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(cx_c, track.y + 0.5, cw, (bar_h - 1.0).max(1.2))), self.brush(col));
                }
                self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(tx - 1.1, cy - 2.5, 2.2, 5.0)), self.brush(rgb_a(c2, 0.99)));
            }
            ProgressStyle::JudgmentCut => {
                // Mini Vergil Unsheathing Yamato rail (gold tsuba guard + mirror-steel blade + diagonal Judgment Cut playhead)
                let rr = rounded_rect(track, 1.3);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgb_a(c1, 0.60)), 0.75, None);
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.99) },
                        D2D1_GRADIENT_STOP { position: 0.52, color: rgba(0.88, 0.97, 1.0, 0.99) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, 1.3), &lin);
                    }
                }
                // Mini gold Tsuba vertical crossguard at blade origin
                self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(track.x - 0.8, cy - bar_h * 0.95, 1.6, bar_h * 1.9)), self.brush(rgba(0.94, 0.81, 0.44, 0.96)));
                self.d2d_ctx.DrawLine(pt(tx - 2.8, cy + 3.0), pt(tx + 2.8, cy - 3.0), self.brush(rgb_a(c1, 0.99)), 2.0, Some(&self.round_stroke));
                self.d2d_ctx.DrawLine(pt(tx - 2.0, cy + 2.3), pt(tx + 2.0, cy - 2.3), self.brush(rgba(0.98, 0.99, 1.0, 0.99)), 0.95, Some(&self.round_stroke));
            }
            ProgressStyle::StyleGauge => {
                // Mini Dante gunmetal-framed DSD gauge + crossguard pip + winged fiery diamond playhead
                let rr = rounded_rect(track, 1.5);
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(tr_col));
                self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgba(0.76, 0.78, 0.83, 0.48)), 0.7, None);
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.98) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.99) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, 1.5), &lin);
                    }
                    self.d2d_ctx.DrawLine(pt(fill.x + 1.0, cy), pt(fill.right() - 1.0, cy), self.brush(rgba(1.0, 0.95, 0.78, 0.50)), 0.65, None);
                }
                // Mini gunmetal DSD crossguard hilt pip on left end
                let gm_br = self.brush(rgba(0.80, 0.82, 0.87, 0.90));
                self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(track.x - 0.8, cy - bar_h * 0.85, 1.4, bar_h * 1.7)), gm_br);
                let d = 2.6f32;
                // Side wing fins behind diamond playhead
                self.fill_triangle(&self.d2d_ctx, pt(tx - d * 1.4, cy - 1.4), pt(tx - 0.8, cy), pt(tx - d * 1.4, cy + 1.4), gm_br);
                self.fill_triangle(&self.d2d_ctx, pt(tx + d * 1.4, cy - 1.4), pt(tx + 0.8, cy), pt(tx + d * 1.4, cy + 1.4), gm_br);
                let obr = self.brush(rgb_a(c2, 0.99));
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx + d * 1.15, cy), pt(tx, cy + d), obr);
                self.fill_triangle(&self.d2d_ctx, pt(tx, cy - d), pt(tx, cy + d), pt(tx - d * 1.15, cy), obr);
                self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.0, radiusY: 1.0 }, self.brush(rgba(1.0, 0.96, 0.88, 0.98)));
            }
            ProgressStyle::SmoothGradient => {
                self.d2d_ctx
                    .FillRoundedRectangle(&rounded_rect(track, bar_h * 0.5), self.brush(tr_col));
                if ratio > 0.002 {
                    let fill = RectF::new(track.x, track.y, (bar_w * ratio).max(bar_h), bar_h);
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.94) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.98) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(fill.x, cy), pt(fill.right(), cy), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill, bar_h * 0.5), &lin);
                    }
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 3.0, radiusY: 3.0 },
                        self.brush(rgb_a(c2, 0.30)),
                    );
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.55, radiusY: 1.55 },
                        self.brush(rgba(1.0, 1.0, 1.0, 0.96)),
                    );
                }
            }
        }
    }

}
