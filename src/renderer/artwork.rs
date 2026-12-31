use super::primitives::{d2d_rect, pt, rgb_a, rgba, rounded_rect};
use super::{FrameCtx, GlassRenderer};
use crate::theme::ArtStyle;
use crate::ui_layout::{lerp, smoothstep, HitTarget, RectF, UiState};
use std::f32::consts::PI;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
};
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;

impl GlassRenderer {
    pub(super) fn draw_shared_artwork(&self, f: &FrameCtx, ui: &UiState) {
        let pill_idx = f.pill_idx;
        let pill_ox = f.pill_ox;
        let card_ox = f.card_ox;
        let design = f.design;
            // 3. Shared-Element Morphing Album Art (shape & frame adapted per theme)
            let t_art = smoothstep(0.0, 0.92, ui.expand_t);
            let p_art = self.pill_layouts[pill_idx].pill_art;
            let c_art = self.card_layout.card_art;
            let base_w = lerp(p_art.w, c_art.w, t_art);
            let base_h = lerp(p_art.h, c_art.h, t_art);
            let base_x = lerp(p_art.x + pill_ox, c_art.x + card_ox, t_art);
            let base_y = lerp(p_art.y, c_art.y, t_art);
            let rx_int = ui.reactive_intensity();
            let beat_pulse = if rx_int > 0.0 {
                ((0.024 * ui.audio_bass + 0.062 * ui.audio_beat) * rx_int).min(0.11)
            } else {
                0.0
            };
            let art_scale = 1.0
                + 0.06 * ui.pre_hover_t * (1.0 - ui.expand_t)
                + 0.05 * ui.hover_amount(HitTarget::CardArt) * ui.expand_t
                + beat_pulse;
            let draw_w = base_w * art_scale;
            let draw_h = base_h * art_scale;
            let morph_art_rect = RectF::new(
                base_x - (draw_w - base_w) * 0.5,
                base_y - (draw_h - base_h) * 0.5,
                draw_w,
                draw_h,
            );
            // Theme-matched audio-reactive aura behind/around album art (Pill & Card)
            if rx_int > 0.0 {
                let aura = ((ui.audio_bass * 0.65 + ui.audio_beat * 1.05) * rx_int).clamp(0.0, 1.5);
                if aura > 0.02 {
                    let (acx, acy) = morph_art_rect.center();
                    let halo_col = f.c1.lerp(f.c2, (ui.audio_treble * 0.65).clamp(0.0, 0.75));
                    let halo_a = (if f.light { 0.42 } else { 0.54 } * aura).min(0.78);
                    unsafe {
                        match design.art {
                            ArtStyle::ItemSlot => {
                                // Blocky Minecraft XP Lime / Diamond slot border glow
                                let pad = 2.0 + 1.8 * aura.min(1.0);
                                let slot = RectF::new(
                                    morph_art_rect.x - pad,
                                    morph_art_rect.y - pad,
                                    morph_art_rect.w + pad * 2.0,
                                    morph_art_rect.h + pad * 2.0,
                                );
                                self.d2d_ctx.DrawRectangle(
                                    &d2d_rect(slot),
                                    self.brush(rgb_a(halo_col, (0.85 * aura).min(0.95))),
                                    1.8,
                                    None,
                                );
                            }
                            ArtStyle::NeonFrame => {
                                // Crisp glowing Cyberpunk rectangle pulse
                                let pad = 2.2 + 2.4 * aura.min(1.0);
                                let nf = RectF::new(
                                    morph_art_rect.x - pad,
                                    morph_art_rect.y - pad,
                                    morph_art_rect.w + pad * 2.0,
                                    morph_art_rect.h + pad * 2.0,
                                );
                                self.d2d_ctx.DrawRoundedRectangle(
                                    &rounded_rect(nf, 5.0),
                                    self.brush(rgb_a(halo_col, (0.78 * aura).min(0.92))),
                                    1.8 + 1.2 * aura.min(1.0),
                                    None,
                                );
                            }
                            ArtStyle::TacReticle => {
                                // Tactical corner target brackets snapping inward on beat
                                let pad = lerp(5.0, 1.5, ui.audio_beat.clamp(0.0, 1.0));
                                let x0 = morph_art_rect.x - pad;
                                let y0 = morph_art_rect.y - pad;
                                let x1 = morph_art_rect.right() + pad;
                                let y1 = morph_art_rect.bottom() + pad;
                                let arm = (morph_art_rect.w * 0.22).clamp(5.0, 10.0);
                                let rbr = self.brush(rgb_a(f.c2, (0.85 * aura).min(0.96)));
                                self.d2d_ctx.DrawLine(pt(x0, y0 + arm), pt(x0, y0), rbr, 1.5, None);
                                self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + arm, y0), rbr, 1.5, None);
                                self.d2d_ctx.DrawLine(pt(x1 - arm, y0), pt(x1, y0), rbr, 1.5, None);
                                self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + arm), rbr, 1.5, None);
                                self.d2d_ctx.DrawLine(pt(x0, y1 - arm), pt(x0, y1), rbr, 1.5, None);
                                self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + arm, y1), rbr, 1.5, None);
                                self.d2d_ctx.DrawLine(pt(x1 - arm, y1), pt(x1, y1), rbr, 1.5, None);
                                self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1, y1 - arm), rbr, 1.5, None);
                            }
                            _ => {
                                let halo_r = draw_w * (0.68 + 0.28 * aura.min(1.15));
                                let stops = [
                                    D2D1_GRADIENT_STOP {
                                        position: 0.0,
                                        color: rgb_a(halo_col, halo_a),
                                    },
                                    D2D1_GRADIENT_STOP {
                                        position: 0.62,
                                        color: rgb_a(halo_col, halo_a * 0.35),
                                    },
                                    D2D1_GRADIENT_STOP {
                                        position: 1.0,
                                        color: rgb_a(halo_col, 0.0),
                                    },
                                ];
                                if let Ok(rad) = self.create_radial_brush(pt(acx, acy), halo_r, halo_r, &stops) {
                                    self.d2d_ctx.FillEllipse(
                                        &D2D1_ELLIPSE {
                                            point: pt(acx, acy),
                                            radiusX: halo_r,
                                            radiusY: halo_r,
                                        },
                                        &rad,
                                    );
                                }
                                if matches!(
                                    design.art,
                                    ArtStyle::HeroFrame | ArtStyle::StellarOrb | ArtStyle::TwinRibbon
                                ) {
                                    let ring_r = draw_w * (0.56 + 0.08 * ui.audio_beat);
                                    self.d2d_ctx.DrawEllipse(
                                        &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: ring_r, radiusY: ring_r },
                                        self.brush(rgb_a(f.c1, (0.55 * aura).min(0.80))),
                                        1.15,
                                        None,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            let (art_radius, art_is_circle) = match design.art {
                ArtStyle::Circle => (draw_w * 0.5, true),
                ArtStyle::Vinyl | ArtStyle::CassetteReel => {
                    (lerp(draw_w * 0.5, 4.5 * art_scale, t_art), t_art < 0.25)
                }
                ArtStyle::Framed => (lerp(draw_w * 0.5, 6.0 * art_scale, t_art), t_art < 0.08),
                ArtStyle::NeonFrame => (lerp(draw_w * 0.5, 4.0 * art_scale, t_art), t_art < 0.08),
                ArtStyle::HyperSquircle => {
                    (lerp(draw_w * 0.5, 17.5 * art_scale, t_art), t_art < 0.08)
                }
                ArtStyle::AeroJewel => (lerp(draw_w * 0.5, 6.0 * art_scale, t_art), t_art < 0.08),
                ArtStyle::WaAvatar => (draw_w * 0.5, true),
                ArtStyle::YtDisc => (lerp(draw_w * 0.5, 8.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::PocketWatch => (draw_w * 0.5, true),
                ArtStyle::ZzzTape => (lerp(draw_w * 0.5, 6.0 * art_scale, t_art), t_art < 0.18),
                ArtStyle::StellarOrb => (lerp(draw_w * 0.5, 8.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::DiscordAvatar => (draw_w * 0.5, true),
                ArtStyle::ItemSlot => (0.0, false),
                ArtStyle::TacReticle => (lerp(draw_w * 0.5, 3.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::CrystalPortrait => (lerp(draw_w * 0.5, 11.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::HeroFrame => (lerp(draw_w * 0.5, 7.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::TwinRibbon => (lerp(draw_w * 0.5, 11.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::Squircle => (lerp(draw_w * 0.5, 13.0 * art_scale, t_art), t_art < 0.08),
            };
            // Hatsune Miku animated twin-tails sweeping behind/flanking the cover (visible in Pill & Card!)
            if design.art == ArtStyle::TwinRibbon {
                self.draw_miku_twintails(morph_art_rect, t_art, ui, f.c1, f.c2);
            }
            let angle_deg = if self.art_bitmap.is_some() && art_is_circle {
                ui.art_angle_deg
            } else {
                0.0
            };
            self.draw_artwork(
                morph_art_rect,
                art_radius,
                angle_deg,
                ui,
                art_is_circle,
                design.art,
            );
    }

    pub(super) fn draw_artwork(
        &self,
        rect: RectF,
        radius: f32,
        angle_deg: f32,
        ui: &UiState,
        is_circle: bool,
        art_style: ArtStyle,
    ) {
        let (cx, cy) = rect.center();
        unsafe {
            // Fast 1-draw-call GPU path via cached ID2D1BitmapBrush (zero PushLayer / zero Geometry COM alloc per frame!)
            if let Some(brush) = &self.art_brush {
                let (bw, bh) = self.art_size;
                let sx = rect.w / bw.max(1.0);
                let sy = rect.h / bh.max(1.0);
                let xf = if angle_deg.abs() > 0.1 {
                    let (s, c) = (angle_deg * (PI / 180.0)).sin_cos();
                    let m11 = sx * c;
                    let m12 = sx * s;
                    let m21 = -sy * s;
                    let m22 = sy * c;
                    Matrix3x2 {
                        M11: m11,
                        M12: m12,
                        M21: m21,
                        M22: m22,
                        M31: cx - (bw * 0.5) * m11 - (bh * 0.5) * m21,
                        M32: cy - (bw * 0.5) * m12 - (bh * 0.5) * m22,
                    }
                } else {
                    Matrix3x2 {
                        M11: sx,
                        M12: 0.0,
                        M21: 0.0,
                        M22: sy,
                        M31: rect.x,
                        M32: rect.y,
                    }
                };
                brush.SetTransform(&xf);
                if is_circle {
                    let ell = D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: rect.w * 0.5,
                        radiusY: rect.h * 0.5,
                    };
                    self.d2d_ctx.FillEllipse(&ell, brush);
                } else {
                    self.d2d_ctx
                        .FillRoundedRectangle(&rounded_rect(rect, radius), brush);
                }
            } else {
                // Clean translucent fallback tile with GlassPlay ring + play triangle emblem
                let (c1, c2) = ui.effective_palette();
                let bg_br = self.brush(rgba(1.0, 1.0, 1.0, 0.14));
                if is_circle {
                    let ell = D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: rect.w * 0.5,
                        radiusY: rect.h * 0.5,
                    };
                    self.d2d_ctx.FillEllipse(&ell, bg_br);
                } else {
                    self.d2d_ctx
                        .FillRoundedRectangle(&rounded_rect(rect, radius), bg_br);
                }
                let s = rect.w / 32.0;
                let ring = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.34,
                    radiusY: rect.h * 0.34,
                };
                self.d2d_ctx.DrawEllipse(
                    &ring,
                    self.brush(rgb_a(c2, 0.78)),
                    (1.3 * s).max(0.8),
                    None,
                );
                let tw = rect.w * 0.16;
                let th = rect.h * 0.19;
                let ox = rect.w * 0.03;
                self.fill_triangle(
                    &self.d2d_ctx,
                    pt(cx - tw * 0.72 + ox, cy - th),
                    pt(cx + tw * 1.15 + ox, cy),
                    pt(cx - tw * 0.72 + ox, cy + th),
                    self.brush(rgb_a(c1, 0.96)),
                );
            }

            // Theme-specific artwork decorations & border
            if (art_style == ArtStyle::Vinyl || art_style == ArtStyle::CassetteReel) && is_circle {
                // Double fine groove rings, optional diagonal vinyl sheen & center spindle hub
                if art_style == ArtStyle::Vinyl {
                    let rad = angle_deg * (PI / 180.0);
                    let (sa, ca) = rad.sin_cos();
                    self.d2d_ctx.DrawLine(
                        pt(cx - ca * (rect.w * 0.44), cy - sa * (rect.h * 0.44)),
                        pt(cx + ca * (rect.w * 0.44), cy + sa * (rect.h * 0.44)),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.085)),
                        5.5,
                        None,
                    );
                    for frac in [0.28f32, 0.40f32] {
                        let g = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: rect.w * frac,
                            radiusY: rect.h * frac,
                        };
                        self.d2d_ctx
                            .DrawEllipse(&g, self.brush(rgba(0.0, 0.0, 0.0, 0.34)), 0.95, None);
                    }
                } else {
                    let groove = D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: rect.w * 0.36,
                        radiusY: rect.h * 0.36,
                    };
                    self.d2d_ctx
                        .DrawEllipse(&groove, self.brush(rgba(0.0, 0.0, 0.0, 0.36)), 1.0, None);
                }
                let hole = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 3.4,
                    radiusY: 3.4,
                };
                self.d2d_ctx
                    .FillEllipse(&hole, self.brush(rgba(0.08, 0.06, 0.04, 0.92)));
                let hub_bd = if art_style == ArtStyle::Vinyl {
                    rgb_a(ui.effective_accent(), 0.72)
                } else {
                    rgba(0.95, 0.80, 0.52, 0.68)
                };
                self.d2d_ctx.DrawEllipse(&hole, self.brush(hub_bd), 0.9, None);
                if art_style == ArtStyle::CassetteReel {
                    // 3 vintage tape-reel radial spokes
                    let base_a = angle_deg * (PI / 180.0);
                    let spoke_br = self.brush(rgba(0.95, 0.80, 0.52, 0.72));
                    for i in 0..3 {
                        let a = base_a + i as f32 * (2.0 * PI / 3.0);
                        self.d2d_ctx.DrawLine(
                            pt(cx + a.cos() * 3.4, cy + a.sin() * 3.4),
                            pt(cx + a.cos() * (rect.w * 0.27), cy + a.sin() * (rect.h * 0.27)),
                            spoke_br,
                            1.1,
                            None,
                        );
                    }
                }
            }

            // Thin white concentric inner disc ring for YouTube Music spinning disc
            if art_style == ArtStyle::YtDisc && is_circle {
                let inner_ring = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.34,
                    radiusY: rect.h * 0.34,
                };
                self.d2d_ctx.DrawEllipse(
                    &inner_ring,
                    self.brush(rgba(1.0, 1.0, 1.0, 0.55)),
                    1.1,
                    None,
                );
            }

            // Subtle glossy top-half reflection overlay for Windows 7 Aero jewel cover
            if art_style == ArtStyle::AeroJewel {
                let gloss_rect = RectF::new(
                    rect.x + 1.0,
                    rect.y + 1.0,
                    (rect.w - 2.0).max(1.0),
                    (rect.h * 0.46).max(1.0),
                );
                let gr = if is_circle {
                    gloss_rect.h * 0.5
                } else {
                    radius.min(gloss_rect.h * 0.5)
                };
                self.d2d_ctx.FillRoundedRectangle(
                    &rounded_rect(gloss_rect, gr),
                    self.brush(rgba(1.0, 1.0, 1.0, 0.20)),
                );
            }

            // Delicate Liquid Glass top specular edge highlight for Squircle / Circle artwork
            if matches!(art_style, ArtStyle::Squircle | ArtStyle::Circle) && rect.w > 18.0 {
                let light = ui.cfg.theme.is_light();
                if is_circle {
                    let spec = D2D1_ELLIPSE {
                        point: pt(cx, cy - rect.h * 0.28),
                        radiusX: rect.w * 0.28,
                        radiusY: rect.h * 0.11,
                    };
                    self.d2d_ctx.FillEllipse(
                        &spec,
                        self.brush(rgba(1.0, 1.0, 1.0, if light { 0.22 } else { 0.10 })),
                    );
                } else {
                    let pad = radius.max(5.0).min(rect.w * 0.32);
                    self.d2d_ctx.DrawLine(
                        pt(rect.x + pad, rect.y + 1.0),
                        pt(rect.right() - pad, rect.y + 1.0),
                        self.brush(rgba(1.0, 1.0, 1.0, if light { 0.52 } else { 0.28 })),
                        1.0,
                        None,
                    );
                }
            }

            let (border_col, border_w) = match art_style {
                ArtStyle::NeonFrame => (rgb_a(ui.effective_accent(), 0.92), 1.5),
                ArtStyle::HyperSquircle => (rgb_a(ui.effective_accent(), 0.72), 1.35),
                ArtStyle::CassetteReel => (rgba(0.88, 0.68, 0.36, 0.82), 1.45),
                ArtStyle::AeroJewel => (rgba(0.92, 0.98, 1.0, 0.85), 1.4),
                ArtStyle::WaAvatar => (rgb_a(ui.effective_accent(), 0.72), 1.3),
                ArtStyle::YtDisc => (rgb_a(ui.effective_accent(), 0.78), 1.35),
                ArtStyle::PocketWatch => (rgb_a(ui.effective_palette().1, 0.82), 1.4),
                ArtStyle::ZzzTape => (rgb_a(ui.effective_accent(), 0.90), 1.55),
                ArtStyle::StellarOrb => (rgb_a(ui.effective_accent(), 0.82), 1.35),
                ArtStyle::DiscordAvatar => (
                    if ui.media.playing {
                        rgb_a(ui.effective_palette().1, 0.88)
                    } else {
                        rgba(1.0, 1.0, 1.0, 0.25)
                    },
                    if ui.media.playing { 1.65 } else { 1.1 },
                ),
                ArtStyle::ItemSlot => (rgba(0.46, 0.54, 0.50, 0.88), 1.4),
                ArtStyle::TacReticle => (rgb_a(ui.effective_accent(), 0.75), 1.3),
                ArtStyle::CrystalPortrait => (rgba(1.0, 1.0, 1.0, 0.92), 1.65),
                ArtStyle::HeroFrame => (rgb_a(ui.effective_accent(), 0.92), 1.75),
                ArtStyle::TwinRibbon => (rgb_a(ui.effective_accent(), 0.92), 1.55),
                ArtStyle::Circle => (rgba(1.0, 1.0, 1.0, 0.82), 1.5),
                ArtStyle::Vinyl => (rgb_a(ui.effective_accent(), 0.65), 1.3),
                ArtStyle::Framed => (rgba(1.0, 1.0, 1.0, 0.32), 1.0),
                ArtStyle::Squircle => (
                    if ui.cfg.theme.is_light() {
                        rgba(1.0, 1.0, 1.0, 0.72)
                    } else {
                        rgba(1.0, 1.0, 1.0, 0.42)
                    },
                    1.15,
                ),
            };
            let bbr = self.brush(border_col);
            if is_circle {
                let ell = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.5,
                    radiusY: rect.h * 0.5,
                };
                self.d2d_ctx.DrawEllipse(&ell, bbr, border_w, None);
            } else {
                self.d2d_ctx
                    .DrawRoundedRectangle(&rounded_rect(rect, radius), bbr, border_w, None);
            }
            // Signature WhatsApp green online/voice badge dot at bottom-right of avatar
            if (art_style == ArtStyle::WaAvatar || art_style == ArtStyle::DiscordAvatar) && rect.w >= 26.0 {
                let r = rect.w * 0.5;
                let bx = rect.right() - r * 0.22;
                let by = rect.bottom() - r * 0.22;
                let br_dot = (rect.w * 0.12).clamp(3.0, 6.5);
                let dot = D2D1_ELLIPSE {
                    point: pt(bx, by),
                    radiusX: br_dot,
                    radiusY: br_dot,
                };
                let (fill_c, cut_c) = if art_style == ArtStyle::DiscordAvatar {
                    (rgb_a(ui.effective_palette().1, 1.0), rgba(0.169, 0.176, 0.192, 1.0))
                } else {
                    (rgb_a(ui.effective_accent(), 1.0), rgba(0.043, 0.078, 0.102, 1.0))
                };
                self.d2d_ctx.FillEllipse(&dot, self.brush(fill_c));
                self.d2d_ctx.DrawEllipse(&dot, self.brush(cut_c), 1.6, None);
            }
            // Extra theme-specific artwork overlays
            match art_style {
                ArtStyle::PocketWatch if is_circle => {
                    let c2 = ui.effective_palette().1;
                    let ring_r = rect.w * 0.42;
                    let inner = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: ring_r, radiusY: ring_r };
                    let g_col = rgb_a(c2, 0.78);
                    let s_col = rgba(0.88, 0.92, 0.98, 0.80);
                    self.d2d_ctx.DrawEllipse(&inner, self.brush(g_col), 0.95, None);
                    // 12 clock-face hour tick marks (longer gold at 12,3,6,9; silver dots otherwise)
                    for h_idx in 0..12 {
                        let a = h_idx as f32 * (2.0 * PI / 12.0);
                        if h_idx % 3 == 0 {
                            let r0 = rect.w * 0.35;
                            let r1 = rect.w * 0.46;
                            self.d2d_ctx.DrawLine(
                                pt(cx + a.cos() * r0, cy + a.sin() * r0),
                                pt(cx + a.cos() * r1, cy + a.sin() * r1),
                                self.brush(g_col),
                                1.2,
                                None,
                            );
                        } else {
                            let r_dot = rect.w * 0.415;
                            let hd = D2D1_ELLIPSE {
                                point: pt(cx + a.cos() * r_dot, cy + a.sin() * r_dot),
                                radiusX: 0.9,
                                radiusY: 0.9,
                            };
                            self.d2d_ctx.FillEllipse(&hd, self.brush(s_col));
                        }
                    }
                    // Delicate gold pocket-watch winder crown & sweeping second hand
                    if rect.w >= 40.0 {
                        let gbr = self.brush(g_col);
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(cx - 2.2, rect.y - 3.6, 4.4, 3.8)),
                            gbr,
                        );
                        let bow = D2D1_ELLIPSE { point: pt(cx, rect.y - 5.2), radiusX: 3.4, radiusY: 2.2 };
                        self.d2d_ctx.DrawEllipse(&bow, gbr, 1.0, None);
                    }
                    // Subtle golden second-hand tick riding the bezel while playing
                    if ui.media.playing {
                        let sec_a = -PI * 0.5 + (ui.anim_epoch.elapsed().as_secs_f32() * 0.55) % (2.0 * PI);
                        let r_in = rect.w * 0.30;
                        let r_out = rect.w * 0.44;
                        self.d2d_ctx.DrawLine(
                            pt(cx + sec_a.cos() * r_in, cy + sec_a.sin() * r_in),
                            pt(cx + sec_a.cos() * r_out, cy + sec_a.sin() * r_out),
                            self.brush(rgba(1.0, 0.94, 0.72, 0.82)),
                            1.15,
                            None,
                        );
                    }
                }
                ArtStyle::ZzzTape => {
                    let c1 = ui.effective_accent();
                    let c2 = ui.effective_palette().1;
                    if is_circle {
                        let groove = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rect.w * 0.36, radiusY: rect.h * 0.36 };
                        self.d2d_ctx.DrawEllipse(&groove, self.brush(rgba(0.0, 0.0, 0.0, 0.44)), 1.2, None);
                        // Subtle outer notched kinetic Drive-Disc ring
                        let r_out = rect.w * 0.47;
                        let notch_br = self.brush(rgb_a(c1, 0.55));
                        let base_a = angle_deg * (PI / 180.0);
                        for i in 0..8 {
                            let a = base_a * 0.5 + i as f32 * (2.0 * PI / 8.0);
                            self.d2d_ctx.DrawLine(
                                pt(cx + a.cos() * (r_out - 2.0), cy + a.sin() * (r_out - 2.0)),
                                pt(cx + a.cos() * r_out, cy + a.sin() * r_out),
                                notch_br,
                                1.1,
                                None,
                            );
                        }
                        // Spinning 3-spoke Drive-Disc blades in c2
                        let obr = self.brush(rgb_a(c2, 0.95));
                        for i in 0..3 {
                            let a = base_a + i as f32 * (2.0 * PI / 3.0);
                            self.d2d_ctx.DrawLine(
                                pt(cx + a.cos() * 4.5, cy + a.sin() * 4.5),
                                pt(cx + a.cos() * (rect.w * 0.34), cy + a.sin() * (rect.h * 0.34)),
                                obr,
                                1.9,
                                None,
                            );
                        }
                        let hub = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: 4.4, radiusY: 4.4 };
                        self.d2d_ctx.DrawEllipse(&hub, self.brush(rgb_a(c1, 0.95)), 1.7, None);
                        let dot = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: 1.9, radiusY: 1.9 };
                        self.d2d_ctx.FillEllipse(&dot, self.brush(rgba(0.06, 0.06, 0.07, 0.96)));
                    } else {
                        // Jet-black comic hard-shadow offset (+2.2, +2.2) along right & bottom edges
                        let sh_br = self.brush(rgba(0.0, 0.0, 0.0, 0.80));
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(rect.right(), rect.y + 2.2, 2.2, rect.h)),
                            sh_br,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(rect.x + 2.2, rect.bottom(), rect.w, 2.2)),
                            sh_br,
                        );
                        // Bold orange L-brackets with crisp outer black shadow on Card art
                        let obr = self.brush(rgb_a(c2, 0.96));
                        let l = 7.5f32;
                        self.d2d_ctx.DrawLine(pt(rect.x + 1.0, rect.y + 1.0), pt(rect.x + l + 1.0, rect.y + 1.0), sh_br, 2.2, None);
                        self.d2d_ctx.DrawLine(pt(rect.x + 1.0, rect.y + 1.0), pt(rect.x + 1.0, rect.y + l + 1.0), sh_br, 2.2, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x + l, rect.y), obr, 2.1, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x, rect.y + l), obr, 2.1, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right() - l, rect.bottom()), obr, 2.1, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right(), rect.bottom() - l), obr, 2.1, None);
                        // Random Play VHS spine tab (two horizontal micro-stripes in c1 & c2 along top-right edge)
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(rect.right() - 11.5, rect.y + 2.6, 8.5, 2.0)),
                            self.brush(rgb_a(c1, 0.95)),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(rect.right() - 8.5, rect.y + 5.6, 5.5, 1.8)),
                            self.brush(rgb_a(c2, 0.95)),
                        );
                    }
                }
                ArtStyle::StellarOrb => {
                    let c2 = ui.effective_palette().1;
                    if is_circle {
                        let or = rect.w * 0.39;
                        let orb = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: or, radiusY: or };
                        self.d2d_ctx.DrawEllipse(&orb, self.brush(rgb_a(c2, 0.62)), 1.0, None);
                        let base_a = angle_deg * (PI / 180.0);
                        let gbr = self.brush(rgb_a(ui.effective_accent(), 0.96));
                        for i in 0..2 {
                            let a = base_a + i as f32 * PI;
                            let sd = D2D1_ELLIPSE {
                                point: pt(cx + a.cos() * or, cy + a.sin() * or),
                                radiusX: 1.5,
                                radiusY: 1.5,
                            };
                            self.d2d_ctx.FillEllipse(&sd, gbr);
                        }
                    } else {
                        // Light Cone frame: inner cyan corner ticks + golden 4-point starburst top-right
                        let cbr = self.brush(rgb_a(c2, 0.68));
                        let tk = 4.5f32;
                        self.d2d_ctx.DrawLine(pt(rect.x + 2.5, rect.y + 2.5), pt(rect.x + 2.5 + tk, rect.y + 2.5), cbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(rect.x + 2.5, rect.y + 2.5), pt(rect.x + 2.5, rect.y + 2.5 + tk), cbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(rect.right() - 2.5, rect.bottom() - 2.5), pt(rect.right() - 2.5 - tk, rect.bottom() - 2.5), cbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(rect.right() - 2.5, rect.bottom() - 2.5), pt(rect.right() - 2.5, rect.bottom() - 2.5 - tk), cbr, 1.0, None);
                        let sx = rect.right() - 2.0;
                        let sy = rect.y + 2.0;
                        let len = 4.6f32;
                        let tw = 1.1f32;
                        let gbr = self.brush(rgb_a(ui.effective_accent(), 0.96));
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx + tw, sy), pt(sx, sy + len), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx, sy + len), pt(sx - tw, sy), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx, sy - tw), pt(sx + len, sy), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx + len, sy), pt(sx, sy + tw), gbr);
                        let core = D2D1_ELLIPSE { point: pt(sx, sy), radiusX: 1.1, radiusY: 1.1 };
                        self.d2d_ctx.FillEllipse(&core, self.brush(rgba(1.0, 0.99, 0.94, 1.0)));
                    }
                }
                ArtStyle::TacReticle => {
                    let abr = self.brush(rgb_a(ui.effective_accent(), 0.78));
                    if is_circle {
                        let r = rect.w * 0.42;
                        self.d2d_ctx.DrawLine(pt(cx - r, cy), pt(cx - r * 0.52, cy), abr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(cx + r * 0.52, cy), pt(cx + r, cy), abr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(cx, cy - r), pt(cx, cy - r * 0.52), abr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(cx, cy + r * 0.52), pt(cx, cy + r), abr, 1.0, None);
                    } else {
                        let t = 5.0f32;
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x + t, rect.y), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x, rect.y + t), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.y), pt(rect.right() - t, rect.y), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.y), pt(rect.right(), rect.y + t), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.bottom()), pt(rect.x + t, rect.bottom()), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.bottom()), pt(rect.x, rect.bottom() - t), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right() - t, rect.bottom()), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right(), rect.bottom() - t), abr, 1.4, None);
                    }
                }
                ArtStyle::CrystalPortrait => {
                    // Hovering miniature faceted green crystal diamond on top corner
                    let dx = rect.right() - 4.0;
                    let dy = rect.y + 4.0;
                    let dh = if is_circle { 4.8 } else { 6.6 };
                    let dw = dh * 0.56;
                    self.fill_triangle(&self.d2d_ctx, pt(dx, dy - dh), pt(dx - dw, dy), pt(dx, dy + dh), self.brush(rgba(0.38, 0.96, 0.40, 0.98)));
                    self.fill_triangle(&self.d2d_ctx, pt(dx, dy - dh), pt(dx, dy + dh), pt(dx + dw, dy), self.brush(rgba(0.08, 0.62, 0.20, 0.98)));
                    self.d2d_ctx.DrawLine(pt(dx, dy - dh), pt(dx - dw, dy), self.brush(rgba(1.0, 1.0, 1.0, 0.88)), 0.9, None);
                }
                ArtStyle::HeroFrame => {
                    let (c1, c2) = ui.effective_palette();
                    if ui.media.playing {
                        if is_circle {
                            let halo = D2D1_ELLIPSE {
                                point: pt(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5),
                                radiusX: rect.w * 0.5 + 1.8,
                                radiusY: rect.h * 0.5 + 1.8,
                            };
                            self.d2d_ctx.DrawEllipse(&halo, self.brush(rgb_a(c2, 0.45)), 1.0, None);
                        } else {
                            let outer = RectF::new(rect.x - 1.6, rect.y - 1.6, rect.w + 3.2, rect.h + 3.2);
                            self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(outer, 8.2), self.brush(rgb_a(c2, 0.45)), 1.0, None);
                        }
                    }
                    let cx = rect.x + rect.w * 0.5;
                    if is_circle {
                        let ty = rect.y + 1.0;
                        let gbr = self.brush(rgb_a(c1, 0.96));
                        self.fill_triangle(&self.d2d_ctx, pt(cx - 3.6, ty + 1.8), pt(cx, ty - 2.6), pt(cx + 3.6, ty + 1.8), gbr);
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, ty + 0.5), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgb_a(c2, 0.98)));
                    } else {
                        let sd = 2.4;
                        let gbr = self.brush(rgb_a(c1, 0.96));
                        for (sx, sy) in [
                            (rect.x + 1.0, rect.y + 1.0),
                            (rect.right() - 1.0, rect.y + 1.0),
                            (rect.x + 1.0, rect.bottom() - 1.0),
                            (rect.right() - 1.0, rect.bottom() - 1.0),
                        ] {
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sd), pt(sx - sd, sy), pt(sx, sy + sd), gbr);
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sd), pt(sx, sy + sd), pt(sx + sd, sy), gbr);
                        }
                        let ty = rect.y;
                        self.fill_triangle(&self.d2d_ctx, pt(cx - 6.0, ty + 1.6), pt(cx - 2.0, ty - 3.8), pt(cx, ty + 0.8), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(cx, ty + 0.8), pt(cx + 2.0, ty - 3.8), pt(cx + 6.0, ty + 1.6), gbr);
                        let cbr = self.brush(rgb_a(c2, 0.98));
                        self.fill_triangle(&self.d2d_ctx, pt(cx, ty - 4.4), pt(cx - 2.1, ty - 0.6), pt(cx, ty + 2.6), cbr);
                        self.fill_triangle(&self.d2d_ctx, pt(cx, ty - 4.4), pt(cx, ty + 2.6), pt(cx + 2.1, ty - 0.6), cbr);
                        // Emerald-Green Ultimate-Ready indicator dot at top-right corner
                        let ux = rect.right() - 3.5;
                        let uy = rect.y + 3.5;
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(ux, uy), radiusX: 3.4, radiusY: 3.4 }, gbr);
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(ux, uy), radiusX: 2.3, radiusY: 2.3 }, self.brush(rgba(0.18, 0.91, 0.42, 0.99)));
                        // Lv. 15 beveled gold Hero Shield badge at bottom-right corner
                        let lx = rect.right() - 4.5;
                        let ly = rect.bottom() - 4.5;
                        let ld = 4.6;
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ld), pt(lx - ld * 0.88, ly), pt(lx, ly + ld), self.brush(rgba(0.05, 0.08, 0.18, 0.96)));
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ld), pt(lx, ly + ld), pt(lx + ld * 0.88, ly), self.brush(rgba(0.05, 0.08, 0.18, 0.96)));
                        let ldi = 2.6;
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ldi), pt(lx - ldi * 0.8, ly), pt(lx, ly + ldi), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ldi), pt(lx, ly + ldi), pt(lx + ldi * 0.8, ly), gbr);
                        // Mini crimson-gold dual underline along bottom inner edge of portrait
                        let bw = (rect.w - 14.0).max(16.0);
                        let bx = rect.x + 5.0;
                        let by = rect.bottom() - 5.6;
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(RectF::new(bx, by, bw, 2.0), 1.0), self.brush(rgb_a(c2, 0.95)));
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(RectF::new(bx, by + 2.4, bw * 0.80, 1.4), 0.7), self.brush(rgb_a(c1, 0.95)));
                    }
                }
                ArtStyle::ItemSlot => {
                    // Active/Selected Minecraft Hotbar slot frame (refined silver-sage stone)
                    let dk = self.brush(rgba(0.10, 0.12, 0.14, 0.86));
                    self.d2d_ctx.DrawLine(pt(rect.x + 1.2, rect.y + 1.2), pt(rect.right() - 1.2, rect.y + 1.2), dk, 1.2, None);
                    self.d2d_ctx.DrawLine(pt(rect.x + 1.2, rect.y + 1.2), pt(rect.x + 1.2, rect.bottom() - 1.2), dk, 1.2, None);
                    let lt = self.brush(rgba(0.78, 0.86, 0.82, 0.58));
                    self.d2d_ctx.DrawLine(pt(rect.x + 1.2, rect.bottom() - 1.2), pt(rect.right() - 1.2, rect.bottom() - 1.2), lt, 1.2, None);
                    self.d2d_ctx.DrawLine(pt(rect.right() - 1.2, rect.y + 1.2), pt(rect.right() - 1.2, rect.bottom() - 1.2), lt, 1.2, None);
                    self.d2d_ctx.DrawRectangle(
                        &d2d_rect(RectF::new(rect.x - 1.0, rect.y - 1.0, rect.w + 2.0, rect.h + 2.0)),
                        self.brush(rgba(0.76, 0.84, 0.80, 0.86)),
                        1.8,
                        None,
                    );
                    self.d2d_ctx.DrawRectangle(
                        &d2d_rect(RectF::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0)),
                        self.brush(rgba(0.05, 0.06, 0.07, 0.84)),
                        1.0,
                        None,
                    );
                }
                ArtStyle::TwinRibbon => {
                    // Hatsune Miku iconic angled open-frame black/magenta hairtie clips (matching reference)
                    let (c1, c2) = ui.effective_palette();
                    let clip_c = rgb_a(c2, 0.99);
                    let glow_c = rgb_a(c2, 0.30);
                    let dark_c = rgba(0.05, 0.06, 0.10, 0.97);
                    let w = rect.w;
                    let h = rect.h;
                    let cx = rect.x + w * 0.5;
                    let cw = if is_circle {
                        (w * 0.125).clamp(3.2, 4.4)
                    } else {
                        (w * 0.098).clamp(5.0, 7.0)
                    };
                    let ch = cw * 1.72;
                    // Sleek subtle dark Vocaloid headset band arching across top edge in Card mode
                    if !is_circle {
                        let band_y = rect.y - 1.1;
                        self.d2d_ctx.DrawLine(
                            pt(rect.x + cw * 1.5, band_y),
                            pt(rect.right() - cw * 1.5, band_y),
                            self.brush(rgba(0.06, 0.08, 0.13, 0.86)),
                            1.8,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(rect.x + cw * 1.7, band_y - 0.25),
                            pt(rect.right() - cw * 1.7, band_y - 0.25),
                            self.brush(rgb_a(c1, 0.65)),
                            0.75,
                            Some(&self.round_stroke),
                        );
                    }
                    // Iconic angled open-slot hairties tilted outward (±34°) at upper corners
                    let clip_y = if is_circle {
                        rect.y + h * 0.16
                    } else {
                        rect.y + h * 0.07
                    };
                    let x_spread = if is_circle { w * 0.42 } else { w * 0.46 };
                    for side in [-1.0f32, 1.0f32] {
                        let hx = cx + side * x_spread;
                        let hy = clip_y;
                        let rot = Matrix3x2::rotation(side * 34.0, hx, hy);
                        self.d2d_ctx.SetTransform(&rot);
                        let outer_r = rounded_rect(
                            RectF::new(hx - cw * 0.5 - 1.0, hy - ch * 0.5 - 1.0, cw + 2.0, ch + 2.0),
                            1.6,
                        );
                        self.d2d_ctx.FillRoundedRectangle(&outer_r, self.brush(glow_c));
                        let frame_r = rounded_rect(
                            RectF::new(hx - cw * 0.5, hy - ch * 0.5, cw, ch),
                            1.1,
                        );
                        self.d2d_ctx.FillRoundedRectangle(&frame_r, self.brush(dark_c));
                        self.d2d_ctx
                            .DrawRoundedRectangle(&frame_r, self.brush(clip_c), 1.35, None);
                        // Open inner slot giving Miku's signature hollow rectangular hair-clip look
                        let slot_w = (cw * 0.34).max(1.1);
                        let slot_h = (ch * 0.54).max(2.0);
                        let slot_r = rounded_rect(
                            RectF::new(hx - slot_w * 0.5, hy - slot_h * 0.5, slot_w, slot_h),
                            0.5,
                        );
                        self.d2d_ctx
                            .FillRoundedRectangle(&slot_r, self.brush(rgb_a(c1, 0.72)));
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    }
                }
                _ => {}
            }
        }
    }

    /// Draws Hatsune Miku's iconic slender multi-strand flowing turquoise twin-tails behind the cover,
    /// inspired by her classic Vocaloid silhouette with zero overlap against title plaque, progress bar,
    /// or window borders across all Pill sizes and Card heights.
    fn draw_miku_twintails(
        &self,
        rect: RectF,
        t_art: f32,
        ui: &UiState,
        c1: crate::palette::Rgb,
        c2: crate::palette::Rgb,
    ) {
        let w = rect.w;
        let h = rect.h;
        let cx = rect.x + w * 0.5;
        let s = (w / 54.0).clamp(0.42, 1.40);
        // Tight non-overlapping horizontal flare & vertical drop:
        // - Pill (w=24..33): flare 4.0..5.6px, drop 1.8..2.6px (clean above mini progress bar & left of title)
        // - Card (w=54..78): flare 8.6..10.4px, drop 4.2..5.8px (clean above progress bar & left of plaque)
        let flare = lerp((w * 0.175).clamp(4.0, 5.8), (w * 0.162).clamp(8.4, 10.6), t_art);
        let drop = lerp((h * 0.08).clamp(1.6, 2.7), (h * 0.085).clamp(4.0, 5.8), t_art);
        let t = ui.anim_epoch.elapsed().as_secs_f32();
        let rx_b = ui.audio_beat * ui.reactive_intensity();
        let beat_flare = (rx_b * 1.4 * s).min(2.2);

        let hi_col = c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 1.0), 0.40);
        let mid_col = c1;
        let tip_col = c1.lerp(c2, 0.16).lerp(crate::palette::Rgb::new(0.05, 0.12, 0.18), 0.18);
        let tail_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(hi_col, 0.98) },
            D2D1_GRADIENT_STOP { position: 0.45, color: rgb_a(mid_col, 0.97) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(tip_col, 0.95) },
        ];
        let wisp_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(hi_col, 0.90) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(mid_col, 0.78) },
        ];

        unsafe {
            let outline_c = rgba(0.03, 0.09, 0.13, 0.72);
            let shine_c = rgba(0.94, 1.0, 1.0, 0.62);

            for side in [-1.0f32, 1.0f32] {
                let sway = if ui.media.playing {
                    (t * 2.3 + side * 0.8).sin() * (1.15 * s) + side * beat_flare * 0.55
                } else {
                    0.0
                };

                // Narrow root anchored right inside the tilted hair-clip
                let rx = cx + side * (w * 0.43);
                let ry = rect.y + h * lerp(0.16, 0.08, t_art);
                // Main slender ribbon sweeps gently out then curls gracefully INWARD at the tip (reference pose!)
                let tip_x = cx + side * (w * 0.50 + flare * 0.42) + sway;
                let tip_y = rect.bottom() + drop;

                // 1. Delicate outer fluttering wisp splitting outward (classic anime light strand)
                if let Ok(wisp_geom) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = wisp_geom.Open() {
                        let wt_x = cx + side * (w * 0.50 + flare * 0.98) + sway * 1.1;
                        let wt_y = rect.y + h * 0.84 + drop * 0.35;
                        sink.BeginFigure(pt(rx, ry + 0.8 * s), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(cx + side * (w * 0.50 + flare * 0.82), rect.y + h * 0.14),
                            point2: pt(cx + side * (w * 0.50 + flare * 1.04) + sway * 0.55, rect.y + h * 0.56),
                            point3: pt(wt_x, wt_y),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(cx + side * (w * 0.50 + flare * 0.70) + sway * 0.35, rect.y + h * 0.58),
                            point2: pt(cx + side * (w * 0.50 + flare * 0.48), rect.y + h * 0.24),
                            point3: pt(rx, ry + 3.0 * s),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        if sink.Close().is_ok() {
                            if let Ok(wbr) = self.create_linear_brush(
                                pt(rx, ry),
                                pt(wt_x, wt_y),
                                &wisp_stops,
                            ) {
                                self.d2d_ctx.FillGeometry(&wisp_geom, &wbr, None);
                            }
                            self.d2d_ctx.DrawGeometry(
                                &wisp_geom,
                                self.brush(outline_c),
                                (0.65 * s).clamp(0.5, 0.8),
                                None,
                            );
                        }
                    }
                }

                // 2. Main slender S-curved Miku twin-tail ribbon (narrow neck -> graceful outward swell -> tapered inward curl)
                if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        sink.BeginFigure(pt(rx, ry), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(cx + side * (w * 0.50 + flare * 0.78), rect.y + h * 0.10),
                            point2: pt(cx + side * (w * 0.50 + flare * 0.96) + sway * 0.55, rect.y + h * 0.68),
                            point3: pt(tip_x, tip_y),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(cx + side * (w * 0.50 + flare * 0.30) + sway * 0.25, rect.y + h * 0.66),
                            point2: pt(cx + side * (w * 0.50 + flare * 0.24), rect.y + h * 0.24),
                            point3: pt(rx - side * 0.6 * s, ry + 3.8 * s),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        if sink.Close().is_ok() {
                            if let Ok(tbr) = self.create_linear_brush(
                                pt(rx, ry),
                                pt(tip_x, tip_y),
                                &tail_stops,
                            ) {
                                self.d2d_ctx.FillGeometry(&geom, &tbr, None);
                            }
                            self.d2d_ctx.DrawGeometry(
                                &geom,
                                self.brush(outline_c),
                                (0.78 * s).clamp(0.55, 0.90),
                                None,
                            );
                        }
                    }
                }

                // 3. Secondary fine lower inner flick strand (gives multi-strand layered hair ends like reference)
                if let Ok(sub_geom) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = sub_geom.Open() {
                        let st_x = cx + side * (w * 0.50 + flare * 0.08) + sway * 0.45;
                        let st_y = rect.bottom() + drop * 0.62;
                        sink.BeginFigure(
                            pt(cx + side * (w * 0.50 + flare * 0.26), rect.y + h * 0.46),
                            D2D1_FIGURE_BEGIN_FILLED,
                        );
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(cx + side * (w * 0.50 + flare * 0.40), rect.y + h * 0.70),
                            point2: pt(cx + side * (w * 0.50 + flare * 0.26) + sway * 0.3, rect.y + h * 0.92),
                            point3: pt(st_x, st_y),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(cx + side * (w * 0.50 + flare * 0.14), rect.y + h * 0.86),
                            point2: pt(cx + side * (w * 0.50 + flare * 0.14), rect.y + h * 0.62),
                            point3: pt(cx + side * (w * 0.50 + flare * 0.16), rect.y + h * 0.48),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        if sink.Close().is_ok() {
                            self.d2d_ctx.FillGeometry(&sub_geom, self.brush(rgb_a(mid_col, 0.88)), None);
                        }
                    }
                }

                // 4. Crisp anime specular hair highlight thread along outer curve
                if let Ok(hl_geom) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = hl_geom.Open() {
                        sink.BeginFigure(
                            pt(cx + side * (w * 0.50 + flare * 0.28), rect.y + h * 0.16),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(cx + side * (w * 0.50 + flare * 0.68), rect.y + h * 0.22),
                            point2: pt(cx + side * (w * 0.50 + flare * 0.72) + sway * 0.35, rect.y + h * 0.52),
                            point3: pt(cx + side * (w * 0.50 + flare * 0.50) + sway * 0.55, rect.y + h * 0.78),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        if sink.Close().is_ok() {
                            self.d2d_ctx.DrawGeometry(
                                &hl_geom,
                                self.brush(shine_c),
                                (1.05 * s).clamp(0.65, 1.25),
                                Some(&self.round_stroke),
                            );
                        }
                    }
                }
            }
        }
    }

}
