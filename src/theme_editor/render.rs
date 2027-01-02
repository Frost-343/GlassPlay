//! Hardware-accelerated Direct2D + DirectWrite studio renderer for the Theme Editor.
//!
//! Renders:
//! - Top Studio Header with live-preview pill toggle, pixel-font pill toggle & randomizer
//! - Left Studio Live Showcase: BOTH a realistic Mini Card AND Mini Pill reflecting every selected part
//! - Seamless Mix Name pill frame + compact scrollable "Mis Mezclas" visual preset cards
//! - Right 6 Tactile Part Selector Blocks (`3×2`) with quick `‹`/`›` arrows & 1-click "Igualar todo"
//! - Category filter pills + scrollable 4-column Visual Theme Picker Grid with color preview bars
//! - Clean bottom action bar (`Restaurar base`, `Cerrar`, `Guardar y aplicar`).

use super::{
    rect_apply_all_btn, rect_btn_close, rect_btn_reset, rect_btn_save, rect_category_tab,
    rect_grid_viewport, rect_header_live, rect_header_pixel, rect_header_random, rect_name_box,
    rect_part_card, rect_part_next, rect_part_prev, rect_preset_del, rect_preset_dup,
    rect_preset_new, rect_presets_viewport, sc, EditorHit, EditorState, ThemeCategory, CLIENT_H,
    CLIENT_W, PART_META,
};
use crate::theme::{ArtStyle, BgStyle, ButtonStyle, EqStyle, ProgressStyle, ThemeDesign, ThemePalette};
use crate::ui_layout::{RectF, Rgb};
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1LinearGradientBrush,
    ID2D1RadialGradientBrush, ID2D1RenderTarget, ID2D1SolidColorBrush,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2,
    D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD,
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
};

const D2DERR_RECREATE_TARGET: i32 = 0x8899_000Cu32 as i32;

#[inline]
fn rgba(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r.clamp(0.0, 1.0),
        g: g.clamp(0.0, 1.0),
        b: b.clamp(0.0, 1.0),
        a: a.clamp(0.0, 1.0),
    }
}

#[inline]
fn rgb_a(c: Rgb, a: f32) -> D2D1_COLOR_F {
    rgba(c.r, c.g, c.b, a)
}

#[inline]
fn pt(x: f32, y: f32) -> D2D_POINT_2F {
    D2D_POINT_2F { x, y }
}

#[inline]
fn d2d_rect(r: RectF) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.right(),
        bottom: r.bottom(),
    }
}

#[inline]
fn rr(r: RectF, rad: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: d2d_rect(r),
        radiusX: rad,
        radiusY: rad,
    }
}

#[inline]
fn contrast_text(c: Rgb) -> D2D1_COLOR_F {
    let luma = 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
    if luma > 0.58 {
        rgba(0.05, 0.07, 0.10, 0.98)
    } else {
        rgba(0.98, 0.99, 1.0, 0.99)
    }
}

pub(crate) struct EditorD2d {
    _factory: ID2D1Factory,
    rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    fmt_title: IDWriteTextFormat,
    fmt_h2: IDWriteTextFormat,
    fmt_section: IDWriteTextFormat,
    fmt_body: IDWriteTextFormat,
    fmt_bold: IDWriteTextFormat,
    fmt_center_bold: IDWriteTextFormat,
    fmt_center_sm: IDWriteTextFormat,
    fmt_small: IDWriteTextFormat,
    fmt_right_sm: IDWriteTextFormat,
    fmt_micro: IDWriteTextFormat,
}

