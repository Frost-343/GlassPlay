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
    pub(super) unsafe fn draw_bg_stylized(&self, f: &FrameCtx, ui: &UiState, b: BgCtx) {
        let (gx, gw, gh, card_ox) = (f.gx, f.gw, f.gh, f.card_ox);
        let card_gh = gh.min(f.card_h);
        let (op, design, light, tint_on) = (f.op, f.design, f.light, f.tint_on);
        let (c1, c2, ts, outer_rr) = (f.c1, f.c2, f.ts, f.outer_rr);
        let (breath, op_norm, wash_op, glow_op, panel_op, tex_op) =
            (b.breath, b.op_norm, b.wash_op, b.glow_op, b.panel_op, b.tex_op);
        match design.bg {
                BgStyle::CyberHud => {
                    // Deep neon gradient + ambient art halo + subtle CRT/HUD scanlines
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.26 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.5,
                            color: rgb_a(c2, (0.09 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, (0.28 * wash_op * ts).min(0.96)),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Neon radial halo behind album art
                    let halo_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.24 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c2, (0.12 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(halo) = self.create_radial_brush(
                        pt(gx + 46.0, 36.0),
                        115.0,
                        90.0,
                        &halo_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &halo);
                    }
                    // Subtle horizontal scanlines (4px pitch)
                    let scan_br = self.brush(rgba(0.65, 0.78, 1.0, 0.045 * tex_op));
                    let mut sy = 3.0f32;
                    while sy < gh {
                        self.d2d_ctx
                            .DrawLine(pt(gx, sy), pt(gx + gw, sy), scan_br, 1.0, None);
                        sy += 4.0;
                    }
                    // Top technical telemetry scale ticks
                    let tick_br = self.brush(rgb_a(c1, 0.42));
                    let mut tx = gx + 18.0;
                    while tx < gx + gw - 16.0 {
                        self.d2d_ctx.DrawLine(pt(tx, 2.0), pt(tx, 4.0), tick_br, 1.0, None);
                        tx += 12.0;
                    }
                    // Subtle neon PCB circuit traces + 3 vertical telemetry bars on right edge
                    let pcb1_c = rgb_a(c1, 0.18);
                    let pcb2_c = rgb_a(c2, 0.16);
                    let rx = gx + gw;
                    let pcb1 = self.brush(pcb1_c);
                    self.d2d_ctx.DrawLine(pt(rx - 44.0, 12.0), pt(rx - 22.0, 12.0), pcb1, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(rx - 22.0, 12.0), pt(rx - 14.0, 20.0), pcb1, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(rx - 14.0, 20.0), pt(rx - 14.0, (gh * 0.48).max(24.0)), pcb1, 1.0, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rx - 44.0, 12.0), radiusX: 2.0, radiusY: 2.0 }, pcb1);
                    let pcb2 = self.brush(pcb2_c);
                    self.d2d_ctx.DrawLine(pt(rx - 52.0, gh - 12.0), pt(rx - 26.0, gh - 12.0), pcb2, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(rx - 26.0, gh - 12.0), pt(rx - 18.0, gh - 20.0), pcb2, 1.0, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rx - 52.0, gh - 12.0), radiusX: 2.0, radiusY: 2.0 }, pcb2);
                    if gh >= 72.0 {
                        let data_br = self.brush(rgb_a(c1, 0.14));
                        for (col_i, segs) in [3usize, 5, 2].into_iter().enumerate() {
                            let dx = rx - 10.0 - col_i as f32 * 3.8;
                            for s in 0..segs {
                                let dy = 26.0 + s as f32 * 4.5;
                                self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(dx, dy, 1.8, 2.5)), data_br);
                            }
                        }
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        // Cyberdeck terminal display framing Row 1
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.04, 0.05, 0.11, (0.72 * panel_op * va).min(0.95))),
                        );
                        // Subtle inner phosphor sheen across top of display
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.x + 1.5, plaque.y + 1.5, plaque.w - 3.0, 11.0), 2.0),
                            self.brush(rgb_a(c1, 0.06 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.54 * va)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.right() - 18.0, plaque.y + 4.0, 6.0, 2.2)),
                            self.brush(rgb_a(c1, 0.92 * va)),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.right() - 10.0, plaque.y + 4.0, 6.0, 2.2)),
                            self.brush(rgb_a(c2, 0.92 * va)),
                        );
                        // Chamfered tech-deck dock framing Row 3
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.04, 0.05, 0.10, (0.72 * panel_op * va).min(0.95))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c2, 0.40 * va)),
                            1.0,
                            None,
                        );
                        let line_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.68 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.62 * va) },
                        ];
                        if let Ok(lb) = self.create_linear_brush(
                            pt(dock.x + 8.0, dock.y),
                            pt(dock.right() - 8.0, dock.y),
                            &line_stops,
                        ) {
                            self.d2d_ctx.DrawLine(
                                pt(dock.x + 8.0, dock.y + 0.8),
                                pt(dock.right() - 8.0, dock.y + 0.8),
                                &lb,
                                1.1,
                                None,
                            );
                        }
                        let tbr = self.brush(rgb_a(c1, 0.78 * va));
                        self.d2d_ctx.DrawLine(pt(dock.x + 2.0, dock.y + 2.0), pt(dock.x + 8.0, dock.y + 2.0), tbr, 1.2, None);
                        self.d2d_ctx.DrawLine(pt(dock.right() - 8.0, dock.bottom() - 2.0), pt(dock.right() - 2.0, dock.bottom() - 2.0), tbr, 1.2, None);
                    }
                }
                BgStyle::Horizon => {
                    // Warm vertical twilight gradient + glowing top sun arc
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.34 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c1.lerp(c2, 0.5), (0.14 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, (0.26 * wash_op * ts).min(0.96)),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let sun_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, (0.42 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c1, (0.18 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(sun) = self.create_radial_brush(
                        pt(gx + gw * 0.5, 0.0),
                        gw * 0.55,
                        gh * 0.65,
                        &sun_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &sun);
                    }
                    // Truly transparent sliced retro synthwave sun clipped to EllipseGeometry (anchored to Card height)
                    let scx = gx + gw * 0.80;
                    let scy = card_gh * 0.42;
                    let sr = 24.0f32.min(card_gh * 0.38);
                    let sun_rect = RectF::new(scx - sr, scy - sr, sr * 2.0, sr * 2.0);
                    let disc_ell = D2D1_ELLIPSE {
                        point: pt(scx, scy),
                        radiusX: sr,
                        radiusY: sr,
                    };
                    let disc_a = (0.38 * glow_op).min(0.90);
                    let disc_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, disc_a),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c1, disc_a * 0.92),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: if tint_on {
                                rgb_a(c2, disc_a * 0.88)
                            } else {
                                rgba(0.95, 0.25, 0.55, disc_a * 0.88)
                            },
                        },
                    ];
                    if let (Ok(sun_geom), Ok(sun_br)) = (
                        self.d2d_factory.CreateEllipseGeometry(&disc_ell),
                        self.create_linear_brush(
                            pt(scx, scy - sr),
                            pt(scx, scy + sr),
                            &disc_stops,
                        ),
                    ) {
                        if let Ok(mask) = sun_geom.cast::<ID2D1Geometry>() {
                            let mut layer_params = D2D1_LAYER_PARAMETERS1 {
                                contentBounds: d2d_rect(sun_rect),
                                geometricMask: std::mem::ManuallyDrop::new(Some(mask)),
                                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                                maskTransform: Matrix3x2::identity(),
                                opacity: 1.0,
                                opacityBrush: std::mem::ManuallyDrop::new(None),
                                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                            };
                            self.d2d_ctx.PushLayer(&layer_params, None);
                            std::mem::ManuallyDrop::drop(&mut layer_params.geometricMask);
                            // Draw only the sunlit bands so gaps stay 100% transparent
                            let top_h = sr * 1.10;
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(scx - sr - 1.0, scy - sr - 1.0, sr * 2.0 + 2.0, top_h)),
                                &sun_br,
                            );
                            for (y_off, band_h) in [
                                (0.19f32, 0.14f32),
                                (0.41f32, 0.12f32),
                                (0.62f32, 0.10f32),
                                (0.81f32, 0.18f32),
                            ] {
                                self.d2d_ctx.FillRectangle(
                                    &d2d_rect(RectF::new(
                                        scx - sr - 1.0,
                                        scy + sr * y_off,
                                        sr * 2.0 + 2.0,
                                        (sr * band_h).max(1.0),
                                    )),
                                    &sun_br,
                                );
                            }
                            self.d2d_ctx.PopLayer();
                        }
                    }
                    // Perspective neon horizon grid + subtle mountain ridge silhouette (anchored to Card height)
                    let grid_h = if ui.expand_t > 0.25 { 22.0 } else { 10.0 };
                    let gy0 = (card_gh - grid_h).max(card_gh * 0.5);
                    if card_gh >= 72.0 {
                        let mtn_br = self.brush(rgba(0.18, 0.06, 0.16, (0.18 * wash_op).min(0.65)));
                        self.fill_triangle(&self.d2d_ctx, pt(gx + gw * 0.42, gy0), pt(gx + gw * 0.58, gy0 - 16.0), pt(gx + gw * 0.72, gy0), mtn_br);
                        self.fill_triangle(&self.d2d_ctx, pt(gx + gw * 0.64, gy0), pt(gx + gw * 0.79, gy0 - 11.0), pt(gx + gw * 0.94, gy0), mtn_br);
                    }
                    let h_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.42) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.42) },
                    ];
                    if let Ok(hbr) = self.create_linear_brush(pt(gx, gy0), pt(gx + gw, gy0), &h_stops) {
                        self.d2d_ctx.DrawLine(pt(gx, gy0), pt(gx + gw, gy0), &hbr, 1.1, None);
                    }
                    let rbr = self.brush(rgb_a(c1, 0.14 * tex_op));
                    self.d2d_ctx.DrawLine(pt(gx, gy0 + grid_h * 0.38), pt(gx + gw, gy0 + grid_h * 0.38), rbr, 0.8, None);
                    self.d2d_ctx.DrawLine(pt(gx, gy0 + grid_h * 0.72), pt(gx + gw, gy0 + grid_h * 0.72), rbr, 0.8, None);
                    for i in -3..=3 {
                        let top_x = gx + gw * 0.5 + i as f32 * (gw * 0.08);
                        let bot_x = gx + gw * 0.5 + i as f32 * (gw * 0.20);
                        self.d2d_ctx.DrawLine(pt(top_x, gy0), pt(bot_x, card_gh), rbr, 0.8, None);
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 13.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.14, 0.07, 0.11, (0.56 * panel_op * va).min(0.92))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.40 * va)),
                            1.0,
                            None,
                        );
                        // Two tiny solar pips top-right of Row 1 plaque
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 12.0, plaque.y + 8.0), radiusX: 1.5, radiusY: 1.5 },
                            self.brush(rgb_a(c2, 0.88 * va)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 7.0, plaque.y + 8.0), radiusX: 1.5, radiusY: 1.5 },
                            self.brush(rgb_a(c1, 0.86 * va)),
                        );
                        // Row 3 Synthwave Glass Dock
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 16.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.14, 0.06, 0.12, (0.54 * panel_op * va).min(0.92))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c2, 0.34 * va)),
                            1.0,
                            None,
                        );
                        let dt_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.56 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.56 * va) },
                        ];
                        if let Ok(dt) = self.create_linear_brush(
                            pt(dock.x + 12.0, dock.y),
                            pt(dock.right() - 12.0, dock.y),
                            &dt_stops,
                        ) {
                            self.d2d_ctx.DrawLine(
                                pt(dock.x + 12.0, dock.y + 0.8),
                                pt(dock.right() - 12.0, dock.y + 0.8),
                                &dt,
                                1.0,
                                None,
                            );
                        }
                    }
                }
                BgStyle::SilverFiligree => {
                    // Midnight-silver vertical gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.18, 0.22, 0.30, (0.36 * wash_op * ts).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.06, 0.10, (0.46 * wash_op).min(0.95)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Warm golden gaslamp glow behind artwork
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, (0.22 * breath * ts * glow_op).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 44.0, 38.0),
                        105.0,
                        85.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Subtle interlocking Victorian clockwork gears (anchored to Card height)
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let gear_ang = if ui.media.playing { t_now * 0.42 } else { 0.0 };
                    let gears = [
                        (gx + gw - 26.0, card_gh - 20.0, 18.0f32, 10usize, if tint_on { rgb_a(c1, (0.14 * tex_op).min(0.24)) } else { rgba(0.86, 0.90, 0.96, (0.11 * tex_op).min(0.20)) }, gear_ang),
                        (gx + gw - 52.0, card_gh - 10.0, 12.0f32, 8usize, rgb_a(c2, (0.125 * tex_op).min(0.22)), -gear_ang * 1.25 + 0.22),
                        (gx + 22.0, 18.0, 14.0f32, 9usize, rgb_a(c2, (0.075 * tex_op).min(0.14)), gear_ang * 0.85),
                    ];
                    for (gcx, gcy, gr, teeth, gcol, base_rot) in gears {
                        let gbr = self.brush(gcol);
                        let ring = D2D1_ELLIPSE { point: pt(gcx, gcy), radiusX: gr, radiusY: gr };
                        self.d2d_ctx.DrawEllipse(&ring, gbr, 2.0, None);
                        let inner_r = gr * 0.56;
                        let iring = D2D1_ELLIPSE { point: pt(gcx, gcy), radiusX: inner_r, radiusY: inner_r };
                        self.d2d_ctx.DrawEllipse(&iring, gbr, 1.0, None);
                        let hub = D2D1_ELLIPSE { point: pt(gcx, gcy), radiusX: gr * 0.20, radiusY: gr * 0.20 };
                        self.d2d_ctx.FillEllipse(&hub, gbr);
                        for t in 0..teeth {
                            let a = base_rot + t as f32 * (2.0 * PI / teeth as f32);
                            self.d2d_ctx.DrawLine(
                                pt(gcx + a.cos() * (gr - 1.0), gcy + a.sin() * (gr - 1.0)),
                                pt(gcx + a.cos() * (gr + 3.2), gcy + a.sin() * (gr + 3.2)),
                                gbr,
                                2.2,
                                None,
                            );
                        }
                        for sp in 0..4 {
                            let a = base_rot + sp as f32 * (PI * 0.5);
                            self.d2d_ctx.DrawLine(
                                pt(gcx + a.cos() * (gr * 0.20), gcy + a.sin() * (gr * 0.20)),
                                pt(gcx + a.cos() * (gr - 1.0), gcy + a.sin() * (gr - 1.0)),
                                gbr,
                                1.0,
                                None,
                            );
                        }
                    }
                    // Warm brushed brass diagonal glint across top bezel
                    let brass_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.0) },
                        D2D1_GRADIENT_STOP { position: 0.5, color: rgb_a(c2, 0.14 * tex_op) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.95, 0.97, 1.0, 0.0) },
                    ];
                    if let Ok(br_glint) = self.create_linear_brush(pt(gx + 16.0, 0.0), pt(gx + gw - 16.0, 14.0), &brass_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &br_glint);
                    }
                    // Double baroque filigree border
                    let inset = 4.5f32;
                    let inner = RectF::new(
                        gx + inset,
                        inset,
                        (gw - inset * 2.0).max(8.0),
                        (gh - inset * 2.0).max(8.0),
                    );
                    let irr = rounded_rect(inner, (outer_rr.radiusX - 3.5).max(3.0));
                    self.d2d_ctx.DrawRoundedRectangle(
                        &irr,
                        self.brush(rgba(0.86, 0.90, 0.96, 0.30)),
                        0.95,
                        None,
                    );
                    if gh >= 90.0 {
                        let ins2 = 7.5f32;
                        let inner2 = RectF::new(
                            gx + ins2,
                            ins2,
                            (gw - ins2 * 2.0).max(8.0),
                            (gh - ins2 * 2.0).max(8.0),
                        );
                        let irr2 = rounded_rect(inner2, (outer_rr.radiusX - 5.5).max(2.0));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &irr2,
                            self.brush(rgb_a(c2, 0.24)),
                            0.8,
                            None,
                        );
                    }
                    // Top center Victorian crest flourish (diamond + tapering silver wings)
                    let mcx = gx + gw * 0.5;
                    let mcy = 4.5f32;
                    let wing_br = self.brush(rgba(0.88, 0.92, 0.98, 0.48));
                    self.d2d_ctx.DrawLine(pt(mcx - 18.0, mcy), pt(mcx - 5.0, mcy), wing_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(mcx + 5.0, mcy), pt(mcx + 18.0, mcy), wing_br, 1.0, None);
                    let crest_br = self.brush(rgb_a(c2, 0.86));
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, mcy - 2.6), pt(mcx + 3.4, mcy), pt(mcx, mcy + 2.6), crest_br);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, mcy - 2.6), pt(mcx, mcy + 2.6), pt(mcx - 3.4, mcy), crest_br);
                    // Ornate 4-corner Victorian rosettes (corner-radius-safe placement)
                    if gh >= 44.0 {
                        let d_col = rgb_a(c2, 0.82);
                        let p_col = rgba(0.95, 0.97, 1.0, 0.90);
                        let dr = 3.2f32;
                        let r_off = (irr.radiusX * 0.40).max(4.0);
                        let corners = [
                            (inner.x + r_off, inner.y + r_off, 1.0, 1.0),
                            (inner.right() - r_off, inner.y + r_off, -1.0, 1.0),
                            (inner.x + r_off, inner.bottom() - r_off, 1.0, -1.0),
                            (inner.right() - r_off, inner.bottom() - r_off, -1.0, -1.0),
                        ];
                        for (dx, dy, sx, sy) in corners {
                            let dbr = self.brush(d_col);
                            self.d2d_ctx.DrawLine(pt(dx, dy - dr), pt(dx + dr, dy), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx + dr, dy), pt(dx, dy + dr), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx, dy + dr), pt(dx - dr, dy), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx - dr, dy), pt(dx, dy - dr), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx + sx * dr, dy + sy * dr), pt(dx + sx * (dr + 3.2), dy + sy * (dr + 3.2)), dbr, 0.85, None);
                            let pearl = D2D1_ELLIPSE { point: pt(dx, dy), radiusX: 1.0, radiusY: 1.0 };
                            self.d2d_ctx.FillEllipse(&pearl, self.brush(p_col));
                        }
                    }
                    // Case-file velvet nameplate plaque framing Row 1 & Victorian Row 3 dock when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.05, 0.07, 0.13, (0.62 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.86, 0.90, 0.96, 0.36 * va)),
                            0.95,
                            None,
                        );
                        let gdbr = self.brush(rgb_a(c2, 0.85 * va));
                        let py_mid = plaque.y + plaque.h * 0.5;
                        for px in [plaque.x, plaque.right()] {
                            self.fill_triangle(&self.d2d_ctx, pt(px, py_mid - 2.4), pt(px + 2.4, py_mid), pt(px, py_mid + 2.4), gdbr);
                            self.fill_triangle(&self.d2d_ctx, pt(px, py_mid - 2.4), pt(px, py_mid + 2.4), pt(px - 2.4, py_mid), gdbr);
                        }
                        // Victorian Row 3 console dock matching Astral/Mythic symmetry
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 7.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.05, 0.07, 0.13, (0.62 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.86, 0.90, 0.96, 0.34 * va)),
                            0.95,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 12.0, dock.y + 0.8),
                            pt(dock.right() - 12.0, dock.y + 0.8),
                            self.brush(rgb_a(c2, 0.52 * va)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::ZzzStreet => {
                    // Asphalt dark gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.14, 0.14, 0.15, (0.34 * wash_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.05, 0.06, (0.48 * wash_op).min(0.96)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Subtle CRT horizontal scanlines every 4px
                    let scan_br = self.brush(rgba(1.0, 1.0, 1.0, 0.028 * tex_op));
                    let mut sy = 4.0f32;
                    while sy < gh {
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(gx + 2.0, sy, (gw - 4.0).max(2.0), 1.0)),
                            scan_br,
                        );
                        sy += 4.0;
                    }
                    // 45° ZZZ comic halftone dot clusters in bottom-left & top-right corners
                    {
                        let ht_c1 = self.brush(rgb_a(c1, 0.08 * tex_op));
                        let ht_wh = self.brush(rgba(1.0, 1.0, 1.0, 0.045 * tex_op));
                        let step = 6.2f32;
                        for r in 0..4 {
                            let cnt = 4 - r;
                            for c_i in 0..cnt {
                                // Bottom-left cluster
                                let lx = gx + 10.0 + c_i as f32 * step + (r as f32 * 0.5 * step);
                                let ly = gh - 10.0 - r as f32 * step * 0.85;
                                let rad = (1.55 - (r + c_i) as f32 * 0.16).max(0.65);
                                self.d2d_ctx.FillEllipse(
                                    &D2D1_ELLIPSE { point: pt(lx, ly), radiusX: rad, radiusY: rad },
                                    if (r + c_i) % 2 == 0 { ht_c1 } else { ht_wh },
                                );
                                // Top-right cluster
                                let rx = gx + gw - 10.0 - c_i as f32 * step - (r as f32 * 0.5 * step);
                                let ry = 13.0 + r as f32 * step * 0.85;
                                self.d2d_ctx.FillEllipse(
                                    &D2D1_ELLIPSE { point: pt(rx, ry), radiusX: rad, radiusY: rad },
                                    if (r + c_i) % 2 == 0 { ht_c1 } else { ht_wh },
                                );
                            }
                        }
                    }
                    // Bold top caution-tape banner (animated scrolling acid-lime hazard stripes + orange line)
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();
                    let tape_shift = if ui.media.playing { (t_now * 14.0) % 11.0 } else { 0.0 };
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx, 0.0, gw, 6.0)),
                        self.brush(rgba(0.03, 0.03, 0.04, (0.92 * panel_op).min(0.97))),
                    );
                    let tape_br = self.brush(rgb_a(c1, 0.86));
                    let mut tx = gx - 15.0 + tape_shift;
                    while tx < gx + gw + 11.0 {
                        self.d2d_ctx.DrawLine(pt(tx + 4.0, 0.0), pt(tx, 6.0), tape_br, 3.6, None);
                        tx += 11.0;
                    }
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx, 6.0, gw, 1.5)),
                        self.brush(rgb_a(c2, 0.94)),
                    );
                    // 4 industrial corner bolts with Phillips screw slots (+) — corner-radius-safe inset
                    let bx_in = (f.corner_r * 0.62).max(10.0);
                    let by_bot = (f.corner_r * 0.58).max(9.5);
                    let bolts = [
                        (gx + bx_in, 13.5),
                        (gx + gw - bx_in, 13.5),
                        (gx + bx_in, gh - by_bot),
                        (gx + gw - bx_in, gh - by_bot),
                    ];
                    let bolt_c = rgba(0.18, 0.19, 0.21, 0.94);
                    let rim_c = rgba(0.0, 0.0, 0.0, 0.78);
                    let slot_c = rgb_a(c1, 0.88);
                    for (bx, by) in bolts {
                        let b = D2D1_ELLIPSE { point: pt(bx, by), radiusX: 2.8, radiusY: 2.8 };
                        self.d2d_ctx.FillEllipse(&b, self.brush(bolt_c));
                        self.d2d_ctx.DrawEllipse(&b, self.brush(rim_c), 0.7, None);
                        let sbr = self.brush(slot_c);
                        self.d2d_ctx.DrawLine(pt(bx - 1.5, by), pt(bx + 1.5, by), sbr, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(bx, by - 1.5), pt(bx, by + 1.5), sbr, 0.85, None);
                    }
                    // Recessed CRT monitor screen framing Row 1 & street-punk bottom control deck when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        // Subtle 3×2 HDD TV-Array watermark on right background
                        let tv_w = 11.5f32;
                        let tv_h = 8.0f32;
                        let tv_gap = 2.5f32;
                        let tv_x0 = card_ox + f.card_w - 50.0;
                        let tv_y0 = (f.plaque_rect.bottom() + 4.0).min(f.dock_y - 24.0);
                        if tv_y0 > 20.0 {
                            let tv_base = rgba(0.95, 0.95, 0.98, 0.06 * tex_op * ba);
                            let tv_c1 = rgb_a(c1, 0.11 * tex_op * ba);
                            let tv_c2 = rgb_a(c2, 0.11 * tex_op * ba);
                            for row in 0..2 {
                                for col in 0..3 {
                                    let idx = row * 3 + col;
                                    let tx0 = tv_x0 + col as f32 * (tv_w + tv_gap);
                                    let ty0 = tv_y0 + row as f32 * (tv_h + tv_gap);
                                    let trr = rounded_rect(RectF::new(tx0, ty0, tv_w, tv_h), 1.6);
                                    let tc = if idx == 1 { tv_c1 } else if idx == 5 { tv_c2 } else { tv_base };
                                    self.d2d_ctx.DrawRoundedRectangle(&trr, self.brush(tc), 0.9, None);
                                    if idx == 1 || idx == 5 {
                                        self.d2d_ctx.FillRoundedRectangle(
                                            &rounded_rect(RectF::new(tx0 + 1.8, ty0 + 1.8, tv_w - 3.6, tv_h - 3.6), 1.0),
                                            self.brush(rgb_a(if idx == 1 { c1 } else { c2 }, 0.06 * tex_op * ba)),
                                        );
                                    }
                                }
                            }
                        }

                        // Row 1 Random Play CRT Monitor Plaque with jet-black comic hard-shadow
                        let crt = f.plaque_rect;
                        let crr = rounded_rect(crt, 5.0);
                        let crt_sh = rounded_rect(RectF::new(crt.x + 2.5, crt.y + 2.5, crt.w, crt.h), 5.0);
                        self.d2d_ctx.FillRoundedRectangle(&crt_sh, self.brush(rgba(0.0, 0.0, 0.0, 0.72 * ba)));
                        self.d2d_ctx.FillRoundedRectangle(
                            &crr,
                            self.brush(rgba(0.03, 0.03, 0.04, (0.84 * panel_op * ba).min(0.96))),
                        );
                        // Inner phosphor top sheen (follows cover tint & pulses on bass hits)
                        let phosphor_boost = 0.06 + (0.09 * ui.audio_beat * ui.reactive_intensity()).min(0.14);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(crt.x + 1.5, crt.y + 1.5, crt.w - 3.0, 13.0), 3.5),
                            self.brush(rgb_a(c1, phosphor_boost * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &crr,
                            self.brush(rgb_a(c1, 0.84 * ba)),
                            1.4,
                            None,
                        );
                        // 3 staggered VHS signal bars (▎▌▊) left of REC ● LED
                        let vhs_br = self.brush(rgb_a(c1, 0.72 * ba));
                        for i in 0..3 {
                            let bh = 2.6 + i as f32 * 1.6;
                            let bx = crt.right() - 21.0 + i as f32 * 3.0;
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(bx, crt.y + 9.4 - bh, 1.8, bh)),
                                vhs_br,
                            );
                        }
                        // Blinking orange REC status LED with soft halo top-right of CRT screen
                        let rec_on = !ui.media.playing || ((t_now * 2.1).sin() > -0.25);
                        let rec_a = if rec_on { 0.96 } else { 0.26 };
                        if rec_on {
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(crt.right() - 7.0, crt.y + 7.0), radiusX: 4.2, radiusY: 4.2 },
                                self.brush(rgb_a(c2, 0.26 * ba)),
                            );
                        }
                        let rec = D2D1_ELLIPSE { point: pt(crt.right() - 7.0, crt.y + 7.0), radiusX: 2.0, radiusY: 2.0 };
                        self.d2d_ctx.FillEllipse(&rec, self.brush(rgb_a(c2, rec_a * ba)));

                        // Eous / Bangboo #01 CRT Badge in safe top-right pocket (mirrors Mythic minimap)
                        let mx = card_ox + f.card_w - 71.0;
                        let my = 42.0f32;
                        let ms = 25.0f32;
                        let bsh = rounded_rect(RectF::new(mx + 1.5, my + 1.5, ms, ms), 5.0);
                        let brect = RectF::new(mx, my, ms, ms);
                        let brr_b = rounded_rect(brect, 5.0);
                        self.d2d_ctx.FillRoundedRectangle(&bsh, self.brush(rgba(0.0, 0.0, 0.0, 0.72 * ba)));
                        self.d2d_ctx.FillRoundedRectangle(&brr_b, self.brush(rgba(0.04, 0.04, 0.06, 0.92 * ba)));
                        self.d2d_ctx.DrawRoundedRectangle(&brr_b, self.brush(rgb_a(c1, 0.80 * ba)), 1.15, None);
                        // Tilted black rabbit ears with acid-lime inner accents
                        let ear_bg = self.brush(rgba(0.09, 0.09, 0.11, 0.98 * ba));
                        let ear_in = self.brush(rgb_a(c1, 0.85 * ba));
                        let bcx = mx + ms * 0.5;
                        let bcy = my + ms * 0.58;
                        self.fill_triangle(&self.d2d_ctx, pt(bcx - 7.0, bcy - 2.0), pt(bcx - 9.5, my + 3.0), pt(bcx - 2.0, bcy - 4.0), ear_bg);
                        self.fill_triangle(&self.d2d_ctx, pt(bcx + 7.0, bcy - 2.0), pt(bcx + 9.5, my + 3.0), pt(bcx + 2.0, bcy - 4.0), ear_bg);
                        self.fill_triangle(&self.d2d_ctx, pt(bcx - 6.0, bcy - 3.0), pt(bcx - 7.8, my + 5.2), pt(bcx - 3.6, bcy - 4.4), ear_in);
                        self.fill_triangle(&self.d2d_ctx, pt(bcx + 6.0, bcy - 3.0), pt(bcx + 7.8, my + 5.2), pt(bcx + 3.6, bcy - 4.4), ear_in);
                        // Black Bangboo head visor ellipse + bold orange scarf/collar band
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(bcx, bcy), radiusX: 7.4, radiusY: 5.8 },
                            self.brush(rgba(0.02, 0.02, 0.03, 0.98 * ba)),
                        );
                        self.d2d_ctx.DrawEllipse(
                            &D2D1_ELLIPSE { point: pt(bcx, bcy), radiusX: 7.4, radiusY: 5.8 },
                            self.brush(rgba(0.28, 0.30, 0.34, 0.72 * ba)),
                            0.8,
                            None,
                        );
                        // 2 glowing c1 CRT eyes with crisp white glint
                        let eye_br = self.brush(rgb_a(c1, 0.98 * ba));
                        let glint_br = self.brush(rgba(1.0, 1.0, 1.0, 0.92 * ba));
                        for ex_off in [-3.1f32, 3.1f32] {
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(bcx + ex_off, bcy - 0.6), radiusX: 1.7, radiusY: 2.1 },
                                eye_br,
                            );
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(bcx + ex_off - 0.5, bcy - 1.3), radiusX: 0.6, radiusY: 0.6 },
                                glint_br,
                            );
                        }
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(bcx - 7.8, my + ms - 6.2, 15.6, 3.8), 1.6),
                            self.brush(rgb_a(c2, 0.96 * ba)),
                        );

                        // Row 3 Street-Punk Control Deck with hard-shadow & decibel scale micro-ticks
                        let bar = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let brr = rounded_rect(bar, 8.0);
                        let bar_sh = rounded_rect(RectF::new(bar.x + 2.5, bar.y + 2.5, bar.w, bar.h), 8.0);
                        self.d2d_ctx.FillRoundedRectangle(&bar_sh, self.brush(rgba(0.0, 0.0, 0.0, 0.72 * ba)));
                        self.d2d_ctx.FillRoundedRectangle(
                            &brr,
                            self.brush(rgba(0.09, 0.09, 0.10, (0.88 * panel_op * ba).min(0.96))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &brr,
                            self.brush(rgb_a(c1, 0.74 * ba)),
                            1.5,
                            None,
                        );
                        // Top decibel scale micro-ticks along dock upper rim
                        let db_br = self.brush(rgb_a(c1, 0.38 * ba));
                        let mut dx = bar.x + 14.0;
                        let mut di = 0u32;
                        while dx < bar.right() - 14.0 {
                            let th = if di % 4 == 0 { 3.2 } else { 1.8 };
                            self.d2d_ctx.DrawLine(pt(dx, bar.y + 1.5), pt(dx, bar.y + 1.5 + th), db_br, 0.9, None);
                            dx += 10.0;
                            di += 1;
                        }
                        // Subtle top metallic bevel inside dock
                        self.d2d_ctx.DrawLine(
                            pt(bar.x + 10.0, bar.y + 1.0),
                            pt(bar.right() - 10.0, bar.y + 1.0),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.12 * ba)),
                            0.9,
                            None,
                        );
                        // 3 bold slanted orange chevron slashes (///) near bottom-right
                        let sl_br = self.brush(rgb_a(c2, 0.90 * ba));
                        for i in 0..3 {
                            let sx = bar.right() - 28.0 + i as f32 * 7.5;
                            self.d2d_ctx.DrawLine(
                                pt(sx + 4.0, bar.bottom() - 12.0),
                                pt(sx, bar.bottom() - 3.0),
                                sl_br,
                                2.4,
                                None,
                            );
                        }
                    }
                }
                BgStyle::AstralExpress => {
                    // Deep nebula vertical gradient (tints fully when cover tint is ON)
                    let stops = if tint_on {
                        [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: rgb_a(c1, (0.24 * wash_op * ts).min(0.95)),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgb_a(f.pal.base_rgb, (0.50 * wash_op).min(0.95)),
                            },
                        ]
                    } else {
                        [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: rgba(0.08, 0.14, 0.28, (0.42 * wash_op * ts).min(0.95)),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgba(0.03, 0.05, 0.12, (0.50 * wash_op).min(0.95)),
                            },
                        ]
                    };
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Cyan/gold radial warp glow behind artwork
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, (0.24 * breath * ts * glow_op).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c1, (0.12 * breath * ts * glow_op).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 52.0, 36.0),
                        120.0,
                        95.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Sweeping celestial astrolabe orbit arcs (anchored to Card height so Settings stays clean)
                    let gold_arc = D2D1_ELLIPSE {
                        point: pt(gx + gw * 0.82, card_gh * 0.35),
                        radiusX: gw * 0.48,
                        radiusY: card_gh * 0.85,
                    };
                    self.d2d_ctx.DrawEllipse(&gold_arc, self.brush(rgb_a(c1, 0.18)), 1.0, None);
                    let cyan_arc = D2D1_ELLIPSE {
                        point: pt(gx + gw * 0.68, card_gh * 0.88),
                        radiusX: gw * 0.55,
                        radiusY: card_gh * 0.72,
                    };
                    self.d2d_ctx.DrawEllipse(&cyan_arc, self.brush(rgb_a(c2, 0.15)), 0.9, None);
                    // Glowing golden orbital bead on the gold arc
                    let bead_a = -2.2f32;
                    let bead = D2D1_ELLIPSE {
                        point: pt(
                            gold_arc.point.x + bead_a.cos() * gold_arc.radiusX,
                            gold_arc.point.y + bead_a.sin() * gold_arc.radiusY,
                        ),
                        radiusX: 2.0,
                        radiusY: 2.0,
                    };
                    self.d2d_ctx.FillEllipse(&bead, self.brush(rgb_a(c1, 0.92)));
                    // Constellation network in upper-right sky
                    let nodes = [
                        pt(gx + gw * 0.64, (card_gh * 0.22).max(8.0)),
                        pt(gx + gw * 0.72, (card_gh * 0.14).max(6.0)),
                        pt(gx + gw * 0.81, (card_gh * 0.26).max(10.0)),
                        pt(gx + gw * 0.88, (card_gh * 0.18).max(7.0)),
                        pt(gx + gw * 0.93, (card_gh * 0.34).max(13.0)),
                    ];
                    let net_br = self.brush(rgb_a(c2, 0.18));
                    for w in nodes.windows(2) {
                        self.d2d_ctx.DrawLine(w[0], w[1], net_br, 0.7, None);
                    }
                    let star_br = self.brush(rgba(0.96, 0.98, 1.0, 0.55));
                    for n in nodes {
                        let d = D2D1_ELLIPSE { point: n, radiusX: 1.2, radiusY: 1.2 };
                        self.d2d_ctx.FillEllipse(&d, star_br);
                    }
                    // 3 sleek 4-point tapered Honkai starbursts (✦)
                    let sparkles = [
                        (gx + gw * 0.74, 18.0f32.min(card_gh * 0.34), 5.2f32, c1),
                        (gx + gw * 0.89, 26.0f32.min(card_gh * 0.62), 4.0f32, c2),
                        (gx + gw * 0.60, (card_gh - 20.0).max(12.0), 3.6f32, c1),
                    ];
                    for (sx, sy, len, col) in sparkles {
                        let sbr = self.brush(rgb_a(col, 0.82));
                        let tw = len * 0.24;
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx + tw, sy), pt(sx, sy + len), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx, sy + len), pt(sx - tw, sy), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx, sy - tw), pt(sx + len, sy), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx + len, sy), pt(sx, sy + tw), sbr);
                        let core = D2D1_ELLIPSE { point: pt(sx, sy), radiusX: 1.2, radiusY: 1.2 };
                        self.d2d_ctx.FillEllipse(&core, self.brush(rgba(1.0, 0.98, 0.92, 0.95)));
                    }
                    // Astral Express golden ticket rails with diamond end nodes (corner-radius-safe!)
                    let trim_br = self.brush(rgb_a(c1, 0.48));
                    let rail_pad = (f.corner_r + 4.0).max(20.0);
                    let rail_l = gx + rail_pad;
                    let rail_r = (gx + gw - rail_pad).max(rail_l + 8.0);
                    for ry in [2.0f32, gh - 2.5] {
                        self.d2d_ctx.DrawLine(pt(rail_l, ry), pt(rail_r, ry), trim_br, 1.1, None);
                        for rx in [rail_l, rail_r] {
                            self.fill_triangle(&self.d2d_ctx, pt(rx, ry - 2.0), pt(rx + 2.0, ry), pt(rx, ry + 2.0), trim_br);
                            self.fill_triangle(&self.d2d_ctx, pt(rx, ry - 2.0), pt(rx, ry + 2.0), pt(rx - 2.0, ry), trim_br);
                        }
                    }
                    // Golden boarding-pass ticket display plaque + Starlight cabin console dock when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.04, 0.07, 0.16, (0.66 * panel_op * va).min(0.95))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.46 * va)),
                            1.0,
                            None,
                        );
                        // Astral Express livery bar on left edge of ticket (follows cover tint)
                        let livery_col = if tint_on {
                            rgb_a(c2, 0.92 * va)
                        } else {
                            rgba(0.85, 0.23, 0.31, 0.92 * va)
                        };
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 5.0, 2.5, plaque.h - 10.0)),
                            self.brush(livery_col),
                        );
                        // Semicircular boarding-pass ticket punch notches on left/right mid-edges
                        let notch_y = plaque.y + plaque.h * 0.5;
                        for nx in [plaque.x, plaque.right()] {
                            let nell = D2D1_ELLIPSE { point: pt(nx, notch_y), radiusX: 3.4, radiusY: 3.4 };
                            self.d2d_ctx.FillEllipse(&nell, self.brush(rgba(0.04, 0.06, 0.14, (0.92 * panel_op * va).min(0.96))));
                            self.d2d_ctx.DrawEllipse(&nell, self.brush(rgb_a(c1, 0.48 * va)), 0.9, None);
                        }
                        let ct_br = self.brush(rgb_a(c2, 0.58 * va));
                        let cl = 5.0f32;
                        self.d2d_ctx.DrawLine(pt(plaque.x + 2.0, plaque.y + 2.0), pt(plaque.x + 2.0 + cl, plaque.y + 2.0), ct_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(plaque.x + 2.0, plaque.y + 2.0), pt(plaque.x + 2.0, plaque.y + 2.0 + cl), ct_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(plaque.right() - 2.0, plaque.bottom() - 2.0), pt(plaque.right() - 2.0 - cl, plaque.bottom() - 2.0), ct_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(plaque.right() - 2.0, plaque.bottom() - 2.0), pt(plaque.right() - 2.0, plaque.bottom() - 2.0 - cl), ct_br, 1.0, None);
                        // Tiny golden 4-point star top-right of plaque
                        let sx = plaque.right() - 8.0;
                        let sy = plaque.y + 8.0;
                        let sl = 3.6f32;
                        let stbr = self.brush(rgb_a(c1, 0.90 * va));
                        self.d2d_ctx.DrawLine(pt(sx - sl, sy), pt(sx + sl, sy), stbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(sx, sy - sl), pt(sx, sy + sl), stbr, 1.0, None);

                        // Starlight cabin console dock framing Row 3
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.05, 0.08, 0.19, (0.68 * panel_op * va).min(0.95))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c1, 0.30 * va)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 10.0, dock.y + 0.8),
                            pt(dock.right() - 10.0, dock.y + 0.8),
                            self.brush(rgb_a(c2, 0.42 * va)),
                            1.0,
                            None,
                        );
                    }
                }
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
            _ => {}
        }
    }
}
