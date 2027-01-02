use super::primitives::{d2d_rect, pt, rgb_a, rgba, rgba_arr, rounded_rect, surface_alpha};
use super::GlassRenderer;
use crate::theme::{ButtonStyle, ThemePalette};
use crate::ui_layout::{lerp, RectF, UiState};
use std::f32::consts::PI;
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1SolidColorBrush, D2D1_ELLIPSE,
};

impl GlassRenderer {
    pub(super) fn draw_slider(&self, hit: RectF, ratio: f32, pal: &ThemePalette, hover_amt: f32) {
        let rail_h = lerp(4.0, 5.2, hover_amt);
        let cy = hit.y + hit.h * 0.5;
        let rail = RectF::new(hit.x, cy - rail_h * 0.5, hit.w, rail_h);
        let bg = rgba_arr(pal.rail_bg);
        let fg = rgba_arr(pal.rail_fg);
        unsafe {
            self.d2d_ctx
                .FillRoundedRectangle(&rounded_rect(rail, rail_h * 0.5), self.brush(bg));
            let r_clamped = ratio.clamp(0.0, 1.0);
            if r_clamped > 0.002 {
                let fill = RectF::new(rail.x, rail.y, (rail.w * r_clamped).max(rail_h), rail_h);
                self.d2d_ctx
                    .FillRoundedRectangle(&rounded_rect(fill, rail_h * 0.5), self.brush(fg));
            }
            let thumb_r = lerp(5.2, 6.6, hover_amt);
            let tx = rail.x + rail.w * r_clamped;
            let ell = D2D1_ELLIPSE {
                point: pt(tx, cy),
                radiusX: thumb_r,
                radiusY: thumb_r,
            };
            self.d2d_ctx
                .FillEllipse(&ell, self.brush(rgba_arr(pal.thumb)));
        }
    }

