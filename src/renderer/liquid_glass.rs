use crate::config::GlassLevel;
use crate::ui_layout::{RectF, Rgb};
use crate::win_glass;
use std::ffi::c_void;
use std::time::Instant;
use windows::core::{Interface, PCSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{ID3DBlob, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader, ID3D11RasterizerState,
    ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView, ID3D11Texture2D,
    ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BIND_SHADER_RESOURCE,
    D3D11_BUFFER_DESC, D3D11_COMPARISON_NEVER, D3D11_CPU_ACCESS_WRITE, D3D11_CULL_NONE,
    D3D11_FILL_SOLID, D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_WRITE_DISCARD, D3D11_RASTERIZER_DESC, D3D11_SAMPLER_DESC, D3D11_TEXTURE2D_DESC,
    D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_USAGE_DEFAULT, D3D11_USAGE_DYNAMIC, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIAdapter, IDXGIOutput1, IDXGIOutputDuplication, DXGI_ERROR_ACCESS_LOST,
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
    SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, SRCCOPY,
};

const LIQUID_GLASS_HLSL: &str = r#"
Texture2D backdropTex : register(t0);
SamplerState linSamp  : register(s0);

cbuffer GlassCB : register(b0) {
    float4 surf_and_dpi;   // (phys_w, phys_h, dpi_scale, time_s)
    float4 glass_dip;      // (gx, gy, gw, gh)
    float4 cap_rect_phys;  // (win_x - cap_x, win_y - cap_y, cap_w, cap_h)
    float4 params;         // (corner_r_dip, op_norm, is_light, blur_on)
    float4 mouse_and_fx;   // (mouse_dip_x, mouse_dip_y, glint_alpha, is_hdr)
    float4 tint_c1;        // (c1.r, c1.g, c1.b, tint_scale)
    float4 tint_c2;        // (c2.r, c2.g, c2.b, glass_level: 0=Bajo, 1=Medio, 2=Alto)
    float4 audio_fx;       // (bass, beat, treble, reactive_intensity)
};

struct VSOut {
    float4 pos : SV_POSITION;
    float2 uv  : TEXCOORD0;
};

VSOut vs_main(uint vid : SV_VertexID) {
    VSOut o;
    float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? -3.0 : 1.0);
    o.pos = float4(p, 0.0, 1.0);
    o.uv  = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}

