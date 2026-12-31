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
    pub(super) unsafe fn draw_bg_os_apps(&self, f: &FrameCtx, ui: &UiState, b: BgCtx) {
        let (gx, gw, gh, card_ox) = (f.gx, f.gw, f.gh, f.card_ox);
        let card_gh = gh.min(f.card_h);
        let (op, design, light, tint_on) = (f.op, f.design, f.light, f.tint_on);
        let (c1, c2, ts, outer_rr) = (f.c1, f.c2, f.ts, f.outer_rr);
        let (breath, op_norm, wash_op, glow_op, panel_op, tex_op) =
            (b.breath, b.op_norm, b.wash_op, b.glow_op, b.panel_op, b.tex_op);
        match design.bg {
                BgStyle::HyperOs => {
                    // Xiaomi HyperOS frosted graphite + warm Mi Orange ambient glow
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.24 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.45,
                            color: rgb_a(c2, (0.08 * wash_op * ts).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.055, 0.07, (0.25 * wash_op).min(0.96)),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let glow_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.30 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(rad) = self.create_radial_brush(
                        pt(gx + 46.0, 32.0),
                        130.0,
                        100.0,
                        &glow_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    // Super Island optical top sheen
                    let top_h = (gh * 0.22).max(6.0);
                    let top_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(1.0, 1.0, 1.0, 0.10 * lerp(0.65, 1.0, op_norm)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(1.0, 1.0, 1.0, 0.0),
                        },
                    ];
                    if let Ok(ts_br) = self.create_linear_brush(pt(gx, 0.0), pt(gx, top_h), &top_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &ts_br);
                    }
                    // Active orange side pill accent
                    let sh = (gh * 0.34).max(10.0);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(gx + 1.6, (gh - sh) * 0.5, 2.6, sh), 1.3),
                        self.brush(rgb_a(c1, 0.85)),
                    );
                    // HyperOS Control Center Row 1 glass card & Row 3 pill-dock
                    if ui.expand_t > 0.20 {
                        let da = smoothstep(0.20, 0.90, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 14.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.04, 0.045, 0.06, (0.38 * panel_op * da).min(0.88))),
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.06 * (0.65 + 0.5 * op_norm) * da)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.14 * da)),
                            0.95,
                            None,
                        );
                        // Tiny live orange Super Island status pill top-right
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.right() - 16.0, plaque.y + 6.5, 9.0, 3.0), 1.5),
                            self.brush(rgb_a(c1, 0.92 * da)),
                        );

                        let dock = RectF::new(card_ox + 9.0, f.dock_y, f.card_w - 18.0, f.dock_h);
                        let dock_rr = rounded_rect(dock, 22.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &dock_rr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.065 * (0.65 + 0.55 * op_norm) * da)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &dock_rr,
                            self.brush(rgb_a(c1, 0.24 * da)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 18.0, dock.y + 0.8),
                            pt(dock.right() - 18.0, dock.y + 0.8),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.20 * da)),
                            0.85,
                            None,
                        );
                    }
                }
                BgStyle::VintageDeck => {
                    // Warm espresso/walnut brushed Hi-Fi faceplate gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.16 * wash_op * ts).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.5,
                            color: rgb_a(c2, (0.08 * wash_op * ts).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.03, 0.02, (0.42 * wash_op).min(0.95)),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Subtle horizontal brushed-metal texture lines
                    let brush_line = self.brush(rgba(0.95, 0.80, 0.55, 0.04 * tex_op));
                    let mut sy = 4.0f32;
                    while sy < gh {
                        self.d2d_ctx
                            .DrawLine(pt(gx, sy), pt(gx + gw, sy), brush_line, 1.0, None);
                        sy += 5.0;
                    }
                    // Recessed warm-amber VFD display window & Hi-Fi Row 3 console bezel when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let vfd = f.plaque_rect;
                        let vfd_rr = rounded_rect(vfd, 4.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &vfd_rr,
                            self.brush(rgba(0.06, 0.045, 0.03, (0.62 * panel_op * va).min(0.94))),
                        );
                        // Warm amber phosphor inner top sheen
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(vfd.x + 1.5, vfd.y + 1.5, vfd.w - 3.0, 11.0), 3.0),
                            self.brush(rgb_a(c1, 0.07 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &vfd_rr,
                            self.brush(rgb_a(c1, 0.40 * va)),
                            1.0,
                            None,
                        );
                        // Tiny stereo L/R amber LEDs top-right of VFD display
                        let led_a = if ui.media.playing { 0.92 * va } else { 0.28 * va };
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(vfd.right() - 12.0, vfd.y + 7.5), radiusX: 1.5, radiusY: 1.5 },
                            self.brush(rgb_a(c1, led_a)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(vfd.right() - 7.0, vfd.y + 7.5), radiusX: 1.5, radiusY: 1.5 },
                            self.brush(rgb_a(c1, led_a * 0.85)),
                        );
                        // Row 3 Vintage Hi-Fi console bezel
                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 5.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.07, 0.05, 0.035, (0.56 * panel_op * va).min(0.94))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c2, 0.40 * va)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 8.0, dock.y + 0.8),
                            pt(dock.right() - 8.0, dock.y + 0.8),
                            self.brush(rgba(0.95, 0.82, 0.56, 0.28 * va)),
                            0.9,
                            None,
                        );
                    }
                    // 4 Brass corner rivets / screws (corner-radius-safe inset)
                    let inset = (f.corner_r * 0.56).max(8.5);
                    let screw_pts = [
                        (gx + inset, inset),
                        (gx + gw - inset, inset),
                        (gx + inset, gh - inset),
                        (gx + gw - inset, gh - inset),
                    ];
                    let screw_col = if tint_on {
                        rgb_a(c2, 0.72)
                    } else {
                        rgba(0.76, 0.58, 0.30, 0.65)
                    };
                    for (sx, sy) in screw_pts {
                        let ell = D2D1_ELLIPSE {
                            point: pt(sx, sy),
                            radiusX: 2.5,
                            radiusY: 2.5,
                        };
                        self.d2d_ctx
                            .FillEllipse(&ell, self.brush(screw_col));
                        self.d2d_ctx
                            .DrawEllipse(&ell, self.brush(rgba(0.20, 0.14, 0.08, 0.85)), 0.7, None);
                        self.d2d_ctx.DrawLine(
                            pt(sx - 1.5, sy - 1.2),
                            pt(sx + 1.5, sy + 1.2),
                            self.brush(rgba(0.16, 0.10, 0.06, 0.85)),
                            0.75,
                            None,
                        );
                    }
                }
                BgStyle::AeroGlass => {
                    // Windows 7 Frutiger Aero sky-glass vertical gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.26 * wash_op * ts).min(0.94)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.48,
                            color: rgb_a(c2, (0.18 * wash_op * ts).min(0.94)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.16, 0.26, (0.20 * wash_op).min(0.94)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }

                    // Soft translucent aqua caustic orb bottom-right
                    let orb_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.20 * breath * ts * glow_op).min(0.88)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(orb) = self.create_radial_brush(
                        pt(gx + gw * 0.84, gh * 0.82),
                        95.0,
                        72.0,
                        &orb_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &orb);
                    }

                    // Classic Windows 7 diagonal translucent Aero light streaks
                    self.d2d_ctx.DrawLine(
                        pt(gx + gw * 0.15, -10.0),
                        pt(gx + gw * 0.45, gh + 10.0),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.085 * tex_op)),
                        26.0,
                        None,
                    );
                    self.d2d_ctx.DrawLine(
                        pt(gx + gw * 0.58, -10.0),
                        pt(gx + gw * 0.82, gh + 10.0),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.06 * tex_op)),
                        14.0,
                        None,
                    );

                    // Iconic upper-half white specular gloss reflection (anchored to Card height)
                    let gloss_scale = lerp(0.55, 1.0, op_norm);
                    let gloss_h = (card_gh * 0.46).max(1.0);
                    let gloss_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(1.0, 1.0, 1.0, 0.22 * gloss_scale),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(1.0, 1.0, 1.0, 0.04 * gloss_scale),
                        },
                    ];
                    if let Ok(gl) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gloss_h), &gloss_stops)
                    {
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(gx, 0.0, gw, gloss_h)), &gl);
                    }
                    // Subtle glass horizon reflection line
                    self.d2d_ctx.DrawLine(
                        pt(gx, gloss_h),
                        pt(gx + gw, gloss_h),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.14 * gloss_scale)),
                        0.8,
                        None,
                    );
                    // Windows 7 WMP 12 frosted glass panels when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.08, 0.24, 0.38, (0.42 * panel_op * va).min(0.88))),
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.x + 1.0, plaque.y + 1.0, plaque.w - 2.0, plaque.h * 0.46), 7.0),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.14 * gloss_scale * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.92, 0.98, 1.0, 0.46 * va)),
                            1.0,
                            None,
                        );

                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 15.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.06, 0.20, 0.34, (0.48 * panel_op * va).min(0.90))),
                        );
                        // Glossy white top bevel + subtle bottom aqua glow
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 12.0, dock.y + 0.8),
                            pt(dock.right() - 12.0, dock.y + 0.8),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.48 * va)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 16.0, dock.bottom() - 1.0),
                            pt(dock.right() - 16.0, dock.bottom() - 1.0),
                            self.brush(rgb_a(c1, 0.34 * va)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.88, 0.97, 1.0, 0.40 * va)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::WhatsApp => {
                    // Subtle dark WhatsApp chat gradient (tints fully when cover tint is ON)
                    let wa_top = if tint_on {
                        rgb_a(c1, (0.28 * wash_op * ts).min(0.95))
                    } else {
                        rgba(0.0, 0.36, 0.29, (0.28 * wash_op * ts).min(0.95))
                    };
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: wa_top,
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(f.pal.base_rgb, (0.35 * wash_op).min(0.95)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Faint WhatsApp chat-wallpaper micro-dot pattern (1-draw-call cached wrap brush!)
                    if let Some(dots_br) = &self.wa_dots_brush {
                        dots_br.SetOpacity(0.055 * tex_op);
                        dots_br.SetTransform(&Matrix3x2::translation(gx, 0.0));
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, dots_br);
                    }
                    // Outgoing WhatsApp voice-note bubble framing Row 1 & Row 2 when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let bubble = RectF::new(card_ox + 8.0, 7.0, f.card_w - 16.0, (f.dock_y - 8.0).max(90.0));
                        let brr = rounded_rect(bubble, 16.0);
                        let bubble_fill = if tint_on {
                            rgb_a(c1.lerp(f.pal.base_rgb, 0.62), (0.48 * panel_op * ba).min(0.92))
                        } else {
                            rgba(0.0, 0.36, 0.29, (0.40 * panel_op * ba).min(0.92))
                        };
                        self.d2d_ctx.FillRoundedRectangle(
                            &brr,
                            self.brush(bubble_fill),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &brr,
                            self.brush(rgb_a(c1, 0.24 * ba)),
                            1.0,
                            None,
                        );
                        // Iconic WhatsApp blue double checkmarks (✓✓) next to total timestamp
                        let chk_br = self.brush(rgb_a(c2, 0.95 * ba));
                        let bx = card_ox + f.card_w - 92.0;
                        let by = f.dock_y - 12.0;
                        // First check
                        self.d2d_ctx.DrawLine(
                            pt(bx, by),
                            pt(bx + 2.4, by + 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(bx + 2.4, by + 2.6),
                            pt(bx + 6.8, by - 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                        // Second check (shifted +4.2px)
                        self.d2d_ctx.DrawLine(
                            pt(bx + 4.2, by),
                            pt(bx + 6.6, by + 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(bx + 6.6, by + 2.6),
                            pt(bx + 11.0, by - 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                    }
                }
                BgStyle::YtMusic => {
                    // Dark studio YouTube Music vertical gradient (tints fully with cover tint)
                    let yt_top = if tint_on {
                        rgb_a(c1, (0.24 * wash_op * ts).min(0.96))
                    } else {
                        rgba(0.14, 0.03, 0.06, (0.34 * wash_op * ts).min(0.96))
                    };
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: yt_top,
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(f.pal.base_rgb, (0.48 * wash_op).min(0.96)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Radial crimson glow behind album art
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, (0.26 * breath * ts * glow_op).min(0.96)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 44.0, 38.0),
                        110.0,
                        90.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Iconic YouTube Music Red Play-Disc watermark on right background (anchored to Card height)
                    let dcx = gx + gw - 28.0;
                    let dcy = card_gh * 0.56;
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(dcx, dcy), radiusX: 22.0, radiusY: 22.0 },
                        self.brush(rgb_a(c1, 0.11)),
                    );
                    self.d2d_ctx.DrawEllipse(
                        &D2D1_ELLIPSE { point: pt(dcx, dcy), radiusX: 14.0, radiusY: 14.0 },
                        self.brush(rgba(1.0, 1.0, 1.0, 0.12)),
                        1.0,
                        None,
                    );
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(dcx - 3.5, dcy - 5.2),
                        pt(dcx + 5.8, dcy),
                        pt(dcx - 3.5, dcy + 5.2),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.16)),
                    );
                    // Crisp 2.0px YouTube Red top hairline bar
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx + 14.0, 1.0, (gw - 28.0).max(12.0), 2.0)),
                        self.brush(rgb_a(c1, 0.88)),
                    );
                    // Dark charcoal bottom player bar + Now Playing Row 1 capsule when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.08, 0.08, 0.09, (0.68 * panel_op * ba).min(0.95))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.12 * ba)),
                            0.95,
                            None,
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.right() - 15.0, plaque.y + 5.0, 10.0, 2.5), 1.25),
                            self.brush(rgb_a(c1, 0.90 * ba)),
                        );

                        let bar = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let brr = rounded_rect(bar, 15.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &brr,
                            self.brush(rgba(0.10, 0.10, 0.11, (0.72 * panel_op * ba).min(0.95))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &brr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.12 * ba)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(bar.x + 12.0, bar.y, bar.w - 24.0, 1.3)),
                            self.brush(rgb_a(c1, 0.42 * ba)),
                        );
                    }
                }
                BgStyle::DiscordClient => {
                    // Subtle slate top-to-bottom fill
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.20, 0.21, 0.23, (0.22 * wash_op).min(0.95)),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.12, 0.12, 0.13, (0.34 * wash_op).min(0.95)),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Authentic darker #1E1F22 left server rail + active-server pill indicator
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx, 0.0, 7.5, gh)),
                        self.brush(rgba(0.118, 0.122, 0.133, (0.85 * panel_op).min(0.96))),
                    );
                    let ind_h = (gh * 0.50).clamp(12.0, 34.0);
                    let ind_y = (gh - ind_h) * 0.5;
                    let ind_rr = rounded_rect(RectF::new(gx + 1.5, ind_y, 3.5, ind_h), 1.75);
                    self.d2d_ctx
                        .FillRoundedRectangle(&ind_rr, self.brush(rgba(0.95, 0.96, 0.98, 0.92)));
                    // Discord Rich Presence embed + #1E1F22 bottom user-control dock when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = f.plaque_rect;
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.137, 0.141, 0.157, (0.84 * panel_op * ba).min(0.96))),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.08 * ba)),
                            0.9,
                            None,
                        );
                        // Bold Discord Online-Green (#23A55A) vertical embed bar on left inner edge
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.x + 1.0, plaque.y + 3.0, 3.0, plaque.h - 6.0), 1.5),
                            self.brush(rgb_a(c2, 0.96 * ba)),
                        );
                        // 3 subtle green voice-activity dots top-right
                        let vbr = self.brush(rgb_a(c2, 0.86 * ba));
                        for i in 0..3 {
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(plaque.right() - 16.0 + i as f32 * 4.5, plaque.y + 7.5), radiusX: 1.4, radiusY: 1.4 },
                                vbr,
                            );
                        }

                        let dock = RectF::new(card_ox + 8.0, f.dock_y, f.card_w - 16.0, f.dock_h);
                        let drr = rounded_rect(dock, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.118, 0.122, 0.133, (0.84 * panel_op * ba).min(0.96))),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(dock.x + 10.0, dock.y, 64.0, 1.5)),
                            self.brush(rgb_a(c2, 0.55 * ba)),
                        );
                    }
                }
            _ => {}
        }
    }
}
