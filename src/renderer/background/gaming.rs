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
        let rx_int = ui.reactive_intensity();
        let rx_live = rx_int > 0.0 && ui.media.playing;
        let bass_r = if rx_live { ui.reactive_fx(ui.audio_bass) } else { 0.0 };
        let beat_r = if rx_live { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
        let treb_r = if rx_live { ui.reactive_fx(ui.audio_treble) } else { 0.0 };
        let t_now = ui.anim_epoch.elapsed().as_secs_f32();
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
                        if rx_live && treb_r > 0.32 {
                            let glint = self.brush(rgba(1.0, 1.0, 1.0, ((treb_r - 0.24) * 0.95).min(0.85)));
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(ox + 0.6, oy + 0.6, 1.4, 1.4)), glint);
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(ex + 3.4, ey + 2.4, 1.4, 1.4)), glint);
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
                        // Pixel Note Block eighth-note (♪) at top-right of nameplate (hops & spawns pixel glints on beat!)
                        let nx = plaque.right() - 10.0;
                        let ny = plaque.y + 6.0 - 2.4 * beat_r;
                        let n_lime = self.brush(rgb_a(c1, (0.92 + 0.07 * beat_r).min(0.99) * va));
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx + 2.0, ny, 2.0, 6.0)), n_lime);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx, ny + 4.0, 2.0, 2.0)), n_lime);
                        let n_cyan = self.brush(rgb_a(c2, (0.92 + 0.07 * beat_r).min(0.99) * va));
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx + 4.0, ny, 2.0, 2.0)), n_cyan);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx, ny + 6.0, 2.0, 2.0)), n_cyan);
                        if rx_live && beat_r > 0.30 {
                            let gl_a = ((beat_r - 0.22) * 0.95).min(0.90) * va;
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx - 2.5, ny - 2.2 - beat_r, 1.8, 1.8)), self.brush(rgb_a(c1, gl_a)));
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx + 5.8, ny - 3.0 - treb_r, 1.6, 1.6)), self.brush(rgb_a(c2, gl_a)));
                        }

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
                        pt(c_mid, 6.2 + 1.4 * bass_r),
                        self.brush(rgb_a(c1, (0.92 + 0.07 * beat_r).min(0.99))),
                    );
                    // Circular UAV radar sweep rings etched bottom-right of Card
                    let rcx = gx + gw - 28.0;
                    let rcy = card_gh - 22.0;
                    let rbr = self.brush(rgb_a(c2, (0.14 + 0.14 * bass_r).min(0.32)));
                    for rr_val in [10.0f32, 19.0] {
                        self.d2d_ctx.DrawEllipse(&D2D1_ELLIPSE { point: pt(rcx, rcy), radiusX: rr_val, radiusY: rr_val }, rbr, 0.9, None);
                    }
                    self.d2d_ctx.DrawLine(pt(rcx - 20.0, rcy), pt(rcx + 20.0, rcy), rbr, 0.7, None);
                    self.d2d_ctx.DrawLine(pt(rcx, rcy - 20.0), pt(rcx, rcy + 20.0), rbr, 0.7, None);
                    // Live rotating green UAV radar sweep line when playing
                    if ui.media.playing {
                        let sweep_a = t_now * (1.8 + 1.4 * bass_r);
                        self.d2d_ctx.DrawLine(
                            pt(rcx, rcy),
                            pt(rcx + sweep_a.cos() * 19.0, rcy + sweep_a.sin() * 19.0),
                            self.brush(rgb_a(c2, (0.34 + 0.36 * treb_r).min(0.76))),
                            1.35,
                            None,
                        );
                    }
                    if rx_live && beat_r > 0.25 {
                        self.d2d_ctx.DrawEllipse(
                            &D2D1_ELLIPSE { point: pt(rcx + 9.0, rcy - 6.0), radiusX: 2.2 + 3.8 * beat_r, radiusY: 2.2 + 3.8 * beat_r },
                            self.brush(rgba(1.0, 0.24, 0.20, (beat_r - 0.18).clamp(0.0, 0.62))),
                            0.95,
                            None,
                        );
                    }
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
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 12.0, plaque.y + 7.0), radiusX: 1.6 + 0.45 * bass_r, radiusY: 1.6 + 0.45 * bass_r },
                            self.brush(rgba(1.0, 0.24, 0.20, (0.76 + 0.22 * bass_r).min(0.99) * ba)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 6.5, plaque.y + 7.0), radiusX: 1.6 + 0.45 * treb_r, radiusY: 1.6 + 0.45 * treb_r },
                            self.brush(rgb_a(c2, (0.80 + 0.19 * treb_r).min(0.99) * ba)),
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
                    // 6-facet floating crystal diamond watermark on right background (levitates & sparkles on beats!)
                    let dcx = gx + gw - 30.0;
                    let float_dy = if ui.media.playing {
                        (t_now * 2.2).sin() * 2.2 - beat_r * 2.2
                    } else {
                        0.0
                    };
                    let dcy = card_gh * 0.52 + float_dy;
                    let dh = (card_gh * 0.28).clamp(11.0, 26.0);
                    let dw = dh * 0.54;
                    let p_top = pt(dcx, dcy - dh);
                    let p_bot = pt(dcx, dcy + dh);
                    let p_l = pt(dcx - dw, dcy);
                    let p_r = pt(dcx + dw, dcy);
                    let p_ml = pt(dcx - dw * 0.36, dcy);
                    let p_mr = pt(dcx + dw * 0.36, dcy);
                    let glint_add = 0.16 * treb_r;
                    let f_hi = if tint_on { rgb_a(c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.30), (0.28 + glint_add).min(0.52)) } else { rgba(0.46, 0.96, 0.42, (0.26 + glint_add).min(0.50)) };
                    let f_mid = if tint_on { rgb_a(c1, (0.30 + glint_add).min(0.54)) } else { rgba(0.24, 0.88, 0.34, (0.28 + glint_add).min(0.52)) };
                    let f_dk = if tint_on { rgb_a(c2.lerp(crate::palette::Rgb::new(0.05, 0.08, 0.12), 0.30), (0.26 + glint_add * 0.6).min(0.46)) } else { rgba(0.08, 0.62, 0.22, (0.24 + glint_add * 0.6).min(0.44)) };
                    self.fill_triangle(&self.d2d_ctx, p_top, p_l, p_ml, self.brush(f_hi));
                    self.fill_triangle(&self.d2d_ctx, p_top, p_ml, p_mr, self.brush(f_mid));
                    self.fill_triangle(&self.d2d_ctx, p_top, p_mr, p_r, self.brush(f_dk));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_ml, p_l, self.brush(f_mid));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_mr, p_ml, self.brush(f_dk));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_r, p_mr, self.brush(f_dk));
                    self.d2d_ctx.DrawLine(p_top, p_ml, self.brush(rgba(1.0, 1.0, 1.0, 0.40)), 0.9, None);
                    if rx_live && beat_r > 0.28 {
                        let sbr = self.brush(rgb_a(c1, (0.55 + 0.35 * beat_r).min(0.92)));
                        for (ox, oy, rad) in [(-dw - 4.0, -dh * 0.45, 2.2f32), (dw + 4.5, -dh * 0.18, 1.8)] {
                            self.d2d_ctx.DrawLine(pt(dcx + ox - rad, dcy + oy), pt(dcx + ox + rad, dcy + oy), sbr, 0.95, None);
                            self.d2d_ctx.DrawLine(pt(dcx + ox, dcy + oy - rad), pt(dcx + ox, dcy + oy + rad), sbr, 0.95, None);
                        }
                    }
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
                    let jbr = self.brush(rgb_a(c2, (0.94 + 0.05 * beat_r).min(0.99)));
                    let jd = 1.0 + 0.18 * beat_r;
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, 1.8), pt(mcx - 2.9 * jd, 5.1), pt(mcx, 8.4), jbr);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, 1.8), pt(mcx, 8.4), pt(mcx + 2.9 * jd, 5.1), jbr);
                    self.d2d_ctx.DrawLine(pt(mcx, 1.8), pt(mcx - 2.9 * jd, 5.1), self.brush(rgba(1.0, 0.94, 0.78, 0.90)), 0.8, None);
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
                        // 5 glowing golden MLBB Rank Stars top-right of plaque (flare progressively with live peak!)
                        let pk_fx = if rx_live { ui.reactive_fx(ui.audio_peak) } else { 1.0 };
                        for (si, (ox, base_sr)) in [(-34.0, 2.1f32), (-27.0, 2.1), (-20.0, 2.8), (-13.0, 2.1), (-6.0, 2.1)].into_iter().enumerate() {
                            let sx = plaque.right() + ox;
                            let sy = plaque.y + 9.0;
                            let lit = !rx_live || pk_fx >= (si as f32) * 0.16;
                            let sr = if si == 2 {
                                base_sr + 0.75 * beat_r
                            } else if lit && rx_live {
                                base_sr + 0.35 * pk_fx
                            } else {
                                base_sr
                            };
                            let sbr = self.brush(rgb_a(c1, (if lit { 0.96 } else { 0.32 }) * ba));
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
                        let pd = 1.9 + 0.65 * bass_r;
                        let lpx = mx + ms * 0.32;
                        let lpy = my + ms * 0.32;
                        let lord_br = self.brush(rgba(0.61, 0.24, 1.0, (0.86 + 0.13 * beat_r).min(0.99) * ba));
                        self.fill_triangle(&self.d2d_ctx, pt(lpx, lpy - pd), pt(lpx - pd, lpy), pt(lpx, lpy + pd), lord_br);
                        self.fill_triangle(&self.d2d_ctx, pt(lpx, lpy - pd), pt(lpx, lpy + pd), pt(lpx + pd, lpy), lord_br);
                        let tpx = mx + ms * 0.68;
                        let tpy = my + ms * 0.68;
                        let turt_br = self.brush(rgba(0.06, 0.76, 0.52, (0.86 + 0.13 * beat_r).min(0.99) * ba));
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
                        // Miniature MLBB Right-Thumb Curved Skill-Wheel watermark (3 orbs pulse with FFT bands!)
                        let wx = dock.right() - 9.5;
                        let wy = dock.bottom() - 8.5;
                        self.d2d_ctx.DrawEllipse(&D2D1_ELLIPSE { point: pt(wx, wy), radiusX: 4.2 + 0.9 * beat_r, radiusY: 4.2 + 0.9 * beat_r }, self.brush(rgb_a(c1, (0.50 + 0.30 * beat_r).min(0.86) * ba)), 1.0, None);
                        for (oi, (ox, oy, col)) in [
                            (-9.0, 0.5, rgba(0.22, 0.85, 1.0, 0.78 * ba)),   // Recall / Skill 1
                            (-6.8, -6.5, rgba(0.18, 0.91, 0.42, 0.78 * ba)), // Regen / Skill 2
                            (-0.5, -9.2, rgb_a(c2, 0.88 * ba)),              // Ultimate crimson
                        ].into_iter().enumerate() {
                            let ol = if rx_live {
                                ui.reactive_fx(ui.spec_bands[[1, 4, 7][oi]])
                            } else {
                                0.0
                            };
                            let orad = 1.9 + 0.85 * ol;
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(wx + ox, wy + oy), radiusX: orad, radiusY: orad }, self.brush(col));
                        }
                    }
                }
            _ => {}
        }
    }
}
