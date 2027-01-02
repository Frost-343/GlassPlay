use super::mag_capture::MagBackdropCapturer;
use crate::config::GlassLevel;
use crate::theme::ThemePalette;
use crate::ui_layout::{lerp, RectF, Rgb};
use crate::win_glass;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader, ID3D11RasterizerState,
    ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView, ID3D11Texture2D,
    ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BIND_SHADER_RESOURCE, D3D11_BUFFER_DESC,
    D3D11_COMPARISON_NEVER, D3D11_CPU_ACCESS_WRITE, D3D11_CULL_NONE, D3D11_FILL_SOLID,
    D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_WRITE_DISCARD,
    D3D11_RASTERIZER_DESC, D3D11_SAMPLER_DESC, D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP,
    D3D11_USAGE_DYNAMIC, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};

/// Precompiled DXBC shaders generated in `build.rs` from `liquid_glass.hlsl`
/// (eliminates runtime `d3dcompiler_47.dll` loading and saves ~5–12 MB RAM + startup time).
static VS_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/liquid_glass_vs.dxbc"));
static PS_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/liquid_glass_ps.dxbc"));

#[repr(C)]
#[derive(Clone, Copy)]
struct GlassCB {
    surf_and_dpi: [f32; 4],
    glass_dip: [f32; 4],
    cap_rect_phys: [f32; 4],
    params: [f32; 4],
    mouse_and_fx: [f32; 4],
    tint_c1: [f32; 4],
    tint_c2: [f32; 4],
    audio_fx: [f32; 4],
    base_tint: [f32; 4],
}

pub(super) struct LiquidGlassParams {
    pub glass: RectF,
    pub corner_r: f32,
    pub phys_w: u32,
    pub phys_h: u32,
    pub dpi_scale: f32,
    pub op: f32,
    pub is_light: bool,
    pub blur_on: bool,
    pub time_s: f32,
    pub mouse_dip: (f32, f32),
    pub glint_alpha: f32,
    pub c1: Rgb,
    pub c2: Rgb,
    pub base_rgb: Rgb,
    pub themed_body_t: f32,
    pub tint_scale: f32,
    pub glass_level: GlassLevel,
    pub frosted_only: bool,
    pub audio_bass: f32,
    pub audio_beat: f32,
    pub audio_treble: f32,
    pub reactive_intensity: f32,
}

/// Computes balanced translucent body density for non-Aurora themes when Cristal FX is active,
/// keeping authentic theme character & text contrast while letting refraction shine clearly.
pub(super) fn themed_refract_alpha(op: f32, pal: &ThemePalette) -> f32 {
    let raw = (op * pal.base_alpha_scale + pal.base_alpha_bias)
        .clamp(pal.base_alpha_min, pal.base_alpha_max);
    let op_norm = ((op - 0.10) / 0.85).clamp(0.0, 1.0);
    let base_curve = if pal.is_light {
        lerp(0.22, 0.70, op_norm)
    } else {
        lerp(0.18, 0.66, op_norm)
    };
    (base_curve * 0.65 + raw * 0.35).clamp(0.16, 0.74)
}

/// Real-time optical Liquid Glass engine (Snell's-law refraction + dome magnification + RGB
/// chromatic dispersion + frosted blur) backed by asynchronous `Magnification.dll` capture
/// (`MagSetWindowFilterList` excluding only `GlassPlayNative`).
/// Never applies `WDA_EXCLUDEFROMCAPTURE` to `GlassPlayNative`, so the widget remains 100%
/// visible in Discord, OBS, Teams, Zoom, and Meet screen shares.
pub(super) struct LiquidGlassEngine {
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    cb: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    rasterizer: ID3D11RasterizerState,

    mag: Option<MagBackdropCapturer>,
    tex: Option<ID3D11Texture2D>,
    srv: Option<ID3D11ShaderResourceView>,
    tex_size: (u32, u32),
    tex_origin: (i32, i32),
    uploaded_seq: u64,
}