    pub(super) fn draw_circle_btn<F>(&self, rect: RectF, active: bool, hover_amt: f32, ui: &UiState, icon_fn: F)
    where
        F: FnOnce(&ID2D1DeviceContext, f32, f32, &ID2D1SolidColorBrush),
    {
        let pal = ui.effective_theme_palette();
        let design = ui.active_design();
        let (cx, cy) = rect.center();
        let scale = 1.0 + 0.07 * hover_amt;
        let is_play = rect.w > 34.0;
        let accent = ui.effective_accent();
        let op = ui.cfg.opacity;
        let sbg_a = surface_alpha(pal.surface_bg[3], op);
        let sbgh_a = surface_alpha(pal.surface_bg_hover[3], op);

        let (bg, bd, fg, stroke_w) = match design.button {
            ButtonStyle::SpotifySolid if is_play => (
                rgb_a(accent, lerp(0.95, 1.0, hover_amt)),
                rgb_a(accent, 1.0),
                rgba(0.04, 0.08, 0.05, 0.98),
                1.0,
            ),
            ButtonStyle::HyperPill if is_play => (
                rgb_a(accent, lerp(0.94, 1.0, hover_amt)),
                rgba(1.0, 0.82, 0.65, lerp(0.45, 0.80, hover_amt)),
                rgba(1.0, 1.0, 1.0, 0.99),
                1.1,
            ),
            ButtonStyle::TactileKey => {
                let bg = if active && !is_play {
                    rgb_a(accent, lerp(0.36, 0.52, hover_amt))
                } else {
                    rgba(
                        lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                        lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                        lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                        lerp(sbg_a, sbgh_a, hover_amt),
                    )
                };
                let bd = if active {
                    rgb_a(accent, lerp(0.84, 0.98, hover_amt))
                } else {
                    rgba(
                        lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                        lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                        lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                        lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                    )
                };
                (bg, bd, rgba_arr(pal.text_main), 1.15)
            }
            ButtonStyle::MinimalGhost => {
                let bg = if active && !is_play {
                    rgb_a(accent, lerp(0.24, 0.36, hover_amt))
                } else {
                    rgba(1.0, 1.0, 1.0, lerp(0.0, 0.12, hover_amt))
                };
                let bd = if is_play || active || hover_amt > 0.05 {
                    rgba(1.0, 1.0, 1.0, lerp(if is_play { 0.42 } else { 0.0 }, 0.78, hover_amt))
                } else {
                    rgba(1.0, 1.0, 1.0, 0.0)
                };
                (bg, bd, rgba_arr(pal.text_main), 1.0)
            }
            ButtonStyle::SoftPill => {
                let bg = if active {
                    if is_play {
                        rgb_a(accent, lerp(0.28, 0.42, hover_amt))
                    } else {
                        rgb_a(accent, lerp(0.36, 0.50, hover_amt))
                    }
                } else {
                    rgba(
                        lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                        lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                        lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                        lerp(sbg_a, sbgh_a, hover_amt),
                    )
                };
                let bd = if active {
                    rgb_a(accent, lerp(0.82, 0.98, hover_amt))
                } else {
                    rgba(
                        lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                        lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                        lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                        lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                    )
                };
                (bg, bd, rgba_arr(pal.text_main), 1.35)
            }
            ButtonStyle::WaCircle => {
                if is_play {
                    (
                        rgb_a(accent, lerp(0.94, 1.0, hover_amt)),
                        rgb_a(accent, 1.0),
                        rgba(0.04, 0.08, 0.10, 0.98),
                        1.0,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.32, 0.48, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = if active {
                        rgb_a(accent, lerp(0.75, 0.95, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                            lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                            lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                            lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                        )
                    };
                    (bg, bd, rgba_arr(pal.text_main), 1.0)
                }
            }
            ButtonStyle::YtPlayer => {
                if is_play {
                    (
                        rgba(1.0, 1.0, 1.0, lerp(0.95, 1.0, hover_amt)),
                        rgba(1.0, 1.0, 1.0, 1.0),
                        rgba(0.06, 0.06, 0.07, 0.98),
                        1.0,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.32, 0.48, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = if active {
                        rgb_a(accent, lerp(0.75, 0.95, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                            lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                            lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                            lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                        )
                    };
                    (bg, bd, rgba(1.0, 1.0, 1.0, 0.98), 1.0)
                }
            }
            ButtonStyle::FiligreeMedallion => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgba(0.86, 0.90, 0.96, lerp(0.92, 1.0, hover_amt)),
                        rgb_a(c2, 0.95),
                        rgba(0.06, 0.08, 0.12, 0.98),
                        1.35,
                    )
                } else {
                    let bg = if active {
                        rgb_a(c2, lerp(0.28, 0.44, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = if active {
                        rgb_a(c2, 0.90)
                    } else {
                        rgba(
                            lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                            lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                            lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                            lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                        )
                    };
                    (bg, bd, rgba_arr(pal.text_main), 1.05)
                }
            }
            ButtonStyle::ZzzChunky => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgb_a(accent, lerp(0.95, 1.0, hover_amt)),
                        rgba(0.0, 0.0, 0.0, 0.94),
                        rgba(0.05, 0.05, 0.06, 0.99),
                        1.65,
                    )
                } else {
                    let bg = if active {
                        rgb_a(c2, lerp(0.32, 0.48, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = if active {
                        rgb_a(c2, 0.95)
                    } else {
                        rgb_a(accent, lerp(0.50, 0.92, hover_amt))
                    };
                    (bg, bd, rgba(1.0, 1.0, 1.0, 0.98), 1.25)
                }
            }
            ButtonStyle::AstralGold => {
                if is_play {
                    (
                        rgb_a(accent, lerp(0.94, 1.0, hover_amt)),
                        rgba(1.0, 0.96, 0.82, 0.95),
                        rgba(0.05, 0.07, 0.15, 0.98),
                        1.25,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.28, 0.42, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = rgb_a(accent, if active { 0.92 } else { lerp(0.42, 0.84, hover_amt) });
                    (bg, bd, rgba_arr(pal.text_main), 1.0)
                }
            }
            ButtonStyle::DiscordFlat => {
                if is_play {
                    (
                        rgb_a(accent, lerp(0.95, 1.0, hover_amt)),
                        rgb_a(accent, 1.0),
                        rgba(1.0, 1.0, 1.0, 0.99),
                        1.0,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.38, 0.54, hover_amt))
                    } else {
                        rgba(
                            lerp(0.220, 0.300, hover_amt),
                            lerp(0.227, 0.310, hover_amt),
                            lerp(0.251, 0.340, hover_amt),
                            surface_alpha(0.92, op),
                        )
                    };
                    let bd = if active {
                        rgb_a(accent, 0.90)
                    } else {
                        rgba(1.0, 1.0, 1.0, lerp(0.08, 0.22, hover_amt))
                    };
                    (bg, bd, rgba(1.0, 1.0, 1.0, 0.98), 1.0)
                }
            }
            ButtonStyle::StoneBlock => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgba(0.345, 0.659, 0.235, lerp(0.94, 1.0, hover_amt)),
                        rgba(0.05, 0.07, 0.05, 0.92),
                        rgba(0.98, 1.0, 0.98, 0.99),
                        1.4,
                    )
                } else {
                    let bg = if active {
                        rgb_a(c2, lerp(0.36, 0.52, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = if active {
                        rgb_a(c2, 0.90)
                    } else {
                        rgba(
                            lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt * 0.65),
                            lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt * 0.65),
                            lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt * 0.65),
                            0.88,
                        )
                    };
                    (bg, bd, rgba(0.97, 0.99, 0.97, 0.99), 1.25)
                }
            }
            ButtonStyle::TacSwitch => {
                if is_play {
                    (
                        rgb_a(accent, lerp(0.94, 1.0, hover_amt)),
                        rgb_a(accent, 1.0),
                        rgba(0.08, 0.10, 0.09, 0.98),
                        1.2,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.30, 0.46, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = if active {
                        rgb_a(accent, 0.95)
                    } else {
                        rgba(
                            lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                            lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                            lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                            lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                        )
                    };
                    (bg, bd, rgba(1.0, 1.0, 1.0, 0.98), 1.05)
                }
            }
            ButtonStyle::LifeBubble => {
                if is_play {
                    (
                        rgb_a(accent, lerp(0.95, 1.0, hover_amt)),
                        rgba(1.0, 1.0, 1.0, 0.90),
                        rgba(1.0, 1.0, 1.0, 0.99),
                        1.3,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.24, 0.38, hover_amt))
                    } else {
                        rgba(1.0, 1.0, 1.0, lerp(surface_alpha(0.76, op), surface_alpha(0.94, op), hover_amt))
                    };
                    let bd = rgb_a(ui.effective_palette().1, if active { 0.82 } else { lerp(0.34, 0.72, hover_amt) });
                    (bg, bd, rgba_arr(pal.text_main), 1.1)
                }
            }
            ButtonStyle::SkillHex => {
                if is_play {
                    (
                        rgb_a(accent, lerp(0.92, 1.0, hover_amt)),
                        rgba(1.0, 0.95, 0.78, 0.96),
                        rgba(0.05, 0.08, 0.18, 0.98),
                        1.5,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.28, 0.42, hover_amt))
                    } else {
                        rgba(0.11, 0.08, 0.20, lerp(surface_alpha(0.84, op), surface_alpha(0.96, op), hover_amt))
                    };
                    let bd = rgb_a(accent, if active { 0.96 } else { lerp(0.46, 0.88, hover_amt) });
                    (bg, bd, rgba(0.98, 0.96, 0.90, 0.98), 1.15)
                }
            }
            ButtonStyle::AeroOrb => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgb_a(c2, lerp(0.84, 0.96, hover_amt)),
                        rgba(1.0, 1.0, 1.0, lerp(0.82, 0.98, hover_amt)),
                        rgba(1.0, 1.0, 1.0, 0.99),
                        1.25,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.42, 0.58, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(sbg_a, sbgh_a, hover_amt),
                        )
                    };
                    let bd = rgba(1.0, 1.0, 1.0, lerp(0.60, 0.90, hover_amt));
                    (bg, bd, rgba_arr(pal.text_main), 1.1)
                }
            }
            ButtonStyle::CyberSquare => {
                let bg = if active {
                    rgb_a(accent, lerp(0.26, 0.44, hover_amt))
                } else {
                    rgba(
                        lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                        lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                        lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                        lerp(sbg_a, sbgh_a, hover_amt),
                    )
                };
                let bd = if active || is_play {
                    rgb_a(accent, lerp(0.84, 1.0, hover_amt))
                } else {
                    rgba(
                        lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                        lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                        lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                        lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                    )
                };
                (bg, bd, rgba_arr(pal.text_main), 1.25)
            }
            ButtonStyle::MikuSynth => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgb_a(accent, lerp(0.92, 1.0, hover_amt)),
                        rgb_a(c2, lerp(0.84, 1.0, hover_amt)),
                        rgba(0.04, 0.07, 0.11, 0.99),
                        1.5,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.32, 0.48, hover_amt))
                    } else {
                        rgba(0.07, 0.12, 0.19, lerp(surface_alpha(0.82, op), surface_alpha(0.96, op), hover_amt))
                    };
                    let bd = if active {
                        rgb_a(c2, lerp(0.86, 1.0, hover_amt))
                    } else {
                        rgb_a(accent, lerp(0.46, 0.88, hover_amt))
                    };
                    (bg, bd, rgba_arr(pal.text_main), 1.15)
                }
            }
            ButtonStyle::TetoDrill => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgb_a(accent, lerp(0.92, 1.0, hover_amt)),
                        rgb_a(c2, lerp(0.86, 1.0, hover_amt)),
                        rgba(0.10, 0.03, 0.05, 0.99),
                        1.5,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.32, 0.48, hover_amt))
                    } else {
                        rgba(0.14, 0.06, 0.10, lerp(surface_alpha(0.84, op), surface_alpha(0.96, op), hover_amt))
                    };
                    let bd = if active {
                        rgb_a(c2, lerp(0.86, 1.0, hover_amt))
                    } else {
                        rgb_a(accent, lerp(0.48, 0.88, hover_amt))
                    };
                    (bg, bd, rgba_arr(pal.text_main), 1.15)
                }
            }
            ButtonStyle::NeruKey => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgb_a(accent, lerp(0.94, 1.0, hover_amt)),
                        rgb_a(c2, lerp(0.86, 1.0, hover_amt)),
                        rgba(0.06, 0.06, 0.08, 0.99),
                        1.5,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.30, 0.46, hover_amt))
                    } else {
                        rgba(0.09, 0.09, 0.11, lerp(surface_alpha(0.86, op), surface_alpha(0.97, op), hover_amt))
                    };
                    let bd = if active {
                        rgb_a(c2, lerp(0.88, 1.0, hover_amt))
                    } else {
                        rgb_a(accent, lerp(0.50, 0.92, hover_amt))
                    };
                    (bg, bd, rgba_arr(pal.text_main), 1.2)
                }
            }
            ButtonStyle::YamatoHilt => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgba(0.06, 0.11, 0.20, lerp(0.92, 0.99, hover_amt)),
                        rgb_a(accent, lerp(0.90, 1.0, hover_amt)),
                        rgba(0.94, 0.98, 1.0, 0.99),
                        1.7,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.32, 0.48, hover_amt))
                    } else {
                        rgba(0.05, 0.08, 0.15, lerp(surface_alpha(0.86, op), surface_alpha(0.97, op), hover_amt))
                    };
                    let bd = if active {
                        rgb_a(c2, lerp(0.88, 1.0, hover_amt))
                    } else {
                        rgb_a(accent, lerp(0.50, 0.92, hover_amt))
                    };
                    (bg, bd, rgba_arr(pal.text_main), 1.15)
                }
            }
            ButtonStyle::DevilTrigger => {
                let c2 = ui.effective_palette().1;
                if is_play {
                    (
                        rgba(
                            accent.r * 0.52 + 0.06,
                            accent.g * 0.20 + 0.015,
                            accent.b * 0.24 + 0.02,
                            lerp(0.94, 1.0, hover_amt),
                        ),
                        rgb_a(c2, lerp(0.90, 1.0, hover_amt)),
                        rgba(0.97, 0.95, 0.91, 0.99),
                        1.75,
                    )
                } else {
                    let bg = if active {
                        rgb_a(accent, lerp(0.36, 0.52, hover_amt))
                    } else {
                        rgba(0.10, 0.055, 0.065, lerp(surface_alpha(0.88, op), surface_alpha(0.98, op), hover_amt))
                    };
                    let bd = if active {
                        rgb_a(c2, lerp(0.90, 1.0, hover_amt))
                    } else {
                        rgba(0.68, 0.70, 0.75, lerp(0.42, 0.86, hover_amt))
                    };
                    (bg, bd, rgba_arr(pal.text_main), 1.1)
                }
            }
            _ => {
                let bg = if active {
                    if is_play {
                        rgba(1.0, 1.0, 1.0, lerp(0.18, 0.30, hover_amt))
                    } else {
                        rgb_a(accent, lerp(0.32, 0.46, hover_amt))
                    }
                } else {
                    rgba(
                        lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                        lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                        lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                        lerp(sbg_a, sbgh_a, hover_amt),
                    )
                };
                let bd = if active && !is_play {
                    rgb_a(accent, lerp(0.80, 0.96, hover_amt))
                } else {
                    rgba(
                        lerp(pal.surface_bd[0], pal.surface_bd_hover[0], hover_amt),
                        lerp(pal.surface_bd[1], pal.surface_bd_hover[1], hover_amt),
                        lerp(pal.surface_bd[2], pal.surface_bd_hover[2], hover_amt),
                        lerp(pal.surface_bd[3], pal.surface_bd_hover[3], hover_amt),
                    )
                };
                let fg = if active && !is_play {
                    rgba(1.0, 1.0, 1.0, 0.98)
                } else {
                    rgba_arr(pal.text_main)
                };
                (bg, bd, fg, 1.0)
            }
        };

        unsafe {
            match design.button {
                ButtonStyle::RoundedSquare
                | ButtonStyle::CyberSquare
                | ButtonStyle::HyperPill
                | ButtonStyle::TactileKey
                | ButtonStyle::ZzzChunky
                | ButtonStyle::DiscordFlat
                | ButtonStyle::StoneBlock
                | ButtonStyle::TacSwitch => {
                    let w = rect.w * scale;
                    let h = rect.h * scale;
                    let r = RectF::new(cx - w * 0.5, cy - h * 0.5, w, h);
                    let corner = match design.button {
                        ButtonStyle::CyberSquare | ButtonStyle::TactileKey => 4.0,
                        ButtonStyle::HyperPill => if is_play { 13.5 } else { 10.5 },
                        ButtonStyle::ZzzChunky | ButtonStyle::DiscordFlat => 8.0,
                        ButtonStyle::TacSwitch => 3.0,
                        ButtonStyle::StoneBlock => 1.0,
                        _ => 7.5,
                    };
                    let rr = rounded_rect(r, corner);
                    if design.button == ButtonStyle::ZzzChunky {
                        // Comic hard-shadow offset
                        let sh = rounded_rect(RectF::new(r.x + 2.0, r.y + 2.0, r.w, r.h), corner);
                        self.d2d_ctx.FillRoundedRectangle(&sh, self.brush(rgba(0.0, 0.0, 0.0, 0.72)));
                    }
                    self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                    self.d2d_ctx
                        .DrawRoundedRectangle(&rr, self.brush(bd), stroke_w, None);
                    if design.button == ButtonStyle::ZzzChunky {
                        let c2 = ui.effective_palette().1;
                        if is_play {
                            self.d2d_ctx.DrawLine(
                                pt(r.x + 6.0, r.y + 1.8),
                                pt(r.right() - 6.0, r.y + 1.8),
                                self.brush(rgba(1.0, 1.0, 1.0, 0.48)),
                                1.2,
                                None,
                            );
                            // Bold diagonal c2 corner racing slash at bottom-right
                            self.fill_triangle(
                                &self.d2d_ctx,
                                pt(r.right() - 10.5, r.bottom() - 1.5),
                                pt(r.right() - 1.5, r.bottom() - 10.5),
                                pt(r.right() - 1.5, r.bottom() - 1.5),
                                self.brush(rgb_a(c2, 0.96)),
                            );
                        } else {
                            // Tiny c2 corner indicator pip at bottom-right
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(r.right() - 4.8, r.bottom() - 4.8, 2.2, 2.2)),
                                self.brush(rgb_a(c2, 0.92)),
                            );
                        }
                    }
                    if design.button == ButtonStyle::StoneBlock {
                        let (hi_c, hi_w, lo_c, lo_w) = if is_play {
                            (rgba(0.62, 0.88, 0.42, 0.84), 1.7, rgba(0.16, 0.36, 0.10, 0.88), 2.0)
                        } else {
                            (rgba(0.74, 0.80, 0.78, 0.30), 1.5, rgba(0.03, 0.04, 0.05, 0.54), 1.8)
                        };
                        let hi = self.brush(hi_c);
                        self.d2d_ctx.DrawLine(pt(r.x + 1.5, r.y + 1.6), pt(r.right() - 1.5, r.y + 1.6), hi, hi_w, None);
                        self.d2d_ctx.DrawLine(pt(r.x + 1.6, r.y + 1.5), pt(r.x + 1.6, r.bottom() - 1.5), hi, hi_w, None);
                        let lo = self.brush(lo_c);
                        self.d2d_ctx.DrawLine(pt(r.x + 1.5, r.bottom() - 1.8), pt(r.right() - 1.5, r.bottom() - 1.8), lo, lo_w, None);
                        self.d2d_ctx.DrawLine(pt(r.right() - 1.8, r.y + 1.5), pt(r.right() - 1.8, r.bottom() - 1.5), lo, lo_w, None);
                    } else if design.button == ButtonStyle::TacSwitch && !is_play {
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(r.x + 2.5, r.y + 6.0, 2.0, (r.h - 12.0).max(4.0))),
                            self.brush(rgb_a(accent, 0.85)),
                        );
                    }
                    if design.button == ButtonStyle::RoundedSquare {
                        // Arctic top frost bevel highlight
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 4.0, r.y + 1.2),
                            pt(r.right() - 4.0, r.y + 1.2),
                            self.brush(rgba(0.90, 0.96, 1.0, 0.26)),
                            1.0,
                            None,
                        );
                    } else if design.button == ButtonStyle::CyberSquare {
                        // Neon top bevel + micro corner ticks on Play
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 3.0, r.y + 1.2),
                            pt(r.right() - 3.0, r.y + 1.2),
                            self.brush(rgb_a(accent, if is_play { 0.72 } else { 0.28 })),
                            1.0,
                            None,
                        );
                        if is_play {
                            let cbr = self.brush(rgb_a(ui.effective_palette().1, 0.92));
                            let tl = 4.0f32;
                            self.d2d_ctx.DrawLine(pt(r.x, r.y), pt(r.x + tl, r.y), cbr, 1.4, None);
                            self.d2d_ctx.DrawLine(pt(r.x, r.y), pt(r.x, r.y + tl), cbr, 1.4, None);
                            self.d2d_ctx.DrawLine(pt(r.right(), r.bottom()), pt(r.right() - tl, r.bottom()), cbr, 1.4, None);
                            self.d2d_ctx.DrawLine(pt(r.right(), r.bottom()), pt(r.right(), r.bottom() - tl), cbr, 1.4, None);
                        }
                    } else if design.button == ButtonStyle::HyperPill && is_play {
                        // Super Island upper optical pill sheen
                        let dome = RectF::new(r.x + 3.0, r.y + 1.5, (r.w - 6.0).max(2.0), (r.h * 0.42).max(2.0));
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(dome, (corner - 1.5).max(2.0)),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.24)),
                        );
                    }
                    if design.button == ButtonStyle::TactileKey {
                        // Top specular bevel + bottom recessed shadow for physical key depth
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 3.0, r.y + 1.3),
                            pt(r.right() - 3.0, r.y + 1.3),
                            self.brush(rgba(1.0, 0.88, 0.66, 0.34)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 3.0, r.bottom() - 1.3),
                            pt(r.right() - 3.0, r.bottom() - 1.3),
                            self.brush(rgba(0.0, 0.0, 0.0, 0.45)),
                            1.2,
                            None,
                        );
                        if is_play {
                            // Tiny glowing vintage amber LED on top of Play/Pause key
                            let led = D2D1_ELLIPSE {
                                point: pt(cx, r.y + 4.8),
                                radiusX: 1.7,
                                radiusY: 1.7,
                            };
                            let led_col = if ui.media.playing {
                                rgb_a(accent, 0.98)
                            } else {
                                rgba(0.91, 0.66, 0.28, 0.32)
                            };
                            self.d2d_ctx.FillEllipse(&led, self.brush(led_col));
                        }
                    }
                }
                ButtonStyle::MikuSynth => {
                    let c2 = ui.effective_palette().1;
                    if is_play {
                        let rad = rect.w * 0.5 * scale;
                        // Soft magenta concert aura behind Play orb
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(cx, cy),
                                radiusX: rad + 3.6,
                                radiusY: rad + 3.6,
                            },
                            self.brush(rgb_a(c2, lerp(0.16, 0.34, hover_amt))),
                        );
                        // Holographic outer ring with 2 orbiting Vocaloid accent nodes
                        let halo_r = rad + 2.5;
                        let halo = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: halo_r,
                            radiusY: halo_r,
                        };
                        self.d2d_ctx.DrawEllipse(
                            &halo,
                            self.brush(rgb_a(c2, lerp(0.45, 0.88, hover_amt))),
                            1.25,
                            None,
                        );
                        let orb_ang = if ui.media.playing {
                            ui.anim_epoch.elapsed().as_secs_f32() * 1.4
                        } else {
                            -0.75
                        };
                        for k in 0..2 {
                            let a = orb_ang + k as f32 * PI;
                            let nx = cx + a.cos() * halo_r;
                            let ny = cy + a.sin() * halo_r;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(nx, ny), radiusX: 1.7, radiusY: 1.7 },
                                self.brush(if k == 0 { rgb_a(accent, 0.98) } else { rgb_a(c2, 0.98) }),
                            );
                        }
                        let ell = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: rad,
                            radiusY: rad,
                        };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(bg));
                        let spec = D2D1_ELLIPSE {
                            point: pt(cx, cy - rad * 0.34),
                            radiusX: rad * 0.56,
                            radiusY: rad * 0.28,
                        };
                        self.d2d_ctx
                            .FillEllipse(&spec, self.brush(rgba(1.0, 1.0, 1.0, 0.32)));
                        self.d2d_ctx
                            .DrawEllipse(&ell, self.brush(bd), stroke_w, None);
                    } else {
                        let hw = rect.w * 0.5 * scale;
                        let hh = rect.h * 0.5 * scale;
                        let r = RectF::new(cx - hw, cy - hh, hw * 2.0, hh * 2.0);
                        let rr = rounded_rect(r, 7.0);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                        // Crisp top synth-key specular bevel
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 5.0, r.y + 1.0),
                            pt(r.right() - 5.0, r.y + 1.0),
                            self.brush(rgb_a(accent, lerp(0.32, 0.65, hover_amt))),
                            0.85,
                            None,
                        );
                        self.d2d_ctx
                            .DrawRoundedRectangle(&rr, self.brush(bd), stroke_w, None);
                        // Tiny Vocaloid synth LED pip on top edge
                        let led = D2D1_ELLIPSE {
                            point: pt(cx, r.y + 3.6),
                            radiusX: 1.45,
                            radiusY: 1.45,
                        };
                        let led_col = if active || hover_amt > 0.35 {
                            rgb_a(c2, 0.98)
                        } else {
                            rgb_a(accent, 0.72)
                        };
                        self.d2d_ctx.FillEllipse(&led, self.brush(led_col));
                    }
                }
                ButtonStyle::TetoDrill => {
                    let c2 = ui.effective_palette().1;
                    if is_play {
                        // Tailored Brass & Crimson Coat-Button Medallion (distinct from Miku's holographic orb)
                        let rad = rect.w * 0.5 * scale;
                        // Outer warm brass ring bezel
                        let outer_e = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rad + 1.8, radiusY: rad + 1.8 };
                        self.d2d_ctx.FillEllipse(&outer_e, self.brush(rgb_a(c2, lerp(0.84, 0.98, hover_amt))));
                        let ell = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rad - 0.6, radiusY: rad - 0.6 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(bg));
                        // Stitched inner gold hairline ring + 4 miniature brass coat-button studs (N/S/E/W)
                        let inner_e = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: (rad - 3.0).max(2.0), radiusY: (rad - 3.0).max(2.0) };
                        self.d2d_ctx.DrawEllipse(&inner_e, self.brush(rgb_a(c2, 0.56)), 0.85, None);
                        for k in 0..4 {
                            let a = k as f32 * (PI * 0.5);
                            let sx = cx + a.cos() * (rad + 0.6);
                            let sy = cy + a.sin() * (rad + 0.6);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(sx, sy), radiusX: 1.15, radiusY: 1.15 },
                                self.brush(rgba(1.0, 0.96, 0.86, 0.96)),
                            );
                        }
                    } else {
                        // Tailored velvet-crimson pill key with double brass stitch
                        let hw = rect.w * 0.5 * scale;
                        let hh = rect.h * 0.5 * scale;
                        let r = RectF::new(cx - hw, cy - hh, hw * 2.0, hh * 2.0);
                        let rr = rounded_rect(r, hh * 0.85);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                        self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(rgb_a(c2, lerp(0.54, 0.94, hover_amt))), stroke_w, None);
                        // Tiny bottom brass lapel tab
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(cx - 3.8, r.bottom() - 3.0, 7.6, 1.5), 0.75),
                            self.brush(rgb_a(c2, if active || hover_amt > 0.35 { 0.98 } else { 0.68 })),
                        );
                    }
                }
                ButtonStyle::NeruKey => {
                    let c2 = ui.effective_palette().1;
                    if is_play {
                        // Iconic 2007 Japanese Keitai Center D-Pad / OK Softkey
                        let rad = rect.w * 0.5 * scale;
                        let key_r = RectF::new(cx - rad, cy - rad, rad * 2.0, rad * 2.0);
                        let krr = rounded_rect(key_r, 6.5);
                        // Subtle dark chassis recess behind key
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(key_r.x - 1.5, key_r.y - 1.5, key_r.w + 3.0, key_r.h + 3.0), 7.5),
                            self.brush(rgba(0.03, 0.03, 0.04, 0.88)),
                        );
                        self.d2d_ctx.FillRoundedRectangle(&krr, self.brush(bg));
                        self.d2d_ctx.DrawRoundedRectangle(&krr, self.brush(bd), stroke_w, None);
                        // 4 Directional Keitai D-Pad tick notches (N/S/E/W)
                        let tk_br = self.brush(rgba(0.06, 0.06, 0.08, 0.72));
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(cx - 3.0, key_r.y + 2.2, 6.0, 1.3)), tk_br);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(cx - 3.0, key_r.bottom() - 3.5, 6.0, 1.3)), tk_br);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(key_r.x + 2.2, cy - 3.0, 1.3, 6.0)), tk_br);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(key_r.right() - 3.5, cy - 3.0, 1.3, 6.0)), tk_br);
                    } else {
                        // Sharp angular beveled Keitai numeric keypad key
                        let hw = rect.w * 0.5 * scale;
                        let hh = rect.h * 0.5 * scale;
                        let r = RectF::new(cx - hw, cy - hh, hw * 2.0, hh * 2.0);
                        let rr = rounded_rect(r, 4.0);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                        // Crisp top bevel highlight
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 3.0, r.y + 1.0),
                            pt(r.right() - 3.0, r.y + 1.0),
                            self.brush(rgb_a(accent, lerp(0.35, 0.78, hover_amt))),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(bd), stroke_w, None);
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(cx - 5.0, r.bottom() - 3.2, 10.0, 1.6)),
                            self.brush(if active || hover_amt > 0.35 {
                                rgb_a(c2, 0.98)
                            } else {
                                rgb_a(accent, 0.76)
                            }),
                        );
                    }
                }
                ButtonStyle::YamatoHilt => {
                    let c2 = ui.effective_palette().1;
                    let gold_br = self.brush(rgba(0.94, 0.81, 0.44, lerp(0.88, 1.0, hover_amt)));
                    if is_play {
                        // Museum-grade DMC5 Yamato Tsuba (katana guard) medallion: spectral aura + obsidian-steel core + antique gold inner rim + carved hitsu-ana slots + 4 diamond guard studs
                        let rad = rect.w * 0.5 * scale;
                        // Subtle glowing spectral outer halo
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rad + 3.2, radiusY: rad + 3.2 },
                            self.brush(rgb_a(accent, lerp(0.14, 0.30, hover_amt))),
                        );
                        let outer_e = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rad + 2.2, radiusY: rad + 2.2 };
                        self.d2d_ctx.DrawEllipse(&outer_e, self.brush(rgb_a(c2, lerp(0.55, 0.95, hover_amt))), 1.2, None);
                        // Forged obsidian-navy guard body
                        let ell = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rad, radiusY: rad };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(bg));
                        // Ornate antique-gold inner Tsuba rim + outer spectral ice-blue edge
                        let inner_gold = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: (rad - 2.3).max(2.0), radiusY: (rad - 2.3).max(2.0) };
                        self.d2d_ctx.DrawEllipse(&inner_gold, gold_br, 1.35, None);
                        self.d2d_ctx.DrawEllipse(&ell, self.brush(bd), stroke_w, None);
                        // Twin carved crescent hitsu-ana (traditional katana guard slots) rimmed in gold with cyan glow
                        let hi_x = rad * 0.68;
                        let hi_h = rad * 0.32;
                        let h_br = self.brush(rgb_a(accent, lerp(0.65, 0.96, hover_amt)));
                        self.d2d_ctx.DrawLine(pt(cx - hi_x, cy - hi_h), pt(cx - hi_x, cy + hi_h), h_br, 1.5, Some(&self.round_stroke));
                        self.d2d_ctx.DrawLine(pt(cx + hi_x, cy - hi_h), pt(cx + hi_x, cy + hi_h), h_br, 1.5, Some(&self.round_stroke));
                        // 4 forged diamond cardinal Tsuba studs (N/S gold, E/W mirror-silver)
                        let sbr = self.brush(rgba(0.96, 0.99, 1.0, 0.96));
                        for k in 0..4 {
                            let a = k as f32 * (PI * 0.5);
                            let nx = cx + a.cos() * (rad - 1.0);
                            let ny = cy + a.sin() * (rad - 1.0);
                            let d_s = 1.75f32;
                            let br_s = if k % 2 == 0 { gold_br } else { sbr };
                            self.fill_triangle(&self.d2d_ctx, pt(nx, ny - d_s), pt(nx + d_s, ny), pt(nx, ny + d_s), br_s);
                            self.fill_triangle(&self.d2d_ctx, pt(nx, ny - d_s), pt(nx, ny + d_s), pt(nx - d_s, ny), br_s);
                        }
                    } else {
                        // Sleek forged steel Yamato scabbard key with top silver blade gleam & gold/violet diagonal corner pins
                        let hw = rect.w * 0.5 * scale;
                        let hh = rect.h * 0.5 * scale;
                        let r = RectF::new(cx - hw, cy - hh, hw * 2.0, hh * 2.0);
                        let rr = rounded_rect(r, 4.2);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 3.5, r.y + 1.0),
                            pt(r.right() - 3.5, r.y + 1.0),
                            self.brush(rgba(0.94, 0.99, 1.0, lerp(0.42, 0.88, hover_amt))),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(bd), stroke_w, None);
                        // Aristocratic gold top-left & SDT violet bottom-right corner bevel slashes
                        self.d2d_ctx.DrawLine(pt(r.x + 1.0, r.y + 4.8), pt(r.x + 4.8, r.y + 1.0), gold_br, 1.25, None);
                        self.d2d_ctx.DrawLine(pt(r.right() - 4.8, r.bottom() - 1.0), pt(r.right() - 1.0, r.bottom() - 4.8), self.brush(rgb_a(c2, 0.88)), 1.15, None);
                    }
                }
                ButtonStyle::DevilTrigger => {
                    let c2 = ui.effective_palette().1;
                    if is_play {
                        // Sculpted DSD Core Medallion: obsidian-crimson body + molten outer rim + silver inner ring + 4 cardinal rib notches
                        let rad = rect.w * 0.5 * scale;
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rad + 3.2, radiusY: rad + 3.2 },
                            self.brush(rgb_a(c2, lerp(0.16, 0.34, hover_amt))),
                        );
                        let ell = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rad, radiusY: rad };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(bg));
                        self.d2d_ctx.DrawEllipse(&ell, self.brush(bd), stroke_w, None);
                        // Brushed silver inner ring
                        let inner_e = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: (rad - 3.0).max(2.0), radiusY: (rad - 3.0).max(2.0) };
                        self.d2d_ctx.DrawEllipse(&inner_e, self.brush(rgba(0.82, 0.84, 0.88, 0.62)), 0.9, None);
                        // 4 cardinal demonic rib notches (N/S/E/W)
                        let rib_br = self.brush(rgb_a(accent, 0.98));
                        self.fill_triangle(&self.d2d_ctx, pt(cx, cy - rad - 1.2), pt(cx + 2.2, cy - rad + 2.2), pt(cx - 2.2, cy - rad + 2.2), rib_br);
                        self.fill_triangle(&self.d2d_ctx, pt(cx, cy + rad + 1.2), pt(cx + 2.2, cy + rad - 2.2), pt(cx - 2.2, cy + rad - 2.2), rib_br);
                        self.fill_triangle(&self.d2d_ctx, pt(cx - rad - 1.2, cy), pt(cx - rad + 2.2, cy - 2.2), pt(cx - rad + 2.2, cy + 2.2), rib_br);
                        self.fill_triangle(&self.d2d_ctx, pt(cx + rad + 1.2, cy), pt(cx + rad - 2.2, cy - 2.2), pt(cx + rad - 2.2, cy + 2.2), rib_br);
                    } else {
                        // Refined Ebony & Ivory gunmetal bevelled key
                        let hw = rect.w * 0.5 * scale;
                        let hh = rect.h * 0.5 * scale;
                        let r = RectF::new(cx - hw, cy - hh, hw * 2.0, hh * 2.0);
                        let rr = rounded_rect(r, 5.5);
                        self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(bg));
                        self.d2d_ctx.DrawRoundedRectangle(&rr, self.brush(bd), stroke_w, None);
                        // Brushed silver top hairline
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 5.0, r.y + 1.2),
                            pt(r.right() - 5.0, r.y + 1.2),
                            self.brush(rgba(0.92, 0.93, 0.96, 0.42)),
                            0.85,
                            None,
                        );
                        // Crimson/magma lower indicator bar
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(cx - 5.0, r.bottom() - 3.0, 10.0, 1.6)),
                            self.brush(if active || hover_amt > 0.35 {
                                rgb_a(c2, 0.98)
                            } else {
                                rgb_a(accent, 0.86)
                            }),
                        );
                    }
                }
            _ => {
                    let rad = rect.w * 0.5 * scale;
                    let ell = D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: rad,
                        radiusY: rad,
                    };
                    if bg.a > 0.005 {
                        self.d2d_ctx.FillEllipse(&ell, self.brush(bg));
                    }
                    if bd.a > 0.005 {
                        self.d2d_ctx.DrawEllipse(&ell, self.brush(bd), stroke_w, None);
                    }
                    if design.button == ButtonStyle::AeroOrb {
                        // Bottom cyan inner glow
                        let glow = D2D1_ELLIPSE {
                            point: pt(cx, cy + rad * 0.34),
                            radiusX: rad * 0.58,
                            radiusY: rad * 0.30,
                        };
                        self.d2d_ctx.FillEllipse(
                            &glow,
                            self.brush(rgb_a(accent, if is_play { 0.55 } else { 0.28 })),
                        );
                        // Curved upper white dome specular gloss
                        let dome = D2D1_ELLIPSE {
                            point: pt(cx, cy - rad * 0.36),
                            radiusX: rad * 0.68,
                            radiusY: rad * 0.36,
                        };
                        self.d2d_ctx.FillEllipse(
                            &dome,
                            self.brush(rgba(1.0, 1.0, 1.0, if is_play { 0.46 } else { 0.34 })),
                        );
                    } else if design.button == ButtonStyle::FiligreeMedallion && rad > 4.0 {
                        let c2 = ui.effective_palette().1;
                        let ir = rad - 2.4;
                        let inner = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: ir,
                            radiusY: ir,
                        };
                        let gbr = self.brush(rgb_a(c2, 0.65));
                        self.d2d_ctx.DrawEllipse(&inner, gbr, 0.85, None);
                        if is_play {
                            for i in 0..4 {
                                let a = i as f32 * (PI * 0.5);
                                let cd = D2D1_ELLIPSE {
                                    point: pt(cx + a.cos() * ir, cy + a.sin() * ir),
                                    radiusX: 1.15,
                                    radiusY: 1.15,
                                };
                                self.d2d_ctx.FillEllipse(&cd, self.brush(rgb_a(c2, 0.95)));
                            }
                        }
                    } else if design.button == ButtonStyle::AstralGold && is_play {
                        let c2 = ui.effective_palette().1;
                        let or = rad + 2.2;
                        let orbit = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: or, radiusY: or };
                        self.d2d_ctx.DrawEllipse(&orbit, self.brush(rgb_a(c2, 0.45)), 0.9, None);
                        let sbr = self.brush(rgb_a(accent, 0.95));
                        for i in 0..2 {
                            let a = -0.6 + i as f32 * PI;
                            let sd = D2D1_ELLIPSE {
                                point: pt(cx + a.cos() * or, cy + a.sin() * or),
                                radiusX: 1.2,
                                radiusY: 1.2,
                            };
                            self.d2d_ctx.FillEllipse(&sd, sbr);
                        }
                    } else if design.button == ButtonStyle::LifeBubble && is_play {
                        let dome = D2D1_ELLIPSE {
                            point: pt(cx, cy - rad * 0.36),
                            radiusX: rad * 0.62,
                            radiusY: rad * 0.34,
                        };
                        self.d2d_ctx.FillEllipse(&dome, self.brush(rgba(1.0, 1.0, 1.0, 0.30)));
                    } else if design.button == ButtonStyle::SkillHex && is_play {
                        let c2 = ui.effective_palette().1;
                        let halo = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: rad + 2.2,
                            radiusY: rad + 2.2,
                        };
                        self.d2d_ctx.DrawEllipse(&halo, self.brush(rgb_a(c2, 0.60)), 1.1, None);
                        // 4 golden N/S/E/W ultimate skill ring ticks
                        let tbr = self.brush(rgb_a(accent, 0.92));
                        for (dx, dy) in [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] {
                            self.d2d_ctx.DrawLine(
                                pt(cx + dx * (rad + 1.0), cy + dy * (rad + 1.0)),
                                pt(cx + dx * (rad + 3.4), cy + dy * (rad + 3.4)),
                                tbr,
                                1.25,
                                None,
                            );
                        }
                        let dome = D2D1_ELLIPSE {
                            point: pt(cx, cy - rad * 0.38),
                            radiusX: rad * 0.58,
                            radiusY: rad * 0.28,
                        };
                        self.d2d_ctx.FillEllipse(&dome, self.brush(rgba(1.0, 0.98, 0.86, 0.26)));
                        // Emerald-Green Ultimate-Ready indicator orb at top-right
                        let ux = cx + rad * 0.72;
                        let uy = cy - rad * 0.72;
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(ux, uy), radiusX: 3.1, radiusY: 3.1 }, self.brush(rgba(0.05, 0.08, 0.18, 0.96)));
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(ux, uy), radiusX: 2.1, radiusY: 2.1 }, self.brush(rgba(0.18, 0.91, 0.42, 0.98)));
                    } else if design.button == ButtonStyle::SkillHex {
                        // Tiny Arcane Blue mana pip at bottom-center of Skill 1 / Skill 2 buttons
                        let c2 = ui.effective_palette().1;
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(cx, cy + rad - 0.6), radiusX: 1.3, radiusY: 1.3 },
                            self.brush(rgb_a(c2, 0.92)),
                        );
                    } else if matches!(
                        design.button,
                        ButtonStyle::MikuSynth
                            | ButtonStyle::TetoDrill
                            | ButtonStyle::NeruKey
                            | ButtonStyle::YamatoHilt
                            | ButtonStyle::DevilTrigger
                    ) && is_play
                    {
                        // Luminous character-themed inner specular crescent + secondary concert halo ring
                        let c2 = ui.effective_palette().1;
                        let halo = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: rad + 2.0,
                            radiusY: rad + 2.0,
                        };
                        self.d2d_ctx.DrawEllipse(&halo, self.brush(rgb_a(c2, 0.58)), 1.05, None);
                        let dome = D2D1_ELLIPSE {
                            point: pt(cx, cy - rad * 0.34),
                            radiusX: rad * 0.58,
                            radiusY: rad * 0.28,
                        };
                        self.d2d_ctx.FillEllipse(&dome, self.brush(rgba(1.0, 0.98, 0.96, 0.28)));
                    } else if matches!(
                        design.button,
                        ButtonStyle::MikuSynth
                            | ButtonStyle::TetoDrill
                            | ButtonStyle::NeruKey
                            | ButtonStyle::YamatoHilt
                            | ButtonStyle::DevilTrigger
                    ) {
                        // Tiny secondary accent LED pip at bottom of Pill secondary keys
                        let c2 = ui.effective_palette().1;
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(cx, cy + rad - 1.2), radiusX: 1.2, radiusY: 1.2 },
                            self.brush(rgb_a(c2, 0.92)),
                        );
                    } else if design.button == ButtonStyle::GlassCircle && rad > 4.0 {
                        // iOS 26 Liquid Glass curved upper specular crescent
                        let dome = D2D1_ELLIPSE {
                            point: pt(cx, cy - rad * 0.36),
                            radiusX: rad * 0.54,
                            radiusY: rad * 0.24,
                        };
                        self.d2d_ctx.FillEllipse(
                            &dome,
                            self.brush(rgba(1.0, 1.0, 1.0, if pal.is_light { 0.42 } else { 0.16 })),
                        );
                        if is_play {
                            let inner = D2D1_ELLIPSE {
                                point: pt(cx, cy),
                                radiusX: (rad - 1.8).max(2.0),
                                radiusY: (rad - 1.8).max(2.0),
                            };
                            self.d2d_ctx.DrawEllipse(&inner, self.brush(rgb_a(accent, 0.42)), 0.9, None);
                        }
                    } else if design.button == ButtonStyle::SoftPill && rad > 4.0 {
                        // Catppuccin pastel upper sheen + soft outer halo on Play
                        let dome = D2D1_ELLIPSE {
                            point: pt(cx, cy - rad * 0.34),
                            radiusX: rad * 0.52,
                            radiusY: rad * 0.22,
                        };
                        self.d2d_ctx.FillEllipse(
                            &dome,
                            self.brush(rgba(1.0, 0.95, 1.0, 0.18)),
                        );
                        if is_play {
                            let halo = D2D1_ELLIPSE {
                                point: pt(cx, cy),
                                radiusX: rad + 2.0,
                                radiusY: rad + 2.0,
                            };
                            self.d2d_ctx.DrawEllipse(&halo, self.brush(rgb_a(accent, 0.38)), 1.0, None);
                        }
                    }
                }
            }
            self.icon_brush.SetColor(&fg);
            icon_fn(&self.d2d_ctx, cx, cy, &self.icon_brush);
        }
    }

}
