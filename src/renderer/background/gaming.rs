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
    pub(super) unsafe fn draw_bg_gaming(&self, f: &FrameCtx, ui: &UiState, b: BgCtx) {
        let (gx, gw, gh, card_ox) = (f.gx, f.gw, f.gh, f.card_ox);
        let card_gh = gh.min(f.card_h);
        let (op, design, light, tint_on) = (f.op, f.design, f.light, f.tint_on);
        let (c1, c2, ts, outer_rr) = (f.c1, f.c2, f.ts, f.outer_rr);
        let (breath, op_norm, wash_op, glow_op, panel_op, tex_op) =
            (b.breath, b.op_norm, b.wash_op, b.glow_op, b.panel_op, b.tex_op);
        match design.bg {
                BgStyle::MinecraftGui => {
                    // Deepslate brick staggered texture below the grass overhang
                    let bw = 16.0f32;
                    let bh = 10.0f32;
                    let b_hi_c = rgba(0.18, 0.21, 0.24, (0.34 * wash_op).min(0.90));
                    let b_lo_c = rgba(0.10, 0.12, 0.15, (0.38 * wash_op).min(0.90));
                    let mortar_c = rgba(0.04, 0.05, 0.06, (0.44 * wash_op).min(0.92));
                    let mut row = 0i32;
                    let mut py = 10.0f32;
                    while py < gh {
                        let off = if row % 2 == 1 { bw * 0.5 } else { 0.0 };
                        let mut px = gx - off;
                        let mut col = 0i32;
                        while px < gx + gw {
                            let x0 = px.max(gx);
                            let x1 = (px + bw - 1.0).min(gx + gw);
                            let y1 = (py + bh - 1.0).min(gh);
                            if x1 > x0 && y1 > py {
                                let bcol = if (row + col) % 2 == 0 { b_hi_c } else { b_lo_c };
                                self.d2d_ctx.FillRectangle(
                                    &d2d_rect(RectF::new(x0, py, x1 - x0, y1 - py)),
                                    self.brush(bcol),
                                );
                            }
                            px += bw;
                            col += 1;
                        }
                        self.d2d_ctx.DrawLine(pt(gx, py + bh - 0.5), pt(gx + gw, py + bh - 0.5), self.brush(mortar_c), 1.0, None);
                        py += bh;
                        row += 1;
                    }
                    // Embedded subtle pixel ore flecks tucked in bottom-right bricks of Card
                    if card_gh >= 46.0 && gw >= 120.0 {
                        let ore_a = 0.62 * lerp(0.70, 1.0, op_norm);
                        let diam_br = self.brush(if tint_on { rgb_a(c2, ore_a) } else { rgba(0.259, 0.839, 0.808, ore_a) });
                        let ox = gx + gw - 26.0;
                        let oy = card_gh - 18.0;
                        for (dx, dy) in [(0.0, 0.0), (3.0, 1.5), (1.0, 3.5)] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(ox + dx, oy + dy, 2.5, 2.5)), diam_br);
                        }
                        let emer_br = self.brush(if tint_on { rgb_a(c1, ore_a) } else { rgba(0.337, 0.808, 0.306, ore_a) });
                        let ex = gx + gw - 44.0;
                        let ey = card_gh - 12.0;
                        for (dx, dy) in [(0.0, 0.0), (3.0, 2.0)] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(ex + dx, ey + dy, 2.5, 2.5)), emer_br);
                        }
                    }
                    // Stepped pixel-art Grass Block overhang along the top edge (re-tints with cover when tint is ON)
                    let grass_op = lerp(0.76, 0.98, op_norm);
                    let t_blend = if tint_on { ui.cfg.tint_level.blend() * 0.88 } else { 0.0 };
                    let g_main_rgb = crate::palette::Rgb::new(0.459, 0.725, 0.282).lerp(c1, t_blend);
                    let g_dark_rgb = crate::palette::Rgb::new(0.361, 0.608, 0.212).lerp(c1.lerp(crate::palette::Rgb::new(0.05, 0.06, 0.08), 0.28), t_blend);
                    let g_hi_rgb = crate::palette::Rgb::new(0.588, 0.824, 0.373).lerp(c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.28), t_blend);
                    let dirt_rgb = crate::palette::Rgb::new(0.478, 0.337, 0.231).lerp(c2.lerp(crate::palette::Rgb::new(0.14, 0.10, 0.08), 0.48), t_blend);
                    let g_main_c = rgb_a(g_main_rgb, grass_op);
                    let g_dark_c = rgb_a(g_dark_rgb, grass_op);
                    let g_hi_c = rgb_a(g_hi_rgb, grass_op);
                    let dirt_c = rgb_a(dirt_rgb, (0.86 * grass_op).min(0.94));
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx, 0.0, gw, 4.5)), self.brush(g_main_c));
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx, 0.0, gw, 1.5)), self.brush(g_hi_c));
                    const OVERHANG: [f32; 10] = [2.5, 5.0, 2.0, 4.0, 6.0, 2.5, 4.5, 1.5, 5.5, 3.0];
                    let col_w = 6.0f32;
                    let mut idx = 0usize;
                    let mut cx_g = gx;
                    while cx_g < gx + gw {
                        let cw = col_w.min(gx + gw - cx_g);
                        let drop = OVERHANG[idx % OVERHANG.len()].min(6.0);
                        let gcol = if idx.is_multiple_of(2) { g_main_c } else { g_dark_c };
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(cx_g, 4.5, cw, drop)), self.brush(gcol));
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(cx_g, 4.5 + drop, cw, 2.0)), self.brush(dirt_c));
                        cx_g += col_w;
                        idx += 1;
                    }
                    // Authentic 3D Minecraft panel frame
                    let hi_c = rgba(0.62, 0.68, 0.66, 0.32);
                    let lo_c = rgba(0.03, 0.04, 0.05, 0.58);
                    let blk_c = rgba(0.04, 0.05, 0.06, (0.76 * lerp(0.65, 1.0, op_norm)).min(0.88));
                    self.d2d_ctx.DrawLine(pt(gx + 1.8, 10.5), pt(gx + 1.8, gh - 1.8), self.brush(hi_c), 1.8, None);
                    let lo = self.brush(lo_c);
                    self.d2d_ctx.DrawLine(pt(gx + 1.8, gh - 2.0), pt(gx + gw - 1.8, gh - 2.0), lo, 2.0, None);
                    self.d2d_ctx.DrawLine(pt(gx + gw - 2.0, 10.5), pt(gx + gw - 2.0, gh - 1.8), lo, 2.0, None);
                    self.d2d_ctx.DrawRectangle(&d2d_rect(RectF::new(gx + 0.75, 0.75, (gw - 1.5).max(2.0), (gh - 1.5).max(2.0))), self.brush(blk_c), 1.5, None);
                    // Expanded Card/Settings: Recessed Deepslate nameplate & Hotbar dock
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        self.d2d_ctx.FillRectangle(&d2d_rect(plaque), self.brush(rgba(0.07, 0.09, 0.11, (0.74 * panel_op * va).min(0.94))));
                        let dk_in_c = rgba(0.04, 0.05, 0.06, 0.84 * va);
                        let lt_in_c = rgba(0.42, 0.48, 0.46, 0.52 * va);
                        let dk_in = self.brush(dk_in_c);
                        self.d2d_ctx.DrawLine(pt(plaque.x, plaque.y + 0.75), pt(plaque.right(), plaque.y + 0.75), dk_in, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(plaque.x + 0.75, plaque.y), pt(plaque.x + 0.75, plaque.bottom()), dk_in, 1.5, None);
                        let lt_in = self.brush(lt_in_c);
                        self.d2d_ctx.DrawLine(pt(plaque.x, plaque.bottom() - 0.6), pt(plaque.right(), plaque.bottom() - 0.6), lt_in, 1.2, None);
                        self.d2d_ctx.DrawLine(pt(plaque.right() - 0.6, plaque.y), pt(plaque.right() - 0.6, plaque.bottom()), lt_in, 1.2, None);
                        // Tiny pixel Note Block eighth-note (♪) at top-right of nameplate
                        let nx = plaque.right() - 10.0;
                        let ny = plaque.y + 6.0;
                        let n_lime = self.brush(rgb_a(c1, 0.92 * va));
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx + 2.0, ny, 2.0, 6.0)), n_lime);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx, ny + 4.0, 2.0, 2.0)), n_lime);
                        let n_cyan = self.brush(rgb_a(c2, 0.92 * va));
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx + 4.0, ny, 2.0, 2.0)), n_cyan);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx, ny + 6.0, 2.0, 2.0)), n_cyan);

                        // Recessed Minecraft Hotbar trough framing Row 3
                        let hotbar = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        self.d2d_ctx.FillRectangle(&d2d_rect(hotbar), self.brush(rgba(0.09, 0.11, 0.14, (0.80 * panel_op * va).min(0.95))));
                        let dk_in = self.brush(dk_in_c);
                        self.d2d_ctx.DrawLine(pt(hotbar.x + 1.0, hotbar.y + 1.0), pt(hotbar.right() - 1.0, hotbar.y + 1.0), dk_in, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(hotbar.x + 1.0, hotbar.y + 1.0), pt(hotbar.x + 1.0, hotbar.bottom() - 1.0), dk_in, 1.5, None);
                        let lt_in = self.brush(lt_in_c);
                        self.d2d_ctx.DrawLine(pt(hotbar.x + 1.0, hotbar.bottom() - 1.0), pt(hotbar.right() - 1.0, hotbar.bottom() - 1.0), lt_in, 1.2, None);
                        self.d2d_ctx.DrawLine(pt(hotbar.right() - 1.0, hotbar.y + 1.0), pt(hotbar.right() - 1.0, hotbar.bottom() - 1.0), lt_in, 1.2, None);
                        self.d2d_ctx.DrawLine(pt(hotbar.x + 8.0, hotbar.y + 2.2), pt(hotbar.right() - 8.0, hotbar.y + 2.2), self.brush(rgb_a(c1, 0.28 * va)), 1.0, None);
                        self.d2d_ctx.DrawRectangle(&d2d_rect(hotbar), self.brush(rgba(0.04, 0.05, 0.06, 0.80 * va)), 1.4, None);
                    }
                }
                BgStyle::TacticalHud => {
                    // Matte tactical dark gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.11, 0.14, 0.12, (0.36 * wash_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.06, 0.05, (0.50 * wash_op).min(0.96)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Faint tactical cross-grid lines every 24px
                    let grid_br = self.brush(rgba(0.65, 0.72, 0.66, 0.04 * tex_op));
                    let mut px = gx + 24.0;
                    while px < gx + gw {
                        self.d2d_ctx.DrawLine(pt(px, 2.0), pt(px, gh - 2.0), grid_br, 1.0, None);
                        px += 24.0;
                    }
                    let mut py = 24.0f32;
                    while py < gh {
                        self.d2d_ctx.DrawLine(pt(gx + 2.0, py), pt(gx + gw - 2.0, py), grid_br, 1.0, None);
                        py += 24.0;
                    }
                    // Top tactical compass bearing strip + glowing amber heading caret
                    let c_mid = gx + gw * 0.5;
                    let tk_br = self.brush(rgba(0.85, 0.90, 0.85, 0.34));
                    let mut c_idx = 0i32;
                    let mut cx_t = gx + 18.0;
                    while cx_t < gx + gw - 18.0 {
                        let th_tick = if c_idx % 3 == 0 { 3.5 } else { 2.0 };
                        self.d2d_ctx.DrawLine(pt(cx_t, 2.0), pt(cx_t, 2.0 + th_tick), tk_br, 0.9, None);
                        cx_t += 9.0;
                        c_idx += 1;
                    }
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(c_mid - 3.2, 2.0),
                        pt(c_mid + 3.2, 2.0),
                        pt(c_mid, 6.2),
                        self.brush(rgb_a(c1, 0.92)),
                    );
                    // Circular UAV radar sweep rings etched bottom-right of Card
                    let rcx = gx + gw - 28.0;
                    let rcy = card_gh - 22.0;
                    let rbr = self.brush(rgb_a(c2, 0.14));
                    for rr_val in [10.0f32, 19.0] {
                        self.d2d_ctx.DrawEllipse(&D2D1_ELLIPSE { point: pt(rcx, rcy), radiusX: rr_val, radiusY: rr_val }, rbr, 0.9, None);
                    }
                    self.d2d_ctx.DrawLine(pt(rcx - 20.0, rcy), pt(rcx + 20.0, rcy), rbr, 0.7, None);
                    self.d2d_ctx.DrawLine(pt(rcx, rcy - 20.0), pt(rcx, rcy + 20.0), rbr, 0.7, None);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(rcx + 9.0, rcy - 6.0), radiusX: 1.8, radiusY: 1.8 },
                        self.brush(rgba(1.0, 0.24, 0.20, 0.72)),
                    );
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(rcx, rcy - 2.6),
                        pt(rcx + 2.4, rcy + 2.2),
                        pt(rcx - 2.4, rcy + 2.2),
                        self.brush(rgb_a(c2, 0.72)),
                    );
                    // Crisp top-right UAV radar green status dot
                    let uav = D2D1_ELLIPSE {
                        point: pt(gx + gw - 9.0, 9.0),
                        radiusX: 2.3,
                        radiusY: 2.3,
                    };
                    self.d2d_ctx
                        .FillEllipse(&uav, self.brush(rgba(0.224, 0.827, 0.325, 0.92)));
                    // Amber tactical corner L-brackets (corner-radius-safe inset)
                    let bbr = self.brush(rgb_a(c1, 0.85));
                    let l = 10.0f32;
                    let m = (f.corner_r * 0.34).max(3.0);
                    let x0 = gx + m;
                    let y0 = m;
                    let x1 = gx + gw - m;
                    let y1 = gh - m;
                    self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + l, y0), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0, y0 + l), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1 - l, y0), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + l), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + l, y1), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0, y1 - l), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1 - l, y1), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1, y1 - l), bbr, 1.4, None);
                    // Tactical intel Row 1 comms display + armored bottom tray when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.06, 0.08, 0.07, (0.72 * panel_op * ba).min(0.95))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.34 * ba)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 3.0, 2.5, plaque.h - 6.0)),
                            self.brush(rgb_a(c1, 0.90 * ba)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 12.0, plaque.y + 7.0), radiusX: 1.6, radiusY: 1.6 },
                            self.brush(rgba(1.0, 0.24, 0.20, 0.85 * ba)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 6.5, plaque.y + 7.0), radiusX: 1.6, radiusY: 1.6 },
                            self.brush(rgb_a(c2, 0.92 * ba)),
                        );

                        let tray = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let trr = rounded_rect(tray, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &trr,
                            self.brush(rgba(0.11, 0.13, 0.12, (0.82 * panel_op * ba).min(0.96))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &trr,
                            self.brush(rgba(0.55, 0.60, 0.56, 0.28 * ba)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::LifeHud => {
                    // Clean bright sky-white life-sim frosted gradient
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.96, 0.985, 1.0, (0.56 * wash_op).min(0.92)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.88, 0.94, 0.99, (0.66 * wash_op).min(0.92)) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Subtle top emerald crystal glow
                    let glow_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.20 * breath * ts * glow_op).min(0.92)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(spot) = self.create_radial_brush(pt(gx + gw * 0.80, gh * 0.28), 110.0, 80.0, &glow_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // 6-facet floating crystal diamond watermark on right background (anchored to Card height & follows cover tint)
                    let dcx = gx + gw - 30.0;
                    let dcy = card_gh * 0.52;
                    let dh = (card_gh * 0.28).clamp(11.0, 26.0);
                    let dw = dh * 0.54;
                    let p_top = pt(dcx, dcy - dh);
                    let p_bot = pt(dcx, dcy + dh);
                    let p_l = pt(dcx - dw, dcy);
                    let p_r = pt(dcx + dw, dcy);
                    let p_ml = pt(dcx - dw * 0.36, dcy);
                    let p_mr = pt(dcx + dw * 0.36, dcy);
                    let f_hi = if tint_on { rgb_a(c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.30), 0.28) } else { rgba(0.46, 0.96, 0.42, 0.26) };
                    let f_mid = if tint_on { rgb_a(c1, 0.30) } else { rgba(0.24, 0.88, 0.34, 0.28) };
                    let f_dk = if tint_on { rgb_a(c2.lerp(crate::palette::Rgb::new(0.05, 0.08, 0.12), 0.30), 0.26) } else { rgba(0.08, 0.62, 0.22, 0.24) };
                    self.fill_triangle(&self.d2d_ctx, p_top, p_l, p_ml, self.brush(f_hi));
                    self.fill_triangle(&self.d2d_ctx, p_top, p_ml, p_mr, self.brush(f_mid));
                    self.fill_triangle(&self.d2d_ctx, p_top, p_mr, p_r, self.brush(f_dk));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_ml, p_l, self.brush(f_mid));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_mr, p_ml, self.brush(f_dk));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_r, p_mr, self.brush(f_dk));
                    self.d2d_ctx.DrawLine(p_top, p_ml, self.brush(rgba(1.0, 1.0, 1.0, 0.40)), 0.9, None);
                    // Crisp white Row 1 status plaque + bottom frosted control dock when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 10.0);
                        self.d2d_ctx.FillRoundedRectangle(&prr, self.brush(rgba(1.0, 1.0, 1.0, (0.66 * panel_op * ba).min(0.92))));
                        self.d2d_ctx.DrawRoundedRectangle(&prr, self.brush(rgb_a(c2, 0.34 * ba)), 1.0, None);
                        // Tiny faceted crystal diamond badge top-right of plaque
                        let bx = plaque.right() - 10.0;
                        let by = plaque.y + 10.0;
                        self.fill_triangle(&self.d2d_ctx, pt(bx, by - 5.2), pt(bx - 3.2, by), pt(bx, by + 5.2), self.brush(rgb_a(c1, 0.95 * ba)));
                        self.fill_triangle(&self.d2d_ctx, pt(bx, by - 5.2), pt(bx, by + 5.2), pt(bx + 3.2, by), self.brush(rgb_a(c2, 0.95 * ba)));

                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 12.0);
                        self.d2d_ctx.FillRoundedRectangle(&drr, self.brush(rgba(1.0, 1.0, 1.0, (0.72 * panel_op * ba).min(0.94))));
                        self.d2d_ctx.DrawRoundedRectangle(&drr, self.brush(rgb_a(c2, 0.30 * ba)), 1.0, None);
                    }
                }
                BgStyle::MythicCrest => {
                    // MLBB Mythical Glory / Project NEXT (tints fully when cover tint is ON)
                    let stops = if tint_on {
                        [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1.lerp(f.pal.base_rgb, 0.72), (0.66 * wash_op).min(0.96)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(f.pal.base_rgb, (0.80 * wash_op).min(0.96)) },
                        ]
                    } else {
                        [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.11, 0.08, 0.20, (0.66 * wash_op).min(0.96)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.05, 0.04, 0.10, (0.80 * wash_op).min(0.96)) },
                        ]
                    };
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let crimson_glow = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, (0.24 * breath * ts * glow_op).min(0.96)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(spot) = self.create_radial_brush(pt(gx + gw * 0.84, gh * 0.22), 112.0, 84.0, &crimson_glow) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    let gold_glow = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.18 * breath * ts * glow_op).min(0.96)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(spot) = self.create_radial_brush(pt(gx + gw * 0.18, gh * 0.82), 112.0, 74.0, &gold_glow) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Inner ornate gold filigree frame + corner-radius-safe diamond studs
                    let ins = 4.5;
                    let fr = RectF::new(gx + ins, ins, gw - ins * 2.0, gh - ins * 2.0);
                    let fr_r = (outer_rr.radiusX - 3.0).max(2.0);
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(fr, fr_r), self.brush(rgb_a(c1, 0.36)), 0.9, None);
                    let cd = 2.6;
                    let r_off = (fr_r * 0.40).max(3.0);
                    for (cx, cy) in [
                        (fr.x + r_off, fr.y + r_off),
                        (fr.right() - r_off, fr.y + r_off),
                        (fr.x + r_off, fr.bottom() - r_off),
                        (fr.right() - r_off, fr.bottom() - r_off),
                    ] {
                        let gbr = self.brush(rgb_a(c1, 0.80));
                        self.fill_triangle(&self.d2d_ctx, pt(cx, cy - cd), pt(cx - cd, cy), pt(cx, cy + cd), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(cx, cy - cd), pt(cx, cy + cd), pt(cx + cd, cy), gbr);
                    }
                    // Top-center MLBB 5v5 Match Scoreboard + Mythical Glory Winged Crest
                    let mcx = gx + gw * 0.5;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(mcx - 31.0, 2.8, 17.0, 3.0), 1.5),
                        self.brush(rgba(0.184, 0.608, 1.0, 0.82)),
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(mcx + 14.0, 2.8, 17.0, 3.0), 1.5),
                        self.brush(rgba(1.0, 0.231, 0.361, 0.82)),
                    );
                    let wing_br = self.brush(rgb_a(c1, 0.92));
                    self.fill_triangle(&self.d2d_ctx, pt(mcx - 12.5, 2.2), pt(mcx - 3.6, 6.2), pt(mcx - 5.2, 3.0), wing_br);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx + 12.5, 2.2), pt(mcx + 5.2, 3.0), pt(mcx + 3.6, 6.2), wing_br);
                    let jbr = self.brush(rgb_a(c2, 0.98));
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, 1.8), pt(mcx - 2.9, 5.1), pt(mcx, 8.4), jbr);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, 1.8), pt(mcx, 8.4), pt(mcx + 2.9, 5.1), jbr);
                    self.d2d_ctx.DrawLine(pt(mcx, 1.8), pt(mcx - 2.9, 5.1), self.brush(rgba(1.0, 0.94, 0.78, 0.90)), 0.8, None);
                    // Expanded Hero Info plaque (5 Mythic Stars), dedicated pocket minimap & Right-Thumb Skill-Wheel Dock
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(&prr, self.brush(rgba(0.08, 0.06, 0.16, (0.78 * panel_op * ba).min(0.96))));
                        self.d2d_ctx.DrawRoundedRectangle(&prr, self.brush(rgb_a(c1, 0.48 * ba)), 1.0, None);
                        // Gold-to-crimson vertical accent bar on left edge
                        let ab_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.96 * ba) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.94 * ba) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(plaque.x, plaque.y + 5.0), pt(plaque.x, plaque.bottom() - 5.0), &ab_stops) {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 5.0, 2.6, plaque.h - 10.0)), &lin);
                        }
                        // 5 glowing golden MLBB Rank Stars top-right of plaque
                        let sbr = self.brush(rgb_a(c1, 0.96 * ba));
                        for (ox, sr) in [(-34.0, 2.1), (-27.0, 2.1), (-20.0, 2.8), (-13.0, 2.1), (-6.0, 2.1)] {
                            let sx = plaque.right() + ox;
                            let sy = plaque.y + 9.0;
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sr), pt(sx - sr * 0.72, sy), pt(sx, sy + sr), sbr);
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sr), pt(sx, sy + sr), pt(sx + sr * 0.72, sy), sbr);
                        }

                        // Upright square MLBB Land of Dawn minimap tucked in empty 25x25 pocket below Copy & left of Settings
                        let ms = 25.0;
                        let mx = card_ox + f.card_w - 71.0;
                        let my = 42.0;
                        let mrect = RectF::new(mx, my, ms, ms);
                        let mrr = rounded_rect(mrect, 4.0);
                        self.d2d_ctx.FillRoundedRectangle(&mrr, self.brush(rgba(0.05, 0.05, 0.11, (0.76 * panel_op * ba).min(0.96))));
                        self.d2d_ctx.DrawRoundedRectangle(&mrr, self.brush(rgb_a(c1, 0.50 * ba)), 0.95, None);
                        let lane_br = self.brush(rgb_a(c1, 0.30 * ba));
                        let pad = 3.0;
                        self.d2d_ctx.DrawLine(pt(mx + pad, my + ms - pad), pt(mx + pad, my + pad), lane_br, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(mx + pad, my + pad), pt(mx + ms - pad, my + pad), lane_br, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(mx + pad, my + ms - pad), pt(mx + ms - pad, my + ms - pad), lane_br, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(mx + ms - pad, my + ms - pad), pt(mx + ms - pad, my + pad), lane_br, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(mx + pad, my + ms - pad), pt(mx + ms - pad, my + pad), self.brush(rgb_a(c1, 0.26 * ba)), 0.8, None);
                        self.d2d_ctx.DrawLine(
                            pt(mx + pad, my + pad),
                            pt(mx + ms - pad, my + ms - pad),
                            self.brush(rgba(0.24, 0.72, 0.96, 0.32 * ba)),
                            1.5,
                            None,
                        );
                        let pd = 1.9;
                        let lpx = mx + ms * 0.32;
                        let lpy = my + ms * 0.32;
                        let lord_br = self.brush(rgba(0.61, 0.24, 1.0, 0.90 * ba));
                        self.fill_triangle(&self.d2d_ctx, pt(lpx, lpy - pd), pt(lpx - pd, lpy), pt(lpx, lpy + pd), lord_br);
                        self.fill_triangle(&self.d2d_ctx, pt(lpx, lpy - pd), pt(lpx, lpy + pd), pt(lpx + pd, lpy), lord_br);
                        let tpx = mx + ms * 0.68;
                        let tpy = my + ms * 0.68;
                        let turt_br = self.brush(rgba(0.06, 0.76, 0.52, 0.90 * ba));
                        self.fill_triangle(&self.d2d_ctx, pt(tpx, tpy - pd), pt(tpx - pd, tpy), pt(tpx, tpy + pd), turt_br);
                        self.fill_triangle(&self.d2d_ctx, pt(tpx, tpy - pd), pt(tpx, tpy + pd), pt(tpx + pd, tpy), turt_br);
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * 0.30, my + ms * 0.60), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgba(0.64, 0.32, 1.0, 0.82 * ba)));
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * 0.60, my + ms * 0.78), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgba(1.0, 0.47, 0.16, 0.82 * ba)));
                        let blue_br = self.brush(rgba(0.18, 0.66, 1.0, 0.90 * ba));
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + pad + 0.8, my + ms - pad - 0.8), radiusX: 1.75, radiusY: 1.75 }, blue_br);
                        for (fx, fy) in [(0.15, 0.58), (0.36, 0.64), (0.44, 0.85)] {
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * fx, my + ms * fy), radiusX: 0.8, radiusY: 0.8 }, blue_br);
                        }
                        let red_br = self.brush(rgba(1.0, 0.23, 0.36, 0.90 * ba));
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms - pad - 0.8, my + pad + 0.8), radiusX: 1.75, radiusY: 1.75 }, red_br);
                        for (fx, fy) in [(0.56, 0.15), (0.64, 0.36), (0.85, 0.42)] {
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * fx, my + ms * fy), radiusX: 0.8, radiusY: 0.8 }, red_br);
                        }
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms - pad - 0.5, my + ms - pad - 0.5), radiusX: 1.35, radiusY: 1.35 }, self.brush(rgb_a(c1, 0.96 * ba)));

                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 7.0);
                        self.d2d_ctx.FillRoundedRectangle(&drr, self.brush(rgba(0.06, 0.05, 0.14, (0.82 * panel_op * ba).min(0.96))));
                        self.d2d_ctx.DrawRoundedRectangle(&drr, self.brush(rgb_a(c1, 0.40 * ba)), 1.0, None);
                        self.d2d_ctx.DrawLine(pt(dock.x + 8.0, dock.y + 0.8), pt(dock.right() - 8.0, dock.y + 0.8), self.brush(rgb_a(c1, 0.62 * ba)), 1.0, None);
                        self.d2d_ctx.DrawLine(pt(dock.x + 14.0, dock.bottom() - 0.8), pt(dock.right() - 14.0, dock.bottom() - 0.8), self.brush(rgb_a(c2, 0.46 * ba)), 0.95, None);
                        // Miniature MLBB Right-Thumb Curved Skill-Wheel watermark
                        let wx = dock.right() - 9.5;
                        let wy = dock.bottom() - 8.5;
                        self.d2d_ctx.DrawEllipse(&D2D1_ELLIPSE { point: pt(wx, wy), radiusX: 4.2, radiusY: 4.2 }, self.brush(rgb_a(c1, 0.50 * ba)), 1.0, None);
                        for (ox, oy, col) in [
                            (-9.0, 0.5, rgba(0.22, 0.85, 1.0, 0.78 * ba)),   // Recall / Skill 1
                            (-6.8, -6.5, rgba(0.18, 0.91, 0.42, 0.78 * ba)), // Regen / Skill 2
                            (-0.5, -9.2, rgb_a(c2, 0.88 * ba)),              // Ultimate crimson
                        ] {
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(wx + ox, wy + oy), radiusX: 1.9, radiusY: 1.9 }, self.brush(col));
                        }
                    }
                }
                BgStyle::YamatoRift => {
                    // DMC5 Vergil: "I Am The Storm That Is Approaching" — Tailored Midnight Coat x Yamato Silver-Blue, Gold Tsuba & SDT Violet
                    let gold_tsuba = rgba(0.92, 0.79, 0.44, 1.0);
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: if tint_on {
                                rgb_a(c1.lerp(f.pal.base_rgb, 0.80), (0.72 * wash_op).min(0.97))
                            } else {
                                rgba(0.025, 0.055, 0.125, (0.74 * wash_op).min(0.97))
                            },
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.48,
                            color: rgb_a(f.pal.base_rgb, (0.78 * wash_op).min(0.98)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: if tint_on {
                                rgb_a(c2.lerp(f.pal.base_rgb, 0.82), (0.76 * wash_op).min(0.98))
                            } else {
                                rgba(0.055, 0.038, 0.125, (0.78 * wash_op).min(0.98))
                            },
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx + gw * 0.45, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }

                    // Cold storm-sky moonlight & Sin Devil Trigger ambient pools
                    let ice_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.28 * breath * glow_op).min(0.80)) },
                        D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(c1, (0.09 * breath * glow_op).min(0.28)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(pt(gx + gw * 0.12, card_gh * 0.20), gw * 0.54, card_gh * 0.84, &ice_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    let sdt_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, (0.25 * breath * glow_op).min(0.76)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(pt(gx + gw * 0.90, card_gh * 0.84), gw * 0.50, card_gh * 0.78, &sdt_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }

                    // Tailored DMC5 Coat vertical pinstripe fabric texture (subtle aristocratic weave)
                    let stripe_br = self.brush(rgba(0.80, 0.90, 1.0, 0.032 * tex_op));
                    let mut sx_pin = gx + 14.0;
                    while sx_pin < gx + gw - 10.0 {
                        self.d2d_ctx.DrawLine(pt(sx_pin, 5.0), pt(sx_pin, card_gh - 5.0), stripe_br, 0.75, None);
                        sx_pin += 18.0;
                    }

                    // Aristocratic DMC5 Coat Silver-Gold Baroque Filigree + SDT Wing-Vein Flanks (crisp even at rest)
                    let lapel_c1 = self.brush(rgb_a(c1, 0.24 * tex_op));
                    let lapel_s = self.brush(rgba(0.88, 0.96, 1.0, 0.22 * tex_op));
                    let lapel_g = self.brush(rgba(0.93, 0.80, 0.44, 0.30 * tex_op));
                    // Left & right symmetrical SDT crystal wing-chevron + gold coat embroidery
                    for &(edge_x, dir) in &[(gx + 3.5, 1.0f32), (gx + gw - 3.5, -1.0f32)] {
                        let apex_x = edge_x + dir * 9.5;
                        let apex_y = card_gh * 0.48;
                        self.d2d_ctx.DrawLine(pt(edge_x, card_gh * 0.14), pt(apex_x, apex_y), lapel_c1, 1.8, None);
                        self.d2d_ctx.DrawLine(pt(edge_x + dir * 2.0, card_gh * 0.20), pt(apex_x - dir * 1.5, apex_y), lapel_s, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(apex_x, apex_y), pt(edge_x, card_gh * 0.84), lapel_g, 1.25, None);
                        // Tiny baroque gold diamond stud at the lapel apex
                        self.fill_triangle(&self.d2d_ctx, pt(apex_x, apex_y - 2.2), pt(apex_x + 2.0, apex_y), pt(apex_x, apex_y + 2.2), lapel_g);
                        self.fill_triangle(&self.d2d_ctx, pt(apex_x, apex_y - 2.2), pt(apex_x, apex_y + 2.2), pt(apex_x - 2.0, apex_y), lapel_g);
                    }

                    // Signature DMC5 Yamato Dimensional Void-Portal Rift + Drifting Glass Shards (iconic even at rest!)
                    let rx0 = gx + gw * 0.85;
                    let ry0 = card_gh * 0.03;
                    let rx1 = gx + gw * 0.36;
                    let ry1 = card_gh * 0.96;
                    // Soft cyan/violet dimensional aura around the portal tear
                    self.d2d_ctx.DrawLine(pt(rx0, ry0), pt(rx1, ry1), self.brush(rgb_a(c1, 0.16 * tex_op)), 6.5, None);
                    // Deep dark-void dimensional slit rimmed by glowing spectral cyan & SDT violet lips
                    self.d2d_ctx.DrawLine(pt(rx0 - 1.4, ry0), pt(rx1 - 1.4, ry1), self.brush(rgb_a(c1, 0.34 * tex_op)), 1.5, None);
                    self.d2d_ctx.DrawLine(pt(rx0 + 1.4, ry0), pt(rx1 + 1.4, ry1), self.brush(rgb_a(c2, 0.32 * tex_op)), 1.5, None);
                    self.d2d_ctx.DrawLine(pt(rx0, ry0), pt(rx1, ry1), self.brush(rgba(0.01, 0.015, 0.04, 0.62 * tex_op)), 2.2, None);
                    self.d2d_ctx.DrawLine(pt(rx0, ry0), pt(rx1, ry1), self.brush(rgba(0.95, 0.99, 1.0, 0.42 * tex_op)), 0.75, None);
                    // Secondary intersecting SDT violet dimensional fracture
                    self.d2d_ctx.DrawLine(pt(gx + gw * 0.55, card_gh * 0.02), pt(gx + gw * 0.96, card_gh * 0.70), self.brush(rgb_a(c2, 0.22 * tex_op)), 2.2, None);
                    self.d2d_ctx.DrawLine(pt(gx + gw * 0.55, card_gh * 0.02), pt(gx + gw * 0.96, card_gh * 0.70), self.brush(rgba(0.96, 0.99, 1.0, 0.34 * tex_op)), 0.65, None);
                    // 4 faceted crystalline dimensional glass shards floating near the Yamato rift
                    let shard_br1 = self.brush(rgb_a(c1, 0.19 * tex_op));
                    let shard_br2 = self.brush(rgb_a(c2, 0.18 * tex_op));
                    let shard_hi = self.brush(rgba(0.96, 0.99, 1.0, 0.22 * tex_op));
                    for &(ax, ay, bx, by, cx_s, cy_s, use_c2) in &[
                        (0.75f32, 0.20f32, 0.80f32, 0.13f32, 0.78f32, 0.28f32, false),
                        (0.61, 0.65, 0.66, 0.56, 0.68, 0.70, true),
                        (0.46, 0.78, 0.50, 0.72, 0.49, 0.84, false),
                        (0.84, 0.44, 0.89, 0.39, 0.87, 0.50, true),
                    ] {
                        let p_a = pt(gx + gw * ax, card_gh * ay);
                        let p_b = pt(gx + gw * bx, card_gh * by);
                        let p_c = pt(gx + gw * cx_s, card_gh * cy_s);
                        self.fill_triangle(&self.d2d_ctx, p_a, p_b, p_c, if use_c2 { shard_br2 } else { shard_br1 });
                        self.d2d_ctx.DrawLine(p_a, p_b, shard_hi, 0.65, None);
                    }
                    // Poised resting Spectral Mirage Sword hovering subtly in background right (Card mode)
                    if ui.expand_t > 0.25 {
                        let ma = smoothstep(0.25, 0.90, ui.expand_t) * 0.20 * tex_op;
                        let mx = gx + gw * 0.86;
                        let my = card_gh * 0.56;
                        let mb = self.brush(rgb_a(c1, ma));
                        let mw = self.brush(rgba(0.95, 0.99, 1.0, ma * 1.15));
                        self.fill_triangle(&self.d2d_ctx, pt(mx - 14.0, my + 8.0), pt(mx + 14.0, my - 10.0), pt(mx - 11.0, my + 11.5), mb);
                        self.d2d_ctx.DrawLine(pt(mx - 13.0, my + 9.5), pt(mx + 13.0, my - 9.0), mw, 0.8, None);
                        self.d2d_ctx.DrawLine(pt(mx - 12.0, my + 5.5), pt(mx - 8.5, my + 12.0), self.brush(rgba(gold_tsuba.r, gold_tsuba.g, gold_tsuba.b, ma * 1.3)), 1.2, None);
                    }

                    // Top Forged Yamato Katana Spine (Gold Tsuba Notch + Habaki Collar -> Mirror-Silver Mune -> Ice-Blue & SDT Violet)
                    let top_pad = (f.corner_r + 2.0).max(14.0);
                    let top_w = (gw - top_pad * 2.0).max(12.0);
                    // Vertical gold tsuba notch + habaki collar at left origin of the top blade ridge
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx + top_pad - 1.0, 0.8, 2.2, 4.2)),
                        self.brush(rgba(0.94, 0.81, 0.44, 0.92)),
                    );
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx + top_pad + 1.5, 1.5, 9.5, 2.4)),
                        self.brush(rgba(0.93, 0.80, 0.44, 0.88)),
                    );
                    let blade_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.97, 0.99, 1.0, 0.96) },
                        D2D1_GRADIENT_STOP { position: 0.28, color: rgb_a(c1, 0.95) },
                        D2D1_GRADIENT_STOP { position: 0.68, color: rgba(0.90, 0.97, 1.0, 0.80) },
                        D2D1_GRADIENT_STOP { position: 0.92, color: rgb_a(c2, 0.90) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(bbr) = self.create_linear_brush(pt(gx + top_pad + 11.5, 0.0), pt(gx + top_pad + top_w, 0.0), &blade_stops) {
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx + top_pad + 11.5, 1.7, (top_w - 11.5).max(4.0), 1.9)), &bbr);
                    }

                    // Vergil Unique Audio-Reactive Show (ONLY when Reactivo is ON & playing):
                    // 1. Slanting Bury-the-Light storm rain streaks
                    // 2. Judgment Cut End shattered dimensional sphere + intersecting razor cuts on beats
                    // 3. 8-Band Summoned Mirage Blades volley lunging across the stage
                    let rx = ui.reactive_intensity();
                    let rx_live = rx > 0.0 && ui.media.playing;
                    let beat_r = if rx_live { (ui.audio_beat * rx).clamp(0.0, 1.35) } else { 0.0 };
                    let bass_r = if rx_live { (ui.audio_bass * rx).clamp(0.0, 1.35) } else { 0.0 };
                    let treb_r = if rx_live { (ui.audio_treble * rx).clamp(0.0, 1.35) } else { 0.0 };
                    if rx_live {
                        let t_now = ui.anim_epoch.elapsed().as_secs_f32();

                        // 1. Slanting Bury-the-Light storm rain streaks accelerating with treble/bass
                        let rain_a = ((0.08 + 0.16 * treb_r + 0.08 * bass_r) * tex_op).min(0.30);
                        let rain_br = self.brush(rgba(0.84, 0.94, 1.0, rain_a));
                        let speed = 1.15 + 0.9 * treb_r;
                        for ri in 0..10usize {
                            let rf = ri as f32;
                            let fall = (t_now * speed + rf * 0.21).fract();
                            let rx0 = gx + gw * ((rf * 0.117 + 0.06) % 0.94) - fall * 16.0;
                            let ry0 = -8.0 + fall * (card_gh + 16.0);
                            let rlen = 9.0 + 9.0 * treb_r;
                            self.d2d_ctx.DrawLine(pt(rx0, ry0), pt(rx0 - rlen * 0.42, ry0 + rlen), rain_br, 0.8, None);
                        }

                        // 2. Judgment Cut End: expanding dimensional void sphere + razor intersecting cuts on beat hits
                        if beat_r > 0.16 {
                            let jc_a = ((0.18 + 0.56 * beat_r) * glow_op).min(0.82);
                            let step_idx = ((t_now * 5.0) as usize) % 3;
                            let jx = gx + gw * [0.76f32, 0.52, 0.82][step_idx];
                            let jy = card_gh * [0.42f32, 0.54, 0.36][step_idx];
                            let jr = (14.0 + 26.0 * beat_r).min(46.0);
                            // Translucent dimensional distortion sphere
                            let jc_stops = [
                                D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, jc_a * 0.28) },
                                D2D1_GRADIENT_STOP { position: 0.72, color: rgb_a(c1, jc_a * 0.18) },
                                D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                            ];
                            if let Ok(jrad) = self.create_radial_brush(pt(jx, jy), jr, jr, &jc_stops) {
                                self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(jx, jy), radiusX: jr, radiusY: jr }, &jrad);
                            }
                            self.d2d_ctx.DrawEllipse(
                                &D2D1_ELLIPSE { point: pt(jx, jy), radiusX: jr * 0.88, radiusY: jr * 0.88 },
                                self.brush(rgb_a(c1, jc_a * 0.75)),
                                1.15,
                                None,
                            );
                            // 5 criss-crossing razor-thin Judgment Cut katana slashes through the void sphere
                            let sl_c1 = self.brush(rgb_a(c1, jc_a));
                            let sl_c2 = self.brush(rgb_a(c2, jc_a * 0.88));
                            let sl_w = self.brush(rgba(0.96, 0.99, 1.0, jc_a * 0.95));
                            for si in 0..5usize {
                                let ang = (si as f32 * 0.68) + step_idx as f32 * 0.45;
                                let off_x = (ang * 2.1).cos() * jr * 0.28;
                                let off_y = (ang * 1.7).sin() * jr * 0.28;
                                let len = jr * (1.05 + 0.25 * (si % 2) as f32);
                                let dx = ang.cos() * len;
                                let dy = ang.sin() * len;
                                let cx_s = jx + off_x;
                                let cy_s = jy + off_y;
                                self.d2d_ctx.DrawLine(pt(cx_s - dx, cy_s - dy), pt(cx_s + dx, cy_s + dy), if si % 2 == 0 { sl_c1 } else { sl_c2 }, 2.1, None);
                                self.d2d_ctx.DrawLine(pt(cx_s - dx * 0.84, cy_s - dy * 0.84), pt(cx_s + dx * 0.84, cy_s + dy * 0.84), sl_w, 0.8, None);
                            }
                        }

                        // 3. 8-Band Summoned Mirage Blades volley hovering & darting forward with FFT spectrum
                        for (mi, &band) in ui.spec_bands.iter().enumerate() {
                            let lvl = (band * rx).clamp(0.0, 1.25);
                            if lvl > 0.09 {
                                let mf = mi as f32;
                                let base_x = gx + gw * (0.10 + mf * 0.112);
                                let lunge = (lvl * 15.0 + treb_r * 6.0).min(22.0);
                                let by = card_gh * (0.18 + (mi % 4) as f32 * 0.19) + (t_now * 3.1 + mf).sin() * 2.2;
                                let bx = base_x + lunge;
                                let blen = 10.5 + 11.5 * lvl;
                                let ba = ((0.18 + 0.48 * lvl) * glow_op).min(0.74);
                                let mbr = self.brush(rgb_a(if mi % 2 == 0 { c1 } else { c2 }, ba));
                                // Needle-sharp Mirage Blade + tiny cross-guard glint
                                self.fill_triangle(&self.d2d_ctx, pt(bx - blen * 0.5, by - 1.5), pt(bx + blen * 0.65, by), pt(bx - blen * 0.5, by + 1.5), mbr);
                                self.d2d_ctx.DrawLine(pt(bx - blen * 0.36, by - 2.6), pt(bx - blen * 0.36, by + 2.6), mbr, 0.9, None);
                                self.d2d_ctx.DrawLine(pt(bx - blen * 0.44, by), pt(bx + blen * 0.55, by), self.brush(rgba(0.95, 0.99, 1.0, ba * 0.92)), 0.75, None);
                            }
                        }
                    }

                    // Expanded Card: Tailored Yamato Sheath Plaque + Framed Concentration Gauge + Lacquered Scabbard Dock
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 5.0);
                        // Lacquered midnight-navy plaque fill with subtle cool top sheen
                        let pl_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.06, 0.10, 0.20, (0.82 * panel_op * va).min(0.96)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.03, 0.05, 0.11, (0.86 * panel_op * va).min(0.97)) },
                        ];
                        if let Ok(pl_br) = self.create_linear_brush(pt(plaque.x, plaque.y), pt(plaque.x, plaque.bottom()), &pl_stops) {
                            self.d2d_ctx.FillRoundedRectangle(&prr, &pl_br);
                        }
                        // Inner aristocratic silver hairline + outer Yamato ice-blue frame
                        let inner_pl = rounded_rect(
                            RectF::new(plaque.x + 1.4, plaque.y + 1.4, (plaque.w - 2.8).max(4.0), (plaque.h - 2.8).max(4.0)),
                            3.8,
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&inner_pl, self.brush(rgba(0.86, 0.95, 1.0, 0.16 * va)), 0.75, None);
                        self.d2d_ctx.DrawRoundedRectangle(&prr, self.brush(rgb_a(c1, (0.56 + 0.28 * beat_r).min(0.94) * va)), 1.05, None);

                        // Left vertical forged-blade accent bar (ice-blue -> white -> SDT violet) framing title
                        let vbar_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.96 * va) },
                            D2D1_GRADIENT_STOP { position: 0.5, color: rgba(0.95, 0.99, 1.0, 0.92 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.94 * va) },
                        ];
                        if let Ok(vbr) = self.create_linear_brush(pt(plaque.x, plaque.y + 4.0), pt(plaque.x, plaque.bottom() - 4.0), &vbar_stops) {
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(plaque.x + 2.2, plaque.y + 5.0, 2.2, (plaque.h - 10.0).max(6.0)), 1.1),
                                &vbr,
                            );
                        }
                        // Antique gold corner trim brackets + subtle SDT lower energy line on plaque
                        let g_pin = self.brush(rgba(gold_tsuba.r, gold_tsuba.g, gold_tsuba.b, 0.76 * va));
                        self.d2d_ctx.DrawLine(pt(plaque.x + 4.0, plaque.bottom() - 1.0), pt(plaque.x + 14.0, plaque.bottom() - 1.0), g_pin, 1.3, None);
                        self.d2d_ctx.DrawLine(pt(plaque.right() - 14.0, plaque.bottom() - 1.0), pt(plaque.right() - 4.0, plaque.bottom() - 1.0), g_pin, 1.3, None);
                        self.d2d_ctx.DrawLine(
                            pt(plaque.x + 18.0, plaque.bottom() - 1.0),
                            pt(plaque.right() - 18.0, plaque.bottom() - 1.0),
                            self.brush(rgb_a(c2, 0.28 * va)),
                            0.85,
                            None,
                        );
                        // Crisp katana slash glint accent on upper-left plaque corner
                        self.d2d_ctx.DrawLine(pt(plaque.x + 1.5, plaque.y + 8.5), pt(plaque.x + 9.0, plaque.y + 1.0), self.brush(rgba(0.95, 0.99, 1.0, 0.85 * va)), 1.25, None);

                        // Authentic DMC5 Vergil Slanted-Parallelogram 3-Tier Concentration Gauge + Gold-Silver V Crest
                        let cg_x = plaque.right() - 40.0;
                        let cg_y = plaque.y + 4.8;
                        let conc = if rx_live {
                            (0.32 + 0.68 * (ui.audio_peak * rx + beat_r * 0.35).min(1.0)).clamp(0.25, 1.0)
                        } else if ui.media.playing {
                            0.82
                        } else {
                            0.45
                        };
                        let house = RectF::new(cg_x - 3.5, cg_y - 2.0, 38.8, 9.2);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(house, 2.2),
                            self.brush(rgba(0.02, 0.04, 0.09, 0.90 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(house, 2.2),
                            self.brush(if rx_live && conc > 0.78 {
                                rgb_a(c1, (0.70 + 0.26 * beat_r).min(0.98) * va)
                            } else {
                                rgba(0.84, 0.94, 1.0, 0.36 * va)
                            }),
                            0.85,
                            None,
                        );
                        // Sculpted Vergil "V" & gold diamond Tsuba crest beside Concentration meter
                        let v_cx = cg_x - 9.0;
                        let v_cy = cg_y + 2.6;
                        self.d2d_ctx.DrawLine(pt(v_cx - 2.8, v_cy - 2.6), pt(v_cx, v_cy + 2.8), self.brush(rgb_a(c1, 0.95 * va)), 1.4, None);
                        self.d2d_ctx.DrawLine(pt(v_cx, v_cy + 2.8), pt(v_cx + 2.8, v_cy - 2.6), self.brush(rgb_a(c2, 0.95 * va)), 1.4, None);
                        self.fill_triangle(&self.d2d_ctx, pt(v_cx, v_cy - 4.0), pt(v_cx + 1.5, v_cy - 2.5), pt(v_cx, v_cy - 1.0), g_pin);
                        self.fill_triangle(&self.d2d_ctx, pt(v_cx, v_cy - 4.0), pt(v_cx, v_cy - 1.0), pt(v_cx - 1.5, v_cy - 2.5), g_pin);
                        // 3 forward-slanted DMC5 HUD Concentration bars (/// parallelogram cells)
                        let skew = 2.2f32;
                        let ch_g = 5.2f32;
                        for ti in 0..3usize {
                            let sx = cg_x + ti as f32 * 10.8;
                            let cw_g = 9.0f32;
                            // Empty slanted cell backdrop
                            let bg_br = self.brush(rgba(0.08, 0.14, 0.27, 0.90 * va));
                            self.fill_triangle(&self.d2d_ctx, pt(sx + skew, cg_y), pt(sx + cw_g + skew, cg_y), pt(sx, cg_y + ch_g), bg_br);
                            self.fill_triangle(&self.d2d_ctx, pt(sx + cw_g + skew, cg_y), pt(sx + cw_g, cg_y + ch_g), pt(sx, cg_y + ch_g), bg_br);
                            let fill_f = ((conc * 3.0) - ti as f32).clamp(0.0, 1.0);
                            if fill_f > 0.05 {
                                let fw = cw_g * fill_f;
                                let fc = if ti == 2 {
                                    c2
                                } else if ti == 1 && conc > 0.72 {
                                    c1.lerp(crate::ui_layout::Rgb::new(0.92, 0.98, 1.0), 0.35)
                                } else {
                                    c1
                                };
                                let fbr = self.brush(rgb_a(fc, 0.98 * va));
                                self.fill_triangle(&self.d2d_ctx, pt(sx + skew, cg_y), pt(sx + fw + skew, cg_y), pt(sx, cg_y + ch_g), fbr);
                                self.fill_triangle(&self.d2d_ctx, pt(sx + fw + skew, cg_y), pt(sx + fw, cg_y + ch_g), pt(sx, cg_y + ch_g), fbr);
                                self.d2d_ctx.DrawLine(
                                    pt(sx + skew + 0.6, cg_y + 0.8),
                                    pt(sx + fw + skew - 0.5, cg_y + 0.8),
                                    self.brush(rgba(0.97, 0.99, 1.0, 0.78 * va)),
                                    0.75,
                                    None,
                                );
                            }
                        }

                        // Row 3 Forged Yamato Lacquered Saya (Scabbard) Dock
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 6.5);
                        let d_bg_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.05, 0.08, 0.16, (0.86 * panel_op * va).min(0.97)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.025, 0.04, 0.09, (0.90 * panel_op * va).min(0.98)) },
                        ];
                        if let Ok(dbg) = self.create_linear_brush(pt(dock.x, dock.y), pt(dock.x, dock.bottom()), &d_bg_stops) {
                            self.d2d_ctx.FillRoundedRectangle(&drr, &dbg);
                        }
                        // Subtle inlaid diagonal diamond tsuka-ito weave pattern across scabbard body
                        let weave_br = self.brush(rgb_a(c1, 0.075 * va));
                        let mut dx_w = dock.x + 14.0;
                        let cy_d = dock.y + dock.h * 0.5;
                        while dx_w < dock.right() - 14.0 {
                            self.d2d_ctx.DrawLine(pt(dx_w - 6.0, cy_d), pt(dx_w, cy_d - 6.0), weave_br, 0.85, None);
                            self.d2d_ctx.DrawLine(pt(dx_w, cy_d - 6.0), pt(dx_w + 6.0, cy_d), weave_br, 0.85, None);
                            self.d2d_ctx.DrawLine(pt(dx_w - 6.0, cy_d), pt(dx_w, cy_d + 6.0), weave_br, 0.85, None);
                            self.d2d_ctx.DrawLine(pt(dx_w, cy_d + 6.0), pt(dx_w + 6.0, cy_d), weave_br, 0.85, None);
                            dx_w += 16.0;
                        }
                        self.d2d_ctx.DrawRoundedRectangle(&drr, self.brush(rgb_a(c1, (0.56 + 0.28 * beat_r).min(0.94) * va)), 1.05, None);

                        // Gold Kojiri / Koiguchi scabbard end-cap collars on left & right flanks of dock
                        let cap_g = self.brush(rgba(gold_tsuba.r, gold_tsuba.g, gold_tsuba.b, 0.78 * va));
                        self.d2d_ctx.DrawLine(pt(dock.x + 5.5, dock.y + 6.0), pt(dock.x + 5.5, dock.bottom() - 6.0), cap_g, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(dock.x + 8.0, dock.y + 9.0), pt(dock.x + 8.0, dock.bottom() - 9.0), self.brush(rgb_a(c1, 0.55 * va)), 0.9, None);
                        self.d2d_ctx.DrawLine(pt(dock.right() - 5.5, dock.y + 6.0), pt(dock.right() - 5.5, dock.bottom() - 6.0), cap_g, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(dock.right() - 8.0, dock.y + 9.0), pt(dock.right() - 8.0, dock.bottom() - 9.0), self.brush(rgb_a(c2, 0.55 * va)), 0.9, None);

                        // Razor-thin luminous forged katana top seam
                        let dk_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.94 * va) },
                            D2D1_GRADIENT_STOP { position: 0.52, color: rgba(0.95, 0.99, 1.0, 0.92 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.94 * va) },
                        ];
                        if let Ok(dk_br) = self.create_linear_brush(pt(dock.x + 8.0, dock.y), pt(dock.right() - 8.0, dock.y), &dk_stops) {
                            self.d2d_ctx.DrawLine(pt(dock.x + 8.0, dock.y + 0.9), pt(dock.right() - 8.0, dock.y + 0.9), &dk_br, 1.5, None);
                        }

                        // Sculpted Yamato Katana resting along dock bottom-right (curved kissaki -> steel blade -> gold habaki & tall tsuba -> 5 tsuka-ito diamonds -> gold kashira)
                        let wy = dock.bottom() - 4.5;
                        let tip_x = (dock.right() - 104.0).max(dock.x + 14.0);
                        let tsuba_x = dock.right() - 52.0;
                        // Tapered razor kissaki blade tip
                        self.fill_triangle(
                            &self.d2d_ctx,
                            pt(tip_x - 6.0, wy - 0.6),
                            pt(tip_x + 2.0, wy - 1.3),
                            pt(tip_x + 2.0, wy + 1.2),
                            self.brush(rgba(0.96, 0.99, 1.0, (0.90 + 0.09 * beat_r).min(0.99) * va)),
                        );
                        // Forged blade (spectral ice-blue ha + mirror-white shinogi ridge)
                        self.d2d_ctx.DrawLine(
                            pt(tip_x + 1.5, wy + 0.5),
                            pt(tsuba_x - 2.5, wy + 0.5),
                            self.brush(rgb_a(c1, (0.72 + 0.25 * beat_r).min(0.98) * va)),
                            2.1,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(tip_x + 1.0, wy - 0.4),
                            pt(tsuba_x - 2.5, wy - 0.4),
                            self.brush(rgba(0.97, 0.99, 1.0, (0.90 + 0.09 * beat_r).min(0.99) * va)),
                            1.05,
                            None,
                        );
                        // Gold habaki collar + sculpted tall antique-gold Tsuba guard
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(tsuba_x - 3.2, wy - 1.25, 3.2, 2.5)),
                            cap_g,
                        );
                        self.d2d_ctx.DrawLine(pt(tsuba_x + 0.6, wy - 3.6), pt(tsuba_x + 0.6, wy + 3.6), cap_g, 2.0, None);
                        // 5 Tsuka-ito diamond hilt wraps + gold kashira pommel
                        let wrap_br = self.brush(rgb_a(c1, 0.84 * va));
                        let mut wx = tsuba_x + 5.2;
                        for wi in 0..5usize {
                            let d = 2.2f32;
                            let br = if wi == 4 { self.brush(rgb_a(c2, 0.96 * va)) } else { wrap_br };
                            self.fill_triangle(&self.d2d_ctx, pt(wx, wy - d * 0.72), pt(wx + d, wy), pt(wx, wy + d * 0.72), br);
                            self.fill_triangle(&self.d2d_ctx, pt(wx, wy - d * 0.72), pt(wx, wy + d * 0.72), pt(wx - d, wy), br);
                            wx += 7.0;
                        }
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(wx - 2.2, wy - 1.5, 2.8, 3.0)), cap_g);
                    }
                }
                BgStyle::RebellionHell => {
                    // DMC5 Dante: "Smokin' Sexy Style!" — Charred Gothic Leather x DSD Hellfire Magma & Ebony/Ivory
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: if tint_on {
                                rgb_a(c1.lerp(f.pal.base_rgb, 0.76), (0.70 * wash_op).min(0.96))
                            } else {
                                rgba(0.14, 0.04, 0.05, (0.72 * wash_op).min(0.96))
                            },
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(f.pal.base_rgb, (0.78 * wash_op).min(0.98)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Volcanic hellfire glows: Devil Trigger Crimson top-left + Magma Orange bottom-right
                    let crim_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.32 * breath * glow_op).min(0.86)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(pt(gx + gw * 0.16, card_gh * 0.28), gw * 0.52, card_gh * 0.82, &crim_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    let mag_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, (0.26 * breath * glow_op).min(0.80)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(pt(gx + gw * 0.86, card_gh * 0.86), gw * 0.48, card_gh * 0.74, &mag_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }

                    let rx = ui.reactive_intensity();
                    let rx_live = rx > 0.0 && ui.media.playing;
                    let bass_r = if rx_live { (ui.audio_bass * rx).clamp(0.0, 1.35) } else { 0.0 };
                    let beat_r = if rx_live { (ui.audio_beat * rx).clamp(0.0, 1.35) } else { 0.0 };
                    let treb_r = if rx_live { (ui.audio_treble * rx).clamp(0.0, 1.35) } else { 0.0 };
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();

                    // Cracked Devil Sword Dante magma fissures (glow white-hot orange when Reactivo is ON!)
                    let vein_a = if rx_live {
                        ((0.18 + 0.46 * bass_r + 0.30 * beat_r) * glow_op).min(0.82)
                    } else {
                        0.15 * tex_op
                    };
                    let vein_br = self.brush(rgb_a(c2, vein_a));
                    let vein_core = self.brush(rgba(1.0, 0.92, 0.72, (vein_a * 0.75).min(0.70)));
                    let vein_w = 1.25 + 1.1 * beat_r;
                    for &(x0, y0, x1, y1, x2, y2) in &[
                        (gx + 6.0, card_gh * 0.86, gx + 25.0, card_gh * 0.74, gx + 40.0, card_gh * 0.88),
                        (gx + gw - 8.0, card_gh * 0.80, gx + gw - 28.0, card_gh * 0.66, gx + gw - 44.0, card_gh * 0.74),
                    ] {
                        self.d2d_ctx.DrawLine(pt(x0, y0), pt(x1, y1), vein_br, vein_w, None);
                        self.d2d_ctx.DrawLine(pt(x1, y1), pt(x2, y2), vein_br, vein_w * 0.78, None);
                        if rx_live && (bass_r + beat_r) > 0.25 {
                            self.d2d_ctx.DrawLine(pt(x0, y0), pt(x1, y1), vein_core, 0.65, None);
                        }
                    }

                    // Top charred-leather crimson-to-magma coat seam (corner-radius safe)
                    let top_pad = (f.corner_r + 3.0).max(16.0);
                    let top_w = (gw - top_pad * 2.0).max(12.0);
                    let fire_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.0) },
                        D2D1_GRADIENT_STOP { position: 0.20, color: rgb_a(c1, 0.94) },
                        D2D1_GRADIENT_STOP { position: 0.62, color: rgb_a(c2, 0.92) },
                        D2D1_GRADIENT_STOP { position: 0.86, color: rgb_a(c1, 0.88) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(fbr) = self.create_linear_brush(pt(gx + top_pad, 0.0), pt(gx + top_pad + top_w, 0.0), &fire_stops) {
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx + top_pad, 1.8, top_w, 1.9)), &fbr);
                    }

                    // Dante Unique Audio-Reactive Show (ONLY when Reactivo is ON & playing):
                    // 1. Dual-layered 8-band Sin Devil Trigger Hellfire flame horizon
                    // 2. 10 rising glowing volcanic embers
                    // 3. Ebony & Ivory alternating gunfire tracers on treble/snare
                    // 4. Royal Guard "ROYAL RELEASE" parry shockwave on heavy beat drops!
                    if rx_live {
                        // 1. Dual-layered 8-band blazing Hellfire flame horizon
                        let col_w = ((gw - 28.0) / 8.0).max(8.0);
                        for (bi, &band) in ui.spec_bands.iter().enumerate() {
                            let lvl = (band * rx).clamp(0.0, 1.25);
                            if lvl > 0.05 {
                                let fh = (card_gh * 0.30 * lvl).min(card_gh * 0.38);
                                let bx = gx + 14.0 + bi as f32 * col_w;
                                let mid = bx + col_w * 0.5 + (t_now * 6.5 + bi as f32).sin() * 2.0;
                                let fc = c1.lerp(c2, (lvl * 0.85).clamp(0.0, 1.0));
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(bx + 0.8, card_gh - 1.5),
                                    pt(mid, card_gh - fh - 1.5),
                                    pt(bx + col_w - 0.8, card_gh - 1.5),
                                    self.brush(rgb_a(fc, (0.12 + 0.18 * lvl).min(0.32) * glow_op)),
                                );
                                // Hot golden inner flame core
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(bx + col_w * 0.25, card_gh - 1.5),
                                    pt(mid, card_gh - fh * 0.55 - 1.5),
                                    pt(bx + col_w * 0.75, card_gh - 1.5),
                                    self.brush(rgba(1.0, 0.90, 0.62, (0.08 + 0.14 * lvl).min(0.24) * glow_op)),
                                );
                            }
                        }

                        // 2. 10 rising Sin Devil Trigger volcanic embers
                        for ei in 0..10usize {
                            let ef = ei as f32;
                            let life = (t_now * (0.58 + 0.12 * (ei % 4) as f32) + ef * 0.19).fract();
                            let ex = gx + gw * (0.08 + 0.092 * ef) + (t_now * 3.3 + ef).sin() * 6.5;
                            let ey = card_gh * (0.96 - life * 0.90);
                            let er = (1.1 + 1.8 * bass_r + 1.3 * treb_r).min(3.6) * (life * PI).sin();
                            if er > 0.45 {
                                let ecol = if ei % 3 == 0 { c1 } else { c2 };
                                let ea = ((0.32 + 0.56 * (bass_r + treb_r) * 0.5) * (life * PI).sin()).min(0.88);
                                self.d2d_ctx.FillEllipse(
                                    &D2D1_ELLIPSE { point: pt(ex, ey), radiusX: er, radiusY: er * 1.4 },
                                    self.brush(rgb_a(ecol, ea)),
                                );
                            }
                        }

                        // 3. Alternating Ebony (crimson-amber) & Ivory (bright silver-white) gunfire tracers on trebles
                        if treb_r > 0.26 {
                            let tr_a = ((treb_r - 0.20) * 0.72 * glow_op).min(0.62);
                            let shot = ((t_now * 8.0) as usize) % 2;
                            let y_tr = card_gh * if shot == 0 { 0.34 } else { 0.62 };
                            let x0 = gx + gw * if shot == 0 { 0.20 } else { 0.80 };
                            let x1 = gx + gw * if shot == 0 { 0.84 } else { 0.18 };
                            let tr_col = if shot == 0 {
                                rgba(1.0, 0.96, 0.88, tr_a) // Ivory shot
                            } else {
                                rgb_a(c2, tr_a) // Ebony shot
                            };
                            self.d2d_ctx.DrawLine(pt(x0, y_tr), pt(x1, y_tr + if shot == 0 { -6.0 } else { 6.0 }), self.brush(tr_col), 1.3, Some(&self.round_stroke));
                        }

                        // 4. Royal Guard "ROYAL RELEASE" golden-crimson parry shockwave on heavy beats!
                        if beat_r > 0.34 {
                            let rg_a = ((beat_r - 0.30) * 0.92 * glow_op).min(0.80);
                            let fx = gx + gw * if ((t_now * 3.5) as usize).is_multiple_of(2) { 0.82 } else { 0.22 };
                            let fy = card_gh * 0.36;
                            let fr = 8.0 + 14.0 * beat_r;
                            self.d2d_ctx.DrawEllipse(
                                &D2D1_ELLIPSE { point: pt(fx, fy), radiusX: fr, radiusY: fr },
                                self.brush(rgb_a(c1, rg_a * 0.85)),
                                2.0,
                                None,
                            );
                            self.d2d_ctx.DrawEllipse(
                                &D2D1_ELLIPSE { point: pt(fx, fy), radiusX: fr * 0.65, radiusY: fr * 0.65 },
                                self.brush(rgb_a(c2, rg_a)),
                                1.3,
                                None,
                            );
                            let sbr = self.brush(rgba(1.0, 0.95, 0.82, rg_a));
                            self.d2d_ctx.DrawLine(pt(fx - fr * 0.9, fy), pt(fx + fr * 0.9, fy), sbr, 1.2, None);
                            self.d2d_ctx.DrawLine(pt(fx, fy - fr * 0.9), pt(fx, fy + fr * 0.9), sbr, 1.2, None);
                        }
                    }

                    // Expanded Card: Gothic Leather Plaque + Live Dynamic S/SS/SSS Style Emblem + Ebony/Ivory Forge Dock
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.11, 0.04, 0.05, (0.80 * panel_op * va).min(0.96))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&prr, self.brush(rgb_a(c1, (0.56 + 0.30 * beat_r).min(0.95) * va)), 1.1, None);
                        // Gothic Rebellion metallic rib slashes on plaque left edge
                        let rib_br = self.brush(rgb_a(c2, (0.80 + 0.20 * beat_r).min(1.0) * va));
                        for ri in 0..3usize {
                            let ry = plaque.y + 8.0 + ri as f32 * 9.0;
                            if ry + 4.0 < plaque.bottom() - 4.0 {
                                self.d2d_ctx.DrawLine(pt(plaque.x + 1.2, ry), pt(plaque.x + 4.8, ry + 3.2), rib_br, 1.4, Some(&self.round_stroke));
                            }
                        }
                        // Iconic DMC5 Dante Tone-Driven SSS Style Charge Meter:
                        // Smoothly charges S -> SS -> blazing SSS Overdrive based on the song's spectral tone, brightness & beats!
                        let charge = if rx_live {
                            ui.dante_style.clamp(0.0, 1.0)
                        } else {
                            1.0
                        };
                        let tone = if rx_live { ui.dante_tone.clamp(0.0, 1.0) } else { 0.65 };
                        let overdrive = rx_live && charge >= 0.72;
                        let bx = plaque.right() - 46.0;
                        let by = plaque.y + 3.5;
                        let bw = 42.0f32;
                        let bh = 18.0f32;
                        let b_rect = RectF::new(bx, by, bw, bh);
                        let b_rr = rounded_rect(b_rect, 3.8);

                        // 1. Dramatic blazing fiery aura + 5 rising Hellfire flame tongues & sparks in SSS Overdrive!
                        if overdrive {
                            let ov = ((charge - 0.70) / 0.30).clamp(0.0, 1.0);
                            let pulse = 1.0 + 0.35 * beat_r;
                            let aura_r = RectF::new(
                                bx - 4.0 * pulse,
                                by - 3.2 * pulse,
                                bw + 8.0 * pulse,
                                bh + 6.4 * pulse,
                            );
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(aura_r, 6.0),
                                self.brush(rgb_a(c2, (0.24 + 0.34 * ov + 0.24 * beat_r).min(0.72) * va)),
                            );
                            // 5 flickering flame tongues erupting off the top rim of the SSS badge
                            for fi in 0..5usize {
                                let ff = fi as f32;
                                let fx = bx + 4.5 + ff * 8.2;
                                let wave = (t_now * (10.5 + ff * 1.7) + ff * 1.9).sin() * 0.5 + 0.5;
                                let fh = (3.5 + 6.5 * ov + 4.5 * beat_r) * (0.65 + 0.45 * wave);
                                let fw = 3.2 + 0.9 * ov;
                                let sway = (t_now * 9.0 + ff * 2.1).cos() * 1.4;
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(fx - fw, by + 1.0),
                                    pt(fx + sway, by - fh),
                                    pt(fx + fw, by + 1.0),
                                    self.brush(rgb_a(if fi % 2 == 0 { c1 } else { c2 }, (0.55 + 0.38 * ov).min(0.95) * va)),
                                );
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(fx - fw * 0.48, by + 1.0),
                                    pt(fx + sway * 0.7, by - fh * 0.62),
                                    pt(fx + fw * 0.48, by + 1.0),
                                    self.brush(rgba(1.0, 0.95, 0.72, (0.68 + 0.28 * ov).min(0.98) * va)),
                                );
                            }
                            // Rising hot sparks when pushing peak SSS (>84%)
                            if charge > 0.84 {
                                let sp_br = self.brush(rgba(1.0, 0.96, 0.78, 0.94 * va));
                                for si in 0..4usize {
                                    let sf = si as f32;
                                    let rise = (t_now * (1.8 + sf * 0.35) + sf * 0.27).fract();
                                    let spx = bx + 5.0 + sf * 10.5 + (t_now * 6.0 + sf).sin() * 2.5;
                                    let spy = by - 2.0 - rise * 12.0;
                                    self.d2d_ctx.FillEllipse(
                                        &D2D1_ELLIPSE { point: pt(spx, spy), radiusX: 1.15 * (1.0 - rise * 0.5), radiusY: 1.15 * (1.0 - rise * 0.5) },
                                        sp_br,
                                    );
                                }
                            }
                        } else if rx_live && charge > 0.35 {
                            // Warm growing ember halo during SS charge
                            let mid_glow = ((charge - 0.35) / 0.37).clamp(0.0, 1.0);
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(bx - 2.2, by - 1.8, bw + 4.4, bh + 3.6), 5.0),
                                self.brush(rgb_a(c1, (0.14 + 0.20 * mid_glow + 0.14 * beat_r).min(0.46) * va)),
                            );
                        }

                        // 2. High-contrast charred-obsidian housing so charge fill & S letters pop dramatically
                        self.d2d_ctx.FillRoundedRectangle(
                            &b_rr,
                            self.brush(rgba(0.045, 0.015, 0.022, 0.94 * va)),
                        );

                        // 3. Live Liquid-Fire Charge Fill sweeping left -> right (shifts color with song tone & tier!)
                        let fill_w = (bw * charge).clamp(0.0, bw);
                        if fill_w > 1.5 {
                            let fill_rect = RectF::new(bx, by, fill_w, bh);
                            // Deep crimson in low tones -> blazing orange-gold in bright/high tones
                            let tone_hi = crate::ui_layout::Rgb::new(1.0, 0.84, 0.32);
                            let mid_col = c1.lerp(c2, (0.35 + 0.65 * tone).clamp(0.0, 1.0));
                            let end_col = if overdrive {
                                c2.lerp(tone_hi, (0.45 + 0.45 * tone).clamp(0.0, 1.0))
                            } else {
                                mid_col
                            };
                            let fill_a = if rx_live {
                                (0.36 + 0.42 * charge + 0.16 * beat_r).min(0.88) * va
                            } else {
                                0.30 * va
                            };
                            let f_stops = [
                                D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, fill_a * 0.78) },
                                D2D1_GRADIENT_STOP { position: 0.65, color: rgb_a(mid_col, fill_a) },
                                D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(end_col, (fill_a * 1.15).min(0.95)) },
                            ];
                            if let Ok(fbr) = self.create_linear_brush(pt(bx, by), pt(bx + fill_w, by), &f_stops) {
                                self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, 3.4), &fbr);
                            }
                            // Bright molten leading-edge wave line showing exact live charge front
                            if rx_live && fill_w < bw - 1.5 {
                                self.d2d_ctx.DrawLine(
                                    pt(bx + fill_w, by + 1.4),
                                    pt(bx + fill_w, by + bh - 3.6),
                                    self.brush(rgba(1.0, 0.94, 0.74, 0.92 * va)),
                                    1.45,
                                    None,
                                );
                            }
                        }

                        // 4. Dedicated high-visibility bottom charge bar (0..100%) with 3 tier notches
                        let bar_y = by + bh - 3.2;
                        let bar_r = RectF::new(bx + 2.0, bar_y, bw - 4.0, 2.2);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(bar_r, 1.0),
                            self.brush(rgba(0.14, 0.05, 0.06, 0.92 * va)),
                        );
                        if charge > 0.02 {
                            let bf_w = (bar_r.w * charge).max(2.0);
                            let bf_col = if overdrive {
                                rgba(1.0, 0.96, 0.78, 0.99 * va)
                            } else if charge > 0.34 {
                                rgb_a(c2, 0.98 * va)
                            } else {
                                rgb_a(c1, 0.98 * va)
                            };
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(bar_r.x, bar_r.y, bf_w, bar_r.h), 1.0),
                                self.brush(bf_col),
                            );
                        }
                        // 2 dark tier ticks at 33% and 66% on the charge bar
                        let div_br = self.brush(rgba(0.03, 0.01, 0.015, 0.95 * va));
                        self.d2d_ctx.DrawLine(pt(bar_r.x + bar_r.w * 0.333, bar_r.y), pt(bar_r.x + bar_r.w * 0.333, bar_r.bottom()), div_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(bar_r.x + bar_r.w * 0.666, bar_r.y), pt(bar_r.x + bar_r.w * 0.666, bar_r.bottom()), div_br, 1.0, None);

                        // Glowing border frame (shifts crimson -> magma -> incandescent gold-white on SSS Overdrive)
                        let bd_col = if overdrive {
                            rgba(1.0, 0.92, 0.66, (0.86 + 0.14 * beat_r).min(1.0) * va)
                        } else if rx_live && charge > 0.34 {
                            rgb_a(c2, (0.76 + 0.22 * beat_r).min(0.98) * va)
                        } else {
                            rgb_a(c1, (0.68 + 0.20 * beat_r).min(0.94) * va)
                        };
                        self.d2d_ctx.DrawRoundedRectangle(&b_rr, self.brush(bd_col), if overdrive { 1.45 } else { 1.1 }, None);

                        // 5. Three bold, high-contrast progressive S glyphs (uncharged dark ember -> glowing orange -> white-hot SSS!)
                        let sy = by + 2.6;
                        let sh = 9.4f32;
                        let sw = 7.4f32;
                        for si in 0..3usize {
                            let lx = bx + 5.2 + si as f32 * 11.4;
                            let slot_fill = if rx_live {
                                (charge * 3.0 - si as f32).clamp(0.0, 1.0)
                            } else {
                                1.0
                            };
                            let lit = slot_fill > 0.08;
                            // Soft blazing glow stroke behind active S letters
                            if lit {
                                let glow_col = if overdrive {
                                    rgba(1.0, 0.80, 0.34, (0.45 + 0.35 * beat_r).min(0.85) * slot_fill * va)
                                } else {
                                    rgb_a(if si == 0 { c1 } else { c2 }, 0.42 * slot_fill * va)
                                };
                                let gbr = self.brush(glow_col);
                                self.d2d_ctx.DrawLine(pt(lx + sw, sy), pt(lx, sy), gbr, 3.0, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx, sy), pt(lx, sy + sh * 0.5), gbr, 3.0, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx, sy + sh * 0.5), pt(lx + sw, sy + sh * 0.5), gbr, 3.0, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh * 0.5), pt(lx + sw, sy + sh), gbr, 3.0, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh), pt(lx, sy + sh), gbr, 3.0, Some(&self.round_stroke));
                            }
                            let letter_col = if !lit {
                                // Recessed uncharged S slot (clearly visible as empty target slot)
                                rgba(0.32, 0.14, 0.16, 0.72 * va)
                            } else if overdrive {
                                // White-hot incandescent SSS!
                                rgba(1.0, 0.97, 0.84, 0.99 * va)
                            } else if slot_fill > 0.82 {
                                // Fully charged S or SS: radiant molten gold-ivory
                                rgba(1.0, 0.88 + 0.08 * tone, 0.56 + 0.24 * tone, 0.99 * va)
                            } else {
                                // Currently charging S: bright fiery orange ramping with partial charge
                                rgb_a(c1.lerp(c2, slot_fill), (0.65 + 0.34 * slot_fill) * va)
                            };
                            let lw = if overdrive { 1.9 } else if lit { 1.65 } else { 1.2 };
                            let sbr = self.brush(letter_col);
                            self.d2d_ctx.DrawLine(pt(lx + sw, sy), pt(lx, sy), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx, sy), pt(lx, sy + sh * 0.5), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx, sy + sh * 0.5), pt(lx + sw, sy + sh * 0.5), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh * 0.5), pt(lx + sw, sy + sh), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh), pt(lx, sy + sh), sbr, lw, Some(&self.round_stroke));
                        }

                        // Row 3 Devil Arms Forge Dock with Ebony & Ivory gunmetal/ivory crossed emblem
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.10, 0.04, 0.05, (0.82 * panel_op * va).min(0.96))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&drr, self.brush(rgb_a(c1, (0.56 + 0.30 * beat_r).min(0.95) * va)), 1.1, None);
                        let dk_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.92 * va) },
                            D2D1_GRADIENT_STOP { position: 0.52, color: rgb_a(c2, 0.95 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.92 * va) },
                        ];
                        if let Ok(dk_br) = self.create_linear_brush(pt(dock.x + 8.0, dock.y), pt(dock.right() - 8.0, dock.y), &dk_stops) {
                            self.d2d_ctx.DrawLine(pt(dock.x + 8.0, dock.y + 0.9), pt(dock.right() - 8.0, dock.y + 0.9), &dk_br, 1.4, None);
                        }
                        // Ebony (gunmetal) & Ivory (silver-white) twin barrels + reactive muzzle spark
                        let e_x = dock.right() - 30.0;
                        let e_y = dock.bottom() - 5.2;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(e_x, e_y, 10.5, 3.0), 1.5),
                            self.brush(rgba(0.22, 0.23, 0.27, 0.98 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(RectF::new(e_x, e_y, 10.5, 3.0), 1.5),
                            self.brush(rgb_a(c1, 0.80 * va)),
                            0.75,
                            None,
                        );
                        let i_x = dock.right() - 17.5;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(i_x, e_y, 10.5, 3.0), 1.5),
                            self.brush(rgba(0.96, 0.95, 0.92, 0.96 * va)),
                        );
                        if rx_live && beat_r > 0.30 {
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(i_x + 11.2, e_y + 1.5), radiusX: 1.8 + beat_r, radiusY: 1.8 + beat_r },
                                self.brush(rgb_a(c2, 0.92 * va)),
                            );
                        }
                    }
                }
            _ => {}
        }
    }
}