impl LiquidGlassEngine {
    pub(super) fn new(d3d_device: &ID3D11Device) -> Result<Self, String> {
        unsafe {
            let mut vs_opt = None;
            d3d_device
                .CreateVertexShader(VS_DXBC, None, Some(&mut vs_opt))
                .map_err(|e| format!("CreateVertexShader failed: {e}"))?;
            let vs = vs_opt.ok_or("CreateVertexShader returned None")?;

            let mut ps_opt = None;
            d3d_device
                .CreatePixelShader(PS_DXBC, None, Some(&mut ps_opt))
                .map_err(|e| format!("CreatePixelShader failed: {e}"))?;
            let ps = ps_opt.ok_or("CreatePixelShader returned None")?;

            let cb_desc = D3D11_BUFFER_DESC {
                ByteWidth: std::mem::size_of::<GlassCB>() as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                MiscFlags: 0,
                StructureByteStride: 0,
            };
            let mut cb_opt = None;
            d3d_device
                .CreateBuffer(&cb_desc, None, Some(&mut cb_opt))
                .map_err(|e| format!("CreateBuffer failed: {e}"))?;
            let cb = cb_opt.ok_or("CreateBuffer returned None")?;

            let samp_desc = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                MipLODBias: 0.0,
                MaxAnisotropy: 1,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                BorderColor: [0.0; 4],
                MinLOD: 0.0,
                MaxLOD: f32::MAX,
            };
            let mut samp_opt = None;
            d3d_device
                .CreateSamplerState(&samp_desc, Some(&mut samp_opt))
                .map_err(|e| format!("CreateSamplerState failed: {e}"))?;
            let sampler = samp_opt.ok_or("CreateSamplerState returned None")?;

            let rast_desc = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: D3D11_CULL_NONE,
                FrontCounterClockwise: false.into(),
                DepthBias: 0,
                DepthBiasClamp: 0.0,
                SlopeScaledDepthBias: 0.0,
                DepthClipEnable: false.into(),
                ScissorEnable: false.into(),
                MultisampleEnable: false.into(),
                AntialiasedLineEnable: false.into(),
            };
            let mut rast_opt = None;
            d3d_device
                .CreateRasterizerState(&rast_desc, Some(&mut rast_opt))
                .map_err(|e| format!("CreateRasterizerState failed: {e}"))?;
            let rasterizer = rast_opt.ok_or("CreateRasterizerState returned None")?;