float sdRoundedBox(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

float3 decodeBackdrop(float3 c, float is_hdr) {
    if (is_hdr > 0.5) {
        c = saturate(c / (1.0 + max(max(c.r, c.g), c.b) * 0.35));
        return pow(max(c, 1e-5), 1.0 / 2.2);
    }
    return saturate(c);
}

float3 sampleBlurred(float2 uv, float2 texel, float radius, float is_hdr) {
    static const float2 OFFSETS[8] = {
        float2( 1.000,  0.000),
        float2( 0.707,  0.707),
        float2( 0.000,  1.000),
        float2(-0.707,  0.707),
        float2(-1.000,  0.000),
        float2(-0.707, -0.707),
        float2( 0.000, -1.000),
        float2( 0.707, -0.707)
    };
    float2 pad = texel * 1.5;
    float3 acc = decodeBackdrop(backdropTex.Sample(linSamp, clamp(uv, pad, 1.0 - pad)).rgb, is_hdr) * 0.24;
    if (radius <= 0.35) {
        return acc / 0.24;
    }
    [unroll]
    for (int i = 0; i < 8; i++) {
        float2 s_uv = clamp(uv + OFFSETS[i] * texel * radius, pad, 1.0 - pad);
        acc += decodeBackdrop(backdropTex.Sample(linSamp, s_uv).rgb, is_hdr) * 0.095;
    }
    return acc;
}

float4 ps_main(VSOut i) : SV_TARGET {
    float phys_w    = surf_and_dpi.x;
    float phys_h    = surf_and_dpi.y;
    float dpi_scale = surf_and_dpi.z;
    float time_s    = surf_and_dpi.w;

    float2 px_phys = i.uv * float2(phys_w, phys_h);
    float2 px_dip  = px_phys / dpi_scale;

    float2 g_pos  = glass_dip.xy + float2(1.0, 1.0);
    float2 g_size = max(glass_dip.zw - float2(2.0, 2.0), float2(2.0, 2.0));
    float2 half_b = g_size * 0.5;
    float2 center = g_pos + half_b;
    float2 p      = px_dip - center;

    float corner_r = min(params.x, min(half_b.x, half_b.y));
    float op_norm  = params.y;
    float is_light = params.z;
    float blur_on  = params.w;
    float is_hdr   = mouse_and_fx.w;

    float d = sdRoundedBox(p, half_b, corner_r);
    float aa = 0.80 / dpi_scale;
    float mask = smoothstep(aa, -aa, d);
    if (mask <= 0.001) {
        return float4(0.0, 0.0, 0.0, 0.0);
    }

    // Smooth central-difference outward SDF normal (crease-free around rounded corners)
    float2 eps = float2(1.6, 0.0);
    float2 grad = float2(
        sdRoundedBox(p + eps.xy, half_b, corner_r) - sdRoundedBox(p - eps.xy, half_b, corner_r),
        sdRoundedBox(p + eps.yx, half_b, corner_r) - sdRoundedBox(p - eps.yx, half_b, corner_r)
    );
    float2 N = normalize(grad + float2(1e-5, 0.0));

    // Thick convex Apple iOS 26 Liquid Glass bevel profile
    float dist_in  = max(-d, 0.0);
    float bevel_w  = clamp(min(corner_r * 0.92, min(half_b.x, half_b.y) * 0.78), 10.0, 24.0);
    float u        = saturate(dist_in / bevel_w);
    float edge_rim = pow(1.0 - u, 2.25);

    // Glass FX intensity multiplier (-1=FrostedOnly, 0=Bajo, 1=Medio, 2=Alto)
    float fx_lvl        = tint_c2.w;
    float2 cap_size     = max(cap_rect_phys.zw, float2(1.0, 1.0));
    float2 texel        = 1.0 / cap_size;
    float2 base_uv      = (cap_rect_phys.xy + px_phys) * texel;

    if (fx_lvl < -0.5) {
        // Pure frosted backdrop for non-Aurora themes: crisp anti-aliased full rounded corners
        // with smooth multi-tap frosted blur and zero distortion/chroma override.
        float f_blur = lerp(3.8, 8.2, op_norm) * dpi_scale;
        float3 f_col = sampleBlurred(base_uv, texel, f_blur, is_hdr);
        return float4(saturate(f_col) * mask, mask);
    }

    float refr_scale    = (fx_lvl < 0.5) ? 0.48 : ((fx_lvl < 1.5) ? 1.00 : 1.65);
    float chroma_scale  = (fx_lvl < 0.5) ? 0.35 : ((fx_lvl < 1.5) ? 1.00 : 1.85);
    float fresnel_scale = (fx_lvl < 0.5) ? 0.65 : ((fx_lvl < 1.5) ? 1.00 : 1.40);
    float shimmer_scale = (fx_lvl < 0.5) ? 0.30 : ((fx_lvl < 1.5) ? 1.00 : 1.80);

    // Subtle convex dome magnification across interior + gentle organic shimmer at rim
    float2 norm_p  = p / max(half_b, float2(1.0, 1.0));
    float rx_bass  = audio_fx.x;
    float rx_beat  = audio_fx.y;
    float rx_treb  = audio_fx.z;
    float rx_int   = audio_fx.w;
    float rx_wave  = sin(length(p) * 0.095 - time_s * 6.0) * (rx_bass * 0.85 + rx_beat * 2.15) * rx_int;
    float shimmer  = (sin(p.x * 0.085 + p.y * 0.065 + time_s * 1.05) * 0.42 * shimmer_scale + rx_wave) * edge_rim;
    float refr_dip = lerp(19.5, 11.5, op_norm) * refr_scale * (1.0 + rx_beat * 0.22 * rx_int);

    // Snell's-law inward convex edge displacement + subtle interior lens dome
    float2 disp_dip = -N * (edge_rim * refr_dip + shimmer)
                      - norm_p * (1.85 * lerp(1.0, 0.55, op_norm) * refr_scale);
    float2 disp_phys = disp_dip * dpi_scale;
    float2 disp_uv   = disp_phys * texel;

    // Adaptive optical micro-blur (ultra-crisp crystal at low Cristal, lush frost when Blur ON)
    float blur_r = (blur_on > 0.5)
        ? lerp(3.4, 7.6, op_norm) * dpi_scale
        : lerp(0.75, 3.6, op_norm) * dpi_scale;

    // Prismatic RGB chromatic dispersion strongest along curved glass bevel
    float chroma = edge_rim * lerp(0.18, 0.10, op_norm) * chroma_scale * (1.0 + rx_beat * 0.48 * rx_int);
    float2 uv_r  = base_uv + disp_uv * (1.0 - chroma);
    float2 uv_g  = base_uv + disp_uv;
    float2 uv_b  = base_uv + disp_uv * (1.0 + chroma);

    float3 col;
    if (chroma > 0.012) {
        float r_ch = sampleBlurred(uv_r, texel, blur_r, is_hdr).r;
        float g_ch = sampleBlurred(uv_g, texel, blur_r, is_hdr).g;
        float b_ch = sampleBlurred(uv_b, texel, blur_r, is_hdr).b;
        col = float3(r_ch, g_ch, b_ch);
    } else {
        col = sampleBlurred(uv_g, texel, blur_r, is_hdr);
    }

    // Subtle vibrancy boost characteristic of optical glass transmission
    float luma = dot(col, float3(0.299, 0.587, 0.114));
    col = saturate(lerp(float3(luma, luma, luma), col, 1.12));

    // Directional grazing Fresnel & inner caustic rim lighting
    float2 light_dir = normalize(float2(-0.62, -0.78));
    float ndl_top    = saturate(dot(-N, light_dir));
    float ndl_bot    = saturate(dot(N, light_dir));
    float fresnel    = pow(1.0 - u, 3.4);
    float caustic    = exp(-pow((u - 0.22) * 5.2, 2.0));

    // Interactive cursor proximity lens boost
    float2 m_delta   = (px_dip - mouse_and_fx.xy) / 96.0;
    float cursor_fx  = exp(-dot(m_delta, m_delta)) * mouse_and_fx.z;

    float3 c1 = tint_c1.rgb;
    float3 c2 = tint_c2.rgb;
    float ts  = tint_c1.a;
    float rx_caustic = (rx_bass * 0.16 + rx_beat * 0.34 + rx_treb * 0.10) * rx_int;

    if (is_light > 0.5) {
        // Claro: luminous optical quartz lift + white Fresnel refraction rim
        col = saturate(col * 1.05 + 0.045);
        float3 pearl = float3(0.965, 0.980, 1.000);
        float body_t = lerp(0.22, 0.72, op_norm);
        col = lerp(col, pearl, body_t);
        col += float3(1.0, 1.0, 1.0) * (fresnel * fresnel_scale * (0.34 + 0.26 * ndl_top + 0.22 * cursor_fx + rx_beat * 0.18 * rx_int));
        col += lerp(c1, c2, saturate(norm_p.x * 0.5 + 0.5)) * (caustic * (0.14 * ts * fresnel_scale + rx_caustic));
        col -= float3(0.08, 0.11, 0.16) * (fresnel * 0.14 * ndl_bot);
    } else {
        // Oscuro: smoked obsidian crystal + crisp dual-corner specular meniscus & caustic
        col *= lerp(0.84, 0.62, op_norm);
        float3 obs = float3(0.045, 0.052, 0.075);
        float body_t = lerp(0.14, 0.66, op_norm);
        col = lerp(col, obs, body_t);
        col += float3(0.94, 0.97, 1.0) * (fresnel * fresnel_scale * (0.20 + 0.24 * ndl_top + 0.14 * ndl_bot + 0.24 * cursor_fx + rx_beat * 0.22 * rx_int));
        col += lerp(c1, c2, saturate(norm_p.x * 0.5 + 0.5)) * (caustic * (0.16 * ts * fresnel_scale + rx_caustic));
    }

    col = saturate(col);
    return float4(col * mask, mask);
}
"#;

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
    pub tint_scale: f32,
    pub glass_level: GlassLevel,
    pub frosted_only: bool,
    pub audio_bass: f32,
    pub audio_beat: f32,
    pub audio_treble: f32,
    pub reactive_intensity: f32,
}

