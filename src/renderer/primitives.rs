use super::GlassRenderer;
use crate::ui_layout::{lerp, RectF, Rgb};
use windows::core::PCWSTR;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1LinearGradientBrush, ID2D1RadialGradientBrush, ID2D1RenderTarget,
    ID2D1SolidColorBrush, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2,
    D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, IDWriteFontCollection, IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_REGULAR, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Foundation::Numerics::Matrix3x2;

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
pub(super) fn rgba_arr(c: [f32; 4]) -> D2D1_COLOR_F {
    rgba(c[0], c[1], c[2], c[3])
}

#[inline]
pub(super) fn rgb_a(c: Rgb, a: f32) -> D2D1_COLOR_F {
    rgba(c.r, c.g, c.b, a)
}

#[inline]
pub(super) fn surface_alpha(base_a: f32, op: f32) -> f32 {
    if base_a <= 0.25 {
        base_a
    } else {
        let t = ((op - 0.10) / 0.85).clamp(0.0, 1.0);
        lerp(base_a * 0.44 + 0.08, base_a, t).clamp(0.0, 1.0)
    }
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
pub(super) fn rounded_rect(r: RectF, rad: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: d2d_rect(r),
        radiusX: rad,
        radiusY: rad,
    }
}

#[inline]
pub(super) fn pt(x: f32, y: f32) -> D2D_POINT_2F {
    D2D_POINT_2F { x, y }
}

#[inline]
pub(super) fn mul_matrix3x2(a: Matrix3x2, b: Matrix3x2) -> Matrix3x2 {
    Matrix3x2 {
        M11: a.M11 * b.M11 + a.M12 * b.M21,
        M12: a.M11 * b.M12 + a.M12 * b.M22,
        M21: a.M21 * b.M11 + a.M22 * b.M21,
        M22: a.M21 * b.M12 + a.M22 * b.M22,
        M31: a.M31 * b.M11 + a.M32 * b.M21 + b.M31,
        M32: a.M31 * b.M12 + a.M32 * b.M22 + b.M32,
    }
}

#[inline]
pub(super) fn format_pct_stack(pct: i32, buf: &mut [u8; 8]) -> &str {
    use std::io::Write;
    let mut cur = std::io::Cursor::new(&mut buf[..]);
    let _ = write!(cur, "{}%", pct);
    let len = cur.position() as usize;
    std::str::from_utf8(&buf[..len]).unwrap_or("")
}

pub(super) fn bytes_sig(bytes: &[u8]) -> (usize, u64) {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    (bytes.len(), hash)
}


pub(super) struct TextFormats {
    pub(super) pill_title: IDWriteTextFormat,
    pub(super) pill_artist: IDWriteTextFormat,
    pub(super) card_title: IDWriteTextFormat,
    pub(super) card_artist: IDWriteTextFormat,
    pub(super) small_left: IDWriteTextFormat,
    pub(super) small_right: IDWriteTextFormat,
    pub(super) chip: IDWriteTextFormat,
    pub(super) btn_label: IDWriteTextFormat,
    pub(super) wm_left: IDWriteTextFormat,
    pub(super) wm_right: IDWriteTextFormat,
    pub(super) toast: IDWriteTextFormat,
}


