#[allow(unused_imports)]
use super::super::primitives::{d2d_rect, pt, rgb_a, rgba, rgba_arr, rounded_rect};
use super::super::{FrameCtx, GlassRenderer};
use super::BgCtx;
use crate::theme::BgStyle;
#[allow(unused_imports)]
use crate::ui_layout::{lerp, smoothstep, RectF, UiState, CARD_W};
#[allow(unused_imports)]
use std::f32::consts::PI;
#[allow(unused_imports)]
use windows::core::Interface;
#[allow(unused_imports)]
use windows::Foundation::Numerics::Matrix3x2;
#[allow(unused_imports)]
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
#[allow(unused_imports)]
use windows::Win32::Graphics::Direct2D::{
    ID2D1Geometry, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ELLIPSE, D2D1_LAYER_OPTIONS1_NONE,
    D2D1_LAYER_PARAMETERS1,
};

impl GlassRenderer {
    #[allow(unused_variables)]
    pub(super) unsafe fn draw_bg_classic(&self, f: &FrameCtx, ui: &UiState, b: BgCtx) {
        let (gx, gw, gh, card_ox) = (f.gx, f.gw, f.gh, f.card_ox);
        let card_gh = gh.min(f.card_h);
        let (op, design, light, tint_on) = (f.op, f.design, f.light, f.tint_on);
        let (c1, c2, ts, outer_rr) = (f.c1, f.c2, f.ts, f.outer_rr);
        let (breath, op_norm, wash_op, glow_op, panel_op, tex_op) =
            (b.breath, b.op_norm, b.wash_op, b.glow_op, b.panel_op, b.tex_op);
        let rx_int = ui.reactive_intensity();
        let rx_live = rx_int > 0.0 && ui.media.playing;
        let bass_r = if rx_live { ui.reactive_fx(ui.audio_bass) } else { 0.0 };
        let beat_r = if rx_live { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
        let treb_r = if rx_live { ui.reactive_fx(ui.audio_treble) } else { 0.0 };
        let t_now = ui.anim_epoch.elapsed().as_secs_f32();
        match design.bg {
                BgStyle::Aurora => {
                    let rw = if f.refract_active { 0.50 } else { 1.0 };
                    let alpha_tl = ((if light { 0.26 } else { 0.34 }) * wash_op * ts * rw).min(0.98);
                    let alpha_mid = ((if light { 0.09 } else { 0.14 }) * wash_op * ts * rw).min(0.98);
                    let alpha_br = ((if light { 0.22 } else { 0.28 }) * wash_op * ts * rw).min(0.98);
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, alpha_tl),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.48,
                            color: rgb_a(c1.lerp(c2, 0.5), alpha_mid),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, alpha_br),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let g1_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.34 * breath * ts * glow_op * rw).min(0.98)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(rad1) = self.create_radial_brush(
                        pt(gx + gw * 0.18, gh * 0.30),
                        gw * 0.52,
                        gh * 0.85,
                        &g1_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad1);
                    }
                    let g2_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, (0.28 * breath * ts * glow_op * rw).min(0.98)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(rad2) = self.create_radial_brush(
                        pt(gx + gw * 0.86, gh * 0.78),
                        gw * 0.50,
                        gh * 0.82,
                        &g2_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad2);
                    }
                    // iOS 26 Liquid Glass upper curved specular meniscus
                    let dome_h = (gh * 0.28).max(8.0);
                    let dome_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(
                                1.0,
                                1.0,
                                1.0,
                                (if light { 0.34 } else { 0.12 }) * lerp(0.70, 1.0, op_norm),
                            ),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(1.0, 1.0, 1.0, 0.0),
                        },
                    ];
                    if let Ok(dome) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, dome_h), &dome_stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &dome);
                    }
                    self.d2d_ctx.DrawLine(
                        pt(gx + (outer_rr.radiusX * 0.65).max(8.0), 1.4),
                        pt((gx + gw - (outer_rr.radiusX * 0.65).max(8.0)).max(gx + 10.0), 1.4),
                        self.brush(rgba(
                            1.0,
                            1.0,
                            1.0,
                            ((if light { 0.62 } else { 0.22 }) + 0.12 * treb_r).min(0.88),
                        )),
                        0.8 + 0.35 * treb_r,
                        None,
                    );
                    // Subtle lower caustic bounce
                    let caustic_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, 0.0),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(
                                c2,
                                ((if light { 0.11 } else { 0.14 }) + 0.10 * bass_r) * glow_op * ts,
                            ),
                        },
                    ];
                    if let Ok(caust) =
                        self.create_linear_brush(pt(gx, gh * 0.72), pt(gx, gh), &caustic_stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &caust);
                    }
                    // Delicate drifting liquid-glass light bubbles on right flank when Reactivo is ON
                    if rx_live {
                        for bi in 0..3usize {
                            let bf = bi as f32;
                            let life = (t_now * (0.28 + 0.08 * bf) + bf * 0.33).fract();
                            let bx = gx + gw * (0.76 + 0.075 * bf) + (t_now * 1.9 + bf * 2.1).sin() * 4.0;
                            let by = card_gh * (0.94 - life * 0.86);
                            let rad = 1.2 + 0.55 * bf + 0.7 * beat_r;
                            let ba = ((0.14 + 0.18 * treb_r) * (life * PI).sin()).min(0.32);
                            let bcol = if light {
                                rgba(1.0, 1.0, 1.0, ba * 1.15)
                            } else {
                                rgb_a(if bi % 2 == 0 { c1 } else { c2 }, ba)
                            };
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(bx, by), radiusX: rad, radiusY: rad },
                                self.brush(bcol),
                            );
                        }
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        // Liquid Glass Row 1 plaque
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 14.0);
                        let p_fill = if light {
                            rgba(1.0, 1.0, 1.0, (0.44 * panel_op * va).min(0.92))
                        } else {
                            rgba(1.0, 1.0, 1.0, 0.055 * (0.65 + 0.5 * op_norm) * va)
                        };
                        self.d2d_ctx.FillRoundedRectangle(&prr, self.brush(p_fill));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, if light { 0.52 * va } else { 0.16 * va })),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(plaque.x + 12.0, plaque.y + 0.8),
                            pt(plaque.right() - 12.0, plaque.y + 0.8),
                            self.brush(rgba(
                                1.0,
                                1.0,
                                1.0,
                                ((if light { 0.68 } else { 0.24 }) + 0.18 * beat_r).min(0.92) * va,
                            )),
                            0.8 + 0.3 * beat_r,
                            None,
                        );
                        // Floating Liquid Glass Row 3 dock
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 18.0);
                        let d_fill = if light {
                            rgba(1.0, 1.0, 1.0, (0.48 * panel_op * va).min(0.92))
                        } else {
                            rgba(0.05, 0.06, 0.09, (0.36 * panel_op * va).min(0.88))
                        };
                        self.d2d_ctx.FillRoundedRectangle(&drr, self.brush(d_fill));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgba(1.0, 1.0, 1.0, if light { 0.56 * va } else { 0.14 * va })),
                            0.95,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 16.0, dock.y + 0.8),
                            pt(dock.right() - 16.0, dock.y + 0.8),
                            self.brush(rgba(1.0, 1.0, 1.0, if light { 0.55 * va } else { 0.18 * va })),
                            0.85,
                            None,
                        );
                    }
                }
                BgStyle::Bento => {
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.28 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.5,
                            color: rgb_a(c1.lerp(c2, 0.5), (0.12 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, (0.24 * wash_op * ts).min(0.96)),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let g1_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.28 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(rad1) = self.create_radial_brush(
                        pt(gx + gw * 0.20, gh * 0.28),
                        gw * 0.50,
                        gh * 0.82,
                        &g1_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad1);
                    }
                    let pink_col = if tint_on {
                        rgb_a(c2, (0.22 * breath * ts * glow_op).min(0.96))
                    } else {
                        rgba(0.961, 0.761, 0.906, (0.18 * breath * ts * glow_op).min(0.96))
                    };
                    let pink_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: pink_col,
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(pink_col.r, pink_col.g, pink_col.b, 0.0),
                        },
                    ];
                    if let Ok(rad2) = self.create_radial_brush(
                        pt(gx + gw * 0.84, gh * 0.76),
                        gw * 0.48,
                        gh * 0.80,
                        &pink_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad2);
                    }
                    // Soft frosted top edge sheen
                    let sheen_h = (gh * 0.22).max(6.0);
                    let sheen_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.92, 0.90, 1.0, 0.10 * lerp(0.65, 1.0, op_norm)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.92, 0.90, 1.0, 0.0),
                        },
                    ];
                    if let Ok(sh) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, sheen_h), &sheen_stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &sh);
                    }
                    // 3 Catppuccin pastel macOS dots centered at top with tiny inner specular highlight
                    let dcx = gx + gw * 0.5;
                    let dcy = 6.2f32;
                    let dot_colors = [
                        rgba(0.953, 0.545, 0.659, 0.92), // Red #F38BA8
                        rgba(0.980, 0.702, 0.529, 0.92), // Peach #FAB387
                        rgba(0.651, 0.890, 0.631, 0.92), // Green #A6E3A1
                    ];
                    for (i, dc) in dot_colors.into_iter().enumerate() {
                        let px = dcx + (i as f32 - 1.0) * 7.2;
                        let band = if rx_live {
                            ui.reactive_fx(ui.spec_bands[[0, 3, 6][i]])
                        } else {
                            0.0
                        };
                        let dy = -1.9 * band;
                        let dr = 2.3 + 0.45 * band;
                        let d = D2D1_ELLIPSE {
                            point: pt(px, dcy + dy),
                            radiusX: dr,
                            radiusY: dr,
                        };
                        self.d2d_ctx.FillEllipse(&d, self.brush(dc));
                        let spec = D2D1_ELLIPSE {
                            point: pt(px - 0.6, dcy + dy - 0.6),
                            radiusX: 0.7,
                            radiusY: 0.7,
                        };
                        self.d2d_ctx.FillEllipse(&spec, self.brush(rgba(1.0, 1.0, 1.0, 0.55)));
                    }
                    // Subtle centered pastel accent bar beneath window dots
                    let bar_w = 32.0 + 18.0 * bass_r;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(dcx - bar_w * 0.5, 10.2, bar_w, 1.3), 0.65),
                        self.brush(rgb_a(c1, (0.28 + 0.30 * beat_r).min(0.72))),
                    );
                    if ui.expand_t > 0.15 {
                        let ba = smoothstep(0.15, 0.85, ui.expand_t);
                        // Row 1 Bento sub-card (#181825 translucent)
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 14.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.094, 0.094, 0.145, (0.52 * panel_op * ba).min(0.92))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.30 * ba)),
                            1.0,
                            None,
                        );
                        // Left pastel accent strip
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.x + 1.2, plaque.y + 8.0, 2.4, plaque.h - 16.0), 1.2),
                            self.brush(rgb_a(c1, 0.88 * ba)),
                        );
                        // Two tiny pastel corner pips (Mauve + Pink) top-right
                        let pip_r = 1.5 + 0.55 * beat_r;
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 12.5, plaque.y + 8.0), radiusX: pip_r, radiusY: pip_r },
                            self.brush(rgb_a(c1, (0.82 + 0.16 * beat_r).min(0.99) * ba)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 7.5, plaque.y + 8.0), radiusX: pip_r, radiusY: pip_r },
                            self.brush(rgba(0.961, 0.761, 0.906, (0.86 + 0.13 * treb_r).min(0.99) * ba)),
                        );
                        // Row 3 Cozy Pastel Bento Dock
                        let dock_r = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let dock_rr = rounded_rect(dock_r, 17.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &dock_rr,
                            self.brush(rgba(0.094, 0.094, 0.145, (0.56 * panel_op * ba).min(0.92))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &dock_rr,
                            self.brush(rgb_a(c2, 0.30 * ba)),
                            1.0,
                            None,
                        );
                        let top_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.45 * ba) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.45 * ba) },
                        ];
                        if let Ok(tl) = self.create_linear_brush(
                            pt(dock_r.x + 14.0, dock_r.y),
                            pt(dock_r.right() - 14.0, dock_r.y),
                            &top_stops,
                        ) {
                            self.d2d_ctx.DrawLine(
                                pt(dock_r.x + 14.0, dock_r.y + 0.8),
                                pt(dock_r.right() - 14.0, dock_r.y + 0.8),
                                &tl,
                                1.0,
                                None,
                            );
                        }
                    }
                }
                BgStyle::VinylDeck => {
                    // Studio dark vertical deck + subtle emerald spotlight behind album art
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.22 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.45,
                            color: rgb_a(c2, (0.08 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.02, 0.04, 0.03, (0.35 * wash_op).min(0.96)),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.30 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 42.0, 36.0),
                        115.0,
                        95.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Ghosted vinyl record grooves peeking from right edge (anchored to Card height)
                    let vcx = gx + gw + 8.0;
                    let vcy = card_gh * 0.55;
                    let g_br = self.brush(rgba(1.0, 1.0, 1.0, (0.055 + 0.075 * bass_r) * tex_op));
                    for r in [24.0f32, 34.0, 44.0, 54.0, 64.0] {
                        let ring = D2D1_ELLIPSE { point: pt(vcx, vcy), radiusX: r, radiusY: r };
                        self.d2d_ctx.DrawEllipse(&ring, g_br, 1.0, None);
                    }
                    let sheen_ang = if ui.media.playing {
                        t_now * 0.35
                    } else {
                        -0.65
                    };
                    let (sa, ca) = (sheen_ang.sin(), sheen_ang.cos());
                    let s_br = self.brush(rgba(1.0, 1.0, 1.0, 0.045 * lerp(0.7, 1.0, op_norm)));
                    self.d2d_ctx.DrawLine(
                        pt(vcx - ca * 58.0, vcy - sa * 58.0),
                        pt(vcx + ca * 58.0, vcy + sa * 58.0),
                        s_br,
                        10.0,
                        None,
                    );
                    let lbl_r = 16.0 + 2.2 * beat_r;
                    let lbl_ring = D2D1_ELLIPSE { point: pt(vcx, vcy), radiusX: lbl_r, radiusY: lbl_r };
                    self.d2d_ctx.DrawEllipse(&lbl_ring, self.brush(rgb_a(c1, (0.16 + 0.24 * beat_r).min(0.48))), 1.6 + 0.5 * beat_r, None);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(vcx, vcy), radiusX: 4.0, radiusY: 4.0 },
                        self.brush(rgb_a(c1, (0.24 + 0.24 * beat_r).min(0.58))),
                    );
                    // Crisp vertical Spotify Green active strip on left edge
                    let sh = ((gh * 0.40) * (1.0 + 0.12 * bass_r)).clamp(10.0, (gh - 12.0).max(10.0));
                    let sy = (gh - sh) * 0.5;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(gx + 1.5, sy, 3.0, sh), 1.5),
                        self.brush(rgb_a(c1, 0.88)),
                    );
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        // Sleek dark #141815 Now-Playing Card framing Row 1
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.078, 0.094, 0.082, (0.68 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.26 * va)),
                            1.0,
                            None,
                        );
                        // Emerald vertical accent bar on left edge of Row 1 card
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.x + 1.2, plaque.y + 7.0, 2.4, plaque.h - 14.0), 1.2),
                            self.brush(rgb_a(c1, 0.88 * va)),
                        );
                        // Subtle emerald 3-bar Spotify sound-wave arc lines top-right (animated with FFT when Reactivo is ON)
                        let wbr = self.brush(rgb_a(c1, (0.72 + 0.24 * beat_r).min(0.98) * va));
                        let wx = plaque.right() - 16.0;
                        let wy = plaque.y + 8.0;
                        for (i, base_len) in [10.0f32, 8.0, 6.0].into_iter().enumerate() {
                            let yy = wy + i as f32 * 2.8;
                            let dyn_len = if rx_live {
                                (base_len * (0.65 + 0.65 * ui.reactive_fx(ui.spec_bands[[1, 4, 6][i]]))).clamp(4.0, 11.5)
                            } else {
                                base_len
                            };
                            self.d2d_ctx.DrawLine(
                                pt(wx, yy + 0.6),
                                pt(wx + dyn_len, yy - 0.6),
                                wbr,
                                1.25,
                                Some(&self.round_stroke),
                            );
                        }
                        // Sleek dark #0D120F Studio Player Bar framing Row 3
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 15.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.051, 0.071, 0.059, (0.78 * panel_op * va).min(0.95))),
                        );
                        // Subtle emerald under-glow beneath Play button area
                        let pg_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.14 * glow_op * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                        ];
                        if let Ok(pg) = self.create_radial_brush(
                            pt(dock.x + 68.0, dock.y + dock.h * 0.5),
                            44.0,
                            24.0,
                            &pg_stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&drr, &pg);
                        }
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c1, 0.28 * va)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 12.0, dock.y + 0.8),
                            pt(dock.right() - 12.0, dock.y + 0.8),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.16 * va)),
                            0.85,
                            None,
                        );
                    }
                }
                BgStyle::FrostSlab => {
                    // Matte Scandinavian frosted wash + top frost accent bar + aurora borealis ribbon
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.20 * wash_op * ts).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, (0.16 * wash_op * ts).min(0.95)),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Delicate diagonal Northern Lights aurora ribbon top-right
                    let aur_stops = if tint_on {
                        [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: rgb_a(c1, (0.22 * breath * ts * glow_op).min(0.92)),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 0.5,
                                color: rgb_a(c2, (0.14 * breath * ts * glow_op).min(0.92)),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgb_a(c1, 0.0),
                            },
                        ]
                    } else {
                        [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: rgba(0.533, 0.753, 0.816, (0.18 * breath * ts * glow_op).min(0.92)),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 0.5,
                                color: rgba(0.639, 0.745, 0.549, (0.12 * breath * ts * glow_op).min(0.92)),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgba(0.533, 0.753, 0.816, 0.0),
                            },
                        ]
                    };
                    if let Ok(aur) = self.create_radial_brush(
                        pt(gx + gw * 0.78, gh * 0.14),
                        gw * 0.55,
                        gh * 0.58,
                        &aur_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &aur);
                    }
                    // Top architectural frost accent strip
                    let bar_rect = RectF::new(gx + 14.0, 2.0, (gw - 28.0).max(12.0), 2.5);
                    let bar_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.0),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.5,
                            color: rgb_a(c1, 0.85),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(bbr) = self.create_linear_brush(
                        pt(bar_rect.x, 2.0),
                        pt(bar_rect.right(), 2.0),
                        &bar_stops,
                    ) {
                        self.d2d_ctx
                            .FillRoundedRectangle(&rounded_rect(bar_rect, 1.25), &bbr);
                    }
                    // Geometric Arctic ice-crystal / snowflake prism in bottom-right corner of Card
                    let scx = gx + gw - 24.0;
                    let scy = card_gh - 20.0;
                    let sbr = self.brush(rgb_a(c1, (0.13 + 0.24 * treb_r).min(0.42)));
                    let sf_rot = if ui.media.playing { t_now * 0.25 } else { 0.0 };
                    let hex_r = 6.5f32 + 1.2 * beat_r;
                    for i in 0..6 {
                        let a = sf_rot + i as f32 * (PI / 3.0);
                        let a2 = sf_rot + (i + 1) as f32 * (PI / 3.0);
                        self.d2d_ctx.DrawLine(
                            pt(scx, scy),
                            pt(scx + a.cos() * 15.0, scy + a.sin() * 15.0),
                            sbr,
                            1.0,
                            None,
                        );
                        // Tiny V-branches halfway along spoke
                        let mx = scx + a.cos() * 8.5;
                        let my = scy + a.sin() * 8.5;
                        for off in [-0.55f32, 0.55f32] {
                            let ba = a + off;
                            self.d2d_ctx.DrawLine(
                                pt(mx, my),
                                pt(mx + ba.cos() * 4.5, my + ba.sin() * 4.5),
                                sbr,
                                0.85,
                                None,
                            );
                        }
                        // Inner hexagon ring
                        self.d2d_ctx.DrawLine(
                            pt(scx + a.cos() * hex_r, scy + a.sin() * hex_r),
                            pt(scx + a2.cos() * hex_r, scy + a2.sin() * hex_r),
                            sbr,
                            0.85,
                            None,
                        );
                    }
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(scx, scy), radiusX: 1.6 + 0.8 * beat_r, radiusY: 1.6 + 0.8 * beat_r },
                        self.brush(rgba(0.92, 0.96, 1.0, (0.52 + 0.36 * beat_r).min(0.92))),
                    );
                    // Delicate falling frost snow crystals on right flank when Reactivo is ON
                    if rx_live {
                        for fi in 0..4usize {
                            let ff = fi as f32;
                            let life = (t_now * (0.24 + 0.06 * ff) + ff * 0.27).fract();
                            let fx = gx + gw * (0.68 + 0.08 * ff) + (t_now * 1.4 + ff * 1.7).sin() * 3.5;
                            let fy = card_gh * (0.08 + life * 0.84);
                            let fr = 0.85 + 0.55 * treb_r;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(fx, fy), radiusX: fr, radiusY: fr },
                                self.brush(rgba(0.92, 0.97, 1.0, ((0.20 + 0.28 * treb_r) * (life * PI).sin()).min(0.48))),
                            );
                        }
                    }
                    // Architectural inner frost frame + corner-radius-safe corner notch ticks
                    let ins = 5.0f32;
                    let ifr = RectF::new(gx + ins, ins, (gw - ins * 2.0).max(8.0), (gh - ins * 2.0).max(8.0));
                    let ifr_r = (outer_rr.radiusX - 3.5).max(2.0);
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(ifr, ifr_r),
                        self.brush(rgb_a(c1, 0.20)),
                        0.9,
                        None,
                    );
                    let r_off = (ifr_r * 0.42).max(2.0);
                    let nbr = self.brush(rgb_a(c1, 0.45));
                    for (nx, ny, sx, sy) in [
                        (ifr.x + r_off, ifr.y + r_off, 1.0, 1.0),
                        (ifr.right() - r_off, ifr.y + r_off, -1.0, 1.0),
                        (ifr.x + r_off, ifr.bottom() - r_off, 1.0, -1.0),
                        (ifr.right() - r_off, ifr.bottom() - r_off, -1.0, -1.0),
                    ] {
                        self.d2d_ctx.DrawLine(pt(nx, ny), pt(nx + sx * 4.0, ny), nbr, 1.1, None);
                        self.d2d_ctx.DrawLine(pt(nx, ny), pt(nx, ny + sy * 4.0), nbr, 1.1, None);
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        // Recessed Polar-Night Row 1 data slab with frost left bar
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 5.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.18, 0.20, 0.25, (0.62 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.28 * va)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(plaque.x + 6.0, plaque.y + 0.8),
                            pt(plaque.right() - 6.0, plaque.y + 0.8),
                            self.brush(rgba(0.90, 0.96, 1.0, 0.24 * va)),
                            0.8,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 4.0, 2.5, plaque.h - 8.0)),
                            self.brush(rgb_a(c1, 0.90 * va)),
                        );
                        // Tiny ice diamond badge top-right of Row 1 slab
                        let ix = plaque.right() - 8.0;
                        let iy = plaque.y + 8.0;
                        let idr = 2.6f32 + 0.8 * beat_r;
                        let ibr = self.brush(rgb_a(c1, (0.82 + 0.16 * treb_r).min(0.99) * va));
                        self.fill_triangle(&self.d2d_ctx, pt(ix, iy - idr), pt(ix + idr, iy), pt(ix, iy + idr), ibr);
                        self.fill_triangle(&self.d2d_ctx, pt(ix, iy - idr), pt(ix, iy + idr), pt(ix - idr, iy), ibr);
                        // Frosted Row 3 console tray
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.16, 0.19, 0.24, (0.56 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c1, 0.26 * va)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 8.0, dock.y + 0.8),
                            pt(dock.right() - 8.0, dock.y + 0.8),
                            self.brush(rgba(0.90, 0.96, 1.0, 0.24 * va)),
                            0.8,
                            None,
                        );
                    }
                }
                BgStyle::Stealth => {
                    // Pure OLED pitch-black: smoked glass at low Cristal, zero aurora, ultra-subtle whisper
                    if tint_on {
                        let whisper = [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: rgb_a(c1, (0.08 * glow_op).min(0.45)),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgb_a(c2, 0.0),
                            },
                        ];
                        if let Ok(rad) = self.create_radial_brush(
                            pt(gx + 36.0, 32.0),
                            90.0,
                            80.0,
                            &whisper,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                        }
                    }
                    // Precision top-center monochrome laser telemetry indicator
                    let laser_w = 28.0 + 28.0 * bass_r;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(gx + gw * 0.5 - laser_w * 0.5, 2.2, laser_w, 1.2), 0.6),
                        self.brush(rgba(1.0, 1.0, 1.0, (0.28 + 0.36 * beat_r).min(0.72))),
                    );
                    // Precision monochrome hairline frame + corner-radius-safe registration crosshairs (+)
                    let ins = 5.0f32;
                    let ifr = RectF::new(gx + ins, ins, (gw - ins * 2.0).max(8.0), (gh - ins * 2.0).max(8.0));
                    let ifr_r = (outer_rr.radiusX - 3.0).max(2.0);
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(ifr, ifr_r),
                        self.brush(if tint_on { rgb_a(c1, 0.16) } else { rgba(1.0, 1.0, 1.0, 0.10) }),
                        0.8,
                        None,
                    );
                    let r_off = (ifr_r * 0.42).max(2.5);
                    let cbr = self.brush(if tint_on {
                        rgb_a(c1, (0.45 + 0.32 * beat_r).min(0.84))
                    } else {
                        rgba(1.0, 1.0, 1.0, (0.36 + 0.32 * beat_r).min(0.76))
                    });
                    let cl = 3.2f32 + 1.8 * beat_r;
                    for (px, py) in [
                        (ifr.x + r_off, ifr.y + r_off),
                        (ifr.right() - r_off, ifr.y + r_off),
                        (ifr.x + r_off, ifr.bottom() - r_off),
                        (ifr.right() - r_off, ifr.bottom() - r_off),
                    ] {
                        self.d2d_ctx.DrawLine(pt(px - cl, py), pt(px + cl, py), cbr, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(px, py - cl), pt(px, py + cl), cbr, 0.85, None);
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 4.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.0, 0.0, 0.0, (0.30 * panel_op * va).min(0.85))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.16 * va)),
                            0.85,
                            None,
                        );
                        // Precision 4px corner ticks on Row 1 plaque
                        let tbr = self.brush(rgba(1.0, 1.0, 1.0, 0.38 * va));
                        let tl = 4.0f32;
                        for (px, py, sx, sy) in [
                            (plaque.x, plaque.y, 1.0, 1.0),
                            (plaque.right(), plaque.y, -1.0, 1.0),
                            (plaque.x, plaque.bottom(), 1.0, -1.0),
                            (plaque.right(), plaque.bottom(), -1.0, -1.0),
                        ] {
                            self.d2d_ctx.DrawLine(pt(px, py), pt(px + sx * tl, py), tbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(px, py), pt(px, py + sy * tl), tbr, 1.0, None);
                        }
                        if rx_live && beat_r > 0.35 {
                            let ping_r = 2.6 + 3.2 * beat_r;
                            self.d2d_ctx.DrawEllipse(
                                &D2D1_ELLIPSE { point: pt(plaque.right() - 7.0, plaque.y + 7.0), radiusX: ping_r, radiusY: ping_r },
                                self.brush(rgba(1.0, 1.0, 1.0, (beat_r - 0.28).clamp(0.0, 0.58) * va)),
                                0.8,
                                None,
                            );
                        }
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 7.0, plaque.y + 7.0), radiusX: 1.6, radiusY: 1.6 },
                            self.brush(rgba(1.0, 1.0, 1.0, if ui.media.playing { 0.94 * va } else { 0.28 * va })),
                        );
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 4.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.0, 0.0, 0.0, (0.30 * panel_op * va).min(0.85))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.14 * va)),
                            0.85,
                            None,
                        );
                    }
                }
            _ => {}
        }
    }
}