struct GdiFallback {
    mem_dc: HDC,
    bitmap: HBITMAP,
    bits: *mut u8,
    w: i32,
    h: i32,
    tex: ID3D11Texture2D,
    srv: ID3D11ShaderResourceView,
    last_cap: Instant,
    last_origin: (i32, i32),
}

impl Drop for GdiFallback {
    fn drop(&mut self) {
        unsafe {
            if !self.bitmap.is_invalid() {
                let _ = DeleteObject(self.bitmap);
            }
            if !self.mem_dc.is_invalid() {
                let _ = DeleteDC(self.mem_dc);
            }
        }
    }
}

pub(super) struct LiquidGlassEngine {
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    cb: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    rasterizer: ID3D11RasterizerState,

    // DXGI Desktop Duplication path (zero CPU copy, GPU-to-GPU)
    dup: Option<IDXGIOutputDuplication>,
    dup_tex: Option<ID3D11Texture2D>,
    dup_srv: Option<ID3D11ShaderResourceView>,
    dup_format: DXGI_FORMAT,
    dup_mon_rect: RECT,
    dup_has_frame: bool,
    dup_failed_permanently: bool,
    dup_retry_after: Option<Instant>,

    // GDI BitBlt fallback path (only if DXGI duplication unavailable)
    gdi: Option<GdiFallback>,