pub(super) unsafe fn build_text_formats(
    dwrite: &IDWriteFactory,
    family: &[u16],
    collection: Option<&IDWriteFontCollection>,
    scale: f32,
) -> Result<TextFormats, String> {
    let make_fmt = |size: f32,
                    weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
                    align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
                    ellipsis: bool|
     -> Result<IDWriteTextFormat, String> {
        let locale: Vec<u16> = "es-ES\0".encode_utf16().collect();
        let fmt = dwrite
            .CreateTextFormat(
                PCWSTR(family.as_ptr()),
                collection,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                PCWSTR(locale.as_ptr()),
            )
            .map_err(|e| format!("CreateTextFormat failed: {e}"))?;
        let _ = fmt.SetTextAlignment(align);
        let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
        if ellipsis {
            let trimming = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            if let Ok(sign) = dwrite.CreateEllipsisTrimmingSign(&fmt) {
                let _ = fmt.SetTrimming(&trimming, &sign);
            }
        }
        Ok(fmt)
    };

    Ok(TextFormats {
        pill_title: make_fmt(12.5 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        pill_artist: make_fmt(10.5 * scale, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        card_title: make_fmt(14.5 * scale, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?,
        card_artist: make_fmt(12.0 * scale, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        small_left: make_fmt(10.0 * scale, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_TEXT_ALIGNMENT_LEADING, false)?,
        small_right: make_fmt(10.0 * scale, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?,
        chip: make_fmt(10.5 * scale, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, false)?,
        btn_label: make_fmt(11.5 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false)?,
        wm_left: make_fmt(9.5 * scale, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, false)?,
        wm_right: make_fmt(9.5 * scale, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?,
        toast: make_fmt(10.5 * scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false)?,
    })
}

impl GlassRenderer {
    pub(super) unsafe fn brush(&self, c: D2D1_COLOR_F) -> &ID2D1SolidColorBrush {
        self.solid_brush.SetColor(&c);
        &self.solid_brush
    }

    #[inline]
    pub(super) unsafe fn push_opacity(&self, w: f32, h: f32, opacity: f32) {
        let lp = D2D1_LAYER_PARAMETERS1 {
            contentBounds: d2d_rect(RectF::new(-40.0, -40.0, w + 80.0, h + 80.0)),
            geometricMask: std::mem::ManuallyDrop::new(None),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: opacity.clamp(0.0, 1.0),
            opacityBrush: std::mem::ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        self.d2d_ctx.PushLayer(&lp, None);
    }


    pub(super) fn fill_triangle<B: windows::core::Param<windows::Win32::Graphics::Direct2D::ID2D1Brush>>(
        &self,
        ctx: &ID2D1DeviceContext,
        p1: D2D_POINT_2F,
        p2: D2D_POINT_2F,
        p3: D2D_POINT_2F,
        br: B,
    ) {
        // Affine matrix mapping cached unit triangle [(0,0), (1,0), (0,1)] -> [p1, p2, p3]
        // (zero COM geometry allocations or CPU tessellation per triangle!).
        let m11 = p2.x - p1.x;
        let m12 = p2.y - p1.y;
        let m21 = p3.x - p1.x;
        let m22 = p3.y - p1.y;
        if (m11 * m22 - m12 * m21).abs() < 1e-6 {
            return;
        }
        let tri_m = Matrix3x2 {
            M11: m11,
            M12: m12,
            M21: m21,
            M22: m22,
            M31: p1.x,
            M32: p1.y,
        };
        unsafe {
            let mut prev = Matrix3x2::identity();
            ctx.GetTransform(&mut prev);
            let combined = if prev == Matrix3x2::identity() {
                tri_m
            } else {
                mul_matrix3x2(tri_m, prev)
            };
            ctx.SetTransform(&combined);
            ctx.FillGeometry(&self.unit_triangle, br, None);
            ctx.SetTransform(&prev);
        }
    }

    pub(super) fn draw_text(
        &self,
        text: &str,
        rect: RectF,
        fmt: &IDWriteTextFormat,
        color: D2D1_COLOR_F,
        shadow: bool,
    ) {
        let mut stack_buf = [0u16; 128];
        let mut stack_len = 0usize;
        let mut overflow_vec: Option<Vec<u16>> = None;
        for u in text.encode_utf16() {
            if let Some(v) = overflow_vec.as_mut() {
                v.push(u);
            } else if stack_len < stack_buf.len() {
                stack_buf[stack_len] = u;
                stack_len += 1;
            } else {
                let mut v = Vec::with_capacity(text.len());
                v.extend_from_slice(&stack_buf);
                v.push(u);
                overflow_vec = Some(v);
            }
        }
        let wide: &[u16] = match overflow_vec.as_deref() {
            Some(v) => v,
            None => &stack_buf[..stack_len],
        };
        if wide.is_empty() {
            return;
        }
        unsafe {
            if shadow {
                let sh_rect = RectF::new(rect.x, rect.y + 1.0, rect.w, rect.h);
                self.d2d_ctx.DrawText(
                    wide,
                    fmt,
                    &d2d_rect(sh_rect),
                    self.brush(rgba(0.0, 0.0, 0.0, 0.42)),
                    D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            self.d2d_ctx.DrawText(
                wide,
                fmt,
                &d2d_rect(rect),
                self.brush(color),
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    pub(super) fn measure_text_width(&self, text: &str, fmt: &IDWriteTextFormat) -> f32 {
        let mut stack_buf = [0u16; 128];
        let mut stack_len = 0usize;
        let mut overflow_vec: Option<Vec<u16>> = None;
        for u in text.encode_utf16() {
            if let Some(v) = overflow_vec.as_mut() {
                v.push(u);
            } else if stack_len < stack_buf.len() {
                stack_buf[stack_len] = u;
                stack_len += 1;
            } else {
                let mut v = Vec::with_capacity(text.len());
                v.extend_from_slice(&stack_buf);
                v.push(u);
                overflow_vec = Some(v);
            }
        }
        let wide: &[u16] = match overflow_vec.as_deref() {
            Some(v) => v,
            None => &stack_buf[..stack_len],
        };
        if wide.is_empty() {
            return 0.0;
        }
        unsafe {
            let Ok(layout) = self.dwrite.CreateTextLayout(wide, fmt, 2000.0, 40.0) else {
                return 0.0;
            };
            let mut metrics = Default::default();
            if layout.GetMetrics(&mut metrics).is_ok() {
                metrics.width
            } else {
                0.0
            }
        }
    }

    #[inline]
    pub(super) fn fmts(&self, ui: &crate::ui_layout::UiState) -> &TextFormats {
        if ui.active_uses_pixel_font() {
            self.fmts_mc.as_ref().unwrap_or(&self.fmts_default)
        } else {
            &self.fmts_default
        }
    }

    pub(super) unsafe fn create_linear_brush(
        &self,
        start: D2D_POINT_2F,
        end: D2D_POINT_2F,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> windows::core::Result<ID2D1LinearGradientBrush> {
        let coll = ID2D1RenderTarget::CreateGradientStopCollection(
            &self.d2d_ctx,
            stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )?;
        self.d2d_ctx.CreateLinearGradientBrush(
            &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: start,
                endPoint: end,
            },
            None,
            &coll,
        )
    }

    pub(super) unsafe fn create_radial_brush(
        &self,
        center: D2D_POINT_2F,
        rx: f32,
        ry: f32,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> windows::core::Result<ID2D1RadialGradientBrush> {
        let coll = ID2D1RenderTarget::CreateGradientStopCollection(
            &self.d2d_ctx,
            stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )?;
        self.d2d_ctx.CreateRadialGradientBrush(
            &D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center,
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: rx,
                radiusY: ry,
            },
            None,
            &coll,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply_m(p: (f32, f32), m: Matrix3x2) -> (f32, f32) {
        (
            p.0 * m.M11 + p.1 * m.M21 + m.M31,
            p.0 * m.M12 + p.1 * m.M22 + m.M32,
        )
    }

    #[test]
    fn unit_triangle_affine_and_composition_exact() {
        let p1 = (10.0, 20.0);
        let p2 = (35.0, 14.0);
        let p3 = (18.0, 48.0);
        let tri = Matrix3x2 {
            M11: p2.0 - p1.0,
            M12: p2.1 - p1.1,
            M21: p3.0 - p1.0,
            M22: p3.1 - p1.1,
            M31: p1.0,
            M32: p1.1,
        };
        let outer = Matrix3x2::rotation(25.0, 50.0, 60.0);
        let combined = mul_matrix3x2(tri, outer);
        for &(u, expected_local) in &[((0.0, 0.0), p1), ((1.0, 0.0), p2), ((0.0, 1.0), p3)] {
            let direct = apply_m(expected_local, outer);
            let via_comb = apply_m(u, combined);
            assert!((direct.0 - via_comb.0).abs() < 1e-4);
            assert!((direct.1 - via_comb.1).abs() < 1e-4);
        }
    }

    #[test]
    fn stack_percent_formatting_matches_std() {
        let mut buf = [0u8; 8];
        assert_eq!(format_pct_stack(0, &mut buf), "0%");
        assert_eq!(format_pct_stack(72, &mut buf), "72%");
        assert_eq!(format_pct_stack(100, &mut buf), "100%");
    }
}
