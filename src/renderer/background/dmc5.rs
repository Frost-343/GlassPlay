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
    pub(super) unsafe fn draw_bg_dmc5(&self, f: &FrameCtx, ui: &UiState, b: BgCtx) {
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
                    let beat_r = if rx_live { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
                    let bass_r = if rx_live { ui.reactive_fx(ui.audio_bass) } else { 0.0 };
                    let treb_r = if rx_live { ui.reactive_fx(ui.audio_treble) } else { 0.0 };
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

                        // 2. Judgment Cut End: expanding dimensional void sphere + razor intersecting cuts on strong beat hits
                        if beat_r > 0.24 {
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
                            let lvl = ui.reactive_fx(band);
                            if lvl > 0.12 {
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
                    // DMC5 Dante: "Smokin' Sexy Style!" — Burgundy Coat Leather x DSD Gunmetal Steel, Hellfire Magma & Ebony/Ivory
                    let gunmetal = rgba(0.76, 0.78, 0.83, 1.0);
                    let ivory = rgba(0.96, 0.94, 0.89, 1.0);
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: if tint_on {
                                rgb_a(c1.lerp(f.pal.base_rgb, 0.78), (0.76 * wash_op).min(0.96))
                            } else {
                                rgba(0.14, 0.04, 0.055, (0.78 * wash_op).min(0.96))
                            },
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(f.pal.base_rgb, (0.82 * wash_op).min(0.97)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.045, 0.02, 0.028, (0.86 * wash_op).min(0.98)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Atmospheric Hellfire glows: Devil Trigger Crimson upper-left + Molten Gold lower-right
                    let crim_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, (0.28 * breath * glow_op).min(0.78)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(pt(gx + gw * 0.16, card_gh * 0.24), gw * 0.50, card_gh * 0.76, &crim_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    let mag_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, (0.22 * breath * glow_op).min(0.68)) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(rad) = self.create_radial_brush(pt(gx + gw * 0.86, card_gh * 0.84), gw * 0.46, card_gh * 0.70, &mag_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }

                    // Subtle Gothic burgundy coat-leather stitched lapel seams + brushed gunmetal pins (always visible at rest)
                    let seam_br = self.brush(rgba(0.92, 0.86, 0.88, 0.065 * tex_op));
                    let stitch_br = self.brush(rgb_a(c1, 0.14 * tex_op));
                    self.d2d_ctx.DrawLine(pt(gx + 10.0, 26.0), pt(gx + 34.0, card_gh - 18.0), seam_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(gx + gw - 10.0, 26.0), pt(gx + gw - 34.0, card_gh - 18.0), seam_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(gx + 13.0, 28.0), pt(gx + 37.0, card_gh - 16.0), stitch_br, 0.7, None);
                    self.d2d_ctx.DrawLine(pt(gx + gw - 13.0, 28.0), pt(gx + gw - 37.0, card_gh - 16.0), stitch_br, 0.7, None);
                    // Faint brushed gunmetal pin studs on coat lapels
                    let pin_br = self.brush(rgba(gunmetal.r, gunmetal.g, gunmetal.b, 0.28 * tex_op));
                    for &(px_s, py_s) in &[
                        (gx + 14.0, card_gh * 0.52),
                        (gx + gw - 14.0, card_gh * 0.52),
                    ] {
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(px_s, py_s), radiusX: 1.3, radiusY: 1.3 }, pin_br);
                    }

                    let rx = ui.reactive_intensity();
                    let rx_live = rx > 0.0 && ui.media.playing;
                    let bass_r = if rx_live { ui.reactive_fx(ui.audio_bass) } else { 0.0 };
                    let beat_r = if rx_live { ui.reactive_fx(ui.audio_beat) } else { 0.0 };
                    let treb_r = if rx_live { ui.reactive_fx(ui.audio_treble) } else { 0.0 };
                    let t_now = ui.anim_epoch.elapsed().as_secs_f32();

                    // Resting Devil Sword Dante (DSD) Split-Blade Magma Fissure on right-mid flank
                    let rk_x = gx + gw * 0.80;
                    let rk_y = card_gh * 0.44;
                    let fissure_a = if rx_live {
                        ((0.26 + 0.42 * bass_r + 0.24 * beat_r) * glow_op).min(0.76)
                    } else {
                        0.22 * tex_op
                    };
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(rk_x - 16.0, rk_y + 24.0),
                        pt(rk_x + 4.0, rk_y - 22.0),
                        pt(rk_x + 12.0, rk_y - 2.0),
                        self.brush(rgba(0.03, 0.01, 0.015, 0.52 * tex_op)),
                    );
                    self.d2d_ctx.DrawLine(
                        pt(rk_x - 16.0, rk_y + 24.0),
                        pt(rk_x + 4.0, rk_y - 22.0),
                        self.brush(rgb_a(c1, fissure_a)),
                        1.7 + 0.8 * beat_r,
                        None,
                    );
                    self.d2d_ctx.DrawLine(
                        pt(rk_x + 4.0, rk_y - 22.0),
                        pt(rk_x + 12.0, rk_y - 2.0),
                        self.brush(rgb_a(c2, fissure_a)),
                        1.4 + 0.7 * beat_r,
                        None,
                    );

                    // Secondary obsidian magma veins (ignite cleanly on bass/beats when Reactivo is ON)
                    let vein_a = if rx_live {
                        ((0.16 + 0.40 * bass_r + 0.26 * beat_r) * glow_op).min(0.72)
                    } else {
                        0.15 * tex_op
                    };
                    let vein_br = self.brush(rgb_a(c2, vein_a));
                    let vein_core = self.brush(rgba(1.0, 0.93, 0.74, (vein_a * 0.72).min(0.64)));
                    let vein_w = 1.2 + 0.85 * beat_r;
                    for &(x0, y0, x1, y1, x2, y2) in &[
                        (gx + 7.0, card_gh * 0.86, gx + 24.0, card_gh * 0.75, gx + 39.0, card_gh * 0.87),
                        (gx + gw - 7.0, card_gh * 0.79, gx + gw - 26.0, card_gh * 0.66, gx + gw - 42.0, card_gh * 0.73),
                    ] {
                        self.d2d_ctx.DrawLine(pt(x0, y0), pt(x1, y1), vein_br, vein_w, None);
                        self.d2d_ctx.DrawLine(pt(x1, y1), pt(x2, y2), vein_br, vein_w * 0.76, None);
                        if rx_live && (bass_r + beat_r) > 0.28 {
                            self.d2d_ctx.DrawLine(pt(x0, y0), pt(x1, y1), vein_core, 0.65, None);
                        }
                    }

                    // Top Spine: Devil Sword Dante (DSD) Metallic Ridge + Central Twin-Horned Crossguard Diamond
                    let top_pad = (f.corner_r + 3.0).max(16.0);
                    let top_w = (gw - top_pad * 2.0).max(12.0);
                    let fire_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.0) },
                        D2D1_GRADIENT_STOP { position: 0.20, color: rgb_a(c1, 0.92) },
                        D2D1_GRADIENT_STOP { position: 0.50, color: rgb_a(c2, 0.96) },
                        D2D1_GRADIENT_STOP { position: 0.80, color: rgb_a(c1, 0.92) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(fbr) = self.create_linear_brush(pt(gx + top_pad, 0.0), pt(gx + top_pad + top_w, 0.0), &fire_stops) {
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx + top_pad, 1.8, top_w, 2.0)), &fbr);
                    }
                    let mid_x = gx + gw * 0.5;
                    let gm_br = self.brush(rgba(gunmetal.r, gunmetal.g, gunmetal.b, 0.88));
                    // Subtle gunmetal ridge shoulders + twin DSD crossguard horns flanking center jewel
                    self.d2d_ctx.DrawLine(pt(mid_x - 24.0, 2.8), pt(mid_x - 7.5, 2.8), gm_br, 1.3, None);
                    self.d2d_ctx.DrawLine(pt(mid_x + 7.5, 2.8), pt(mid_x + 24.0, 2.8), gm_br, 1.3, None);
                    self.fill_triangle(&self.d2d_ctx, pt(mid_x - 10.0, 2.6), pt(mid_x - 4.0, 1.0), pt(mid_x - 3.5, 5.2), gm_br);
                    self.fill_triangle(&self.d2d_ctx, pt(mid_x + 10.0, 2.6), pt(mid_x + 4.0, 1.0), pt(mid_x + 3.5, 5.2), gm_br);
                    let j_br = self.brush(rgb_a(c1.lerp(c2, 0.45 + 0.35 * beat_r), 0.98));
                    self.fill_triangle(&self.d2d_ctx, pt(mid_x, 0.8), pt(mid_x + 4.2, 3.6), pt(mid_x, 6.4), j_br);
                    self.fill_triangle(&self.d2d_ctx, pt(mid_x, 0.8), pt(mid_x, 6.4), pt(mid_x - 4.2, 3.6), j_br);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mid_x, 3.6), radiusX: 1.2, radiusY: 1.2 }, self.brush(ivory));

                    // Dante Calibrated Audio-Reactive Show (ONLY when Reactivo is ON & playing):
                    // 1. Refined 8-band Sin Devil Trigger Hellfire flame horizon (framing bottom cleanly)
                    // 2. 8 smooth rising volcanic embers
                    // 3. Crisp Royal Guard diamond parry pulse anchored in open background flank
                    // 4. Concise angled Ebony & Ivory muzzle-tracer streaks on treble hits
                    if rx_live {
                        // 1. Sleek 8-band Hellfire flame horizon
                        let col_w = ((gw - 28.0) / 8.0).max(8.0);
                        for (bi, &band) in ui.spec_bands.iter().enumerate() {
                            let lvl = ui.reactive_fx(band);
                            if lvl > 0.10 {
                                let fh = (card_gh * 0.24 * lvl).min(card_gh * 0.26);
                                let bx = gx + 14.0 + bi as f32 * col_w;
                                let mid = bx + col_w * 0.5 + (t_now * 6.0 + bi as f32).sin() * 1.8;
                                let fc = c1.lerp(c2, (lvl * 0.85).clamp(0.0, 1.0));
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(bx + 1.4, card_gh - 1.5),
                                    pt(mid, card_gh - fh - 1.5),
                                    pt(bx + col_w - 1.4, card_gh - 1.5),
                                    self.brush(rgb_a(fc, (0.10 + 0.16 * lvl).min(0.26) * glow_op)),
                                );
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(bx + col_w * 0.28, card_gh - 1.5),
                                    pt(mid, card_gh - fh * 0.52 - 1.5),
                                    pt(bx + col_w * 0.72, card_gh - 1.5),
                                    self.brush(rgba(1.0, 0.90, 0.64, (0.07 + 0.13 * lvl).min(0.20) * glow_op)),
                                );
                            }
                        }

                        // 2. 8 smooth rising volcanic embers
                        for ei in 0..8usize {
                            let ef = ei as f32;
                            let life = (t_now * (0.52 + 0.11 * (ei % 4) as f32) + ef * 0.23).fract();
                            let ex = gx + gw * (0.10 + 0.112 * ef) + (t_now * 3.0 + ef).sin() * 5.2;
                            let ey = card_gh * (0.94 - life * 0.86);
                            let er = (0.9 + 1.2 * bass_r + 0.9 * treb_r).min(2.7) * (life * PI).sin();
                            if er > 0.4 {
                                let ecol = if ei % 3 == 0 { c1 } else { c2 };
                                let ea = ((0.26 + 0.44 * (bass_r + treb_r) * 0.5) * (life * PI).sin()).min(0.76);
                                self.d2d_ctx.FillEllipse(
                                    &D2D1_ELLIPSE { point: pt(ex, ey), radiusX: er, radiusY: er * 1.35 },
                                    self.brush(rgb_a(ecol, ea)),
                                );
                            }
                        }

                        // 3. Concise angled Ebony & Ivory gunfire glint streaks in lower-mid flank (never crossing title!)
                        if treb_r > 0.30 {
                            let tr_a = ((treb_r - 0.24) * 0.78 * glow_op).min(0.62);
                            let shot = ((t_now * 7.5) as usize) % 2;
                            let seg_len = 28.0 + 16.0 * treb_r;
                            if shot == 0 {
                                // Ivory silver-white tracer on lower-left flank
                                let x0 = gx + gw * 0.08;
                                let y0 = card_gh * 0.66;
                                self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + seg_len, y0 - 7.0), self.brush(rgba(ivory.r, ivory.g, ivory.b, tr_a)), 1.35, Some(&self.round_stroke));
                            } else {
                                // Ebony crimson-amber tracer on lower-right flank
                                let x0 = gx + gw * 0.92;
                                let y0 = card_gh * 0.62;
                                self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 - seg_len, y0 - 7.0), self.brush(rgb_a(c2, tr_a)), 1.35, Some(&self.round_stroke));
                            }
                        }

                        // 4. Crisp Royal Guard Diamond Parry Pulse in open right background flank on heavy beats
                        if beat_r > 0.36 {
                            let rg_a = ((beat_r - 0.32) * 0.92 * glow_op).min(0.74);
                            let fx = gx + gw * 0.78;
                            let fy = card_gh * 0.50;
                            let fr = 9.0 + 11.0 * beat_r;
                            let d1 = self.brush(rgb_a(c1, rg_a * 0.86));
                            self.d2d_ctx.DrawLine(pt(fx, fy - fr), pt(fx + fr, fy), d1, 1.8, None);
                            self.d2d_ctx.DrawLine(pt(fx + fr, fy), pt(fx, fy + fr), d1, 1.8, None);
                            self.d2d_ctx.DrawLine(pt(fx, fy + fr), pt(fx - fr, fy), d1, 1.8, None);
                            self.d2d_ctx.DrawLine(pt(fx - fr, fy), pt(fx, fy - fr), d1, 1.8, None);
                            let fr2 = fr * 0.64;
                            let d2 = self.brush(rgb_a(c2, rg_a));
                            self.d2d_ctx.DrawLine(pt(fx, fy - fr2), pt(fx + fr2, fy), d2, 1.15, None);
                            self.d2d_ctx.DrawLine(pt(fx + fr2, fy), pt(fx, fy + fr2), d2, 1.15, None);
                            self.d2d_ctx.DrawLine(pt(fx, fy + fr2), pt(fx - fr2, fy), d2, 1.15, None);
                            self.d2d_ctx.DrawLine(pt(fx - fr2, fy), pt(fx, fy - fr2), d2, 1.15, None);
                            let sbr = self.brush(rgba(1.0, 0.95, 0.82, rg_a));
                            self.d2d_ctx.DrawLine(pt(fx - fr * 0.72, fy), pt(fx + fr * 0.72, fy), sbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(fx, fy - fr * 0.72), pt(fx, fy + fr * 0.72), sbr, 1.0, None);
                        }
                    }

                    // Expanded Card: Redesigned Charred-Leather Plaque + Non-Overlapping SSS Meter + Ebony & Ivory Forge Dock
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 6.0);
                        let pl_bg = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.125, 0.045, 0.058, (0.84 * panel_op * va).min(0.96)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.06, 0.022, 0.032, (0.88 * panel_op * va).min(0.97)) },
                        ];
                        if let Ok(pbg) = self.create_linear_brush(pt(plaque.x, plaque.y), pt(plaque.x, plaque.bottom()), &pl_bg) {
                            self.d2d_ctx.FillRoundedRectangle(&prr, &pbg);
                        }
                        // Inner brushed gunmetal hairline bevel + outer crimson border
                        let inner_pl = rounded_rect(
                            RectF::new(plaque.x + 1.4, plaque.y + 1.4, (plaque.w - 2.8).max(8.0), (plaque.h - 2.8).max(8.0)),
                            5.0,
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&inner_pl, self.brush(rgba(gunmetal.r, gunmetal.g, gunmetal.b, 0.22 * va)), 0.8, None);
                        self.d2d_ctx.DrawRoundedRectangle(&prr, self.brush(rgb_a(c1, (0.58 + 0.28 * beat_r).min(0.94) * va)), 1.1, None);
                        // Brushed silver corner rivet studs on plaque
                        let stud_br = self.brush(rgba(gunmetal.r, gunmetal.g, gunmetal.b, 0.62 * va));
                        for &(sx_r, sy_r) in &[
                            (plaque.x + 4.2, plaque.y + 4.2),
                            (plaque.x + 4.2, plaque.bottom() - 4.2),
                            (plaque.right() - 4.2, plaque.bottom() - 4.2),
                        ] {
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(sx_r, sy_r), radiusX: 0.95, radiusY: 0.95 }, stud_br);
                        }
                        // Bottom crimson-magma trim line across plaque
                        self.d2d_ctx.DrawLine(
                            pt(plaque.x + 10.0, plaque.bottom() - 1.0),
                            pt(plaque.right() - 10.0, plaque.bottom() - 1.0),
                            self.brush(rgb_a(c2, 0.34 * va)),
                            0.9,
                            None,
                        );
                        // 3 crisp Gothic Rebellion metallic rib slashes on plaque left edge
                        let rib_br = self.brush(rgb_a(c2, (0.82 + 0.18 * beat_r).min(1.0) * va));
                        for ri in 0..3usize {
                            let ry = plaque.y + 9.0 + ri as f32 * 9.5;
                            if ry + 4.0 < plaque.bottom() - 5.0 {
                                self.d2d_ctx.DrawLine(pt(plaque.x + 1.4, ry), pt(plaque.x + 4.6, ry + 3.0), rib_br, 1.35, Some(&self.round_stroke));
                            }
                        }

                        // Sleek Non-Overlapping DMC5 Dante Tone-Driven SSS Style Charge Meter
                        // (Strictly clear of title_rect thanks to `card_text_insets` title_right_pad = 48.0)
                        let charge = if rx_live {
                            ui.dante_style.clamp(0.0, 1.0)
                        } else {
                            1.0
                        };
                        let tone = if rx_live { ui.dante_tone.clamp(0.0, 1.0) } else { 0.65 };
                        let overdrive = rx_live && charge >= 0.72;
                        let bx = plaque.right() - 44.0;
                        let by = plaque.y + 4.5;
                        let bw = 40.0f32;
                        let bh = 18.5f32;
                        let b_rect = RectF::new(bx, by, bw, bh);
                        let b_rr = rounded_rect(b_rect, 3.8);

                        // 1. Sleek blazing fiery aura + 5 calibrated flame tongues & sparks in SSS Overdrive
                        if overdrive {
                            let ov = ((charge - 0.70) / 0.30).clamp(0.0, 1.0);
                            let pulse = 1.0 + 0.28 * beat_r;
                            let aura_r = RectF::new(
                                bx - 3.4 * pulse,
                                by - 2.6 * pulse,
                                bw + 6.8 * pulse,
                                bh + 5.2 * pulse,
                            );
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(aura_r, 5.5),
                                self.brush(rgb_a(c2, (0.20 + 0.30 * ov + 0.20 * beat_r).min(0.64) * va)),
                            );
                            for fi in 0..5usize {
                                let ff = fi as f32;
                                let fx = bx + 4.2 + ff * 7.9;
                                let wave = (t_now * (10.5 + ff * 1.7) + ff * 1.9).sin() * 0.5 + 0.5;
                                let fh = (3.0 + 4.5 * ov + 3.2 * beat_r).min(7.5) * (0.65 + 0.42 * wave);
                                let fw = 2.8 + 0.8 * ov;
                                let sway = (t_now * 9.0 + ff * 2.1).cos() * 1.2;
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(fx - fw, by + 1.0),
                                    pt(fx + sway, by - fh),
                                    pt(fx + fw, by + 1.0),
                                    self.brush(rgb_a(if fi % 2 == 0 { c1 } else { c2 }, (0.52 + 0.36 * ov).min(0.92) * va)),
                                );
                                self.fill_triangle(
                                    &self.d2d_ctx,
                                    pt(fx - fw * 0.48, by + 1.0),
                                    pt(fx + sway * 0.7, by - fh * 0.62),
                                    pt(fx + fw * 0.48, by + 1.0),
                                    self.brush(rgba(1.0, 0.95, 0.72, (0.64 + 0.26 * ov).min(0.96) * va)),
                                );
                            }
                            if charge > 0.84 {
                                let sp_br = self.brush(rgba(1.0, 0.96, 0.78, 0.92 * va));
                                for si in 0..4usize {
                                    let sf = si as f32;
                                    let rise = (t_now * (1.8 + sf * 0.35) + sf * 0.27).fract();
                                    let spx = bx + 4.5 + sf * 10.0 + (t_now * 6.0 + sf).sin() * 2.0;
                                    let spy = by - 1.5 - rise * 10.0;
                                    self.d2d_ctx.FillEllipse(
                                        &D2D1_ELLIPSE { point: pt(spx, spy), radiusX: 1.05 * (1.0 - rise * 0.45), radiusY: 1.05 * (1.0 - rise * 0.45) },
                                        sp_br,
                                    );
                                }
                            }
                        } else if rx_live && charge > 0.35 {
                            let mid_glow = ((charge - 0.35) / 0.37).clamp(0.0, 1.0);
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(RectF::new(bx - 2.0, by - 1.6, bw + 4.0, bh + 3.2), 4.8),
                                self.brush(rgb_a(c1, (0.12 + 0.18 * mid_glow + 0.12 * beat_r).min(0.42) * va)),
                            );
                        }

                        // 2. High-contrast charred-obsidian housing
                        self.d2d_ctx.FillRoundedRectangle(
                            &b_rr,
                            self.brush(rgba(0.042, 0.015, 0.022, 0.95 * va)),
                        );

                        // 3. Liquid-fire charge fill sweeping left -> right
                        let fill_w = (bw * charge).clamp(0.0, bw);
                        if fill_w > 1.5 {
                            let fill_rect = RectF::new(bx, by, fill_w, bh);
                            let tone_hi = crate::ui_layout::Rgb::new(1.0, 0.85, 0.34);
                            let mid_col = c1.lerp(c2, (0.35 + 0.65 * tone).clamp(0.0, 1.0));
                            let end_col = if overdrive {
                                c2.lerp(tone_hi, (0.45 + 0.45 * tone).clamp(0.0, 1.0))
                            } else {
                                mid_col
                            };
                            let fill_a = if rx_live {
                                (0.34 + 0.40 * charge + 0.14 * beat_r).min(0.86) * va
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
                            if rx_live && fill_w < bw - 1.5 {
                                self.d2d_ctx.DrawLine(
                                    pt(bx + fill_w, by + 1.4),
                                    pt(bx + fill_w, by + bh - 3.6),
                                    self.brush(rgba(1.0, 0.94, 0.74, 0.92 * va)),
                                    1.4,
                                    None,
                                );
                            }
                        }

                        // 4. Dedicated 3-tier bottom charge bar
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
                        let div_br = self.brush(rgba(0.03, 0.01, 0.015, 0.95 * va));
                        self.d2d_ctx.DrawLine(pt(bar_r.x + bar_r.w * 0.333, bar_r.y), pt(bar_r.x + bar_r.w * 0.333, bar_r.bottom()), div_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(bar_r.x + bar_r.w * 0.666, bar_r.y), pt(bar_r.x + bar_r.w * 0.666, bar_r.bottom()), div_br, 1.0, None);

                        let bd_col = if overdrive {
                            rgba(1.0, 0.92, 0.66, (0.86 + 0.14 * beat_r).min(1.0) * va)
                        } else if rx_live && charge > 0.34 {
                            rgb_a(c2, (0.74 + 0.22 * beat_r).min(0.96) * va)
                        } else {
                            rgb_a(c1, (0.68 + 0.20 * beat_r).min(0.94) * va)
                        };
                        self.d2d_ctx.DrawRoundedRectangle(&b_rr, self.brush(bd_col), if overdrive { 1.4 } else { 1.1 }, None);
                        // Brushed silver corner ticks on SSS badge
                        let tk_br = self.brush(rgba(gunmetal.r, gunmetal.g, gunmetal.b, 0.72 * va));
                        self.d2d_ctx.DrawLine(pt(bx + 1.0, by + 3.2), pt(bx + 3.2, by + 1.0), tk_br, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(bx + bw - 3.2, by + 1.0), pt(bx + bw - 1.0, by + 3.2), tk_br, 0.85, None);

                        // 5. Three progressive bold S glyphs
                        let sy = by + 2.8;
                        let sh = 9.4f32;
                        let sw = 7.0f32;
                        for si in 0..3usize {
                            let lx = bx + 4.8 + si as f32 * 10.9;
                            let slot_fill = if rx_live {
                                (charge * 3.0 - si as f32).clamp(0.0, 1.0)
                            } else {
                                1.0
                            };
                            let lit = slot_fill > 0.08;
                            if lit {
                                let glow_col = if overdrive {
                                    rgba(1.0, 0.80, 0.34, (0.42 + 0.32 * beat_r).min(0.80) * slot_fill * va)
                                } else {
                                    rgb_a(if si == 0 { c1 } else { c2 }, 0.40 * slot_fill * va)
                                };
                                let gbr = self.brush(glow_col);
                                self.d2d_ctx.DrawLine(pt(lx + sw, sy), pt(lx, sy), gbr, 2.8, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx, sy), pt(lx, sy + sh * 0.5), gbr, 2.8, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx, sy + sh * 0.5), pt(lx + sw, sy + sh * 0.5), gbr, 2.8, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh * 0.5), pt(lx + sw, sy + sh), gbr, 2.8, Some(&self.round_stroke));
                                self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh), pt(lx, sy + sh), gbr, 2.8, Some(&self.round_stroke));
                            }
                            let letter_col = if !lit {
                                rgba(0.32, 0.14, 0.16, 0.72 * va)
                            } else if overdrive {
                                rgba(1.0, 0.97, 0.84, 0.99 * va)
                            } else if slot_fill > 0.82 {
                                rgba(1.0, 0.88 + 0.08 * tone, 0.56 + 0.24 * tone, 0.99 * va)
                            } else {
                                rgb_a(c1.lerp(c2, slot_fill), (0.65 + 0.34 * slot_fill) * va)
                            };
                            let lw = if overdrive { 1.85 } else if lit { 1.6 } else { 1.2 };
                            let sbr = self.brush(letter_col);
                            self.d2d_ctx.DrawLine(pt(lx + sw, sy), pt(lx, sy), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx, sy), pt(lx, sy + sh * 0.5), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx, sy + sh * 0.5), pt(lx + sw, sy + sh * 0.5), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh * 0.5), pt(lx + sw, sy + sh), sbr, lw, Some(&self.round_stroke));
                            self.d2d_ctx.DrawLine(pt(lx + sw, sy + sh), pt(lx, sy + sh), sbr, lw, Some(&self.round_stroke));
                        }

                        // Row 3 Devil Arms Forge Dock — Layered Charred Leather & Brushed Gunmetal + Sculpted Ebony & Ivory Pistols
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 7.5);
                        let d_bg = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.11, 0.042, 0.055, (0.86 * panel_op * va).min(0.97)) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.05, 0.02, 0.028, (0.90 * panel_op * va).min(0.98)) },
                        ];
                        if let Ok(dbg) = self.create_linear_brush(pt(dock.x, dock.y), pt(dock.x, dock.bottom()), &d_bg) {
                            self.d2d_ctx.FillRoundedRectangle(&drr, &dbg);
                        }
                        // Faint gothic crosshatch leather grip lines across dock body
                        let hatch_br = self.brush(rgb_a(c1, 0.075 * va));
                        let mut hx = dock.x + 14.0;
                        while hx < dock.right() - 14.0 {
                            self.d2d_ctx.DrawLine(pt(hx - 4.0, dock.y + 8.0), pt(hx + 4.0, dock.bottom() - 8.0), hatch_br, 0.75, None);
                            hx += 16.0;
                        }
                        self.d2d_ctx.DrawRoundedRectangle(&drr, self.brush(rgb_a(c1, (0.56 + 0.26 * beat_r).min(0.92) * va)), 1.1, None);
                        // Brushed silver-gunmetal side rivets on dock flanks
                        let riv_br = self.brush(rgba(gunmetal.r, gunmetal.g, gunmetal.b, 0.68 * va));
                        for &(rx_s, ry_s) in &[
                            (dock.x + 4.5, dock.y + 6.5),
                            (dock.x + 4.5, dock.bottom() - 6.5),
                            (dock.right() - 4.5, dock.y + 6.5),
                            (dock.right() - 4.5, dock.bottom() - 6.5),
                        ] {
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rx_s, ry_s), radiusX: 1.0, radiusY: 1.0 }, riv_br);
                        }
                        let dk_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.94 * va) },
                            D2D1_GRADIENT_STOP { position: 0.50, color: rgb_a(c2, 0.96 * va) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.94 * va) },
                        ];
                        if let Ok(dk_br) = self.create_linear_brush(pt(dock.x + 8.0, dock.y), pt(dock.right() - 8.0, dock.y), &dk_stops) {
                            self.d2d_ctx.DrawLine(pt(dock.x + 8.0, dock.y + 0.9), pt(dock.right() - 8.0, dock.y + 0.9), &dk_br, 1.45, None);
                        }
                        // Sculpted Ebony & Ivory Twin Pistols (slide + grip + engraving + alternating reactive muzzle spark!)
                        let p_y = dock.bottom() - 7.0;
                        // Ebony (left: dark matte gunmetal slide, engraved silver line, ivory grip handle)
                        let e_x = dock.right() - 34.0;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(e_x, p_y, 11.2, 2.8), 1.0),
                            self.brush(rgba(0.18, 0.19, 0.23, 0.98 * va)),
                        );
                        self.d2d_ctx.DrawLine(pt(e_x + 1.5, p_y + 1.1), pt(e_x + 9.2, p_y + 1.1), self.brush(rgba(gunmetal.r, gunmetal.g, gunmetal.b, 0.72 * va)), 0.65, None);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(e_x + 0.4, p_y + 2.4, 3.2, 2.8), 0.7),
                            self.brush(rgba(ivory.r, ivory.g, ivory.b, 0.92 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(RectF::new(e_x, p_y, 11.2, 2.8), 1.0),
                            self.brush(rgb_a(c1, 0.72 * va)),
                            0.65,
                            None,
                        );
                        // Ivory (right: brushed silver-ivory slide, dark engraved grip handle)
                        let i_x = dock.right() - 19.5;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(i_x, p_y, 11.2, 2.8), 1.0),
                            self.brush(rgba(ivory.r, ivory.g, ivory.b, 0.97 * va)),
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(i_x + 7.6, p_y + 2.4, 3.2, 2.8), 0.7),
                            self.brush(rgba(0.16, 0.16, 0.20, 0.96 * va)),
                        );
                        self.d2d_ctx.DrawLine(pt(i_x + 1.4, p_y + 1.1), pt(i_x + 8.6, p_y + 1.1), self.brush(rgba(0.32, 0.34, 0.38, 0.55 * va)), 0.65, None);
                        // Alternating subtle reactive muzzle flash glint on beat drops
                        if rx_live && beat_r > 0.30 {
                            let flash_ebony = ((t_now * 6.0) as usize).is_multiple_of(2);
                            let (fx_m, fcol) = if flash_ebony {
                                (e_x + 12.0, c2)
                            } else {
                                (i_x - 0.8, crate::ui_layout::Rgb::new(1.0, 0.96, 0.82))
                            };
                            let fr_m = 1.6 + 1.1 * beat_r;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(fx_m, p_y + 1.4), radiusX: fr_m, radiusY: fr_m },
                                self.brush(rgb_a(fcol, (0.78 + 0.18 * beat_r).min(0.96) * va)),
                            );
                        }
                    }
                }
            _ => {}
        }
    }
}
