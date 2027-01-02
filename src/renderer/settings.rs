use super::primitives::{
    d2d_rect, format_pct_stack, pt, rgb_a, rgba, rgba_arr, rounded_rect, surface_alpha,
};
use super::GlassRenderer;
use crate::theme::{BgStyle, ThemePalette};
use crate::ui_layout::{lerp, smoothstep, ChipId, HitTarget, Layout, RectF, SettingsTab, UiState};
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;

impl GlassRenderer {
    pub(super) fn draw_settings(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.effective_theme_palette();
        let text_main = rgba_arr(pal.text_main);
        let text_sub = rgba_arr(pal.text_sub);
        let div_col = rgba_arr(pal.divider);

        unsafe {
            self.d2d_ctx.DrawLine(
                pt(15.0, layout.divider_y),
                pt(layout.width - 15.0, layout.divider_y),
                self.brush(div_col),
                1.0,
                None,
            );
        }

        let fmts = self.fmts(ui);
        let design = ui.active_design();
        let accent = ui.effective_accent();

        // Segmented tab bar (Ajustes | Temas)
        let tab_r = design.chip_radius.min(13.0);
        let inner_r = (tab_r - 2.0).max(1.5);
        unsafe {
            let op = ui.cfg.opacity;
            let track_bg = rgba(
                pal.surface_bg[0],
                pal.surface_bg[1],
                pal.surface_bg[2],
                surface_alpha(pal.surface_bg[3], op) * 0.72,
            );
            let track_rr = rounded_rect(layout.tab_bar, tab_r);
            self.d2d_ctx
                .FillRoundedRectangle(&track_rr, self.brush(track_bg));
            self.d2d_ctx.DrawRoundedRectangle(
                &track_rr,
                self.brush(rgba_arr(pal.surface_bd)),
                0.9,
                None,
            );
        }
        for (tab, label, rect) in [
            (SettingsTab::General, "Ajustes", layout.tab_general),
            (SettingsTab::Themes, "Temas", layout.tab_themes),
        ] {
            let active = ui.settings_tab == tab;
            let hov = ui.hover_amount(HitTarget::SettingsTab(tab));
            let rr = rounded_rect(rect, inner_r);
            unsafe {
                if active {
                    self.d2d_ctx.FillRoundedRectangle(
                        &rr,
                        self.brush(rgb_a(accent, lerp(0.36, 0.50, hov))),
                    );
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rr,
                        self.brush(rgb_a(accent, 0.90)),
                        1.15,
                        None,
                    );
                } else if hov > 0.01 {
                    let hbg = rgba(
                        pal.surface_bg_hover[0],
                        pal.surface_bg_hover[1],
                        pal.surface_bg_hover[2],
                        pal.surface_bg_hover[3] * 0.65 * hov,
                    );
                    self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(hbg));
                }
            }
            let fg = if active {
                rgba(1.0, 1.0, 1.0, 0.99)
            } else if hov > 0.25 {
                text_main
            } else {
                text_sub
            };
            self.draw_text(label, rect, &fmts.chip, fg, false);
        }
        // "Editor ✦" action pill on the tab bar (opens separate native Theme Editor window)
        {
            let custom_active = ui.active_custom().is_some();
            let hov = ui.hover_amount(HitTarget::OpenThemeEditor);
            let rr = rounded_rect(layout.tab_editor, inner_r);
            unsafe {
                if custom_active {
                    let c2 = ui.effective_palette().1;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rr,
                        self.brush(rgb_a(c2, lerp(0.28, 0.44, hov))),
                    );
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rr,
                        self.brush(rgb_a(c2, 0.88)),
                        1.1,
                        None,
                    );
                } else if hov > 0.01 {
                    self.d2d_ctx.FillRoundedRectangle(
                        &rr,
                        self.brush(rgb_a(accent, 0.24 * hov)),
                    );
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rr,
                        self.brush(rgb_a(accent, 0.65 * hov)),
                        0.95,
                        None,
                    );
                }
            }
            let ed_fg = if custom_active {
                rgba(1.0, 1.0, 1.0, 0.99)
            } else if hov > 0.25 {
                text_main
            } else {
                rgb_a(accent, 0.92)
            };
            self.draw_text("Editor ✦", layout.tab_editor, &fmts.chip, ed_fg, false);
        }

        match ui.settings_tab {
            SettingsTab::General => {
                // Opacity Row ("Cristal")
                self.draw_text(
                    "Cristal",
                    layout.opacity_label,
                    &fmts.small_left,
                    text_main,
                    false,
                );
                let op_ratio = ((ui.cfg.opacity - 0.10) / (0.95 - 0.10)).clamp(0.0, 1.0);
                self.draw_slider(layout.opacity_slider_hit, op_ratio, &pal, ui.op_hover_t);
                let mut op_buf = [0u8; 8];
                let op_str = format_pct_stack((ui.cfg.opacity * 100.0).round() as i32, &mut op_buf);
                self.draw_text(
                    op_str,
                    layout.opacity_val,
                    &fmts.small_right,
                    text_sub,
                    false,
                );

                // 11 Settings Chips
                for chip in &layout.chips {
                    let active = ui.chip_is_active(chip.id);
                    let hov = ui.hover_amount(HitTarget::Chip(chip.id));
                    let lifted =
                        RectF::new(chip.rect.x, chip.rect.y - 1.2 * hov, chip.rect.w, chip.rect.h);
                    let rr = rounded_rect(lifted, design.chip_radius);
                    let bg = if active {
                        rgb_a(accent, lerp(0.34, 0.50, hov))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hov),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hov),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hov),
                            lerp(
                                surface_alpha(pal.surface_bg[3], ui.cfg.opacity),
                                surface_alpha(pal.surface_bg_hover[3], ui.cfg.opacity),
                                hov,
                            ),
                        )
                    };
                    let bd = if active {
                        rgb_a(accent, lerp(0.82, 0.96, hov))
                    } else {
                        rgba(
                            lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hov),
                            lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hov),
                            lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hov),
                            lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hov),
                        )
                    };
                    let fg = if active {
                        rgba(1.0, 1.0, 1.0, 0.98)
                    } else {
                        text_main
                    };

                    unsafe {
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                        self.d2d_ctx
                            .DrawRoundedRectangle(&rr, self.brush(bd), 1.0, None);
                    }
                    let label = match chip.id {
                        ChipId::Tint => ui.cfg.tint_level.chip_label(),
                        ChipId::PillSize => ui.cfg.pill_size.chip_label(),
                        ChipId::GlassLevel => ui.cfg.glass_level.chip_label(),
                        ChipId::AudioReactive => ui.cfg.reactive_level.chip_label(),
                        _ => chip.id.label(),
                    };
                    self.draw_text(label, lifted, &fmts.chip, fg, false);
                }
            }
            SettingsTab::Themes => {
                // 26 Theme Chips with swatch dots (4x7 grid)
                for tchip in &layout.theme_chips {
                    let active = ui.active_custom().is_none() && ui.cfg.theme == tchip.id;
                    let tp = tchip.id.palette();
                    let hov = ui.hover_amount(HitTarget::Theme(tchip.id));
                    let lifted = RectF::new(
                        tchip.rect.x,
                        tchip.rect.y - 1.2 * hov,
                        tchip.rect.w,
                        tchip.rect.h,
                    );
                    let rr = rounded_rect(lifted, design.chip_radius.min(11.0));
                    let bg = if active {
                        rgb_a(tp.accent1, lerp(0.30, 0.44, hov))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hov),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hov),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hov),
                            lerp(
                                surface_alpha(pal.surface_bg[3], ui.cfg.opacity),
                                surface_alpha(pal.surface_bg_hover[3], ui.cfg.opacity),
                                hov,
                            ),
                        )
                    };
                    let bd = if active {
                        rgb_a(tp.accent1, lerp(0.88, 1.0, hov))
                    } else {
                        rgba(
                            lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hov),
                            lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hov),
                            lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hov),
                            lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hov),
                        )
                    };
                    let fg = if active && !tp.is_light {
                        rgba(1.0, 1.0, 1.0, 0.99)
                    } else {
                        text_main
                    };

                    unsafe {
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rr,
                            self.brush(bd),
                            if active { 1.35 } else { 1.0 },
                            None,
                        );

                        // Theme swatch dot (reuses cached solid_brush — zero COM allocations)
                        let dot_cx = lifted.x + 11.0;
                        let dot_cy = lifted.y + lifted.h * 0.5;
                        let dot_ell = D2D1_ELLIPSE {
                            point: pt(dot_cx, dot_cy),
                            radiusX: 4.5,
                            radiusY: 4.5,
                        };
                        self.d2d_ctx
                            .FillEllipse(&dot_ell, self.brush(rgb_a(tp.accent1, 1.0)));
                        self.d2d_ctx.DrawEllipse(
                            &dot_ell,
                            self.brush(rgba(1.0, 1.0, 1.0, if tp.is_light { 0.85 } else { 0.45 })),
                            0.8,
                            None,
                        );
                    }

                    let label_rect =
                        RectF::new(lifted.x + 17.0, lifted.y, lifted.w - 20.0, lifted.h);
                    self.draw_text(tchip.id.label(), label_rect, &fmts.chip, fg, false);
                }
            }
        }

        // Corner watermark — visible ONLY in Settings drawer (zero per-frame heap allocs)
        let wm_col = rgba_arr(pal.wm_col);
        const WM_TEXT: &str = concat!("Frost_343 · v", env!("CARGO_PKG_VERSION"));
        self.draw_text(
            "Ctrl+Alt+S / G",
            layout.wm_left,
            &fmts.wm_left,
            wm_col,
            false,
        );
        self.draw_text(WM_TEXT, layout.wm_right, &fmts.wm_right, wm_col, false);
    }

    pub(super) fn draw_toast(&self, glass: RectF, text: &str, alpha: f32, ui: &UiState, pal: &ThemePalette) {
        let ease = smoothstep(0.0, 1.0, alpha);
        let dy = (1.0 - ease) * 5.0;
        let is_vol = text.starts_with("Vol ") || text == "Silencio";
        let th = if is_vol { 25.0 } else { 22.0 };
        let fmts = self.fmts(ui);
        let tw = (self.measure_text_width(text, &fmts.toast) + 30.0)
            .clamp(66.0, 176.0)
            .min((glass.w - 16.0).max(56.0));
        let x = glass.x + (glass.w - tw) * 0.5;
        let y = if ui.expand_t > 0.35 {
            ui.card_h() * 0.52 + dy
        } else {
            (glass.h - th) * 0.5 + dy * 0.4
        };
        let rect = RectF::new(x, y, tw, th);
        let design = ui.active_design();
        let c1 = ui.effective_accent();
        let rad = design.chip_radius.min(th * 0.5);
        let rr = rounded_rect(rect, rad);
        unsafe {
            // Soft drop shadow for clean separation over card elements
            let sh_rr = rounded_rect(
                RectF::new(rect.x - 1.5, rect.y + 1.5, rect.w + 3.0, rect.h + 2.0),
                rad + 1.0,
            );
            self.d2d_ctx
                .FillRoundedRectangle(&sh_rr, self.brush(rgba(0.0, 0.0, 0.0, 0.40 * alpha)));

            // High-opacity themed background so underlying icons never bleed through
            self.d2d_ctx.FillRoundedRectangle(
                &rr,
                self.brush(rgba(
                    pal.toast_bg[0],
                    pal.toast_bg[1],
                    pal.toast_bg[2],
                    0.95 * alpha,
                )),
            );
            self.d2d_ctx
                .FillRoundedRectangle(&rr, self.brush(rgb_a(c1, 0.14 * alpha)));

            // Accent-tinted crisp border + subtle top highlight
            self.d2d_ctx
                .DrawRoundedRectangle(&rr, self.brush(rgb_a(c1, 0.72 * alpha)), 1.15, None);
            let hl_pad = rad.max(4.0);
            if rect.w > hl_pad * 2.0 {
                self.d2d_ctx.DrawLine(
                    pt(rect.x + hl_pad, rect.y + 1.0),
                    pt(rect.right() - hl_pad, rect.y + 1.0),
                    self.brush(rgba(1.0, 1.0, 1.0, 0.20 * alpha)),
                    0.8,
                    None,
                );
            }

            // Leading status accent indicator
            let dot_cy = if is_vol {
                rect.y + (rect.h - 4.0) * 0.5
            } else {
                rect.y + rect.h * 0.5
            };
            if design.bg == BgStyle::CyberHud {
                let bar = RectF::new(rect.x + 8.0, dot_cy - 4.5, 2.4, 9.0);
                self.d2d_ctx
                    .FillRectangle(&d2d_rect(bar), self.brush(rgb_a(c1, 0.98 * alpha)));
            } else {
                let halo = D2D1_ELLIPSE {
                    point: pt(rect.x + 10.5, dot_cy),
                    radiusX: 5.0,
                    radiusY: 5.0,
                };
                self.d2d_ctx
                    .FillEllipse(&halo, self.brush(rgb_a(c1, 0.26 * alpha)));
                let dot = D2D1_ELLIPSE {
                    point: pt(rect.x + 10.5, dot_cy),
                    radiusX: 2.7,
                    radiusY: 2.7,
                };
                self.d2d_ctx
                    .FillEllipse(&dot, self.brush(rgb_a(c1, 0.98 * alpha)));
            }

            // Live mini volume meter bar for volume/mute toasts
            if is_vol {
                let bar_w = rect.w - 18.0;
                let bar_rect = RectF::new(rect.x + 9.0, rect.bottom() - 4.2, bar_w, 2.2);
                self.d2d_ctx.FillRoundedRectangle(
                    &rounded_rect(bar_rect, 1.1),
                    self.brush(rgba(1.0, 1.0, 1.0, 0.16 * alpha)),
                );
                let vol_ratio = if ui.audio.muted {
                    0.0
                } else {
                    ui.audio.volume.clamp(0.0, 1.0)
                };
                if vol_ratio > 0.005 {
                    let fill_rect = RectF::new(
                        bar_rect.x,
                        bar_rect.y,
                        (bar_w * vol_ratio).max(2.2),
                        bar_rect.h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(fill_rect, 1.1),
                        self.brush(rgb_a(c1, 0.96 * alpha)),
                    );
                }
            }
        }
        let text_rect = RectF::new(
            rect.x + 17.0,
            rect.y + if is_vol { -1.5 } else { 0.0 },
            rect.w - 23.0,
            rect.h - if is_vol { 2.0 } else { 0.0 },
        );
        self.draw_text(
            text,
            text_rect,
            &fmts.toast,
            rgba(1.0, 1.0, 1.0, 0.98 * alpha),
            false,
        );
    }

}
