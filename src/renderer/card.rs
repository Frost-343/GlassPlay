use super::primitives::{
    d2d_rect, format_pct_stack, pt, rgba, rgba_arr, rounded_rect, surface_alpha,
};
use super::GlassRenderer;
use crate::ui_layout::{lerp, HitTarget, Layout, RectF, UiMode, UiState};
use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::{D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ELLIPSE};

impl GlassRenderer {
    pub(super) fn draw_card_row1(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.effective_theme_palette();
        let light = pal.is_light;
        let text_main = rgba_arr(pal.text_main);
        let text_sub = rgba_arr(pal.text_sub);

        // Title (with horizontal marquee if overflowing) & Artist
        let title = if ui.media.connected && !ui.media.title.is_empty() {
            ui.media.title.as_str()
        } else {
            "Sin reproducción"
        };
        let artist = if ui.media.connected {
            if ui.media.artist.is_empty() {
                "Música"
            } else {
                ui.media.artist.as_str()
            }
        } else {
            "Abre tu música y dale play"
        };

        let miku_shift = match ui.active_design().art {
            crate::theme::ArtStyle::TwinRibbon => 5.0,
            crate::theme::ArtStyle::TwinDrills => 10.5,
            _ => 0.0,
        };
        let title_rect = RectF::new(
            layout.card_title.x + miku_shift,
            layout.card_title.y,
            (layout.card_title.w - miku_shift).max(80.0),
            layout.card_title.h,
        );
        let artist_rect = RectF::new(
            layout.card_artist.x + miku_shift,
            layout.card_artist.y,
            (layout.card_artist.w - miku_shift).max(80.0),
            layout.card_artist.h,
        );

        let card_needs_marquee = ui.media.connected
            && !ui.media.title.is_empty()
            && self.cached_title_w > title_rect.w + 4.0;
        if card_needs_marquee {
            let text_w = self.cached_title_w;
            let overflow = (text_w - title_rect.w + 14.0).max(0.0);
            let cycle = 8.0f32;
            let p = (ui.marquee_start.elapsed().as_secs_f32() % cycle) / cycle;
            let offset = if p < 0.20 {
                0.0
            } else if p < 0.70 {
                -((p - 0.20) / 0.50) * overflow
            } else if p < 0.85 {
                -overflow
            } else {
                -((1.0 - p) / 0.15) * overflow
            };
            unsafe {
                self.d2d_ctx
                    .PushAxisAlignedClip(&d2d_rect(title_rect), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            }
            let shifted = RectF::new(
                title_rect.x + offset,
                title_rect.y,
                text_w + 20.0,
                title_rect.h,
            );
            let fmts = self.fmts(ui);
            self.draw_text(title, shifted, &fmts.card_title, text_main, !light);
            unsafe {
                self.d2d_ctx.PopAxisAlignedClip();
            }
        } else {
            let fmts = self.fmts(ui);
            self.draw_text(
                title,
                title_rect,
                &fmts.card_title,
                text_main,
                !light,
            );
        }
        let fmts = self.fmts(ui);
        self.draw_text(
            artist,
            artist_rect,
            &fmts.card_artist,
            text_sub,
            ui.active_uses_pixel_font(),
        );

        // Top-right Action Buttons (Copy, Pin & Settings)
        if ui.media.connected {
            self.draw_circle_btn(
                layout.copy_btn,
                false,
                ui.hover_amount(HitTarget::CopyBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    // Minimal two-sheet copy icon
                    let back = rounded_rect(RectF::new(cx - 4.2, cy - 4.5, 6.2, 7.2), 1.2);
                    ctx.DrawRoundedRectangle(&back, br, 1.2, None);
                    let front = rounded_rect(RectF::new(cx - 1.6, cy - 2.0, 6.2, 7.2), 1.2);
                    ctx.DrawRoundedRectangle(&front, br, 1.35, None);
                },
            );
        }
        self.draw_circle_btn(
            layout.pin_btn,
            ui.cfg.pinned_expanded,
            ui.hover_amount(HitTarget::PinBtn),
            ui,
            |ctx, cx, cy, br| unsafe {
                // Minimal pushpin icon
                ctx.DrawLine(pt(cx - 3.5, cy + 3.5), pt(cx + 0.5, cy - 0.5), br, 1.5, Some(&self.round_stroke));
                ctx.DrawLine(pt(cx - 2.0, cy - 3.0), pt(cx + 3.0, cy + 2.0), br, 1.5, Some(&self.round_stroke));
                ctx.DrawLine(pt(cx + 0.5, cy - 0.5), pt(cx + 3.2, cy - 3.2), br, 2.1, Some(&self.round_stroke));
            },
        );
        self.draw_circle_btn(
            layout.settings_btn,
            ui.mode == UiMode::Settings,
            ui.hover_amount(HitTarget::SettingsBtn),
            ui,
            |ctx, cx, cy, br| unsafe {
                // Minimal gear icon
                let ell = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 3.1,
                    radiusY: 3.1,
                };
                ctx.DrawEllipse(&ell, br, 1.45, None);
                for i in 0..6 {
                    let a = i as f32 * (PI / 3.0);
                    let r1 = 4.2;
                    let r2 = 5.9;
                    ctx.DrawLine(
                        pt(cx + a.cos() * r1, cy + a.sin() * r1),
                        pt(cx + a.cos() * r2, cy + a.sin() * r2),
                        br,
                        1.45,
                        Some(&self.round_stroke),
                    );
                }
            },
        );
    }