impl EditorD2d {
    pub(crate) unsafe fn new(hwnd: HWND, phys_w: u32, phys_h: u32, dpi: f32) -> Result<Self, String> {
        let factory: ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).map_err(|e| format!("{e}"))?;
        let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
            dpiX: dpi,
            dpiY: dpi,
            ..Default::default()
        };
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U {
                width: phys_w.max(1),
                height: phys_h.max(1),
            },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        let rt = factory
            .CreateHwndRenderTarget(&rt_props, &hwnd_props)
            .map_err(|e| format!("{e}"))?;
        rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);
        let brush = rt
            .CreateSolidColorBrush(&rgba(1.0, 1.0, 1.0, 1.0), None)
            .map_err(|e| format!("{e}"))?;

        let dwrite: IDWriteFactory =
            DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).map_err(|e| format!("{e}"))?;
        let family: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
        let locale: Vec<u16> = "es-ES\0".encode_utf16().collect();

        let mk = |size: f32,
                  weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
                  align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
                  ellipsis: bool|
         -> Result<IDWriteTextFormat, String> {
            let f = dwrite
                .CreateTextFormat(
                    PCWSTR(family.as_ptr()),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale.as_ptr()),
                )
                .map_err(|e| format!("{e}"))?;
            let _ = f.SetTextAlignment(align);
            let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            if ellipsis {
                let trim = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                if let Ok(sign) = dwrite.CreateEllipsisTrimmingSign(&f) {
                    let _ = f.SetTrimming(&trim, &sign);
                }
            }
            Ok(f)
        };

        Ok(Self {
            _factory: factory,
            rt,
            brush,
            fmt_title: mk(16.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?,
            fmt_h2: mk(12.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
            fmt_section: mk(10.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?,
            fmt_body: mk(12.0, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
            fmt_bold: mk(12.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
            fmt_center_bold: mk(12.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false)?,
            fmt_center_sm: mk(11.0, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, false)?,
            fmt_small: mk(10.5, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
            fmt_right_sm: mk(10.0, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?,
            fmt_micro: mk(9.2, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false)?,
        })
    }

    #[inline]
    unsafe fn br(&self, c: D2D1_COLOR_F) -> &ID2D1SolidColorBrush {
        self.brush.SetColor(&c);
        &self.brush
    }

    unsafe fn lin_brush(
        &self,
        p0: D2D_POINT_2F,
        p1: D2D_POINT_2F,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> windows::core::Result<ID2D1LinearGradientBrush> {
        let coll = ID2D1RenderTarget::CreateGradientStopCollection(
            &self.rt,
            stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )?;
        self.rt.CreateLinearGradientBrush(
            &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: p0,
                endPoint: p1,
            },
            None,
            &coll,
        )
    }

    unsafe fn rad_brush(
        &self,
        c: D2D_POINT_2F,
        rx: f32,
        ry: f32,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> windows::core::Result<ID2D1RadialGradientBrush> {
        let coll = ID2D1RenderTarget::CreateGradientStopCollection(
            &self.rt,
            stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )?;
        self.rt.CreateRadialGradientBrush(
            &D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: c,
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: rx,
                radiusY: ry,
            },
            None,
            &coll,
        )
    }

    unsafe fn text(&self, s: &str, r: RectF, fmt: &IDWriteTextFormat, col: D2D1_COLOR_F) {
        let mut stack_buf = [0u16; 128];
        let mut len = 0usize;
        let mut heap: Option<Vec<u16>> = None;
        for u in s.encode_utf16() {
            if let Some(v) = heap.as_mut() {
                v.push(u);
            } else if len < stack_buf.len() {
                stack_buf[len] = u;
                len += 1;
            } else {
                let mut v = Vec::with_capacity(s.len());
                v.extend_from_slice(&stack_buf);
                v.push(u);
                heap = Some(v);
            }
        }
        let wide = heap.as_deref().unwrap_or(&stack_buf[..len]);
        if wide.is_empty() {
            return;
        }
        self.rt.DrawText(
            wide,
            fmt,
            &d2d_rect(r),
            self.br(col),
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }

    unsafe fn pill_btn(
        &self,
        r: RectF,
        rad: f32,
        label: &str,
        colors: (D2D1_COLOR_F, D2D1_COLOR_F, D2D1_COLOR_F),
        fmt: &IDWriteTextFormat,
    ) {
        let (fill, bd, txt) = colors;
        self.rt.FillRoundedRectangle(&rr(r, rad), self.br(fill));
        self.rt.DrawRoundedRectangle(&rr(r, rad), self.br(bd), 1.0, None);
        self.text(label, r, fmt, txt);
    }
}

impl EditorState {
    pub(crate) unsafe fn paint_d2d(&mut self) {
        if self.d2d.is_none() {
            self.d2d = EditorD2d::new(
                self.hwnd,
                sc(CLIENT_W, self.scale) as u32,
                sc(CLIENT_H, self.scale) as u32,
                self.dpi,
            )
            .ok();
        }
        let Some(d) = self.d2d.as_ref() else {
            return;
        };

        d.rt.BeginDraw();
        d.rt.Clear(Some(&rgba(0.043, 0.059, 0.086, 1.0)));

        let pal = self.draft.palette();
        let design = self.draft.design();
        let c1 = pal.accent1;
        let c2 = pal.accent2;

        // 1. TOP STUDIO HEADER
        self.draw_header(d, c1, c2);

        // 2. LEFT COLUMN: Dual Live Preview + Mix Name + Mis Mezclas
        self.draw_preview_showcase(d, &pal, &design);
        self.draw_name_card(d, c1);
        self.draw_presets_card(d, c1);

        // 3. RIGHT COLUMN: 6 Modular Part Blocks + Category Filter + Visual Theme Picker Grid
        self.draw_part_blocks(d, c1, c2);
        self.draw_theme_grid(d, c1, c2);

        // 4. BOTTOM ACTION BAR
        self.draw_footer(d, c1, c2);

        if let Err(e) = d.rt.EndDraw(None, None) {
            if e.code().0 == D2DERR_RECREATE_TARGET {
                self.d2d = None;
            }
        }
    }

    unsafe fn draw_header(&self, d: &EditorD2d, c1: Rgb, c2: Rgb) {
        let hdr = RectF::new(0.0, 0.0, CLIENT_W, 52.0);
        d.rt.FillRectangle(&d2d_rect(hdr), d.br(rgba(0.055, 0.072, 0.106, 1.0)));

        // Glowing dual-accent bottom hairline
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.72) },
            D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(c2, 0.55) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.22, 0.27, 0.36, 0.55) },
        ];
        if let Ok(lin) = d.lin_brush(pt(0.0, 51.5), pt(CLIENT_W, 51.5), &stops) {
            d.rt.DrawLine(pt(0.0, 51.5), pt(CLIENT_W, 51.5), &lin, 1.4, None);
        }

        // Dual-tone studio emblem
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(24.0, 26.0), radiusX: 11.5, radiusY: 11.5 },
            d.br(rgb_a(c1, 0.20)),
        );
        d.rt.FillEllipse(
            &D2D1_ELLIPSE { point: pt(24.0, 26.0), radiusX: 7.5, radiusY: 7.5 },
            d.br(rgb_a(c1, 0.96)),
        );
        d.rt.DrawEllipse(
            &D2D1_ELLIPSE { point: pt(24.0, 26.0), radiusX: 9.2, radiusY: 9.2 },
            d.br(rgb_a(c2, 0.86)),
            1.4,
            None,
        );

        d.text(
            "Editor de Temas",
            RectF::new(44.0, 7.0, 240.0, 22.0),
            &d.fmt_title,
            rgba(0.96, 0.98, 1.0, 0.99),
        );
        d.text(
            "Elige una pieza y toca cualquier tema — vista previa al instante",
            RectF::new(44.0, 28.0, 430.0, 18.0),
            &d.fmt_small,
            rgba(0.58, 0.65, 0.76, 0.92),
        );

        // Random button
        let hov_r = self.hovered == EditorHit::HeaderRandom;
        d.pill_btn(
            rect_header_random(),
            13.0,
            "✦ Aleatorio",
            (
                if hov_r { rgba(0.15, 0.19, 0.27, 1.0) } else { rgba(0.10, 0.13, 0.19, 1.0) },
                if hov_r { rgb_a(c1, 0.80) } else { rgba(0.22, 0.27, 0.36, 0.85) },
                rgba(0.93, 0.96, 1.0, 0.96),
            ),
            &d.fmt_center_sm,
        );

        // Pixel font toggle pill
        let px_on = self.draft.pixel_font;
        let hov_p = self.hovered == EditorHit::HeaderPixelFont;
        d.pill_btn(
            rect_header_pixel(),
            13.0,
            if px_on { "Px Voxel ✓" } else { "Px Voxel" },
            (
                if px_on {
                    rgb_a(c1, 0.22)
                } else if hov_p {
                    rgba(0.15, 0.19, 0.27, 1.0)
                } else {
                    rgba(0.10, 0.13, 0.19, 1.0)
                },
                if px_on || hov_p { rgb_a(c1, 0.88) } else { rgba(0.22, 0.27, 0.36, 0.85) },
                if px_on { rgb_a(c1, 0.99) } else { rgba(0.84, 0.89, 0.96, 0.92) },
            ),
            &d.fmt_center_sm,
        );

        // Live preview toggle pill
        let lv = self.live_preview;
        let hov_l = self.hovered == EditorHit::HeaderLivePreview;
        d.pill_btn(
            rect_header_live(),
            13.0,
            if lv { "● Vista en vivo ON" } else { "○ Vista en vivo OFF" },
            (
                if lv {
                    rgb_a(c1, if hov_l { 0.28 } else { 0.18 })
                } else if hov_l {
                    rgba(0.15, 0.19, 0.27, 1.0)
                } else {
                    rgba(0.10, 0.13, 0.19, 1.0)
                },
                if lv { rgb_a(c1, 0.92) } else if hov_l { rgba(0.36, 0.42, 0.54, 0.9) } else { rgba(0.22, 0.27, 0.36, 0.85) },
                if lv { rgb_a(c1, 0.99) } else { rgba(0.68, 0.74, 0.84, 0.92) },
            ),
            &d.fmt_center_sm,
        );
    }

    unsafe fn draw_preview_showcase(&self, d: &EditorD2d, pal: &ThemePalette, design: &ThemeDesign) {
        let card = RectF::new(16.0, 64.0, 312.0, 240.0);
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

        // --- C. PALETTE SWATCH STRIP ---
        let swatches = [
            ("Base", pal.base_rgb),
            ("Acento 1", pal.accent1),
            ("Acento 2", pal.accent2),
        ];
        for (i, (lbl, col)) in swatches.iter().enumerate() {
            let sx = 28.0 + i as f32 * 98.0;
            let sr = RectF::new(sx, 275.0, 92.0, 20.0);
            d.rt.FillRoundedRectangle(&rr(sr, 6.0), d.br(rgba(0.095, 0.12, 0.17, 1.0)));
            d.rt.DrawRoundedRectangle(&rr(sr, 6.0), d.br(rgba(0.20, 0.25, 0.34, 0.75)), 0.8, None);
            let sw = RectF::new(sx + 5.0, 279.0, 12.0, 12.0);
            d.rt.FillRoundedRectangle(&rr(sw, 3.5), d.br(rgb_a(*col, 0.99)));
            d.rt.DrawRoundedRectangle(&rr(sw, 3.5), d.br(rgba(1.0, 1.0, 1.0, 0.25)), 0.7, None);
            d.text(
                lbl,
                RectF::new(sx + 22.0, 275.0, 66.0, 20.0),
                &d.fmt_small,
                rgba(0.76, 0.82, 0.90, 0.94),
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

    unsafe fn draw_name_card(&self, d: &EditorD2d, c1: Rgb) {
        let card = RectF::new(16.0, 314.0, 312.0, 42.0);
        d.rt.FillRoundedRectangle(&rr(card, 11.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 11.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);
        d.text(
            "Nombre",
            RectF::new(28.0, 320.0, 56.0, 30.0),
            &d.fmt_bold,
            rgba(0.76, 0.82, 0.90, 0.96),
        );
        let nb = rect_name_box();
        d.rt.FillRoundedRectangle(&rr(nb, 8.0), d.br(rgba(0.086, 0.106, 0.141, 1.0)));
        d.rt.DrawRoundedRectangle(
            &rr(nb, 8.0),
            d.br(if self.edit_focused {
                rgb_a(c1, 0.95)
            } else {
                rgba(0.24, 0.30, 0.40, 0.90)
            }),
            if self.edit_focused { 1.4 } else { 1.0 },
            None,
        );
    }

    unsafe fn draw_presets_card(&self, d: &EditorD2d, c1: Rgb) {
        let card = RectF::new(16.0, 366.0, 312.0, 178.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        let title = format!("Mis Mezclas ({})", self.presets.len());
        d.text(
            &title,
            RectF::new(28.0, 374.0, 114.0, 24.0),
            &d.fmt_h2,
            rgba(0.95, 0.97, 1.0, 0.98),
        );

        let btns = [
            (rect_preset_new(), EditorHit::PresetNew, "+ Nuevo", false),
            (rect_preset_dup(), EditorHit::PresetDup, "Duplicar", false),
            (rect_preset_del(), EditorHit::PresetDel, "Borrar", true),
        ];
        for (r, hit, lbl, danger) in btns {
            let hov = self.hovered == hit;
            let fill = if danger {
                if hov { rgba(0.32, 0.12, 0.16, 1.0) } else { rgba(0.20, 0.09, 0.12, 1.0) }
            } else if hov {
                rgba(0.16, 0.21, 0.30, 1.0)
            } else {
                rgba(0.11, 0.14, 0.21, 1.0)
            };
            let bd = if danger {
                rgba(0.75, 0.28, 0.34, if hov { 0.95 } else { 0.65 })
            } else if hov {
                rgb_a(c1, 0.85)
            } else {
                rgba(0.22, 0.28, 0.38, 0.85)
            };
            let tc = if danger {
                rgba(1.0, 0.72, 0.76, 0.98)
            } else {
                rgba(0.90, 0.94, 1.0, 0.96)
            };
            d.pill_btn(r, 7.0, lbl, (fill, bd, tc), &d.fmt_micro);
        }

        let vp = rect_presets_viewport();
        if self.presets.is_empty() {
            d.rt.FillRoundedRectangle(&rr(vp, 10.0), d.br(rgba(0.052, 0.068, 0.098, 0.90)));
            d.rt.DrawRoundedRectangle(&rr(vp, 10.0), d.br(rgba(0.18, 0.23, 0.32, 0.55)), 1.0, None);
            d.text(
                "Sin mezclas guardadas aún",
                RectF::new(vp.x + 10.0, vp.y + 42.0, vp.w - 20.0, 20.0),
                &d.fmt_center_bold,
                rgba(0.76, 0.82, 0.90, 0.85),
            );
            d.text(
                "Mezcla a la derecha y pulsa Guardar y aplicar",
                RectF::new(vp.x + 10.0, vp.y + 64.0, vp.w - 20.0, 18.0),
                &d.fmt_center_sm,
                rgba(0.54, 0.61, 0.72, 0.85),
            );
            return;
        }

        d.rt.PushAxisAlignedClip(&d2d_rect(vp), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        for (idx, mix) in self.presets.iter().enumerate() {
            let row = RectF::new(vp.x, vp.y + idx as f32 * 36.0 - self.presets_scroll, vp.w, 32.0);
            if row.bottom() < vp.y || row.y > vp.bottom() {
                continue;
            }
            let selected = self.selected_idx == Some(idx);
            let is_active = self.active_idx == Some(idx);
            let hov = self.hovered == EditorHit::PresetRow(idx);
            let mp = mix.palette();

            let fill = if selected {
                rgb_a(mp.accent1, 0.18)
            } else if hov {
                rgba(0.13, 0.17, 0.24, 1.0)
            } else {
                rgba(0.09, 0.115, 0.165, 1.0)
            };
            let bd = if selected {
                rgb_a(mp.accent1, 0.90)
            } else if hov {
                rgba(0.28, 0.35, 0.48, 0.90)
            } else {
                rgba(0.18, 0.23, 0.32, 0.70)
            };
            d.rt.FillRoundedRectangle(&rr(row, 8.0), d.br(fill));
            d.rt.DrawRoundedRectangle(&rr(row, 8.0), d.br(bd), if selected { 1.3 } else { 0.9 }, None);

            // Dual swatch dots
            let cy = row.y + row.h * 0.5;
            d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(row.x + 14.0, cy), radiusX: 4.5, radiusY: 4.5 }, d.br(rgb_a(mp.accent1, 0.98)));
            d.rt.FillEllipse(&D2D1_ELLIPSE { point: pt(row.x + 25.0, cy), radiusX: 4.5, radiusY: 4.5 }, d.br(rgb_a(mp.accent2, 0.98)));

            let name_w = if is_active { row.w - 94.0 } else { row.w - 42.0 };
            d.text(
                &mix.name,
                RectF::new(row.x + 36.0, row.y, name_w, row.h),
                if selected || is_active { &d.fmt_bold } else { &d.fmt_body },
                rgba(0.95, 0.97, 1.0, 0.98),
            );
            if is_active {
                let bdg = RectF::new(row.right() - 54.0, row.y + 7.0, 48.0, 18.0);
                d.rt.FillRoundedRectangle(&rr(bdg, 9.0), d.br(rgb_a(mp.accent1, 0.24)));
                d.text("★ Uso", bdg, &d.fmt_micro, rgb_a(mp.accent1, 0.99));
            }
        }
        d.rt.PopAxisAlignedClip();
    }

    unsafe fn draw_part_blocks(&self, d: &EditorD2d, c1: Rgb, _c2: Rgb) {
        let card = RectF::new(344.0, 64.0, 476.0, 152.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        d.text(
            "1. ELIGE UNA PIEZA A EDITAR",
            RectF::new(356.0, 71.0, 230.0, 18.0),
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

    unsafe fn draw_theme_grid(&self, d: &EditorD2d, c1: Rgb, _c2: Rgb) {
        let card = RectF::new(344.0, 226.0, 476.0, 318.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        d.text(
            "2. ASIGNAR TEMA A:",
            RectF::new(356.0, 233.0, 126.0, 18.0),
            &d.fmt_section,
            rgba(0.60, 0.68, 0.80, 0.92),
        );
        let (p_icon, p_name) = PART_META[self.active_part];
        let badge = RectF::new(476.0, 232.0, 90.0, 19.0);
        d.rt.FillRoundedRectangle(&rr(badge, 9.5), d.br(rgb_a(c1, 0.22)));
        d.rt.DrawRoundedRectangle(&rr(badge, 9.5), d.br(rgb_a(c1, 0.78)), 0.9, None);
        let b_lbl = format!("{} {}", p_icon, p_name);
        d.text(&b_lbl, badge, &d.fmt_micro, rgb_a(c1, 0.99));

        d.text(
            "Doble clic = aplicar a las 6 piezas",
            RectF::new(580.0, 233.0, 228.0, 18.0),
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

    unsafe fn draw_footer(&self, d: &EditorD2d, c1: Rgb, c2: Rgb) {
        d.rt.DrawLine(
            pt(16.0, 553.0),
            pt(CLIENT_W - 16.0, 553.0),
            d.br(rgba(0.18, 0.23, 0.32, 0.75)),
            1.0,
            None,
        );

        let status = if let Some(idx) = self.selected_idx.filter(|&i| i < self.presets.len()) {
            format!("Editando mezcla #{} · {}", idx + 1, self.presets[idx].name)
        } else {
            format!(
                "Nuevo mix · Colores {} · Fondo {}",
                self.draft.palette.label(),
                self.draft.bg.label()
            )
        };
        d.text(
            &status,
            RectF::new(20.0, 563.0, 412.0, 30.0),
            &d.fmt_small,
            rgba(0.62, 0.70, 0.82, 0.92),
        );

        // Restaurar base
        let hov_rst = self.hovered == EditorHit::BtnReset;
        d.pill_btn(
            rect_btn_reset(),
            10.0,
            "Restaurar base",
            (
                if hov_rst { rgba(0.15, 0.19, 0.27, 1.0) } else { rgba(0.095, 0.12, 0.175, 1.0) },
                if hov_rst { rgb_a(c1, 0.75) } else { rgba(0.22, 0.28, 0.38, 0.85) },
                rgba(0.88, 0.92, 0.98, 0.96),
            ),
            &d.fmt_center_sm,
        );

        // Cerrar
        let hov_cls = self.hovered == EditorHit::BtnClose;
        d.pill_btn(
            rect_btn_close(),
            10.0,
            "Cerrar",
            (
                if hov_cls { rgba(0.15, 0.19, 0.27, 1.0) } else { rgba(0.095, 0.12, 0.175, 1.0) },
                if hov_cls { rgba(0.36, 0.43, 0.56, 0.92) } else { rgba(0.22, 0.28, 0.38, 0.85) },
                rgba(0.84, 0.89, 0.96, 0.94),
            ),
            &d.fmt_center_sm,
        );

        // Primary CTA: Guardar y aplicar (accent gradient with auto-contrast bold text)
        let save_r = rect_btn_save();
        let hov_s = self.hovered == EditorHit::BtnSave;
        let sstops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, if hov_s { 1.0 } else { 0.94 }) },
            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1.lerp(c2, 0.42), if hov_s { 1.0 } else { 0.92 }) },
        ];
        if let Ok(lin) = d.lin_brush(pt(save_r.x, save_r.y), pt(save_r.right(), save_r.y), &sstops) {
            d.rt.FillRoundedRectangle(&rr(save_r, 10.0), &lin);
        }
        d.rt.DrawRoundedRectangle(
            &rr(save_r, 10.0),
            d.br(rgba(1.0, 1.0, 1.0, if hov_s { 0.55 } else { 0.25 })),
            1.1,
            None,
        );
        d.text(
            "Guardar y aplicar",
            save_r,
            &d.fmt_center_bold,
            contrast_text(c1),
        );
    }
}
