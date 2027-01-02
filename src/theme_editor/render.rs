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
    hsv_to_rgb, rect_btn_close, rect_btn_reset, rect_btn_save, rect_header_live,
    rect_header_pixel, rect_header_random, rect_name_box, rect_preset_del, rect_preset_dup,
    rect_preset_new, rect_presets_viewport, rect_tab_colors, rect_tab_mixer, sc, EditorHit,
    EditorState, CLIENT_H, CLIENT_W,
};
use crate::ui_layout::{RectF, Rgb};
use std::ffi::c_void;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
    D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1LinearGradientBrush,
    ID2D1RadialGradientBrush, ID2D1RenderTarget, ID2D1SolidColorBrush,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_PROPERTIES, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2,
    D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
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
pub(super) fn rgba(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r.clamp(0.0, 1.0),
        g: g.clamp(0.0, 1.0),
        b: b.clamp(0.0, 1.0),
        a: a.clamp(0.0, 1.0),
    }
}

#[inline]
pub(super) fn rgb_a(c: Rgb, a: f32) -> D2D1_COLOR_F {
    rgba(c.r, c.g, c.b, a)
}

#[inline]
pub(super) fn pt(x: f32, y: f32) -> D2D_POINT_2F {
    D2D_POINT_2F { x, y }
}

#[inline]
pub(super) fn d2d_rect(r: RectF) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.right(),
        bottom: r.bottom(),
    }
}

#[inline]
pub(super) fn rr(r: RectF, rad: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: d2d_rect(r),
        radiusX: rad,
        radiusY: rad,
    }
}

#[inline]
pub(super) fn contrast_text(c: Rgb) -> D2D1_COLOR_F {
    let luma = 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
    if luma > 0.58 {
        rgba(0.05, 0.07, 0.10, 0.98)
    } else {
        rgba(0.98, 0.99, 1.0, 0.99)
    }
}

#[inline]
pub(super) fn u8_rgb_a(c: [u8; 3], a: f32) -> D2D1_COLOR_F {
    rgba(c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, a)
}

unsafe fn build_hsv_wheel_bitmap(rt: &ID2D1RenderTarget) -> Option<ID2D1Bitmap> {
    const SZ: u32 = 256;
    let half = SZ as f32 * 0.5;
    let rad = half - 2.0;
    let mut pixels = vec![0u8; (SZ * SZ * 4) as usize];
    for py in 0..SZ {
        let dy = py as f32 + 0.5 - half;
        for px in 0..SZ {
            let dx = px as f32 + 0.5 - half;
            let dist_px = (dx * dx + dy * dy).sqrt();
            let aa = ((rad + 0.75 - dist_px) / 1.5).clamp(0.0, 1.0);
            if aa <= 0.0 {
                continue;
            }
            let s = (dist_px / rad).clamp(0.0, 1.0);
            let h = dy.atan2(dx).to_degrees().rem_euclid(360.0);
            let [r, g, b] = hsv_to_rgb(h, s, 1.0);
            let off = ((py * SZ + px) * 4) as usize;
            pixels[off] = (b as f32 * aa).round() as u8;
            pixels[off + 1] = (g as f32 * aa).round() as u8;
            pixels[off + 2] = (r as f32 * aa).round() as u8;
            pixels[off + 3] = (aa * 255.0).round() as u8;
        }
    }
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    rt.CreateBitmap(
        D2D_SIZE_U { width: SZ, height: SZ },
        Some(pixels.as_ptr() as *const c_void),
        SZ * 4,
        &props,
    )
    .ok()
}

pub(crate) struct EditorD2d {
    _factory: ID2D1Factory,
    pub(super) rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    pub(super) wheel_bmp: Option<ID2D1Bitmap>,
    wheel_bmp_attempted: bool,
    pub(super) fmt_title: IDWriteTextFormat,
    pub(super) fmt_h2: IDWriteTextFormat,
    pub(super) fmt_section: IDWriteTextFormat,
    pub(super) fmt_body: IDWriteTextFormat,
    pub(super) fmt_bold: IDWriteTextFormat,
    pub(super) fmt_center_bold: IDWriteTextFormat,
    pub(super) fmt_center_sm: IDWriteTextFormat,
    pub(super) fmt_small: IDWriteTextFormat,
    pub(super) fmt_right_sm: IDWriteTextFormat,
    pub(super) fmt_micro: IDWriteTextFormat,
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
            wheel_bmp: None,
            wheel_bmp_attempted: false,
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

    pub(super) unsafe fn ensure_wheel_bmp(&mut self) {
        if !self.wheel_bmp_attempted {
            self.wheel_bmp_attempted = true;
            self.wheel_bmp = build_hsv_wheel_bitmap(&self.rt);
        }
    }

    #[inline]
    pub(super) unsafe fn br(&self, c: D2D1_COLOR_F) -> &ID2D1SolidColorBrush {
        self.brush.SetColor(&c);
        &self.brush
    }

