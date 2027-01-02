use super::layout::{
    adv_wheel_center, hsv_to_rgb, rect_adv_extra, rect_adv_flip_mode, rect_adv_gradient,
    rect_adv_rad_slider, rect_adv_sat_slider, rect_adv_slot, rect_adv_tint_base,
    rect_adv_val_slider, rect_apply_all_btn, rect_category_tab, rect_grid_viewport,
    rect_part_card, rect_part_next, rect_part_prev, AdvDrag, ColorSlot, EditorHit, ThemeCategory,
    GRADIENT_PRESETS, PART_META,
};
use super::render::{contrast_text, d2d_rect, pt, rgb_a, rgba, rr, u8_rgb_a, EditorD2d};
use super::EditorState;
use crate::theme::{ThemeDesign, ThemePalette};
use crate::ui_layout::{RectF, Rgb};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D1_GRADIENT_STOP};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE,
};

impl EditorState {
    pub(super) unsafe fn draw_part_blocks(&self, d: &EditorD2d, c1: Rgb, _c2: Rgb) {
        let card = RectF::new(344.0, 102.0, 476.0, 150.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        d.text(
            "1. ELIGE QUÉ PIEZA CAMBIAR",
            RectF::new(356.0, 109.0, 236.0, 18.0),
            &d.fmt_section,
            rgba(0.60, 0.68, 0.80, 0.92),
        );

        // Smart 1-click "Igualar todo a <Tema>" button
        let cur_t = self.part_theme(self.active_part);
        let cur_p = cur_t.palette();
        let all_lbl = format!("Igualar todo a {}", cur_t.label());
        let hov_all = self.hovered == EditorHit::ApplyAllFromActive;
        d.pill_btn(
            rect_apply_all_btn(),
            9.0,
            &all_lbl,
            (
                if hov_all { rgb_a(cur_p.accent1, 0.28) } else { rgb_a(cur_p.accent1, 0.14) },
                rgb_a(cur_p.accent1, if hov_all { 0.95 } else { 0.55 }),
                rgb_a(cur_p.accent1, 0.99),
            ),
            &d.fmt_micro,
        );

        // 6 Interactive Part Blocks (3x2 grid)
        for (i, &(icon, label)) in PART_META.iter().enumerate() {
            let r = rect_part_card(i);
            let tid = self.part_theme(i);
            let tp = tid.palette();
            let active = self.active_part == i;
            let hov = matches!(
                self.hovered,
                EditorHit::PartCard(p) | EditorHit::PartPrev(p) | EditorHit::PartNext(p) if p == i
            );

            let fill = if active {
                rgb_a(c1, 0.15)
            } else if hov {
                rgba(0.125, 0.16, 0.23, 1.0)
            } else {
                rgba(0.092, 0.118, 0.17, 1.0)
            };
            let bd = if active {
                rgb_a(c1, 0.96)
            } else if hov {
                rgba(0.30, 0.37, 0.50, 0.92)
            } else {
                rgba(0.19, 0.24, 0.34, 0.78)
            };
            d.rt.FillRoundedRectangle(&rr(r, 10.0), d.br(fill));
            d.rt.DrawRoundedRectangle(&rr(r, 10.0), d.br(bd), if active { 1.6 } else { 1.0 }, None);

            // Active left accent bar
            if active {
                d.rt.FillRoundedRectangle(
                    &rr(RectF::new(r.x + 2.5, r.y + 8.0, 3.0, r.h - 16.0), 1.5),
                    d.br(rgb_a(c1, 0.98)),
                );
            }

            // Part name (top-left)
            let title = format!("{} {}", icon, label);
            d.text(
                &title,
                RectF::new(r.x + 10.0, r.y + 5.0, 92.0, 18.0),
                &d.fmt_bold,
                if active { rgba(0.98, 0.99, 1.0, 1.0) } else { rgba(0.84, 0.89, 0.96, 0.94) },
            );

            // Quick ‹ / › step buttons (top-right inside block)
            for (btn_r, hit, ch) in [
                (rect_part_prev(i), EditorHit::PartPrev(i), "‹"),
                (rect_part_next(i), EditorHit::PartNext(i), "›"),
            ] {
                let bh = self.hovered == hit;
                d.rt.FillRoundedRectangle(
                    &rr(btn_r, 5.0),
                    d.br(if bh { rgb_a(c1, 0.30) } else { rgba(0.14, 0.18, 0.26, 0.85) }),
                );
                d.text(
                    ch,
                    btn_r,
                    &d.fmt_center_sm,
                    if bh { rgb_a(c1, 0.99) } else { rgba(0.74, 0.80, 0.90, 0.92) },
                );
            }

            // Bottom line: swatch dots + assigned theme name
            let by = r.y + 34.0;
            d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(r.x + 15.0, by), radiusX: 4.0, radiusY: 4.0 }, d.br(rgb_a(tp.accent1, 0.98)));
            d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(r.x + 25.0, by), radiusX: 4.0, radiusY: 4.0 }, d.br(rgb_a(tp.accent2, 0.98)));
            d.text(
                tid.label(),
                RectF::new(r.x + 34.0, r.y + 25.0, r.w - 40.0, 18.0),
                &d.fmt_small,
                if active { rgb_a(c1, 0.99) } else { rgba(0.70, 0.77, 0.87, 0.94) },
            );
        }
    }

    pub(super) unsafe fn draw_theme_grid(&self, d: &EditorD2d, c1: Rgb, _c2: Rgb) {
        let card = RectF::new(344.0, 260.0, 476.0, 316.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        d.text(
            "2. ELIGE TEMA PARA:",
            RectF::new(356.0, 267.0, 126.0, 18.0),
            &d.fmt_section,
            rgba(0.60, 0.68, 0.80, 0.92),
        );
        let (p_icon, p_name) = PART_META[self.active_part];
        let badge = RectF::new(476.0, 266.0, 92.0, 19.0);
        d.rt.FillRoundedRectangle(&rr(badge, 9.5), d.br(rgb_a(c1, 0.22)));
        d.rt.DrawRoundedRectangle(&rr(badge, 9.5), d.br(rgb_a(c1, 0.78)), 0.9, None);
        let b_lbl = format!("{} {}", p_icon, p_name);
        d.text(&b_lbl, badge, &d.fmt_micro, rgb_a(c1, 0.99));

        d.text(
            "Doble clic = aplicar a las 6 piezas",
            RectF::new(580.0, 267.0, 228.0, 18.0),
            &d.fmt_right_sm,
            rgba(0.54, 0.61, 0.73, 0.88),
        );

        // Category filter pills
        for (i, &cat) in ThemeCategory::ALL.iter().enumerate() {
            let r = rect_category_tab(i);
            let active = self.category == cat;
            let hov = self.hovered == EditorHit::CategoryTab(i);
            d.pill_btn(
                r,
                11.5,
                cat.label(),
                (
                    if active {
                        rgb_a(c1, 0.24)
                    } else if hov {
                        rgba(0.14, 0.18, 0.26, 1.0)
                    } else {
                        rgba(0.095, 0.12, 0.175, 1.0)
                    },
                    if active {
                        rgb_a(c1, 0.92)
                    } else if hov {
                        rgba(0.28, 0.35, 0.48, 0.88)
                    } else {
                        rgba(0.18, 0.23, 0.32, 0.70)
                    },
                    if active { rgb_a(c1, 0.99) } else { rgba(0.76, 0.82, 0.90, 0.94) },
                ),
                &d.fmt_micro,
            );
        }

        // Scrollable 4-column visual theme cards
        let vp = rect_grid_viewport();
        let themes = self.filtered_themes();
        let selected_tid = self.part_theme(self.active_part);

        d.rt.PushAxisAlignedClip(&d2d_rect(vp), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        for (idx, &tid) in themes.iter().enumerate() {
            let col = (idx % 4) as f32;
            let row = (idx / 4) as f32;
            let tr = RectF::new(
                vp.x + col * 113.0,
                vp.y + row * 60.0 - self.grid_scroll,
                107.0,
                54.0,
            );
            if tr.bottom() < vp.y || tr.y > vp.bottom() {
                continue;
            }
            let tp = tid.palette();
            let is_sel = tid == selected_tid;
            let hov = self.hovered == EditorHit::ThemeCard(tid);

            let fill = if is_sel {
                rgb_a(tp.accent1, 0.20)
            } else if hov {
                rgba(0.135, 0.175, 0.25, 1.0)
            } else {
                rgba(0.095, 0.122, 0.175, 1.0)
            };
            let bd = if is_sel {
                rgb_a(tp.accent1, 0.98)
            } else if hov {
                rgb_a(tp.accent1, 0.65)
            } else {
                rgba(0.19, 0.24, 0.34, 0.75)
            };
            d.rt.FillRoundedRectangle(&rr(tr, 9.0), d.br(fill));
            d.rt.DrawRoundedRectangle(&rr(tr, 9.0), d.br(bd), if is_sel { 1.6 } else { 0.95 }, None);

            // Top mini visual theme color strip (base tile + accent1->accent2 bar)
            let base_tile = RectF::new(tr.x + 7.0, tr.y + 7.0, 22.0, 12.0);
            d.rt.FillRoundedRectangle(&rr(base_tile, 4.0), d.br(rgb_a(tp.base_rgb, 0.98)));
            d.rt.DrawRoundedRectangle(&rr(base_tile, 4.0), d.br(rgba(1.0, 1.0, 1.0, 0.20)), 0.7, None);

            let bar = RectF::new(tr.x + 33.0, tr.y + 7.0, tr.w - 40.0, 12.0);
            let bstops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(tp.accent1, 0.98) },
                D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(tp.accent2, 0.98) },
            ];
            if let Ok(lin) = d.lin_brush(pt(bar.x, bar.y), pt(bar.right(), bar.y), &bstops) {
                d.rt.FillRoundedRectangle(&rr(bar, 4.0), &lin);
            }

            // Theme Name + Category tag / Checkmark
            d.text(
                tid.label(),
                RectF::new(tr.x + 7.0, tr.y + 22.0, tr.w - 14.0, 16.0),
                &d.fmt_bold,
                rgba(0.96, 0.98, 1.0, 0.98),
            );
            d.text(
                ThemeCategory::of_theme(tid).label(),
                RectF::new(tr.x + 7.0, tr.y + 37.0, tr.w - 28.0, 13.0),
                &d.fmt_small,
                if is_sel { rgb_a(tp.accent1, 0.96) } else { rgba(0.55, 0.62, 0.74, 0.88) },
            );
            if is_sel {
                d.rt.FillEllipse(
                    &D2D1_ELLIPSE { point: pt(tr.right() - 12.0, tr.bottom() - 10.0), radiusX: 6.5, radiusY: 6.5 },
                    d.br(rgb_a(tp.accent1, 0.98)),
                );
                d.text(
                    "✓",
                    RectF::new(tr.right() - 18.5, tr.bottom() - 16.5, 13.0, 13.0),
                    &d.fmt_micro,
                    contrast_text(tp.accent1),
                );
            }
        }
        d.rt.PopAxisAlignedClip();

        // Thin modern vertical scrollbar when grid overflows
        let max_s = self.max_grid_scroll();
        if max_s > 1.0 {
            let track = RectF::new(808.0, vp.y + 2.0, 4.5, vp.h - 4.0);
            d.rt.FillRoundedRectangle(&rr(track, 2.2), d.br(rgba(0.14, 0.18, 0.26, 0.85)));
            let thumb_h = (track.h * (vp.h / (vp.h + max_s))).max(28.0);
            let thumb_y = track.y + (self.grid_scroll / max_s) * (track.h - thumb_h);
            d.rt.FillRoundedRectangle(
                &rr(RectF::new(track.x, thumb_y, track.w, thumb_h), 2.2),
                d.br(rgb_a(c1, 0.78)),
            );
        }
    }

    pub(super) unsafe fn draw_advanced_color_studio(
        &self,
        d: &EditorD2d,
        pal: &ThemePalette,
        design: &ThemeDesign,
    ) {
        let c1 = pal.accent1;
        let c2 = pal.accent2;
        let card = RectF::new(344.0, 102.0, 476.0, 258.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.128, 1.0)));
        d.rt.DrawRoundedRectangle(
            &rr(card, 14.0),
            d.br(rgba(0.18, 0.23, 0.32, 0.78)),
            1.0,
            None,
        );

        // Full-width 4 Target Color Slot Tabs (Base, Acento 1, Acento 2, Fuente)
        for slot in ColorSlot::ALL {
            let sr = rect_adv_slot(slot);
            let active = self.color_slot == slot;
            let hov = self.hovered == EditorHit::AdvSlot(slot);
            let is_cust = self.slot_is_custom(slot);
            let srgb = self.effective_slot_rgb(slot);
            let fill = if active {
                rgb_a(c1, 0.22)
            } else if hov {
                rgba(0.13, 0.17, 0.24, 1.0)
            } else {
                rgba(0.095, 0.12, 0.175, 1.0)
            };
            let bd = if active {
                rgb_a(c1, 0.94)
            } else if hov {
                rgba(0.32, 0.39, 0.52, 0.88)
            } else {
                rgba(0.20, 0.25, 0.34, 0.80)
            };
            d.rt.FillRoundedRectangle(&rr(sr, 9.0), d.br(fill));
            d.rt.DrawRoundedRectangle(&rr(sr, 9.0), d.br(bd), if active { 1.35 } else { 1.0 }, None);

            // Live color swatch dot inside slot tab
            d.rt.FillEllipse(
                &D2D1_ELLIPSE { point: pt(sr.x + 13.0, sr.y + sr.h * 0.5), radiusX: 5.0, radiusY: 5.0 },
                d.br(u8_rgb_a(srgb, 1.0)),
            );
            d.rt.DrawEllipse(
                &D2D1_ELLIPSE { point: pt(sr.x + 13.0, sr.y + sr.h * 0.5), radiusX: 5.0, radiusY: 5.0 },
                d.br(rgba(1.0, 1.0, 1.0, 0.45)),
                0.8,
                None,
            );
            let lbl = if is_cust {
                format!("{} •", slot.label())
            } else {
                slot.label().to_string()
            };
            d.text(
                &lbl,
                RectF::new(sr.x + 21.0, sr.y, sr.w - 25.0, sr.h),
                if active { &d.fmt_center_bold } else { &d.fmt_center_sm },
                if active { rgba(0.98, 0.99, 1.0, 0.99) } else { rgba(0.80, 0.86, 0.94, 0.92) },
            );
        }

        // Interactive 360° Continuous HSV Color Wheel
        let (cx, cy, wr) = adv_wheel_center();
        let active_rgb = self.effective_slot_rgb(self.color_slot);
        let (wh, ws, wv) = self.wheel_hsv;

        // Subtle colored ambient aura behind wheel
        let glow_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: u8_rgb_a(active_rgb, 0.24) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.0, 0.0, 0.0, 0.0) },
        ];
        if let Ok(rad) = d.rad_brush(pt(cx, cy), wr + 15.0, wr + 15.0, &glow_stops) {
            d.rt.FillEllipse(
                &D2D1_ELLIPSE { point: pt(cx, cy), radiusX: wr + 15.0, radiusY: wr + 15.0 },
                &rad,
            );
        }

        // Dark housing bezel
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(cx, cy), radiusX: wr + 3.5, radiusY: wr + 3.5 },
            d.br(rgba(0.045, 0.06, 0.09, 0.98)),
        );
        if let Some(bmp) = d.wheel_bmp.as_ref() {
            let dest = RectF::new(cx - wr, cy - wr, wr * 2.0, wr * 2.0);
            d.rt.DrawBitmap(
                bmp,
                Some(&d2d_rect(dest)),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
        d.rt.DrawEllipse(
            &D2D1_ELLIPSE { point: pt(cx, cy), radiusX: wr + 0.8, radiusY: wr + 0.8 },
            d.br(rgba(1.0, 1.0, 1.0, 0.26)),
            1.2,
            None,
        );

        // Picker handle on the wheel
        let ang = wh.to_radians();
        let px = cx + ang.cos() * ws * wr;
        let py = cy + ang.sin() * ws * wr;
        let wheel_active =
            self.adv_drag == Some(AdvDrag::Wheel) || self.hovered == EditorHit::AdvWheel;
        let knob_r = if wheel_active { 8.0 } else { 7.0 };
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(px, py), radiusX: knob_r + 2.2, radiusY: knob_r + 2.2 },
            d.br(rgba(0.0, 0.0, 0.0, 0.55)),
        );
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(px, py), radiusX: knob_r, radiusY: knob_r },
            d.br(rgba(1.0, 1.0, 1.0, 0.98)),
        );
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(px, py), radiusX: knob_r - 2.3, radiusY: knob_r - 2.3 },
            d.br(u8_rgb_a(active_rgb, 1.0)),
        );
        d.rt.DrawEllipse(
            &D2D1_ELLIPSE { point: pt(px, py), radiusX: knob_r - 2.3, radiusY: knob_r - 2.3 },
            d.br(rgba(0.0, 0.0, 0.0, 0.35)),
            0.8,
            None,
        );

        d.text(
            "Arrastra para elegir color",
            RectF::new(356.0, 300.0, 164.0, 14.0),
            &d.fmt_micro,
            rgba(0.55, 0.62, 0.74, 0.85),
        );

        // Right panel: Live Color Readout Card (HEX / RGB / Custom badge)
        let info_r = RectF::new(528.0, 146.0, 280.0, 34.0);
        d.rt.FillRoundedRectangle(&rr(info_r, 9.0), d.br(rgba(0.095, 0.122, 0.175, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(info_r, 9.0), d.br(rgba(0.20, 0.25, 0.35, 0.82)), 1.0, None);
        let sw = RectF::new(info_r.x + 7.0, info_r.y + 6.0, 22.0, 22.0);
        d.rt.FillRoundedRectangle(&rr(sw, 6.0), d.br(u8_rgb_a(active_rgb, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(sw, 6.0), d.br(rgba(1.0, 1.0, 1.0, 0.45)), 0.9, None);

        let hex_line = format!(
            "{} · #{:02X}{:02X}{:02X}",
            self.color_slot.label(),
            active_rgb[0],
            active_rgb[1],
            active_rgb[2]
        );
        d.text(
            &hex_line,
            RectF::new(info_r.x + 36.0, info_r.y + 3.0, 152.0, 16.0),
            &d.fmt_bold,
            rgba(0.95, 0.97, 1.0, 0.98),
        );
        let rgb_line = format!("RGB {}, {}, {}", active_rgb[0], active_rgb[1], active_rgb[2]);
        d.text(
            &rgb_line,
            RectF::new(info_r.x + 36.0, info_r.y + 18.0, 148.0, 13.0),
            &d.fmt_small,
            rgba(0.60, 0.68, 0.78, 0.90),
        );

        let is_cust = self.slot_is_custom(self.color_slot);
        let badge_r = RectF::new(info_r.right() - 86.0, info_r.y + 8.0, 79.0, 18.0);
        d.rt.FillRoundedRectangle(
            &rr(badge_r, 9.0),
            d.br(if is_cust { rgb_a(c2, 0.22) } else { rgba(0.14, 0.18, 0.25, 0.95) }),
        );
        d.text(
            if is_cust { "Personalizado" } else { "Del tema" },
            badge_r,
            &d.fmt_micro,
            if is_cust { rgba(0.97, 0.98, 1.0, 0.96) } else { rgba(0.64, 0.71, 0.82, 0.90) },
        );

        // Slider 1: Brillo (Value 0..100%)
        let val_r = rect_adv_val_slider();
        let val_pct = format!("{}%", (wv * 100.0).round() as u32);
        d.text("Brillo", RectF::new(val_r.x, 185.0, 120.0, 15.0), &d.fmt_small, rgba(0.84, 0.89, 0.96, 0.94));
        d.text(&val_pct, RectF::new(val_r.right() - 60.0, 185.0, 60.0, 15.0), &d.fmt_right_sm, rgba(0.76, 0.84, 0.94, 0.94));
        let pure_rgb = hsv_to_rgb(wh, ws, 1.0);
        let vstops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.02, 0.02, 0.03, 1.0) },
            D2D1_GRADIENT_STOP { position: 1.0, color: u8_rgb_a(pure_rgb, 1.0) },
        ];
        if let Ok(lin) = d.lin_brush(pt(val_r.x, val_r.y), pt(val_r.right(), val_r.y), &vstops) {
            d.rt.FillRoundedRectangle(&rr(val_r, 5.0), &lin);
        }
        d.rt.DrawRoundedRectangle(&rr(val_r, 5.0), d.br(rgba(1.0, 1.0, 1.0, 0.22)), 0.9, None);
        self.draw_adv_slider_thumb(
            d,
            val_r,
            wv,
            u8_rgb_a(active_rgb, 1.0),
            self.adv_drag == Some(AdvDrag::ValSlider) || self.hovered == EditorHit::AdvValSlider,
        );

        // Slider 2: Saturación (0..100%)
        let sat_r = rect_adv_sat_slider();
        let sat_pct = format!("{}%", (ws * 100.0).round() as u32);
        d.text("Saturación", RectF::new(sat_r.x, 223.0, 120.0, 15.0), &d.fmt_small, rgba(0.84, 0.89, 0.96, 0.94));
        d.text(&sat_pct, RectF::new(sat_r.right() - 60.0, 223.0, 60.0, 15.0), &d.fmt_right_sm, rgba(0.76, 0.84, 0.94, 0.94));
        let gray_rgb = hsv_to_rgb(wh, 0.0, wv);
        let full_sat_rgb = hsv_to_rgb(wh, 1.0, wv);
        let sstops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: u8_rgb_a(gray_rgb, 1.0) },
            D2D1_GRADIENT_STOP { position: 1.0, color: u8_rgb_a(full_sat_rgb, 1.0) },
        ];
        if let Ok(lin) = d.lin_brush(pt(sat_r.x, sat_r.y), pt(sat_r.right(), sat_r.y), &sstops) {
            d.rt.FillRoundedRectangle(&rr(sat_r, 5.0), &lin);
        }
        d.rt.DrawRoundedRectangle(&rr(sat_r, 5.0), d.br(rgba(1.0, 1.0, 1.0, 0.22)), 0.9, None);
        self.draw_adv_slider_thumb(
            d,
            sat_r,
            ws,
            u8_rgb_a(active_rgb, 1.0),
            self.adv_drag == Some(AdvDrag::SatSlider) || self.hovered == EditorHit::AdvSatSlider,
        );

        // Slider 3: Redondeo (Corner radius 4..30 px)
        let rad_r = rect_adv_rad_slider();
        let cur_rad = self
            .draft
            .custom_radius
            .map(|v| v as f32)
            .unwrap_or(design.card_radius)
            .clamp(4.0, 30.0);
        let rad_t = ((cur_rad - 4.0) / 26.0).clamp(0.0, 1.0);
        let rad_lbl = if self.draft.custom_radius.is_some() {
            format!("{} px", cur_rad.round() as u32)
        } else {
            format!("Auto · {} px", cur_rad.round() as u32)
        };
        d.text("Redondeo", RectF::new(rad_r.x, 261.0, 120.0, 15.0), &d.fmt_small, rgba(0.84, 0.89, 0.96, 0.94));
        d.text(&rad_lbl, RectF::new(rad_r.right() - 104.0, 261.0, 104.0, 15.0), &d.fmt_right_sm, rgba(0.76, 0.84, 0.94, 0.94));
        d.rt.FillRoundedRectangle(&rr(rad_r, 5.0), d.br(rgba(0.11, 0.14, 0.20, 1.0)));
        let fill_w = (rad_r.w * rad_t).max(6.0);
        let fill_r = RectF::new(rad_r.x, rad_r.y, fill_w, rad_r.h);
        let rstops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.92) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.92) },
        ];
        if let Ok(lin) = d.lin_brush(pt(rad_r.x, rad_r.y), pt(rad_r.right(), rad_r.y), &rstops) {
            d.rt.FillRoundedRectangle(&rr(fill_r, 5.0), &lin);
        }
        d.rt.DrawRoundedRectangle(&rr(rad_r, 5.0), d.br(rgba(1.0, 1.0, 1.0, 0.20)), 0.9, None);
        self.draw_adv_slider_thumb(
            d,
            rad_r,
            rad_t,
            rgb_a(c1.lerp(c2, rad_t), 1.0),
            self.adv_drag == Some(AdvDrag::RadSlider) || self.hovered == EditorHit::AdvRadSlider,
        );

        // 5 Extra Harmony & Utility Buttons (clear Spanish labels + live footer tooltips)
        let extras: [(EditorHit, &str, bool); 5] = [
            (EditorHit::AdvSwap, "⇄ Invertir", false),
            (EditorHit::AdvComplement, "◐ Opuesto", false),
            (EditorHit::AdvAnalogous, "◑ Armónico", false),
            (EditorHit::AdvAutoBase, "◧ Fondo Auto", false),
            (EditorHit::AdvResetColors, "↺ Reset", true),
        ];
        let has_adv = self.draft.has_advanced_overrides();
        for (i, (hit, label, is_reset)) in extras.iter().enumerate() {
            let br = rect_adv_extra(i);
            let hov = self.hovered == *hit;
            let colors = if *is_reset {
                (
                    if hov {
                        rgba(0.32, 0.12, 0.16, 1.0)
                    } else if has_adv {
                        rgba(0.20, 0.09, 0.12, 1.0)
                    } else {
                        rgba(0.095, 0.12, 0.175, 1.0)
                    },
                    if hov || has_adv {
                        rgba(0.88, 0.34, 0.42, if hov { 0.95 } else { 0.65 })
                    } else {
                        rgba(0.20, 0.25, 0.34, 0.80)
                    },
                    if hov || has_adv {
                        rgba(1.0, 0.78, 0.82, 0.98)
                    } else {
                        rgba(0.62, 0.68, 0.78, 0.85)
                    },
                )
            } else {
                (
                    if hov { rgba(0.15, 0.19, 0.27, 1.0) } else { rgba(0.10, 0.13, 0.19, 1.0) },
                    if hov { rgb_a(c1, 0.86) } else { rgba(0.21, 0.27, 0.36, 0.85) },
                    if hov { rgba(0.98, 0.99, 1.0, 0.98) } else { rgba(0.84, 0.89, 0.96, 0.94) },
                )
            };
            d.pill_btn(br, 8.0, label, colors, &d.fmt_center_sm);
        }
    }

    unsafe fn draw_adv_slider_thumb(
        &self,
        d: &EditorD2d,
        track: RectF,
        t: f32,
        fill_col: D2D1_COLOR_F,
        active: bool,
    ) {
        let kx = track.x + t.clamp(0.0, 1.0) * track.w;
        let ky = track.y + track.h * 0.5;
        let r = if active { 7.6 } else { 6.6 };
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(kx, ky), radiusX: r + 1.8, radiusY: r + 1.8 },
            d.br(rgba(0.0, 0.0, 0.0, 0.50)),
        );
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(kx, ky), radiusX: r, radiusY: r },
            d.br(rgba(0.98, 0.99, 1.0, 0.99)),
        );
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(kx, ky), radiusX: r - 2.3, radiusY: r - 2.3 },
            d.br(fill_col),
        );
    }

    pub(super) unsafe fn draw_advanced_gradients(&self, d: &EditorD2d, c1: Rgb, c2: Rgb) {
        let card = RectF::new(344.0, 368.0, 476.0, 208.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.128, 1.0)));
        d.rt.DrawRoundedRectangle(
            &rr(card, 14.0),
            d.br(rgba(0.18, 0.23, 0.32, 0.78)),
            1.0,
            None,
        );

        d.text(
            "DEGRADADOS LISTOS",
            RectF::new(358.0, 377.0, 190.0, 18.0),
            &d.fmt_section,
            rgba(0.62, 0.70, 0.82, 0.95),
        );

        // Quick Dark / Light base flip pill
        let is_light = self.draft.is_light();
        let hov_flip = self.hovered == EditorHit::AdvFlipLightDark;
        d.pill_btn(
            rect_adv_flip_mode(),
            11.0,
            if is_light { "☾ Modo Oscuro" } else { "☀ Modo Claro" },
            (
                if hov_flip { rgba(0.15, 0.19, 0.27, 1.0) } else { rgba(0.10, 0.13, 0.19, 1.0) },
                if hov_flip { rgb_a(c1, 0.85) } else { rgba(0.22, 0.28, 0.38, 0.85) },
                rgba(0.88, 0.93, 0.98, 0.95),
            ),
            &d.fmt_micro,
        );

        // "Cambiar fondo ✓" toggle pill
        let tb_on = self.tint_base_on_gradient;
        let hov_tb = self.hovered == EditorHit::AdvTintBaseToggle;
        d.pill_btn(
            rect_adv_tint_base(),
            11.0,
            if tb_on { "Cambiar fondo ✓" } else { "Solo acentos" },
            (
                if tb_on {
                    rgb_a(c2, 0.20)
                } else if hov_tb {
                    rgba(0.15, 0.19, 0.27, 1.0)
                } else {
                    rgba(0.10, 0.13, 0.19, 1.0)
                },
                if tb_on || hov_tb { rgb_a(c2, 0.88) } else { rgba(0.22, 0.28, 0.38, 0.85) },
                if tb_on { rgba(0.98, 0.99, 1.0, 0.98) } else { rgba(0.76, 0.82, 0.90, 0.92) },
            ),
            &d.fmt_micro,
        );

        let cur_a1 = self.effective_slot_rgb(ColorSlot::Accent1);
        let cur_a2 = self.effective_slot_rgb(ColorSlot::Accent2);

        // 4×3 Grid of 12 Curated Gradient Buttons
        for (i, g) in GRADIENT_PRESETS.iter().enumerate() {
            let gr = rect_adv_gradient(i);
            let active = cur_a1 == g.accent1 && cur_a2 == g.accent2;
            let hov = self.hovered == EditorHit::AdvGradient(i);

            let fill = if active {
                rgb_a(c1, 0.18)
            } else if hov {
                rgba(0.13, 0.165, 0.235, 1.0)
            } else {
                rgba(0.095, 0.12, 0.175, 1.0)
            };
            let bd = if active {
                rgb_a(c1, 0.95)
            } else if hov {
                rgba(0.36, 0.44, 0.58, 0.92)
            } else {
                rgba(0.18, 0.23, 0.32, 0.80)
            };
            d.rt.FillRoundedRectangle(&rr(gr, 9.0), d.br(fill));
            d.rt.DrawRoundedRectangle(&rr(gr, 9.0), d.br(bd), if active { 1.4 } else { 1.0 }, None);

            // Live linear gradient swatch bar
            let sw = RectF::new(gr.x + 6.0, gr.y + 6.0, gr.w - 12.0, 21.0);
            let gstops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: u8_rgb_a(g.accent1, 1.0) },
                D2D1_GRADIENT_STOP { position: 1.0, color: u8_rgb_a(g.accent2, 1.0) },
            ];
            if let Ok(lin) = d.lin_brush(pt(sw.x, sw.y), pt(sw.right(), sw.y), &gstops) {
                d.rt.FillRoundedRectangle(&rr(sw, 6.0), &lin);
            }
            let sheen = RectF::new(sw.x + 1.0, sw.y + 1.0, sw.w - 2.0, sw.h * 0.42);
            d.rt.FillRoundedRectangle(&rr(sheen, 5.0), d.br(rgba(1.0, 1.0, 1.0, 0.16)));
            // Small base-color indicator dot on swatch corner
            d.rt.FillEllipse(
                &D2D1_ELLIPSE { point: pt(sw.right() - 7.5, sw.y + 7.5), radiusX: 3.5, radiusY: 3.5 },
                d.br(u8_rgb_a(g.base, 0.98)),
            );
            d.rt.DrawEllipse(
                &D2D1_ELLIPSE { point: pt(sw.right() - 7.5, sw.y + 7.5), radiusX: 3.5, radiusY: 3.5 },
                d.br(rgba(1.0, 1.0, 1.0, 0.55)),
                0.7,
                None,
            );

            // Gradient preset title
            d.text(
                g.name,
                RectF::new(gr.x + 4.0, gr.y + 29.0, gr.w - 8.0, 17.0),
                &d.fmt_micro,
                if active { rgba(0.99, 1.0, 1.0, 0.99) } else { rgba(0.84, 0.89, 0.96, 0.92) },
            );
            if active {
                d.rt.FillEllipse(
                    &D2D1_ELLIPSE { point: pt(gr.x + 13.0, sw.y + 10.5), radiusX: 5.8, radiusY: 5.8 },
                    d.br(rgba(0.05, 0.07, 0.11, 0.88)),
                );
                d.text(
                    "✓",
                    RectF::new(gr.x + 7.2, sw.y + 4.7, 11.6, 11.6),
                    &d.fmt_micro,
                    rgba(0.98, 0.99, 1.0, 0.99),
                );
            }
        }
    }
}