    // Window capture exclusion tracking
    affinity_excluded: bool,
}

fn compile_shader(entry: &str, target: &str) -> Result<ID3DBlob, String> {
    let mut blob: Option<ID3DBlob> = None;
    let mut err: Option<ID3DBlob> = None;
    let entry_c = std::ffi::CString::new(entry).map_err(|e| e.to_string())?;
    let target_c = std::ffi::CString::new(target).map_err(|e| e.to_string())?;
    let hr = unsafe {
        D3DCompile(
            LIQUID_GLASS_HLSL.as_ptr() as *const c_void,
            LIQUID_GLASS_HLSL.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry_c.as_ptr() as *const u8),
            PCSTR(target_c.as_ptr() as *const u8),
            0,
            0,
            &mut blob,
            Some(&mut err),
        )
    };
    if let Err(e) = hr {
        let msg = err
            .and_then(|b| unsafe {
                let slice = std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize());
                std::str::from_utf8(slice).ok().map(|s| s.to_owned())
            })
            .unwrap_or_else(|| e.to_string());
        return Err(format!("HLSL compile {entry} failed: {msg}"));
    }
    blob.ok_or_else(|| format!("HLSL compile {entry} returned null blob"))
}

impl LiquidGlassEngine {
    pub(super) fn new(d3d_device: &ID3D11Device) -> Result<Self, String> {
        unsafe {
            let vs_blob = compile_shader("vs_main", "vs_5_0")?;
            let ps_blob = compile_shader("ps_main", "ps_5_0")?;

            let vs_bytes = std::slice::from_raw_parts(
                vs_blob.GetBufferPointer() as *const u8,
                vs_blob.GetBufferSize(),
            );
            let ps_bytes = std::slice::from_raw_parts(
                ps_blob.GetBufferPointer() as *const u8,
                ps_blob.GetBufferSize(),
            );

            let mut vs_opt = None;
            d3d_device
                .CreateVertexShader(vs_bytes, None, Some(&mut vs_opt))
                .map_err(|e| format!("CreateVertexShader failed: {e}"))?;
            let vs = vs_opt.ok_or("CreateVertexShader returned None")?;

            let mut ps_opt = None;
            d3d_device
                .CreatePixelShader(ps_bytes, None, Some(&mut ps_opt))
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
                dup: None,
                dup_tex: None,
                dup_srv: None,
                dup_format: DXGI_FORMAT_B8G8R8A8_UNORM,
                dup_mon_rect: RECT::default(),
                dup_has_frame: false,
                dup_failed_permanently: false,
                dup_retry_after: None,
                gdi: None,
                affinity_excluded: false,
            })
        }
    }

    pub(super) fn sync_affinity(&mut self, hwnd: HWND, active: bool) {
        if self.affinity_excluded == active {
            return;
        }
        win_glass::set_exclude_from_capture(hwnd, active);
        self.affinity_excluded = active;
        if active {
            // Wait one DWM composition frame so the exclusion takes effect before our first capture
            win_glass::flush_dwm();
        } else {
            // Release duplication handles when switching away to non-Aurora themes (0 overhead)
            self.dup = None;
            self.dup_tex = None;
            self.dup_srv = None;
            self.dup_has_frame = false;
            self.gdi = None;
        }
    }

    fn ensure_duplication(
        &mut self,
        d3d_device: &ID3D11Device,
        dxgi_adapter: &IDXGIAdapter,
        win_cx: i32,
        win_cy: i32,
    ) -> bool {
        if self.dup_failed_permanently {
            return false;
        }
        // Check if current duplication already covers the window's monitor
        if self.dup.is_some()
            && win_cx >= self.dup_mon_rect.left
            && win_cx < self.dup_mon_rect.right
            && win_cy >= self.dup_mon_rect.top
            && win_cy < self.dup_mon_rect.bottom
        {
            return true;
        }
        if let Some(until) = self.dup_retry_after {
            if Instant::now() < until {
                return false;
            }
        }

        // Release previous duplication before switching monitors or re-initializing
        self.dup = None;
        self.dup_tex = None;
        self.dup_srv = None;
        self.dup_has_frame = false;

        unsafe {
            let mut chosen = None;
            let mut first = None;
            let mut idx = 0u32;
            while let Ok(out) = dxgi_adapter.EnumOutputs(idx) {
                if let Ok(desc) = out.GetDesc() {
                    let r = desc.DesktopCoordinates;
                    if first.is_none() {
                        first = Some((out.clone(), r));
                    }
                    if win_cx >= r.left && win_cx < r.right && win_cy >= r.top && win_cy < r.bottom {
                        chosen = Some((out, r));
                        break;
                    }
                }
                idx += 1;
            }
            let Some((output, mon_rect)) = chosen.or(first) else {
                self.dup_failed_permanently = true;
                return false;
            };
            let Ok(out1) = output.cast::<IDXGIOutput1>() else {
                self.dup_failed_permanently = true;
                return false;
            };
            match out1.DuplicateOutput(d3d_device) {
                Ok(duplication) => {
                    self.dup = Some(duplication);
                    self.dup_mon_rect = mon_rect;
                    self.dup_retry_after = None;
                    true
                }
                Err(_) => {
                    // Retry once after 1.5s, falling back to GDI BitBlt in the meantime
                    self.dup_retry_after = Some(Instant::now() + std::time::Duration::from_millis(1500));
                    false
                }
            }
        }
    }

    fn update_dxgi_backdrop(
        &mut self,
        d3d_device: &ID3D11Device,
        d3d_ctx: &ID3D11DeviceContext,
        dxgi_adapter: &IDXGIAdapter,
        win_x: i32,
        win_y: i32,
        phys_w: u32,
        phys_h: u32,
    ) -> Option<(&ID3D11ShaderResourceView, [f32; 4], bool)> {
        let win_cx = win_x + (phys_w as i32) / 2;
        let win_cy = win_y + (phys_h as i32) / 2;
        if !self.ensure_duplication(d3d_device, dxgi_adapter, win_cx, win_cy) {
            return None;
        }

        let dup = self.dup.as_ref()?;
        let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut res = None;
        let acquire_res = unsafe { dup.AcquireNextFrame(0, &mut frame_info, &mut res) };
        match acquire_res {
            Ok(()) => {
                if let Some(desktop_res) = res {
                    if let Ok(src_tex) = desktop_res.cast::<ID3D11Texture2D>() {
                        let mut src_desc = D3D11_TEXTURE2D_DESC::default();
                        unsafe { src_tex.GetDesc(&mut src_desc) };

                        let need_new = match &self.dup_tex {
                            Some(t) => {
                                let mut td = D3D11_TEXTURE2D_DESC::default();
                                unsafe { t.GetDesc(&mut td) };
                                td.Width != src_desc.Width
                                    || td.Height != src_desc.Height
                                    || td.Format != src_desc.Format
                            }
                            None => true,
                        };
                        if need_new {
                            let desc = D3D11_TEXTURE2D_DESC {
                                Width: src_desc.Width,
                                Height: src_desc.Height,
                                MipLevels: 1,
                                ArraySize: 1,
                                Format: src_desc.Format,
                                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                                Usage: D3D11_USAGE_DEFAULT,
                                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                                CPUAccessFlags: 0,
                                MiscFlags: 0,
                            };
                            let mut tex_opt = None;
                            let created = unsafe {
                                d3d_device.CreateTexture2D(&desc, None, Some(&mut tex_opt))
                            };
                            if created.is_ok() {
                                if let Some(tex) = tex_opt {
                                    let mut srv_opt = None;
                                    if unsafe {
                                        d3d_device.CreateShaderResourceView(&tex, None, Some(&mut srv_opt))
                                    }
                                    .is_ok()
                                    {
                                        self.dup_tex = Some(tex);
                                        self.dup_srv = srv_opt;
                                        self.dup_format = src_desc.Format;
                                    }
                                }
                            }
                        }
                        if let Some(dst_tex) = &self.dup_tex {
                            unsafe { d3d_ctx.CopyResource(dst_tex, &src_tex) };
                            self.dup_has_frame = true;
                        }
                    }
                }
                unsafe {
                    let _ = dup.ReleaseFrame();
                }
            }
            Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                // Static desktop: keep cached `dup_tex` (zero GPU copy!)
            }
            Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST => {
                self.dup = None;
                self.dup_retry_after = Some(Instant::now() + std::time::Duration::from_millis(400));
            }
            Err(_) => {
                self.dup = None;
                self.dup_retry_after = Some(Instant::now() + std::time::Duration::from_millis(1200));
            }
        }

        if !self.dup_has_frame {
            return None;
        }
        let srv = self.dup_srv.as_ref()?;
        let mon_w = (self.dup_mon_rect.right - self.dup_mon_rect.left).max(1) as f32;
        let mon_h = (self.dup_mon_rect.bottom - self.dup_mon_rect.top).max(1) as f32;
        let cap_rect = [
            (win_x - self.dup_mon_rect.left) as f32,
            (win_y - self.dup_mon_rect.top) as f32,
            mon_w,
            mon_h,
        ];
        let is_hdr = self.dup_format == DXGI_FORMAT_R16G16B16A16_FLOAT;
        Some((srv, cap_rect, is_hdr))
    }

    fn update_gdi_fallback(
        &mut self,
        d3d_device: &ID3D11Device,
        d3d_ctx: &ID3D11DeviceContext,
        win_x: i32,
        win_y: i32,
        phys_w: u32,
        phys_h: u32,
    ) -> Option<(&ID3D11ShaderResourceView, [f32; 4], bool)> {
        let pad = 32i32;
        let cap_x = win_x - pad;
        let cap_y = win_y - pad;
        let cap_w = (phys_w as i32 + pad * 2).max(16);
        let cap_h = (phys_h as i32 + pad * 2).max(16);

        let need_alloc = match &self.gdi {
            Some(g) => g.w != cap_w || g.h != cap_h,
            None => true,
        };
        if need_alloc {
            unsafe {
                let screen_dc = GetDC(HWND::default());
                if screen_dc.is_invalid() {
                    return None;
                }
                let mem_dc = CreateCompatibleDC(screen_dc);
                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: cap_w,
                        biHeight: -cap_h, // Top-down BGRA
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits_ptr: *mut c_void = std::ptr::null_mut();
                let bmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
                    .ok();
                let _ = ReleaseDC(HWND::default(), screen_dc);
                let Some(bitmap) = bmp else {
                    let _ = DeleteDC(mem_dc);
                    return None;
                };
                if bits_ptr.is_null() {
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                }
                SelectObject(mem_dc, bitmap);

                let tdesc = D3D11_TEXTURE2D_DESC {
                    Width: cap_w as u32,
                    Height: cap_h as u32,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DYNAMIC,
                    BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                    CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                    MiscFlags: 0,
                };
                let mut tex_opt = None;
                if d3d_device.CreateTexture2D(&tdesc, None, Some(&mut tex_opt)).is_err() {
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                }
                let Some(tex) = tex_opt else {
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                };
                let mut srv_opt = None;
                if d3d_device.CreateShaderResourceView(&tex, None, Some(&mut srv_opt)).is_err() {
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                }
                let Some(srv) = srv_opt else {
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                };

                self.gdi = Some(GdiFallback {
                    mem_dc,
                    bitmap,
                    bits: bits_ptr as *mut u8,
                    w: cap_w,
                    h: cap_h,
                    tex,
                    srv,
                    last_cap: Instant::now() - std::time::Duration::from_secs(1),
                    last_origin: (i32::MIN, i32::MIN),
                });
            }
        }

        let g = self.gdi.as_mut()?;
        let moved = g.last_origin != (cap_x, cap_y);
        if moved || g.last_cap.elapsed().as_millis() >= 33 {
            unsafe {
                let screen_dc = GetDC(HWND::default());
                if !screen_dc.is_invalid() {
                    let _ = BitBlt(g.mem_dc, 0, 0, g.w, g.h, screen_dc, cap_x, cap_y, SRCCOPY);
                    let _ = ReleaseDC(HWND::default(), screen_dc);

                    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                    if d3d_ctx
                        .Map(&g.tex, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                        .is_ok()
                    {
                        let src_stride = (g.w as usize) * 4;
                        let dst_stride = mapped.RowPitch as usize;
                        let dst = mapped.pData as *mut u8;
                        for row in 0..(g.h as usize) {
                            std::ptr::copy_nonoverlapping(
                                g.bits.add(row * src_stride),
                                dst.add(row * dst_stride),
                                src_stride,
                            );
                        }
                        d3d_ctx.Unmap(&g.tex, 0);
                    }
                }
            }
            g.last_origin = (cap_x, cap_y);
            g.last_cap = Instant::now();
        }

        Some((
            &g.srv,
            [pad as f32, pad as f32, g.w as f32, g.h as f32],
            false,
        ))
    }

    /// Render the real-time refracted Liquid Glass backdrop onto `rtv` BEFORE `d2d_ctx.BeginDraw()`.
    /// Returns `true` if the refracted backdrop was drawn cleanly (so caller skips `d2d_ctx.Clear`).
    pub(super) fn render_backdrop(
        &mut self,
        hwnd: HWND,
        d3d_device: &ID3D11Device,
        d3d_ctx: &ID3D11DeviceContext,
        dxgi_adapter: &IDXGIAdapter,
        rtv: &ID3D11RenderTargetView,
        p: &LiquidGlassParams,
    ) -> bool {
        let Some((win_x, win_y, _, _)) = win_glass::get_window_bounds(hwnd) else {
            return false;
        };

        // Try zero-copy GPU DXGI Desktop Duplication first; fall back to cropped GDI BitBlt if needed
        let acquired = if let Some((srv, cap_rect, is_hdr)) =
            self.update_dxgi_backdrop(d3d_device, d3d_ctx, dxgi_adapter, win_x, win_y, p.phys_w, p.phys_h)
        {
            Some((srv.clone(), cap_rect, is_hdr))
        } else {
            self.update_gdi_fallback(d3d_device, d3d_ctx, win_x, win_y, p.phys_w, p.phys_h)
                .map(|(srv, cap_rect, is_hdr)| (srv.clone(), cap_rect, is_hdr))
        };

        let Some((srv, cap_rect_phys, is_hdr)) = acquired else {
            return false;
        };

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
            mouse_and_fx: [
                p.mouse_dip.0,
                p.mouse_dip.1,
                p.glint_alpha,
                if is_hdr { 1.0 } else { 0.0 },
            ],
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
    use super::{compile_shader, GlassCB};

    #[test]
    fn liquid_glass_hlsl_compiles_and_cb_aligned() {
        assert_eq!(std::mem::size_of::<GlassCB>() % 16, 0);
        let vs = compile_shader("vs_main", "vs_5_0").expect("vs_main HLSL failed");
        let ps = compile_shader("ps_main", "ps_5_0").expect("ps_main HLSL failed");
        unsafe {
            assert!(vs.GetBufferSize() > 0);
            assert!(ps.GetBufferSize() > 0);
        }
    }
}
