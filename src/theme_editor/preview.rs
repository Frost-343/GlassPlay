use super::layout::{rect_preview_swatch, ColorSlot, EditorHit};
use super::render::{contrast_text, d2d_rect, pt, rgb_a, rgba, rr, EditorD2d};
use super::EditorState;
use crate::theme::{ArtStyle, BgStyle, ButtonStyle, EqStyle, ProgressStyle, ThemeDesign, ThemePalette};
use crate::ui_layout::{RectF, Rgb};
use windows::Win32::Graphics::Direct2D::Common::D2D1_GRADIENT_STOP;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;

impl EditorState {
    pub(super) unsafe fn draw_preview_showcase(&self, d: &EditorD2d, pal: &ThemePalette, design: &ThemeDesign) {
        let card = RectF::new(16.0, 62.0, 312.0, 246.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));

        // Subtle ambient studio aura behind the live widgets
        let aura_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(pal.accent1, 0.14) },
            D2D1_GRADIENT_STOP { position: 0.65, color: rgb_a(pal.accent2, 0.06) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(pal.accent2, 0.0) },
        ];
        if let Ok(rad) = d.rad_brush(pt(172.0, 170.0), 156.0, 118.0, &aura_stops) {
            d.rt.FillRoundedRectangle(&rr(card, 14.0), &rad);
        }
        d.rt.DrawRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        // Header label + palette tag
        d.text(
            "VISTA PREVIA EN VIVO",
            RectF::new(28.0, 71.0, 170.0, 16.0),
            &d.fmt_section,
            rgba(0.60, 0.68, 0.80, 0.90),
        );
        let tag_r = RectF::new(224.0, 70.0, 92.0, 17.0);
        d.rt.FillRoundedRectangle(&rr(tag_r, 8.5), d.br(rgb_a(pal.accent1, 0.16)));
        d.text(
            self.draft.palette.label(),
            tag_r,
            &d.fmt_micro,
            rgb_a(pal.accent1, 0.98),
        );

        // --- A. MINI CARD PREVIEW (288 x 124) ---
        let mc = RectF::new(28.0, 92.0, 288.0, 124.0);
        let cr = (design.card_radius * 0.68).clamp(3.0, 18.0);
        self.draw_mini_widget_bg(d, mc, cr, pal, design.bg);

        // Mini artwork (42x42) with real ArtStyle silhouette
        let art = RectF::new(mc.x + 12.0, mc.y + 11.0, 42.0, 42.0);
        self.draw_mini_artwork(d, art, pal, design.art);

        // Mini title & artist
        let title = if self.draft.name.trim().is_empty() {
            "Mi Mix Personalizado"
        } else {
            self.draft.name.as_str()
        };
        let t_shift = match design.art {
            ArtStyle::TwinDrills => 7.0,
            ArtStyle::TwinRibbon => 4.0,
            _ => 0.0,
        };
        let txt_main = rgba(pal.text_main[0], pal.text_main[1], pal.text_main[2], pal.text_main[3]);
        let txt_sub = rgba(pal.text_sub[0], pal.text_sub[1], pal.text_sub[2], pal.text_sub[3]);
        d.text(
            title,
            RectF::new(art.right() + 10.0 + t_shift, mc.y + 13.0, 162.0 - t_shift, 19.0),
            &d.fmt_h2,
            txt_main,
        );
        d.text(
            "Artista · Vista previa",
            RectF::new(art.right() + 10.0 + t_shift, mc.y + 32.0, 162.0 - t_shift, 16.0),
            &d.fmt_small,
            txt_sub,
        );
        // Mini top-right action dots (Pin / Settings)
        for k in 0..2 {
            let bx = mc.right() - 28.0 + k as f32 * 14.0;
            d.rt.FillEllipse(
                &D2D1_ELLIPSE { point: pt(bx, mc.y + 20.0), radiusX: 4.8, radiusY: 4.8 },
                d.br(rgba(pal.surface_bg[0], pal.surface_bg[1], pal.surface_bg[2], 0.55)),
            );
            d.rt.DrawEllipse(
                &D2D1_ELLIPSE { point: pt(bx, mc.y + 20.0), radiusX: 4.8, radiusY: 4.8 },
                d.br(rgb_a(pal.accent1, 0.45)),
                0.8,
                None,
            );
        }

        // Mini themed Progress Bar
        let prog = RectF::new(mc.x + 12.0, mc.y + 63.0, mc.w - 24.0, 6.0);
        self.draw_mini_progress(d, prog, 0.62, pal, design.progress);

        // Mini Controls Dock + ButtonStyle + EqStyle
        let dock = RectF::new(mc.x + 10.0, mc.y + 77.0, mc.w - 20.0, 38.0);
        let dr = (cr * 0.55).clamp(2.5, 11.0);
        d.rt.FillRoundedRectangle(
            &rr(dock, dr),
            d.br(rgba(pal.surface_bg[0], pal.surface_bg[1], pal.surface_bg[2], 0.55)),
        );
        d.rt.DrawRoundedRectangle(&rr(dock, dr), d.br(rgb_a(pal.accent1, 0.34)), 0.9, None);
        self.draw_mini_buttons(d, dock, pal, design.button);
        self.draw_mini_eq(
            d,
            RectF::new(dock.right() - 56.0, dock.y + 9.0, 44.0, 20.0),
            pal,
            design.eq,
        );

        // --- B. MINI PILL PREVIEW (248 x 40) ---
        let pill = RectF::new(48.0, 226.0, 248.0, 40.0);
        let pr = (design.pill_radius * 0.78).clamp(3.0, 20.0);
        self.draw_mini_widget_bg(d, pill, pr, pal, design.bg);
        let p_art = RectF::new(pill.x + 7.0, pill.y + 6.0, 26.0, 26.0);
        self.draw_mini_artwork(d, p_art, pal, design.art);
        d.text(
            title,
            RectF::new(p_art.right() + 9.0, pill.y + 6.0, 140.0, 14.0),
            &d.fmt_small,
            txt_main,
        );
        d.text(
            "Pill · Vista previa",
            RectF::new(p_art.right() + 9.0, pill.y + 19.0, 140.0, 13.0),
            &d.fmt_micro,
            txt_sub,
        );
        self.draw_mini_eq(
            d,
            RectF::new(pill.right() - 40.0, pill.y + 11.0, 28.0, 15.0),
            pal,
            design.eq,
        );
        self.draw_mini_progress(
            d,
            RectF::new(pill.x + 16.0, pill.bottom() - 4.2, pill.w - 32.0, 2.5),
            0.62,
            pal,
            design.progress,
        );

        // --- C. CLICKABLE PALETTE SWATCH STRIP (click any color to jump directly to the wheel!) ---
        let swatches = [
            (ColorSlot::Base, pal.base_rgb),
            (ColorSlot::Accent1, pal.accent1),
            (ColorSlot::Accent2, pal.accent2),
            (ColorSlot::Text, Rgb::new(pal.text_main[0], pal.text_main[1], pal.text_main[2])),
        ];
        for (i, (slot, col)) in swatches.iter().enumerate() {
            let sr = rect_preview_swatch(i);
            let hov = self.hovered == EditorHit::PreviewSwatch(*slot);
            let active = self.advanced_mode && self.color_slot == *slot;
            let fill = if active {
                rgb_a(pal.accent1, 0.18)
            } else if hov {
                rgba(0.14, 0.18, 0.26, 1.0)
            } else {
                rgba(0.095, 0.12, 0.17, 1.0)
            };
            let bd = if active {
                rgb_a(pal.accent1, 0.92)
            } else if hov {
                rgb_a(pal.accent2, 0.85)
            } else {
                rgba(0.20, 0.25, 0.34, 0.78)
            };
            d.rt.FillRoundedRectangle(&rr(sr, 6.5), d.br(fill));
            d.rt.DrawRoundedRectangle(&rr(sr, 6.5), d.br(bd), if active || hov { 1.15 } else { 0.8 }, None);
            let sw = RectF::new(sr.x + 5.0, sr.y + 6.0, 10.0, 10.0);
            d.rt.FillRoundedRectangle(&rr(sw, 3.0), d.br(rgb_a(*col, 0.99)));
            d.rt.DrawRoundedRectangle(&rr(sw, 3.0), d.br(rgba(1.0, 1.0, 1.0, 0.32)), 0.7, None);
            d.text(
                slot.label(),
                RectF::new(sr.x + 17.0, sr.y, sr.w - 20.0, sr.h),
                &d.fmt_micro,
                if active || hov { rgba(0.98, 0.99, 1.0, 0.98) } else { rgba(0.78, 0.84, 0.92, 0.94) },
            );
        }
    }

    unsafe fn draw_mini_widget_bg(
        &self,
        d: &EditorD2d,
        r: RectF,
        rad: f32,
        pal: &ThemePalette,
        bg: BgStyle,
    ) {
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(pal.base_rgb.lerp(pal.accent1, 0.14), 0.98) },
            D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(pal.base_rgb, 0.98) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(pal.base_rgb.lerp(pal.accent2, 0.16), 0.98) },
        ];
        if let Ok(lin) = d.lin_brush(pt(r.x, r.y), pt(r.right(), r.bottom()), &stops) {
            d.rt.FillRoundedRectangle(&rr(r, rad), &lin);
        }

        // Theme-signature mini background details so each BgStyle is instantly recognizable
        match bg {
            BgStyle::YamatoRift => {
                // Vergil: diagonal Yamato dimensional rift + gold habaki spine
                d.rt.DrawLine(pt(r.x + r.w * 0.78, r.y + 3.0), pt(r.x + r.w * 0.42, r.bottom() - 3.0), d.br(rgb_a(pal.accent1, 0.32)), 2.2, None);
                d.rt.DrawLine(pt(r.x + r.w * 0.78, r.y + 3.0), pt(r.x + r.w * 0.42, r.bottom() - 3.0), d.br(rgba(0.95, 0.99, 1.0, 0.50)), 0.7, None);
                d.rt.FillRectangle(&d2d_rect(RectF::new(r.x + rad + 2.0, r.y + 1.5, 10.0, 2.0)), d.br(rgba(0.93, 0.80, 0.44, 0.92)));
            }
            BgStyle::RebellionHell => {
                // Dante: crimson magma fissures + SSS badge
                d.rt.DrawLine(pt(r.x + r.w * 0.65, r.y + 4.0), pt(r.x + r.w * 0.78, r.y + r.h * 0.55), d.br(rgb_a(pal.accent2, 0.45)), 1.6, None);
                d.rt.DrawLine(pt(r.x + r.w * 0.78, r.y + r.h * 0.55), pt(r.x + r.w * 0.90, r.bottom() - 4.0), d.br(rgb_a(pal.accent1, 0.55)), 1.4, None);
                if r.h > 70.0 {
                    d.text("SSS", RectF::new(r.right() - 46.0, r.y + 34.0, 34.0, 14.0), &d.fmt_micro, rgb_a(pal.accent2, 0.92));
                }
            }
            BgStyle::VocaloidStage => {
                // Miku concert diagonal beams
                d.rt.DrawLine(pt(r.x + r.w * 0.28, r.y + 2.0), pt(r.x + r.w * 0.54, r.bottom() - 2.0), d.br(rgb_a(pal.accent1, 0.20)), 7.0, None);
                d.rt.DrawLine(pt(r.x + r.w * 0.72, r.y + 2.0), pt(r.x + r.w * 0.48, r.bottom() - 2.0), d.br(rgb_a(pal.accent2, 0.16)), 5.0, None);
            }
            BgStyle::ChimeraStage => {
                // Teto warm brass stitched top trim + 0401 tag
                d.rt.DrawLine(pt(r.x + rad, r.y + 3.0), pt(r.right() - rad, r.y + 3.0), d.br(rgb_a(pal.accent2, 0.70)), 1.4, None);
            }
            BgStyle::NeruPhone => {
                // Neru keitai top status bar
                d.rt.FillRectangle(&d2d_rect(RectF::new(r.x + 8.0, r.y + 2.0, r.w - 16.0, 2.5)), d.br(rgb_a(pal.accent1, 0.75)));
            }
            BgStyle::ZzzStreet => {
                // Hazard diagonal caution stripe band
                for k in 0..4 {
                    let sx = r.right() - 36.0 + k as f32 * 8.0;
                    d.rt.DrawLine(pt(sx, r.y + 2.0), pt(sx - 6.0, r.y + 10.0), d.br(rgb_a(pal.accent1, 0.55)), 2.5, None);
                }
            }
            BgStyle::AeroGlass | BgStyle::Aurora => {
                // Glossy upper specular band
                let gloss = RectF::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h * 0.42);
                d.rt.FillRoundedRectangle(&rr(gloss, (rad - 1.0).max(2.0)), d.br(rgba(1.0, 1.0, 1.0, if pal.is_light { 0.25 } else { 0.08 })));
            }
            BgStyle::CyberHud | BgStyle::TacticalHud => {
                // Sharp HUD corner brackets
                let b = d.br(rgb_a(pal.accent1, 0.85));
                d.rt.DrawLine(pt(r.x + 4.0, r.y + 12.0), pt(r.x + 4.0, r.y + 4.0), b, 1.5, None);
                d.rt.DrawLine(pt(r.x + 4.0, r.y + 4.0), pt(r.x + 12.0, r.y + 4.0), b, 1.5, None);
                d.rt.DrawLine(pt(r.right() - 12.0, r.bottom() - 4.0), pt(r.right() - 4.0, r.bottom() - 4.0), b, 1.5, None);
                d.rt.DrawLine(pt(r.right() - 4.0, r.bottom() - 12.0), pt(r.right() - 4.0, r.bottom() - 4.0), b, 1.5, None);
            }
            _ => {}
        }

        // Specular outer rim
        let rim_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(pal.accent1, 0.88) },
            D2D1_GRADIENT_STOP { position: 0.5, color: rgba(1.0, 1.0, 1.0, 0.26) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(pal.accent2, 0.82) },
        ];
        if let Ok(rbr) = d.lin_brush(pt(r.x, r.y), pt(r.right(), r.bottom()), &rim_stops) {
            d.rt.DrawRoundedRectangle(&rr(r, rad), &rbr, 1.35, None);
        }
    }

    unsafe fn draw_mini_artwork(
        &self,
        d: &EditorD2d,
        r: RectF,
        pal: &ThemePalette,
        art: ArtStyle,
    ) {
        let is_round = matches!(
            art,
            ArtStyle::Circle | ArtStyle::Vinyl | ArtStyle::YtDisc | ArtStyle::PocketWatch | ArtStyle::StellarOrb | ArtStyle::WaAvatar
        );
        let rad = if is_round {
            r.w * 0.5
        } else if matches!(art, ArtStyle::ItemSlot | ArtStyle::NeonFrame | ArtStyle::TacReticle) {
            3.0
        } else {
            (r.w * 0.22).clamp(4.0, 10.0)
        };

        // Side ornaments behind cover for Vocaloid / UTAU / Fanloid styles
        match art {
            ArtStyle::TwinDrills => {
                let b1 = d.br(rgb_a(pal.accent1, 0.92));
                let b2 = d.br(rgb_a(pal.accent2, 0.85));
                for &side in &[-1.0f32, 1.0] {
                    let bx = if side < 0.0 { r.x - 4.5 } else { r.right() + 4.5 };
                    for ring in 0..3 {
                        let rw = (4.2 - ring as f32 * 0.8).max(1.8);
                        let ry = r.y + r.h * (0.28 + ring as f32 * 0.22);
                        d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(bx, ry), radiusX: rw, radiusY: 3.0 }, b1);
                    }
                    d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(bx, r.y + r.h * 0.16), radiusX: 2.2, radiusY: 2.2 }, b2);
                }
            }
            ArtStyle::TwinRibbon => {
                let b1 = d.br(rgb_a(pal.accent1, 0.88));
                let b2 = d.br(rgb_a(pal.accent2, 0.95));
                for &side in &[-1.0f32, 1.0] {
                    let sx = if side < 0.0 { r.x - 3.0 } else { r.right() + 3.0 };
                    d.rt.DrawLine(pt(sx, r.y + 4.0), pt(sx + side * 3.5, r.bottom() - 2.0), b1, 2.8, None);
                    d.rt.FillRectangle(&d2d_rect(RectF::new(sx - 2.0, r.y + 2.0, 4.0, 4.0)), b2);
                }
            }
            ArtStyle::SidePonytail => {
                let sx = r.x - 3.5;
                d.rt.DrawLine(pt(sx, r.y + 5.0), pt(sx - 3.0, r.bottom() - 1.0), d.br(rgb_a(pal.accent1, 0.95)), 3.2, None);
                d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(r.right() - 2.0, r.y + 2.0), radiusX: 2.2, radiusY: 2.2 }, d.br(rgb_a(pal.accent2, 0.96)));
            }
            _ => {}
        }

        // Cover body gradient
        let cstops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(pal.accent1, 0.95) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(pal.accent2, 0.92) },
        ];
        if let Ok(lin) = d.lin_brush(pt(r.x, r.y), pt(r.right(), r.bottom()), &cstops) {
            d.rt.FillRoundedRectangle(&rr(r, rad), &lin);
        }

        // Inner vinyl/disc hole or glossy music emblem
        let (cx, cy) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
        if matches!(art, ArtStyle::Vinyl | ArtStyle::YtDisc) {
            d.rt.DrawEllipse(&D2D1_ELLIPSE { point: pt(cx, cy), radiusX: r.w * 0.34, radiusY: r.w * 0.34 }, d.br(rgba(0.05, 0.07, 0.10, 0.45)), 1.2, None);
            d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, cy), radiusX: r.w * 0.16, radiusY: r.w * 0.16 }, d.br(rgb_a(pal.base_rgb, 0.95)));
        } else {
            d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, cy), radiusX: r.w * 0.22, radiusY: r.w * 0.22 }, d.br(rgba(1.0, 1.0, 1.0, 0.26)));
        }

        // Border + foreground frame motifs
        d.rt.DrawRoundedRectangle(&rr(r, rad), d.br(rgba(1.0, 1.0, 1.0, 0.48)), 1.1, None);
        match art {
            ArtStyle::YamatoSlash => {
                let sl = r.w * 0.28;
                d.rt.DrawLine(pt(r.x - 1.5, r.y + sl), pt(r.x + sl, r.y - 1.5), d.br(rgb_a(pal.accent1, 0.99)), 2.0, None);
                d.rt.DrawLine(pt(r.right() - sl, r.bottom() + 1.5), pt(r.right() + 1.5, r.bottom() - sl), d.br(rgb_a(pal.accent2, 0.96)), 2.0, None);
                d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(r.right(), r.y), radiusX: 1.6, radiusY: 1.6 }, d.br(rgba(0.93, 0.80, 0.44, 0.95)));
            }
            ArtStyle::DevilCrest => {
                let b = d.br(rgb_a(pal.accent1, 0.98));
                d.rt.DrawLine(pt(r.x - 1.0, r.y + 6.0), pt(r.x - 2.0, r.y - 2.0), b, 2.2, None);
                d.rt.DrawLine(pt(r.right() + 1.0, r.y + 6.0), pt(r.right() + 2.0, r.y - 2.0), b, 2.2, None);
            }
            ArtStyle::PocketWatch => {
                d.rt.DrawEllipse(&D2D1_ELLIPSE { point: pt(cx, r.y - 3.0), radiusX: 3.2, radiusY: 2.5 }, d.br(rgb_a(pal.accent2, 0.92)), 1.3, None);
            }
            _ => {}
        }
    }

    unsafe fn draw_mini_progress(
        &self,
        d: &EditorD2d,
        r: RectF,
        ratio: f32,
        pal: &ThemePalette,
        style: ProgressStyle,
    ) {
        let rad = if matches!(style, ProgressStyle::XpBar | ProgressStyle::LedSegments | ProgressStyle::ArmorPlates) {
            1.2
        } else {
            r.h * 0.5
        };
        d.rt.FillRoundedRectangle(&rr(r, rad), d.br(rgba(pal.rail_bg[0], pal.rail_bg[1], pal.rail_bg[2], 0.45)));

        let fw = (r.w * ratio).max(r.h);
        let fill = RectF::new(r.x, r.y, fw, r.h);
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(pal.accent1, 0.98) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(pal.accent2, 0.98) },
        ];
        if let Ok(lin) = d.lin_brush(pt(fill.x, fill.y), pt(fill.right(), fill.y), &stops) {
            d.rt.FillRoundedRectangle(&rr(fill, rad), &lin);
        }

        let tx = r.x + fw;
        let cy = r.y + r.h * 0.5;
        match style {
            ProgressStyle::JudgmentCut => {
                d.rt.FillRectangle(&d2d_rect(RectF::new(r.x, r.y - 0.5, 2.8, r.h + 1.0)), d.br(rgba(0.93, 0.80, 0.44, 0.96)));
                d.rt.DrawLine(pt(tx - 3.5, cy + 4.0), pt(tx + 3.5, cy - 4.0), d.br(rgb_a(pal.accent1, 0.99)), 2.0, None);
                d.rt.DrawLine(pt(tx - 2.5, cy + 3.0), pt(tx + 2.5, cy - 3.0), d.br(rgba(0.97, 0.99, 1.0, 0.99)), 0.9, None);
            }
            ProgressStyle::StyleGauge => {
                d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(tx, cy), radiusX: r.h * 0.78, radiusY: r.h * 0.78 }, d.br(rgb_a(pal.accent2, 0.98)));
                d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(tx, cy), radiusX: r.h * 0.36, radiusY: r.h * 0.36 }, d.br(rgba(1.0, 0.97, 0.88, 0.99)));
            }
            ProgressStyle::ZzzHazard => {
                let mut sx = fill.x + 5.0;
                while sx < fill.right() - 3.0 {
                    d.rt.DrawLine(pt(sx, fill.bottom()), pt(sx + 3.5, fill.y), d.br(rgba(0.06, 0.06, 0.08, 0.65)), 1.5, None);
                    sx += 9.0;
                }
                d.rt.FillRectangle(&d2d_rect(RectF::new(tx - 2.0, cy - r.h * 0.7, 4.0, r.h * 1.4)), d.br(rgb_a(pal.accent2, 0.98)));
            }
            ProgressStyle::LedSegments | ProgressStyle::XpBar | ProgressStyle::NeruBeep => {
                let mut sx = r.x + 12.0;
                while sx < r.right() - 4.0 {
                    d.rt.DrawLine(pt(sx, r.y), pt(sx, r.bottom()), d.br(rgb_a(pal.base_rgb, 0.85)), 1.4, None);
                    sx += 12.0;
                }
            }
            _ => {
                if r.h >= 4.0 {
                    d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 3.6, radiusY: 3.6 }, d.br(rgba(1.0, 1.0, 1.0, 0.98)));
                }
            }
        }
    }

    unsafe fn draw_mini_buttons(
        &self,
        d: &EditorD2d,
        dock: RectF,
        pal: &ThemePalette,
        style: ButtonStyle,
    ) {
        let cy = dock.y + dock.h * 0.5;
        let is_sq = matches!(
            style,
            ButtonStyle::StoneBlock
                | ButtonStyle::CyberSquare
                | ButtonStyle::TacSwitch
                | ButtonStyle::RoundedSquare
                | ButtonStyle::NeruKey
        );
        // Prev, Play, Next
        let centers = [dock.x + 24.0, dock.x + 54.0, dock.x + 84.0];
        for (idx, &cx) in centers.iter().enumerate() {
            let is_play = idx == 1;
            let rad = if is_play { 12.0 } else { 8.5 };
            let r = RectF::new(cx - rad, cy - rad, rad * 2.0, rad * 2.0);
            let corner = if is_sq { 3.5 } else { rad };
            let fill = if is_play {
                match style {
                    ButtonStyle::YamatoHilt => rgba(0.05, 0.09, 0.18, 0.96),
                    _ => rgb_a(pal.accent1, 0.95),
                }
            } else {
                rgba(pal.surface_bg[0], pal.surface_bg[1], pal.surface_bg[2], 0.65)
            };
            let bd = if is_play && matches!(style, ButtonStyle::YamatoHilt) {
                rgba(0.93, 0.80, 0.44, 0.96)
            } else if is_play {
                rgb_a(pal.accent2, 0.90)
            } else {
                rgb_a(pal.accent1, 0.48)
            };
            d.rt.FillRoundedRectangle(&rr(r, corner), d.br(fill));
            d.rt.DrawRoundedRectangle(&rr(r, corner), d.br(bd), if is_play { 1.5 } else { 0.9 }, None);

            let glyph = if idx == 0 {
                "‹"
            } else if is_play {
                "▶"
            } else {
                "›"
            };
            let g_col = if is_play && !matches!(style, ButtonStyle::YamatoHilt) {
                contrast_text(pal.accent1)
            } else {
                rgba(pal.text_main[0], pal.text_main[1], pal.text_main[2], 0.96)
            };
            d.text(glyph, r, &d.fmt_micro, g_col);
        }

        // Mini volume track inside dock
        let vol = RectF::new(dock.x + 108.0, cy - 2.2, 86.0, 4.4);
        d.rt.FillRoundedRectangle(&rr(vol, 2.2), d.br(rgba(pal.rail_bg[0], pal.rail_bg[1], pal.rail_bg[2], 0.45)));
        d.rt.FillRoundedRectangle(&rr(RectF::new(vol.x, vol.y, vol.w * 0.72, vol.h), 2.2), d.br(rgb_a(pal.accent1, 0.92)));
        d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(vol.x + vol.w * 0.72, cy), radiusX: 3.4, radiusY: 3.4 }, d.br(rgba(pal.thumb[0], pal.thumb[1], pal.thumb[2], 0.98)));
    }

    unsafe fn draw_mini_eq(&self, d: &EditorD2d, r: RectF, pal: &ThemePalette, eq: EqStyle) {
        let heights = [0.46f32, 0.86, 0.62, 0.98, 0.54];
        let step = r.w / 5.0;
        let bw = (step * 0.62).clamp(2.4, 6.0);
        for (i, &hf) in heights.iter().enumerate() {
            let bh = (r.h * hf).max(3.0);
            let bx = r.x + i as f32 * step + (step - bw) * 0.5;
            let by = r.bottom() - bh;
            let col = if i.is_multiple_of(2) { pal.accent1 } else { pal.accent2 };
            let rad = if matches!(eq, EqStyle::PixelBars | EqStyle::NeruSignal | EqStyle::ZzzBlocks) {
                0.8
            } else {
                bw * 0.5
            };
            d.rt.FillRoundedRectangle(&rr(RectF::new(bx, by, bw, bh), rad), d.br(rgb_a(col, 0.95)));
            if matches!(eq, EqStyle::MirageBlades) {
                d.rt.DrawLine(
                    pt(bx - 1.0, r.bottom() - 2.0),
                    pt(bx + bw + 1.0, r.bottom() - 2.0),
                    d.br(rgba(0.93, 0.80, 0.44, 0.90)),
                    0.9,
                    None,
                );
            }
        }
    }
}
