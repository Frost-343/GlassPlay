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
                (0.022 * ui.reactive_fx(ui.audio_bass) + 0.056 * ui.reactive_fx(ui.audio_beat)).min(0.095)
            } else {
                0.0
            };
            let art_scale = 1.0
                + 0.06 * ui.pre_hover_t * (1.0 - ui.expand_t)
                + 0.05 * ui.hover_amount(HitTarget::CardArt) * ui.expand_t
                + beat_pulse;
            let (hair_scale, hair_shift_x) = match design.art {
                ArtStyle::TwinDrills => (lerp(0.80, 0.86, t_art), lerp(0.5, 1.8, t_art)),
                ArtStyle::TwinRibbon => (lerp(0.86, 0.90, t_art), lerp(0.5, 1.0, t_art)),
                ArtStyle::SidePonytail => (lerp(0.88, 0.92, t_art), lerp(1.8, 3.6, t_art)),
                _ => (1.0, 0.0),
            };
            let draw_w = base_w * hair_scale * art_scale;
            let draw_h = base_h * hair_scale * art_scale;
            let morph_art_rect = RectF::new(
                base_x + hair_shift_x - (draw_w - base_w) * 0.5,
                base_y - (draw_h - base_h) * 0.5,
                draw_w,
                draw_h,
            );
            // Theme-matched audio-reactive aura behind/around album art (Pill & Card)
            if rx_int > 0.0 {
                let aura = ui.reactive_fx(ui.audio_bass * 0.48 + ui.audio_beat * 0.78);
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
                            ArtStyle::TwinRibbon => {
                                // Miku Unique Reactive Cover Aura: dual holographic teal/magenta rings + 4 orbiting concert nodes
                                let t_r = ui.anim_epoch.elapsed().as_secs_f32();
                                let r1 = draw_w * (0.56 + 0.10 * ui.audio_beat * rx_int).min(0.72);
                                let r2 = draw_w * (0.64 + 0.12 * ui.audio_treble * rx_int).min(0.80);
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: r1, radiusY: r1 },
                                    self.brush(rgb_a(f.c1, (0.62 * aura).min(0.86))),
                                    1.3,
                                    None,
                                );
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: r2, radiusY: r2 },
                                    self.brush(rgb_a(f.c2, (0.44 * aura).min(0.72))),
                                    1.0,
                                    None,
                                );
                                for k in 0..4usize {
                                    let a = t_r * 2.2 + k as f32 * (PI * 0.5);
                                    let nx = acx + a.cos() * r2;
                                    let ny = acy + a.sin() * r2;
                                    let col = if k % 2 == 0 { f.c1 } else { f.c2 };
                                    self.d2d_ctx.FillEllipse(
                                        &D2D1_ELLIPSE { point: pt(nx, ny), radiusX: 1.6, radiusY: 1.6 },
                                        self.brush(rgb_a(col, (0.85 * aura).min(0.96))),
                                    );
                                }
                            }
                            ArtStyle::TwinDrills => {
                                // Teto Unique Reactive Cover Aura: crimson-gold radial bloom + counter-spinning helical shockwave sparks
                                let t_r = ui.anim_epoch.elapsed().as_secs_f32();
                                let halo_r = draw_w * (0.72 + 0.24 * aura.min(1.1));
                                let stops = [
                                    D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(f.c1, halo_a * 0.95) },
                                    D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(f.c2, halo_a * 0.42) },
                                    D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(f.c2, 0.0) },
                                ];
                                if let Ok(rad) = self.create_radial_brush(pt(acx, acy), halo_r, halo_r, &stops) {
                                    self.d2d_ctx.FillEllipse(
                                        &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: halo_r, radiusY: halo_r },
                                        &rad,
                                    );
                                }
                                let ring_r = draw_w * (0.58 + 0.11 * ui.audio_beat * rx_int).min(0.76);
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: ring_r, radiusY: ring_r },
                                    self.brush(rgb_a(f.c2, (0.64 * aura).min(0.88))),
                                    1.25,
                                    None,
                                );
                                // 3 golden chimera diamond sparks counter-orbiting faster on beats
                                let ang0 = -t_r * 2.8;
                                let d = (1.6 + 1.2 * ui.audio_beat * rx_int).min(3.2);
                                let gbr = self.brush(rgb_a(f.c2, (0.86 * aura).min(0.98)));
                                for k in 0..3usize {
                                    let a = ang0 + k as f32 * (PI * 2.0 / 3.0);
                                    let sx = acx + a.cos() * ring_r;
                                    let sy = acy + a.sin() * ring_r;
                                    self.fill_triangle(&self.d2d_ctx, pt(sx, sy - d), pt(sx + d, sy), pt(sx, sy + d), gbr);
                                    self.fill_triangle(&self.d2d_ctx, pt(sx, sy - d), pt(sx, sy + d), pt(sx - d, sy), gbr);
                                }
                            }
                            ArtStyle::SidePonytail => {
                                // Neru Unique Reactive Cover Aura: incoming-call Keitai vibration sonar brackets (( [ ] ))
                                let vib = (ui.audio_beat * rx_int).clamp(0.0, 1.2);
                                let span = draw_h * 0.34;
                                for ring in 0..2usize {
                                    let rf = ring as f32;
                                    let off = draw_w * 0.50 + 2.8 + rf * 3.6 + vib * (3.2 + rf * 2.4);
                                    let col = if ring == 0 { f.c1 } else { f.c2 };
                                    let alpha = ((0.78 - rf * 0.28) * aura).clamp(0.0, 0.92);
                                    let br = self.brush(rgb_a(col, alpha));
                                    let lw = if ring == 0 { 1.5 } else { 1.1 };
                                    for side in [-1.0f32, 1.0f32] {
                                        let bx = acx + side * off;
                                        let in_x = bx - side * 2.4;
                                        let hh = span * (1.0 - rf * 0.18);
                                        self.d2d_ctx.DrawLine(pt(in_x, acy - hh), pt(bx, acy - hh * 0.55), br, lw, Some(&self.round_stroke));
                                        self.d2d_ctx.DrawLine(pt(bx, acy - hh * 0.55), pt(bx, acy + hh * 0.55), br, lw, Some(&self.round_stroke));
                                        self.d2d_ctx.DrawLine(pt(bx, acy + hh * 0.55), pt(in_x, acy + hh), br, lw, Some(&self.round_stroke));
                                    }
                                }
                            }
                            ArtStyle::YamatoSlash => {
                                // Vergil Unique Reactive Cover Aura: 6 Spiral Swords Mirage Blades orbiting & flaring on beats
                                let t_r = ui.anim_epoch.elapsed().as_secs_f32();
                                let orbit_r = draw_w * (0.58 + 0.13 * ui.audio_beat * rx_int).min(0.78);
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: orbit_r * 0.92, radiusY: orbit_r * 0.92 },
                                    self.brush(rgb_a(f.c1, (0.52 * aura).min(0.80))),
                                    1.2,
                                    None,
                                );
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: orbit_r * 1.04, radiusY: orbit_r * 1.04 },
                                    self.brush(rgb_a(f.c2, (0.36 * aura).min(0.65))),
                                    0.9,
                                    None,
                                );
                                for k in 0..6usize {
                                    let a = t_r * 2.7 + k as f32 * (PI / 3.0);
                                    let cos_a = a.cos();
                                    let sin_a = a.sin();
                                    let px = acx + cos_a * orbit_r;
                                    let py = acy + sin_a * orbit_r;
                                    let tip_x = px + cos_a * (5.8 + 4.0 * ui.audio_beat * rx_int);
                                    let tip_y = py + sin_a * (5.8 + 4.0 * ui.audio_beat * rx_int);
                                    let perp_x = -sin_a * 1.35;
                                    let perp_y = cos_a * 1.35;
                                    let col = if k % 2 == 0 { f.c1 } else { f.c2 };
                                    self.fill_triangle(
                                        &self.d2d_ctx,
                                        pt(px + perp_x, py + perp_y),
                                        pt(tip_x, tip_y),
                                        pt(px - perp_x, py - perp_y),
                                        self.brush(rgb_a(col, (0.88 * aura).min(0.99))),
                                    );
                                }
                            }
                            ArtStyle::DevilCrest => {
                                // Dante Calibrated Reactive Cover Aura: SDT bloom + Royal Guard rings + orbiting molten diamonds
                                let t_r = ui.anim_epoch.elapsed().as_secs_f32();
                                let beat_fx = ui.reactive_fx(ui.audio_beat);
                                let halo_r = draw_w * (0.70 + 0.24 * aura.min(1.08));
                                let stops = [
                                    D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(f.c1, halo_a * 0.92) },
                                    D2D1_GRADIENT_STOP { position: 0.56, color: rgb_a(f.c2, halo_a * 0.46) },
                                    D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(f.c2, 0.0) },
                                ];
                                if let Ok(rad) = self.create_radial_brush(pt(acx, acy), halo_r, halo_r, &stops) {
                                    self.d2d_ctx.FillEllipse(
                                        &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: halo_r, radiusY: halo_r },
                                        &rad,
                                    );
                                }
                                let rg_r = draw_w * (0.55 + 0.14 * beat_fx).min(0.76);
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: rg_r, radiusY: rg_r },
                                    self.brush(rgb_a(f.c2, (0.72 * aura).min(0.92))),
                                    1.45,
                                    None,
                                );
                                self.d2d_ctx.DrawEllipse(
                                    &D2D1_ELLIPSE { point: pt(acx, acy), radiusX: rg_r * 0.89, radiusY: rg_r * 0.89 },
                                    self.brush(rgba(0.90, 0.90, 0.94, (0.42 * aura).min(0.70))),
                                    0.85,
                                    None,
                                );
                                // 4 orbiting molten DSD diamonds around cover
                                for k in 0..4usize {
                                    let a = -t_r * 2.4 + k as f32 * (PI * 0.5);
                                    let sx = acx + a.cos() * rg_r;
                                    let sy = acy + a.sin() * rg_r;
                                    let d = 2.0 + 0.9 * beat_fx;
                                    let dbr = self.brush(if k % 2 == 0 {
                                        rgba(1.0, 0.94, 0.74, (0.86 * aura).min(0.98))
                                    } else {
                                        rgb_a(f.c2, (0.86 * aura).min(0.98))
                                    });
                                    self.fill_triangle(&self.d2d_ctx, pt(sx, sy - d), pt(sx + d * 0.82, sy), pt(sx, sy + d), dbr);
                                    self.fill_triangle(&self.d2d_ctx, pt(sx, sy - d), pt(sx, sy + d), pt(sx - d * 0.82, sy), dbr);
                                }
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
                                    ArtStyle::HeroFrame | ArtStyle::StellarOrb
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
                ArtStyle::TwinRibbon | ArtStyle::TwinDrills => {
                    (lerp(draw_w * 0.5, 11.0 * art_scale, t_art), t_art < 0.15)
                }
                ArtStyle::SidePonytail => {
                    (lerp(draw_w * 0.5, 10.0 * art_scale, t_art), t_art < 0.15)
                }
                ArtStyle::YamatoSlash | ArtStyle::DevilCrest => {
                    (lerp(draw_w * 0.5, 7.0 * art_scale, t_art), t_art < 0.15)
                }
                ArtStyle::Squircle => (lerp(draw_w * 0.5, 13.0 * art_scale, t_art), t_art < 0.08),
            };
            // Animated character hair silhouettes sweeping behind/flanking the cover (Pill & Card!)
            match design.art {
                ArtStyle::TwinRibbon => {
                    self.draw_miku_twintails(morph_art_rect, t_art, ui, f.c1, f.c2);
                }
                ArtStyle::TwinDrills => {
                    self.draw_teto_twindrills(morph_art_rect, t_art, ui, f.c1, f.c2);
                }
                ArtStyle::SidePonytail => {
                    self.draw_neru_ponytail(morph_art_rect, t_art, ui, f.c1, f.c2);
                }
                _ => {}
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
                let light = ui.active_is_light();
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
                ArtStyle::TwinRibbon | ArtStyle::TwinDrills | ArtStyle::SidePonytail => {
                    (rgb_a(ui.effective_accent(), 0.92), 1.55)
                }
                ArtStyle::YamatoSlash => (rgb_a(ui.effective_accent(), 0.94), 1.5),
                ArtStyle::DevilCrest => (rgb_a(ui.effective_accent(), 0.94), 1.6),
                ArtStyle::Circle => (rgba(1.0, 1.0, 1.0, 0.82), 1.5),
                ArtStyle::Vinyl => (rgb_a(ui.effective_accent(), 0.65), 1.3),
                ArtStyle::Framed => (rgba(1.0, 1.0, 1.0, 0.32), 1.0),
                ArtStyle::Squircle => (
                    if ui.active_is_light() {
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
                ArtStyle::TwinDrills => {
                    // Kasane Teto reference details: curved top ahoge (cowlick) + sleek UTAU headphone cups
                    let (c1, c2) = ui.effective_palette();
                    let w = rect.w;
                    let h = rect.h;
                    let cx = rect.x + w * 0.5;
                    let s = (w / 54.0).clamp(0.45, 1.35);
                    let outline_c = rgba(0.18, 0.03, 0.07, 0.88);

                    // 1. Iconic curved crimson ahoge (cowlick) springing from top center of cover
                    let ah_h = if is_circle { (h * 0.14).clamp(3.0, 4.6) } else { (h * 0.125).clamp(5.6, 8.2) };
                    let ah_w = ah_h * 1.15;
                    let ax = cx + w * 0.02;
                    let ay = rect.y + 0.6;
                    if let Ok(ah_g) = self.d2d_factory.CreatePathGeometry() {
                        if let Ok(sink) = ah_g.Open() {
                            sink.BeginFigure(pt(ax - 1.3 * s, ay), D2D1_FIGURE_BEGIN_FILLED);
                            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                                point1: pt(ax - 1.0 * s, ay - ah_h * 0.85),
                                point2: pt(ax + ah_w * 0.52, ay - ah_h * 1.18),
                                point3: pt(ax + ah_w, ay - ah_h * 0.52),
                            });
                            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                                point1: pt(ax + ah_w * 0.55, ay - ah_h * 0.78),
                                point2: pt(ax + 1.0 * s, ay - ah_h * 0.50),
                                point3: pt(ax + 1.4 * s, ay),
                            });
                            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                            if sink.Close().is_ok() {
                                self.d2d_ctx.FillGeometry(&ah_g, self.brush(rgb_a(c1, 0.98)), None);
                                self.d2d_ctx.DrawGeometry(&ah_g, self.brush(outline_c), (0.72 * s).clamp(0.5, 0.85), None);
                            }
                        }
                    }

                    // 2. Subtle UTAU dark-plum/crimson headphone cups tucked on the lower-mid sides (as in reference)
                    let cup_w = (w * 0.075).clamp(2.4, 4.4);
                    let cup_h = (h * 0.25).clamp(7.0, 14.5);
                    let cup_y = rect.y + h * 0.46;
                    let cup_col = c1.lerp(crate::palette::Rgb::new(0.32, 0.10, 0.36), 0.58);
                    for side in [-1.0f32, 1.0f32] {
                        let hx = cx + side * (w * 0.50 - cup_w * 0.15);
                        let rr = rounded_rect(
                            RectF::new(hx - cup_w * 0.5, cup_y - cup_h * 0.5, cup_w, cup_h),
                            cup_w * 0.5,
                        );
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(rgb_a(cup_col, 0.94)));
                        self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(outline_c), 0.85, None);
                        // Tiny metallic highlight pip on headphone cup
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(
                                RectF::new(hx - cup_w * 0.22, cup_y - cup_h * 0.24, cup_w * 0.44, cup_h * 0.48),
                                cup_w * 0.22,
                            ),
                            self.brush(rgb_a(c2, 0.65)),
                        );
                    }
                }
                ArtStyle::SidePonytail => {
                    // Akita Neru iconic single black/yellow angled hair-clip on the left + flip-phone LED on right
                    let (c1, c2) = ui.effective_palette();
                    let w = rect.w;
                    let h = rect.h;
                    let cx = rect.x + w * 0.5;
                    let cw = if is_circle {
                        (w * 0.135).clamp(3.4, 4.8)
                    } else {
                        (w * 0.105).clamp(5.2, 7.2)
                    };
                    let ch = cw * 1.65;
                    let clip_y = if is_circle {
                        rect.y + h * 0.17
                    } else {
                        rect.y + h * 0.09
                    };
                    let hx = cx - if is_circle { w * 0.42 } else { w * 0.46 };
                    let hy = clip_y;
                    let rot = Matrix3x2::rotation(-34.0, hx, hy);
                    self.d2d_ctx.SetTransform(&rot);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(
                            RectF::new(hx - cw * 0.5 - 1.0, hy - ch * 0.5 - 1.0, cw + 2.0, ch + 2.0),
                            1.6,
                        ),
                        self.brush(rgb_a(c1, 0.30)),
                    );
                    let frame_r = rounded_rect(RectF::new(hx - cw * 0.5, hy - ch * 0.5, cw, ch), 1.1);
                    self.d2d_ctx.FillRoundedRectangle(&frame_r, self.brush(rgba(0.06, 0.06, 0.08, 0.98)));
                    self.d2d_ctx.DrawRoundedRectangle(&frame_r, self.brush(rgb_a(c1, 0.98)), 1.35, None);
                    // Inner amber backlit bar inside hair-clip
                    let slot_w = (cw * 0.34).max(1.1);
                    let slot_h = (ch * 0.54).max(2.0);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(hx - slot_w * 0.5, hy - slot_h * 0.5, slot_w, slot_h), 0.5),
                        self.brush(rgb_a(c2, 0.92)),
                    );
                    self.d2d_ctx.SetTransform(&Matrix3x2::identity());

                    // Miniature flip-phone antenna LED pip on opposite upper-right corner
                    let lx = cx + if is_circle { w * 0.38 } else { w * 0.42 };
                    let ly = clip_y + 1.0;
                    let led_r = if is_circle { 1.7 } else { 2.1 } + ui.audio_beat * ui.reactive_intensity() * 0.7;
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(lx, ly), radiusX: led_r + 1.5, radiusY: led_r + 1.5 },
                        self.brush(rgb_a(c2, 0.32)),
                    );
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(lx, ly), radiusX: led_r, radiusY: led_r },
                        self.brush(rgb_a(c1, 0.98)),
                    );
                }
                ArtStyle::YamatoSlash => {
                    // Vergil Iconic Cover Frame: Forged Yamato steel double-bevel + tapered SDT crystal blade-spurs + 4-pt katana glint + gold Tsuba clasps
                    let (c1, c2) = ui.effective_palette();
                    let sl = (rect.w * 0.27).clamp(7.0, 15.5);
                    let br1 = self.brush(rgb_a(c1, 0.98));
                    let br2 = self.brush(rgb_a(c2, 0.96));
                    let brw = self.brush(rgba(0.97, 0.99, 1.0, 0.98));
                    let brg = self.brush(rgba(0.94, 0.81, 0.44, 0.95));

                    // Crisp inner mirror-steel hairline bevel inside cover border
                    let in_r = RectF::new(rect.x + 1.8, rect.y + 1.8, (rect.w - 3.6).max(4.0), (rect.h - 3.6).max(4.0));
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(in_r, (radius - 1.5).max(1.5)),
                        self.brush(rgba(0.90, 0.97, 1.0, 0.40)),
                        0.8,
                        None,
                    );

                    // Top-left tapered spectral-cyan Yamato blade-spur + white razor core + 4-pt katana star glint
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(rect.x - 2.5, rect.y + sl),
                        pt(rect.x - 2.4, rect.y - 2.4),
                        pt(rect.x + sl, rect.y - 2.5),
                        self.brush(rgb_a(c1, 0.28)),
                    );
                    self.d2d_ctx.DrawLine(pt(rect.x - 2.2, rect.y + sl), pt(rect.x + sl, rect.y - 2.2), br1, 2.5, Some(&self.round_stroke));
                    self.d2d_ctx.DrawLine(pt(rect.x - 0.8, rect.y + sl * 0.84), pt(rect.x + sl * 0.84, rect.y - 0.8), brw, 1.0, Some(&self.round_stroke));
                    // 4-point katana lens-glint star at top-left slash intersection
                    let gx_s = rect.x + sl * 0.36;
                    let gy_s = rect.y + sl * 0.36 - 1.2;
                    let gs = (rect.w * 0.085).clamp(2.4, 4.6);
                    self.d2d_ctx.DrawLine(pt(gx_s - gs, gy_s), pt(gx_s + gs, gy_s), brw, 0.9, None);
                    self.d2d_ctx.DrawLine(pt(gx_s, gy_s - gs), pt(gx_s, gy_s + gs), brw, 0.9, None);

                    // Bottom-right tapered Sin Devil Trigger royal-violet counter-slash + white core
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(rect.right() - sl, rect.bottom() + 2.5),
                        pt(rect.right() + 2.4, rect.bottom() + 2.4),
                        pt(rect.right() + 2.5, rect.bottom() - sl),
                        self.brush(rgb_a(c2, 0.28)),
                    );
                    self.d2d_ctx.DrawLine(pt(rect.right() - sl, rect.bottom() + 2.2), pt(rect.right() + 2.2, rect.bottom() - sl), br2, 2.5, Some(&self.round_stroke));
                    self.d2d_ctx.DrawLine(pt(rect.right() - sl * 0.84, rect.bottom() + 0.8), pt(rect.right() + 0.8, rect.bottom() - sl * 0.84), brw, 1.0, Some(&self.round_stroke));

                    // Antique gold Yamato Tsuba corner clasps + corner studs at top-right & bottom-left
                    let arm = (rect.w * 0.14).clamp(3.6, 7.6);
                    self.d2d_ctx.DrawLine(pt(rect.right() - arm, rect.y - 0.9), pt(rect.right() + 0.9, rect.y - 0.9), brg, 1.5, None);
                    self.d2d_ctx.DrawLine(pt(rect.right() + 0.9, rect.y - 0.9), pt(rect.right() + 0.9, rect.y + arm), brg, 1.5, None);
                    self.d2d_ctx.DrawLine(pt(rect.x - 0.9, rect.bottom() - arm), pt(rect.x - 0.9, rect.bottom() + 0.9), brg, 1.5, None);
                    self.d2d_ctx.DrawLine(pt(rect.x - 0.9, rect.bottom() + 0.9), pt(rect.x + arm, rect.bottom() + 0.9), brg, 1.5, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rect.right() + 0.5, rect.y - 0.5), radiusX: 1.35, radiusY: 1.35 }, brg);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rect.x - 0.5, rect.bottom() + 0.5), radiusX: 1.35, radiusY: 1.35 }, brg);

                    // Expanded Card: gleaming Yamato katana-crest diamond pips centered on top & bottom rim
                    if ui.expand_t > 0.45 {
                        let ca = smoothstep(0.45, 0.95, ui.expand_t);
                        let cx = rect.x + rect.w * 0.5;
                        let top_br = self.brush(rgb_a(c1, 0.95 * ca));
                        let bot_br = self.brush(rgb_a(c2, 0.95 * ca));
                        self.fill_triangle(&self.d2d_ctx, pt(cx - 4.6, rect.y - 0.5), pt(cx, rect.y - 3.6), pt(cx + 4.6, rect.y - 0.5), top_br);
                        self.fill_triangle(&self.d2d_ctx, pt(cx - 4.6, rect.bottom() + 0.5), pt(cx, rect.bottom() + 3.6), pt(cx + 4.6, rect.bottom() + 0.5), bot_br);
                    }
                }
                ArtStyle::DevilCrest => {
                    // Dante: brushed gunmetal inner bevel + sculpted SDT winged horns & molten claw-clasps
                    let (c1, c2) = ui.effective_palette();
                    let sp = (rect.w * 0.18).clamp(4.8, 10.5);
                    let gm_br = self.brush(rgba(0.80, 0.82, 0.87, 0.74));
                    let c1_br = self.brush(rgb_a(c1, 0.98));
                    let c2_br = self.brush(rgb_a(c2, 0.96));
                    let dk_br = self.brush(rgba(0.24, 0.04, 0.06, 0.96));
                    // Brushed gunmetal-silver inner bevel frame
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(RectF::new(rect.x + 1.0, rect.y + 1.0, (rect.w - 2.0).max(4.0), (rect.h - 2.0).max(4.0)), 6.2),
                        gm_br,
                        0.85,
                        None,
                    );
                    // Upper-left sculpted SDT winged horn (dark outer horn + crimson blade + magma inner rim + silver rivet)
                    self.fill_triangle(&self.d2d_ctx, pt(rect.x - 1.8, rect.y + sp), pt(rect.x - 2.8, rect.y - 3.0), pt(rect.x + sp * 0.92, rect.y - 1.5), dk_br);
                    self.fill_triangle(&self.d2d_ctx, pt(rect.x - 1.2, rect.y + sp * 0.84), pt(rect.x - 2.2, rect.y - 2.2), pt(rect.x + sp * 0.82, rect.y - 1.0), c1_br);
                    self.d2d_ctx.DrawLine(pt(rect.x - 2.0, rect.y - 2.0), pt(rect.x + sp * 0.76, rect.y - 0.8), c2_br, 0.95, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rect.x + 1.6, rect.y + 1.6), radiusX: 1.05, radiusY: 1.05 }, gm_br);
                    // Upper-right sculpted SDT winged horn
                    self.fill_triangle(&self.d2d_ctx, pt(rect.right() + 1.8, rect.y + sp), pt(rect.right() + 2.8, rect.y - 3.0), pt(rect.right() - sp * 0.92, rect.y - 1.5), dk_br);
                    self.fill_triangle(&self.d2d_ctx, pt(rect.right() + 1.2, rect.y + sp * 0.84), pt(rect.right() + 2.2, rect.y - 2.2), pt(rect.right() - sp * 0.82, rect.y - 1.0), c1_br);
                    self.d2d_ctx.DrawLine(pt(rect.right() + 2.0, rect.y - 2.0), pt(rect.right() - sp * 0.76, rect.y - 0.8), c2_br, 0.95, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rect.right() - 1.6, rect.y + 1.6), radiusX: 1.05, radiusY: 1.05 }, gm_br);
                    // Lower molten claw-clasps
                    self.fill_triangle(&self.d2d_ctx, pt(rect.x - 1.2, rect.bottom() - sp * 0.72), pt(rect.x - 1.6, rect.bottom() + 1.8), pt(rect.x + sp * 0.74, rect.bottom() + 1.2), c2_br);
                    self.fill_triangle(&self.d2d_ctx, pt(rect.right() + 1.2, rect.bottom() - sp * 0.72), pt(rect.right() + 1.6, rect.bottom() + 1.8), pt(rect.right() - sp * 0.74, rect.bottom() + 1.2), c2_br);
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

                // Narrow root anchored cleanly at the outer side of the cover (|[Caratula]|)
                let rx = cx + side * (w * 0.49);
                let ry = rect.y + h * lerp(0.16, 0.08, t_art);
                // Main slender ribbon sweeps gently out then curls gracefully INWARD at the tip
                let tip_x = cx + side * (w * 0.50 + flare * 0.48) + sway;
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

    /// Draws Kasane Teto's iconic wide-mouth hollow inverted-cone twin-drills (`\ /` V-angle):
    /// wide open dark-hollow oval funnel at the top, 5 tightly stacked tapering cylindrical spiral rings,
    /// cylindrical rose-pink specular shading, and a playful corkscrew curl dangling at the bottom tip.
    fn draw_teto_twindrills(
        &self,
        rect: RectF,
        t_art: f32,
        ui: &UiState,
        c1: crate::palette::Rgb,
        _c2: crate::palette::Rgb,
    ) {
        let w = rect.w;
        let h = rect.h;
        let cx = rect.x + w * 0.5;
        let s = (w / 54.0).clamp(0.42, 1.40);
        let t = ui.anim_epoch.elapsed().as_secs_f32();
        let rx_b = ui.audio_beat * ui.reactive_intensity();

        // Cylindrical anime crimson shading (deep inner -> glossy bright rose band -> rich crimson outer)
        let hi_col = c1.lerp(crate::palette::Rgb::new(1.0, 0.86, 0.90), 0.42);
        let mid_col = c1;
        let shade_col = c1.lerp(crate::palette::Rgb::new(0.24, 0.03, 0.08), 0.52);
        let cavity_dark = c1.lerp(crate::palette::Rgb::new(0.10, 0.01, 0.04), 0.82);
        let cavity_mid = c1.lerp(crate::palette::Rgb::new(0.28, 0.03, 0.09), 0.60);

        // Wide inverted-cone dimensions sized to flank BOTH sides cleanly outside |[Caratula]|
        let max_rx = lerp((w * 0.175).clamp(3.1, 4.7), (w * 0.172).clamp(7.4, 10.8), t_art);
        let drill_len = lerp((h * 0.78).clamp(15.0, 22.0), (h * 0.80).clamp(36.0, 56.0), t_art);

        unsafe {
            let outline_c = rgba(0.16, 0.02, 0.06, 0.90);
            let outline_w = (0.78 * s).clamp(0.50, 0.92);
            let cav_br = self.brush(rgb_a(cavity_dark, 0.97));

            for side in [-1.0f32, 1.0f32] {
                let swing = if ui.media.playing {
                    (t * 2.5 + side * 0.9).sin() * 2.0 - side * (rx_b * 2.0).min(2.8)
                } else {
                    0.0
                };
                let bob = if ui.media.playing {
                    (t * 3.0 + side * 0.7).cos() * (0.60 * s) + (rx_b * 1.0 * s).min(1.5)
                } else {
                    0.0
                };

                // Position the ENTIRE wide hollow-mouth drill beside |[Caratula]| (inner edge kisses cover!)
                // Gentle `\ /` V-tilt keeps all 5 rings + tip 100% visible alongside the cover.
                let top_x = cx + side * (w * 0.50 + max_rx * 0.96);
                let top_y = rect.y + h * lerp(0.15, 0.12, t_art) + bob * 0.35;
                let tilt_deg = side * lerp(6.5, 7.5, t_art) + swing;

                let rot = Matrix3x2::rotation(tilt_deg, top_x, top_y);
                self.d2d_ctx.SetTransform(&rot);

                // Cylindrical horizontal gradient across each spiral ring (bright highlight slightly toward outer side)
                let ring_stops = if side < 0.0 {
                    [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(shade_col, 0.99) },
                        D2D1_GRADIENT_STOP { position: 0.32, color: rgb_a(hi_col, 0.99) },
                        D2D1_GRADIENT_STOP { position: 0.66, color: rgb_a(mid_col, 0.99) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(shade_col, 0.99) },
                    ]
                } else {
                    [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(shade_col, 0.99) },
                        D2D1_GRADIENT_STOP { position: 0.34, color: rgb_a(mid_col, 0.99) },
                        D2D1_GRADIENT_STOP { position: 0.68, color: rgb_a(hi_col, 0.99) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(shade_col, 0.99) },
                    ]
                };

                // 1. Playful small S-curved corkscrew tip dangling at the bottom of the drill
                let tip_y0 = top_y + drill_len * 0.86;
                let tip_y1 = top_y + drill_len * 1.08;
                let tip_w = (max_rx * 0.24).max(1.2);
                if let Ok(tg) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = tg.Open() {
                        sink.BeginFigure(pt(top_x - side * tip_w * 0.5, tip_y0), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(top_x + side * tip_w * 1.3, tip_y0 + (tip_y1 - tip_y0) * 0.32),
                            point2: pt(top_x + side * tip_w * 1.1, tip_y0 + (tip_y1 - tip_y0) * 0.80),
                            point3: pt(top_x - side * tip_w * 0.85, tip_y1),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(top_x + side * tip_w * 0.25, tip_y0 + (tip_y1 - tip_y0) * 0.72),
                            point2: pt(top_x - side * tip_w * 0.15, tip_y0 + (tip_y1 - tip_y0) * 0.35),
                            point3: pt(top_x - side * tip_w * 0.5, tip_y0),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        if sink.Close().is_ok() {
                            self.d2d_ctx.FillGeometry(&tg, self.brush(rgb_a(mid_col, 0.98)), None);
                            self.d2d_ctx.DrawGeometry(&tg, self.brush(outline_c), outline_w * 0.9, None);
                        }
                    }
                }

                // 2. Five tightly stacked horizontal-curved tapering spiral rings (drawn bottom -> top!)
                // Each tuple: (y_top_frac, y_bot_frac, top_rx_mult, bot_rx_mult, show_hollow_gap)
                let rings: [(f32, f32, f32, f32, bool); 5] = [
                    (0.71, 0.90, 0.42, 0.28, true),  // Ring 5 (bottom tight loop)
                    (0.54, 0.75, 0.58, 0.42, true),  // Ring 4 (lower-mid spiral)
                    (0.36, 0.58, 0.74, 0.58, false), // Ring 3 (middle band)
                    (0.18, 0.40, 0.88, 0.74, false), // Ring 2 (upper band)
                    (0.00, 0.23, 1.00, 0.88, false), // Ring 1 (widest top collar around hollow mouth)
                ];

                for &(yt_f, yb_f, rw_t, rw_b, hollow_gap) in &rings {
                    let y0 = top_y + drill_len * yt_f;
                    let y1 = top_y + drill_len * yb_f;
                    let rh = y1 - y0;
                    let rx_t = max_rx * rw_t;
                    let rx_b = max_rx * rw_b;
                    let bow = (rx_b * 0.30).max(1.2); // downward cylindrical smile curve of each ring

                    // Small dark hollow interior shadow peeking beneath the looser bottom rings (like reference!)
                    if hollow_gap {
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(top_x, y1 - rh * 0.08),
                                radiusX: rx_b * 0.82,
                                radiusY: (bow * 0.85).max(1.0),
                            },
                            cav_br,
                        );
                    }

                    // Plump curved cylindrical ribbon ring
                    if let Ok(rg) = self.d2d_factory.CreatePathGeometry() {
                        if let Ok(sink) = rg.Open() {
                            sink.BeginFigure(pt(top_x - rx_t, y0), D2D1_FIGURE_BEGIN_FILLED);
                            // Gently curved top seam (matching cylindrical perspective)
                            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                                point1: pt(top_x - rx_t * 0.45, y0 + bow * 0.75),
                                point2: pt(top_x + rx_t * 0.45, y0 + bow * 0.75),
                                point3: pt(top_x + rx_t, y0),
                            });
                            // Rounded right outer shoulder tapering slightly inward to bottom seam
                            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                                point1: pt(top_x + rx_t * 1.06, y0 + rh * 0.42),
                                point2: pt(top_x + rx_b * 1.06, y1 - rh * 0.22),
                                point3: pt(top_x + rx_b, y1),
                            });
                            // Convex downward bottom lip wrapping across front of cone
                            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                                point1: pt(top_x + rx_b * 0.48, y1 + bow),
                                point2: pt(top_x - rx_b * 0.48, y1 + bow),
                                point3: pt(top_x - rx_b, y1),
                            });
                            // Rounded left outer shoulder returning to top seam
                            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                                point1: pt(top_x - rx_b * 1.06, y1 - rh * 0.22),
                                point2: pt(top_x - rx_t * 1.06, y0 + rh * 0.42),
                                point3: pt(top_x - rx_t, y0),
                            });
                            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                            if sink.Close().is_ok() {
                                if let Ok(rbr) = self.create_linear_brush(
                                    pt(top_x - rx_t, y0),
                                    pt(top_x + rx_t, y0),
                                    &ring_stops,
                                ) {
                                    self.d2d_ctx.FillGeometry(&rg, &rbr, None);
                                }
                                self.d2d_ctx.DrawGeometry(&rg, self.brush(outline_c), outline_w, None);
                            }
                        }
                    }

                    // Delicate glossy rose-white highlight streak on each ring's rounded front face
                    let hx = top_x + side * rx_b * 0.22;
                    self.d2d_ctx.DrawLine(
                        pt(hx - rx_b * 0.22, y0 + rh * 0.56),
                        pt(hx + rx_b * 0.22, y0 + rh * 0.62),
                        self.brush(rgba(1.0, 0.92, 0.94, 0.46)),
                        (0.85 * s).clamp(0.5, 1.05),
                        Some(&self.round_stroke),
                    );
                }

                // 3. Iconic WIDE OPEN HOLLOW OVAL MOUTH at the top of Teto's inverted-cone drill!
                let mouth_ry = (max_rx * 0.34).max(1.3);
                let outer_mouth = D2D1_ELLIPSE {
                    point: pt(top_x, top_y),
                    radiusX: max_rx,
                    radiusY: mouth_ry,
                };
                self.d2d_ctx.FillEllipse(&outer_mouth, self.brush(rgb_a(mid_col, 0.99)));
                self.d2d_ctx.DrawEllipse(&outer_mouth, self.brush(outline_c), outline_w, None);

                // Recessed dark burgundy hollow funnel interior
                let inner_mouth = D2D1_ELLIPSE {
                    point: pt(top_x, top_y + mouth_ry * 0.05),
                    radiusX: max_rx * 0.77,
                    radiusY: mouth_ry * 0.62,
                };
                let cav_stops = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(cavity_dark, 0.98) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(cavity_mid, 0.96) },
                ];
                if let Ok(cbr) = self.create_linear_brush(
                    pt(top_x, top_y - mouth_ry * 0.6),
                    pt(top_x, top_y + mouth_ry * 0.6),
                    &cav_stops,
                ) {
                    self.d2d_ctx.FillEllipse(&inner_mouth, &cbr);
                } else {
                    self.d2d_ctx.FillEllipse(&inner_mouth, cav_br);
                }
                self.d2d_ctx.DrawEllipse(&inner_mouth, self.brush(outline_c), outline_w * 0.75, None);

                self.d2d_ctx.SetTransform(&Matrix3x2::identity());
            }
        }
    }

    /// Draws Akita Neru's iconic long asymmetric electric-yellow side-ponytail sweeping off the left side
    /// of the cover, keeping the right side clean and balanced (zero overlap in Pill and Card).
    fn draw_neru_ponytail(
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
        let flare = lerp((w * 0.18).clamp(4.2, 6.0), (w * 0.175).clamp(8.8, 11.2), t_art);
        let drop = lerp((h * 0.085).clamp(1.7, 2.8), (h * 0.09).clamp(4.2, 6.0), t_art);
        let t = ui.anim_epoch.elapsed().as_secs_f32();
        let rx_b = ui.audio_beat * ui.reactive_intensity();
        let beat_flare = (rx_b * 1.5 * s).min(2.2);

        let hi_col = c1.lerp(crate::palette::Rgb::new(1.0, 1.0, 0.92), 0.38);
        let mid_col = c1;
        let tip_col = c1.lerp(c2, 0.52);

        let tail_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(hi_col, 0.99) },
            D2D1_GRADIENT_STOP { position: 0.52, color: rgb_a(mid_col, 0.98) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(tip_col, 0.96) },
        ];
        let wisp_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(hi_col, 0.92) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(tip_col, 0.80) },
        ];

        unsafe {
            let outline_c = rgba(0.14, 0.11, 0.02, 0.80);
            let shine_c = rgba(1.0, 1.0, 0.90, 0.72);
            let side = -1.0f32; // Iconic left side-ponytail!
            let sway = if ui.media.playing {
                (t * 2.5).sin() * (1.25 * s) - beat_flare * 0.6
            } else {
                0.0
            };

            let rx = cx + side * (w * 0.49);
            let ry = rect.y + h * lerp(0.17, 0.09, t_art);
            let tip_x = cx + side * (w * 0.50 + flare * 0.48) + sway;
            let tip_y = rect.bottom() + drop;

            // 1. Sleek outer fluttering yellow lock
            if let Ok(wisp_geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = wisp_geom.Open() {
                    let wt_x = cx + side * (w * 0.50 + flare * 1.02) + sway * 1.15;
                    let wt_y = rect.y + h * 0.82 + drop * 0.40;
                    sink.BeginFigure(pt(rx, ry + 0.8 * s), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(cx + side * (w * 0.50 + flare * 0.86), rect.y + h * 0.14),
                        point2: pt(cx + side * (w * 0.50 + flare * 1.08) + sway * 0.55, rect.y + h * 0.54),
                        point3: pt(wt_x, wt_y),
                    });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(cx + side * (w * 0.50 + flare * 0.68) + sway * 0.35, rect.y + h * 0.56),
                        point2: pt(cx + side * (w * 0.50 + flare * 0.46), rect.y + h * 0.24),
                        point3: pt(rx, ry + 3.2 * s),
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    if sink.Close().is_ok() {
                        if let Ok(wbr) = self.create_linear_brush(pt(rx, ry), pt(wt_x, wt_y), &wisp_stops) {
                            self.d2d_ctx.FillGeometry(&wisp_geom, &wbr, None);
                        }
                        self.d2d_ctx.DrawGeometry(&wisp_geom, self.brush(outline_c), (0.68 * s).clamp(0.5, 0.82), None);
                    }
                }
            }

            // 2. Main fuller long side-ponytail sweep
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(rx, ry), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(cx + side * (w * 0.50 + flare * 0.84), rect.y + h * 0.10),
                        point2: pt(cx + side * (w * 0.50 + flare * 0.98) + sway * 0.55, rect.y + h * 0.68),
                        point3: pt(tip_x, tip_y),
                    });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(cx + side * (w * 0.50 + flare * 0.26) + sway * 0.25, rect.y + h * 0.66),
                        point2: pt(cx + side * (w * 0.50 + flare * 0.22), rect.y + h * 0.24),
                        point3: pt(rx - side * 0.6 * s, ry + 4.2 * s),
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    if sink.Close().is_ok() {
                        if let Ok(tbr) = self.create_linear_brush(pt(rx, ry), pt(tip_x, tip_y), &tail_stops) {
                            self.d2d_ctx.FillGeometry(&geom, &tbr, None);
                        }
                        self.d2d_ctx.DrawGeometry(&geom, self.brush(outline_c), (0.80 * s).clamp(0.55, 0.92), None);
                    }
                }
            }

            // 3. Crisp anime golden-white highlight thread down the side-ponytail
            if let Ok(hl_geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = hl_geom.Open() {
                    sink.BeginFigure(
                        pt(cx + side * (w * 0.50 + flare * 0.30), rect.y + h * 0.17),
                        D2D1_FIGURE_BEGIN_HOLLOW,
                    );
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(cx + side * (w * 0.50 + flare * 0.72), rect.y + h * 0.23),
                        point2: pt(cx + side * (w * 0.50 + flare * 0.74) + sway * 0.35, rect.y + h * 0.54),
                        point3: pt(cx + side * (w * 0.50 + flare * 0.50) + sway * 0.55, rect.y + h * 0.80),
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    if sink.Close().is_ok() {
                        self.d2d_ctx.DrawGeometry(
                            &hl_geom,
                            self.brush(shine_c),
                            (1.10 * s).clamp(0.68, 1.30),
                            Some(&self.round_stroke),
                        );
                    }
                }
            }

            // 4. Subtle tiny short hair-flick on the right side (keeps right side clean, zero overlap with title)
            let fr_x = cx + w * 0.45;
            let fr_y = rect.y + h * 0.22;
            if let Ok(fr_geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = fr_geom.Open() {
                    let ft_x = cx + w * 0.50 + (flare * 0.26).min(2.6);
                    let ft_y = rect.y + h * 0.56;
                    sink.BeginFigure(pt(fr_x, fr_y), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(ft_x + 0.6 * s, rect.y + h * 0.30),
                        point2: pt(ft_x + 0.3 * s, rect.y + h * 0.46),
                        point3: pt(ft_x - 0.6 * s, ft_y),
                    });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(fr_x + 1.0 * s, rect.y + h * 0.44),
                        point2: pt(fr_x + 0.6 * s, rect.y + h * 0.32),
                        point3: pt(fr_x, fr_y + 2.2 * s),
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    if sink.Close().is_ok() {
                        self.d2d_ctx.FillGeometry(&fr_geom, self.brush(rgb_a(mid_col, 0.90)), None);
                    }
                }
            }
        }
    }

}