            Ok(Self {
                vs,
                ps,
                cb,
                sampler,
                rasterizer,
                mag: None,
                tex: None,
                srv: None,
                tex_size: (0, 0),
                tex_origin: (0, 0),
                uploaded_seq: 0,
            })
        }
    }

    /// Pauses the background capture worker and releases the dynamic GPU backdrop texture
    /// (called when both Cristal FX and Blur fondo are OFF, or when the widget is hidden).
    pub(super) fn release_capture(&mut self) -> bool {
        let had_any = self.tex.is_some() || self.srv.is_some() || self.uploaded_seq != 0;
        if let Some(mag) = self.mag.as_ref() {
            mag.pause();
        }
        self.tex = None;
        self.srv = None;
        self.tex_size = (0, 0);
        self.uploaded_seq = 0;
        had_any
    }

    fn upload_bgra_frame(
        &mut self,
        d3d_device: &ID3D11Device,
        d3d_ctx: &ID3D11DeviceContext,
        w: u32,
        h: u32,
        bgra: &[u8],
    ) -> bool {
        let row_bytes = (w as usize).saturating_mul(4);
        if w == 0 || h == 0 || bgra.len() < row_bytes.saturating_mul(h as usize) {
            return false;
        }
        if self.tex.is_none() || self.tex_size != (w, h) {
            self.tex = None;
            self.srv = None;
            let desc = D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                MiscFlags: 0,
            };
            unsafe {
                let mut tex_opt = None;
                if d3d_device
                    .CreateTexture2D(&desc, None, Some(&mut tex_opt))
                    .is_err()
                {
                    return false;
                }
                let Some(tex) = tex_opt else {
                    return false;
                };
                let mut srv_opt = None;
                if d3d_device
                    .CreateShaderResourceView(&tex, None, Some(&mut srv_opt))
                    .is_err()
                {
                    return false;
                }
                self.tex = Some(tex);
                self.srv = srv_opt;
                self.tex_size = (w, h);
            }
        }
        let Some(tex) = self.tex.as_ref() else {
            return false;
        };
        unsafe {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if d3d_ctx
                .Map(tex, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                .is_err()
            {
                return false;
            }
            let dst_stride = mapped.RowPitch as usize;
            let dst = mapped.pData as *mut u8;
            if dst_stride == row_bytes {
                std::ptr::copy_nonoverlapping(bgra.as_ptr(), dst, row_bytes * (h as usize));
            } else {
                for row in 0..(h as usize) {
                    std::ptr::copy_nonoverlapping(
                        bgra.as_ptr().add(row * row_bytes),
                        dst.add(row * dst_stride),
                        row_bytes,
                    );
                }
            }
            d3d_ctx.Unmap(tex, 0);
        }
        true
    }

    /// Render the real-time refracted Liquid Glass backdrop onto `rtv` BEFORE `d2d_ctx.BeginDraw()`.
    /// Returns `true` if drawn cleanly (so caller skips `d2d_ctx.Clear`).
    pub(super) fn render_backdrop(
        &mut self,
        hwnd: HWND,
        d3d_device: &ID3D11Device,
        d3d_ctx: &ID3D11DeviceContext,
        rtv: &ID3D11RenderTargetView,
        p: &LiquidGlassParams,
    ) -> bool {
        let Some((win_x, win_y, _, _)) = win_glass::get_window_bounds(hwnd) else {
            return false;
        };

        if self.mag.is_none() {
            self.mag = Some(MagBackdropCapturer::new(hwnd));
        }

        let last_seq = self.uploaded_seq;
        let mut uploaded_seq = last_seq;
        let mut uploaded_origin = self.tex_origin;
        let mut uploaded_size = self.tex_size;
        let mut upload_err = false;
        // Take temporarily so we can borrow `self` for GPU upload inside closure without extra copy
        if let Some(mag) = self.mag.take() {
            mag.request_and_visit((win_x, win_y, p.phys_w, p.phys_h), last_seq, |seq, origin, size, pixels| {
                if self.upload_bgra_frame(d3d_device, d3d_ctx, size.0, size.1, pixels) {
                    uploaded_seq = seq;
                    uploaded_origin = origin;
                    uploaded_size = size;
                } else {
                    upload_err = true;
                }
            });
            self.mag = Some(mag);
        }
        if upload_err {
            return false;
        }
        if uploaded_seq != last_seq {
            self.uploaded_seq = uploaded_seq;
            self.tex_origin = uploaded_origin;
            self.tex_size = uploaded_size;
        }

        let Some(srv) = self.srv.clone() else {
            return false;
        };
        if self.tex_size.0 == 0 || self.tex_size.1 == 0 {
            return false;
        }

        let cap_rect_phys = [
            (win_x - self.tex_origin.0) as f32,
            (win_y - self.tex_origin.1) as f32,
            self.tex_size.0 as f32,
            self.tex_size.1 as f32,
        ];

        let op_norm = ((p.op - 0.10) / 0.85).clamp(0.0, 1.0);
        let cb_data = GlassCB {
            surf_and_dpi: [p.phys_w as f32, p.phys_h as f32, p.dpi_scale.max(0.5), p.time_s],
            glass_dip: [p.glass.x, p.glass.y, p.glass.w, p.glass.h],
            cap_rect_phys,
            params: [
                p.corner_r,
                op_norm,
                if p.is_light { 1.0 } else { 0.0 },
                if p.blur_on { 1.0 } else { 0.0 },
            ],
            mouse_and_fx: [p.mouse_dip.0, p.mouse_dip.1, p.glint_alpha, 0.0],
            tint_c1: [p.c1.r, p.c1.g, p.c1.b, p.tint_scale],
            tint_c2: [
                p.c2.r,
                p.c2.g,
                p.c2.b,
                if p.frosted_only {
                    -1.0
                } else {
                    p.glass_level.shader_code()
                },
            ],
            audio_fx: [p.audio_bass, p.audio_beat, p.audio_treble, p.reactive_intensity],
            base_tint: [p.base_rgb.r, p.base_rgb.g, p.base_rgb.b, p.themed_body_t],
        };

        unsafe {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if d3d_ctx
                .Map(&self.cb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                .is_err()
            {
                return false;
            }
            std::ptr::copy_nonoverlapping(&cb_data, mapped.pData as *mut GlassCB, 1);
            d3d_ctx.Unmap(&self.cb, 0);

            let vp = D3D11_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: p.phys_w as f32,
                Height: p.phys_h as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            };
            d3d_ctx.RSSetViewports(Some(&[vp]));
            d3d_ctx.RSSetState(&self.rasterizer);
            d3d_ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            d3d_ctx.OMSetBlendState(None, None, 0xFFFF_FFFF);
            d3d_ctx.ClearRenderTargetView(rtv, &[0.0, 0.0, 0.0, 0.0]);

            d3d_ctx.IASetInputLayout(None);
            d3d_ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            d3d_ctx.VSSetShader(&self.vs, None);
            d3d_ctx.PSSetShader(&self.ps, None);
            d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb.clone())]));
            d3d_ctx.PSSetShaderResources(0, Some(&[Some(srv)]));
            d3d_ctx.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));

            d3d_ctx.Draw(3, 0);

            // Unbind SRV & RTV cleanly before Direct2D BeginDraw
            d3d_ctx.PSSetShaderResources(0, Some(&[None]));
            d3d_ctx.OMSetRenderTargets(None, None);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{themed_refract_alpha, GlassCB, PS_DXBC, VS_DXBC};
    use crate::theme::ThemeId;

    #[test]
    fn liquid_glass_hlsl_compiles_and_cb_aligned() {
        assert_eq!(std::mem::size_of::<GlassCB>() % 16, 0);
        assert!(VS_DXBC.starts_with(b"DXBC"), "invalid precompiled VS DXBC");
        assert!(PS_DXBC.starts_with(b"DXBC"), "invalid precompiled PS DXBC");
    }

    #[test]
    fn themed_refract_alpha_preserves_transmission_across_all_themes() {
        for id in ThemeId::ALL {
            let pal = id.palette();
            let lo = themed_refract_alpha(0.10, &pal);
            let mid = themed_refract_alpha(0.50, &pal);
            let hi = themed_refract_alpha(0.95, &pal);
            assert!(
                (0.16..=0.74).contains(&lo)
                    && (0.16..=0.74).contains(&mid)
                    && (0.16..=0.74).contains(&hi),
                "theme {:?} out of translucent crystal range: lo={lo} mid={mid} hi={hi}",
                id
            );
            assert!(lo < mid && mid < hi, "theme {:?} alpha not monotonic", id);
        }
    }
}