    pub(super) fn draw_card_row3(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.effective_theme_palette();
        let text_sub = rgba_arr(pal.text_sub);

        // Playback Controls OR "Abrir música" button
        if ui.media.connected {
            self.draw_circle_btn(
                layout.prev_btn,
                false,
                ui.hover_amount(HitTarget::PrevBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    // Prev bar + left triangle
                    ctx.FillRectangle(
                        &d2d_rect(RectF::new(cx - 5.2, cy - 4.8, 1.9, 9.6)),
                        br,
                    );
                    self.fill_triangle(
                        ctx,
                        pt(cx - 2.6, cy),
                        pt(cx + 4.8, cy - 4.8),
                        pt(cx + 4.8, cy + 4.8),
                        br,
                    );
                },
            );
            self.draw_circle_btn(
                layout.play_pause_btn,
                true,
                ui.hover_amount(HitTarget::PlayPauseBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    if ui.media.playing {
                        ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(cx - 5.0, cy - 6.0, 3.5, 12.0), 1.2),
                            br,
                        );
                        ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(cx + 1.5, cy - 6.0, 3.5, 12.0), 1.2),
                            br,
                        );
                    } else {
                        self.fill_triangle(
                            ctx,
                            pt(cx - 4.0, cy - 6.2),
                            pt(cx + 6.4, cy),
                            pt(cx - 4.0, cy + 6.2),
                            br,
                        );
                    }
                },
            );
            self.draw_circle_btn(
                layout.next_btn,
                false,
                ui.hover_amount(HitTarget::NextBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    self.fill_triangle(
                        ctx,
                        pt(cx - 4.8, cy - 4.8),
                        pt(cx + 2.6, cy),
                        pt(cx - 4.8, cy + 4.8),
                        br,
                    );
                    ctx.FillRectangle(
                        &d2d_rect(RectF::new(cx + 3.3, cy - 4.8, 1.9, 9.6)),
                        br,
                    );
                },
            );
        } else {
            let hov = ui.hover_amount(HitTarget::OpenSpotifyBtn);
            let r = layout.open_spotify_btn;
            let lifted = RectF::new(r.x, r.y - 1.2 * hov, r.w, r.h);
            let rr = rounded_rect(lifted, 15.0);
            unsafe {
                let bg = rgba(0.12, 0.84, 0.38, lerp(0.36, 0.56, hov));
                self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                self.d2d_ctx.DrawRoundedRectangle(
                    &rr,
                    self.brush(rgba(0.16, 0.90, 0.45, lerp(0.76, 0.96, hov))),
                    1.0,
                    None,
                );
            }
            self.draw_text(
                "▶  Abrir música",
                lifted,
                &self.fmts(ui).btn_label,
                rgba(1.0, 1.0, 1.0, 0.98),
                false,
            );
        }

        // Spotify Exclusive Volume Capsule
        let cap_alpha = if ui.audio.available { 1.0 } else { 0.45 };
        let cap_bg = rgba(
            pal.surface_bg[0],
            pal.surface_bg[1],
            pal.surface_bg[2],
            surface_alpha(pal.surface_bg[3], ui.cfg.opacity) * cap_alpha,
        );
        let cap_bd = rgba(
            pal.surface_bd[0],
            pal.surface_bd[1],
            pal.surface_bd[2],
            pal.surface_bd[3] * cap_alpha,
        );
        let cap_rr = rounded_rect(layout.vol_capsule, ui.active_design().capsule_radius);
        unsafe {
            self.d2d_ctx.FillRoundedRectangle(&cap_rr, self.brush(cap_bg));
            self.d2d_ctx
                .DrawRoundedRectangle(&cap_rr, self.brush(cap_bd), 1.0, None);
            // Speaker / Mute icon
            let (mcx, mcy) = layout.mute_btn.center();
            let icon_col = rgba(
                pal.text_main[0],
                pal.text_main[1],
                pal.text_main[2],
                0.92 * cap_alpha,
            );
            {
                let ib = self.brush(icon_col);
                // Speaker cone
                self.d2d_ctx.FillRectangle(
                    &d2d_rect(RectF::new(mcx - 5.2, mcy - 2.3, 3.0, 4.6)),
                    ib,
                );
                self.fill_triangle(
                    &self.d2d_ctx,
                    pt(mcx - 3.2, mcy),
                    pt(mcx + 0.5, mcy - 4.5),
                    pt(mcx + 0.5, mcy + 4.5),
                    ib,
                );
                if ui.audio.muted || ui.audio.volume <= 0.005 {
                    self.d2d_ctx.DrawLine(
                        pt(mcx + 2.2, mcy - 2.6),
                        pt(mcx + 6.4, mcy + 2.6),
                        ib,
                        1.4,
                        Some(&self.round_stroke),
                    );
                    self.d2d_ctx.DrawLine(
                        pt(mcx + 6.4, mcy - 2.6),
                        pt(mcx + 2.2, mcy + 2.6),
                        ib,
                        1.4,
                        Some(&self.round_stroke),
                    );
                } else {
                    self.d2d_ctx.DrawLine(
                        pt(mcx + 2.6, mcy - 2.4),
                        pt(mcx + 3.4, mcy),
                        ib,
                        1.2,
                        Some(&self.round_stroke),
                    );
                    self.d2d_ctx.DrawLine(
                        pt(mcx + 3.4, mcy),
                        pt(mcx + 2.6, mcy + 2.4),
                        ib,
                        1.2,
                        Some(&self.round_stroke),
                    );
                    if ui.audio.volume > 0.45 {
                        self.d2d_ctx.DrawLine(
                            pt(mcx + 5.0, mcy - 4.2),
                            pt(mcx + 6.2, mcy),
                            ib,
                            1.2,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(mcx + 6.2, mcy),
                            pt(mcx + 5.0, mcy + 4.2),
                            ib,
                            1.2,
                            Some(&self.round_stroke),
                        );
                    }
                }
            }
        }

        // Volume slider
        let vol_ratio = if ui.audio.available && !ui.audio.muted {
            ui.audio.volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.draw_slider(
            layout.vol_slider_hit,
            vol_ratio,
            &pal,
            ui.vol_hover_t,
        );
        let mut pct_buf = [0u8; 8];
        let pct_str = if !ui.audio.available {
            "--"
        } else if ui.audio.muted {
            "0%"
        } else {
            format_pct_stack((ui.audio.volume * 100.0).round() as i32, &mut pct_buf)
        };
        self.draw_text(
            pct_str,
            layout.vol_pct,
            &self.fmts(ui).small_right,
            text_sub,
            false,
        );
    }

}