    pub(super) unsafe fn lin_brush(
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

    pub(super) unsafe fn rad_brush(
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

    pub(super) unsafe fn text(&self, s: &str, r: RectF, fmt: &IDWriteTextFormat, col: D2D1_COLOR_F) {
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

    pub(super) unsafe fn pill_btn(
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
        if self.advanced_mode {
            if let Some(d_mut) = self.d2d.as_mut() {
                d_mut.ensure_wheel_bmp();
            }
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

        // 3. RIGHT COLUMN: Primary Segmented Mode Tabs + Active Workspace
        self.draw_mode_tabs(d, c1, c2);
        if self.advanced_mode {
            self.draw_advanced_color_studio(d, &pal, &design);
            self.draw_advanced_gradients(d, c1, c2);
        } else {
            self.draw_part_blocks(d, c1, c2);
            self.draw_theme_grid(d, c1, c2);
        }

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
            "Combina piezas o personaliza colores con vista previa en vivo",
            RectF::new(44.0, 28.0, 412.0, 18.0),
            &d.fmt_small,
            rgba(0.58, 0.65, 0.76, 0.92),
        );

        // Random button (contextual label: parts vs harmonious colors)
        let hov_r = self.hovered == EditorHit::HeaderRandom;
        d.pill_btn(
            rect_header_random(),
            13.0,
            if self.advanced_mode { "✦ Azar color" } else { "✦ Aleatorio" },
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

    unsafe fn draw_mode_tabs(&self, d: &EditorD2d, c1: Rgb, c2: Rgb) {
        let bar = RectF::new(344.0, 62.0, 476.0, 32.0);
        d.rt.FillRoundedRectangle(&rr(bar, 11.0), d.br(rgba(0.056, 0.074, 0.108, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(bar, 11.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        let has_adv = self.draft.has_advanced_overrides();
        let tabs: [(RectF, EditorHit, bool, &str, Rgb); 2] = [
            (rect_tab_mixer(), EditorHit::TabMixer, !self.advanced_mode, "⊞  Mezclar Piezas", c1),
            (
                rect_tab_colors(),
                EditorHit::TabColors,
                self.advanced_mode,
                if has_adv { "◈  Colores y Estilo  •" } else { "◈  Colores y Estilo" },
                c2,
            ),
        ];

        for (r, hit, active, label, acc) in tabs {
            let hov = self.hovered == hit;
            if active {
                let stops = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(acc, 0.28) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1.lerp(c2, 0.5), 0.16) },
                ];
                if let Ok(lin) = d.lin_brush(pt(r.x, r.y), pt(r.right(), r.y), &stops) {
                    d.rt.FillRoundedRectangle(&rr(r, 8.5), &lin);
                }
                d.rt.DrawRoundedRectangle(&rr(r, 8.5), d.br(rgb_a(acc, 0.92)), 1.25, None);
            } else if hov {
                d.rt.FillRoundedRectangle(&rr(r, 8.5), d.br(rgba(0.12, 0.155, 0.22, 0.95)));
            }
            d.text(
                label,
                r,
                if active { &d.fmt_center_bold } else { &d.fmt_center_sm },
                if active {
                    rgba(0.98, 0.99, 1.0, 0.99)
                } else if hov {
                    rgba(0.90, 0.94, 1.0, 0.96)
                } else {
                    rgba(0.66, 0.73, 0.84, 0.92)
                },
            );
        }
    }

    unsafe fn draw_name_card(&self, d: &EditorD2d, c1: Rgb) {
        let card = RectF::new(16.0, 316.0, 312.0, 48.0);
        d.rt.FillRoundedRectangle(&rr(card, 11.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 11.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);
        d.text(
            "Nombre",
            RectF::new(28.0, 325.0, 56.0, 30.0),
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
        let card = RectF::new(16.0, 372.0, 312.0, 204.0);
        d.rt.FillRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.068, 0.088, 0.125, 1.0)));
        d.rt.DrawRoundedRectangle(&rr(card, 14.0), d.br(rgba(0.18, 0.23, 0.32, 0.85)), 1.0, None);

        let title = format!("Mis Mezclas ({})", self.presets.len());
        d.text(
            &title,
            RectF::new(28.0, 379.0, 114.0, 24.0),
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

    unsafe fn draw_footer(&self, d: &EditorD2d, c1: Rgb, c2: Rgb) {
        d.rt.DrawLine(
            pt(16.0, 585.0),
            pt(CLIENT_W - 16.0, 585.0),
            d.br(rgba(0.18, 0.23, 0.32, 0.75)),
            1.0,
            None,
        );

        if let Some(hint) = self.contextual_hint() {
            // Contextual hover tip pill indicator + clear human explanation
            let ico = RectF::new(18.0, 601.0, 16.0, 16.0);
            d.rt.FillRoundedRectangle(&rr(ico, 8.0), d.br(rgb_a(c1, 0.22)));
            d.text("i", ico, &d.fmt_micro, rgb_a(c1, 0.98));
            d.text(
                &hint,
                RectF::new(40.0, 595.0, 396.0, 28.0),
                &d.fmt_small,
                rgba(0.84, 0.90, 0.98, 0.96),
            );
        } else {
            let extra_tag = if self.draft.has_advanced_overrides() {
                " · Color personalizado"
            } else {
                ""
            };
            let status = if let Some(idx) = self.selected_idx.filter(|&i| i < self.presets.len()) {
                format!(
                    "Editando #{} · {}{}",
                    idx + 1,
                    self.presets[idx].name,
                    extra_tag
                )
            } else {
                format!(
                    "Nuevo mix · Base {} · Fondo {}{}",
                    self.draft.palette.label(),
                    self.draft.bg.label(),
                    extra_tag
                )
            };
            d.text(
                &status,
                RectF::new(20.0, 595.0, 416.0, 28.0),
                &d.fmt_small,
                rgba(0.62, 0.70, 0.82, 0.92),
            );
        }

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
