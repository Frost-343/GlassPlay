use crate::config::GlassLevel;
use crate::ui_layout::{RectF, Rgb};
use crate::win_glass;
use std::ffi::c_void;
use std::time::Instant;
use windows::core::Interface;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader, ID3D11RasterizerState,
    ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView, ID3D11Texture2D,
    ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BIND_SHADER_RESOURCE, D3D11_BOX,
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
    SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
    SRCCOPY,
};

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
    old_bitmap: HGDIOBJ,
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
            // Unselect bitmap before DeleteObject so Win32 GDI actually frees the HBITMAP
            if !self.mem_dc.is_invalid() && !self.old_bitmap.is_invalid() {
                SelectObject(self.mem_dc, self.old_bitmap);
            }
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

    // DXGI Desktop Duplication path (cropped CopySubresourceRegion: <1 MB instead of full-monitor 10-33 MB)
    dup: Option<IDXGIOutputDuplication>,
    dup_tex: Option<ID3D11Texture2D>,
    dup_srv: Option<ID3D11ShaderResourceView>,
    dup_format: DXGI_FORMAT,
    dup_mon_rect: RECT,
    dup_crop_origin: (i32, i32),
    dup_crop_size: (u32, u32),
    dup_has_frame: bool,
    dup_retry_after: Option<Instant>,

    // GDI BitBlt fallback path (only if DXGI duplication unavailable or static drag outside crop)
    gdi: Option<GdiFallback>,

    // Window capture exclusion tracking
    affinity_excluded: bool,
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
                dup: None,
                dup_tex: None,
                dup_srv: None,
                dup_format: DXGI_FORMAT_B8G8R8A8_UNORM,
                dup_mon_rect: RECT::default(),
                dup_crop_origin: (0, 0),
                dup_crop_size: (0, 0),
                dup_has_frame: false,
                dup_retry_after: None,
                gdi: None,
                affinity_excluded: false,
            })
        }
    }

    /// Releases DXGI Output Duplication, cropped GPU textures, and GDI buffers immediately
    /// (called when backdrop blur is turned OFF or when the widget is hidden to reclaim 15-30 MB RAM).
    pub(super) fn release_capture(&mut self) -> bool {
        let had_any = self.dup.is_some() || self.dup_tex.is_some() || self.gdi.is_some();
        self.dup = None;
        self.dup_tex = None;
        self.dup_srv = None;
        self.dup_has_frame = false;
        self.dup_crop_size = (0, 0);
        self.dup_retry_after = None;
        self.gdi = None;
        had_any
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
                // Retry after 3s in case monitor was sleeping/switching topology
                self.dup_retry_after = Some(Instant::now() + std::time::Duration::from_secs(3));
                return false;
            };
            let Ok(out1) = output.cast::<IDXGIOutput1>() else {
                self.dup_retry_after = Some(Instant::now() + std::time::Duration::from_secs(3));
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
        win_bounds: (i32, i32, u32, u32),
    ) -> Option<(&ID3D11ShaderResourceView, [f32; 4], bool)> {
        let (win_x, win_y, phys_w, phys_h) = win_bounds;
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

                        let mon_w = src_desc.Width as i32;
                        let mon_h = src_desc.Height as i32;
                        let pad = 48i32;
                        let rel_x = win_x - self.dup_mon_rect.left;
                        let rel_y = win_y - self.dup_mon_rect.top;
                        let bx0 = (rel_x - pad).clamp(0, (mon_w - 1).max(0));
                        let by0 = (rel_y - pad).clamp(0, (mon_h - 1).max(0));
                        let bx1 = (rel_x + phys_w as i32 + pad).clamp(bx0 + 1, mon_w);
                        let by1 = (rel_y + phys_h as i32 + pad).clamp(by0 + 1, mon_h);
                        let copy_w = (bx1 - bx0).max(1) as u32;
                        let copy_h = (by1 - by0).max(1) as u32;

                        let need_new = match &self.dup_tex {
                            Some(t) => {
                                let mut td = D3D11_TEXTURE2D_DESC::default();
                                unsafe { t.GetDesc(&mut td) };
                                td.Width != copy_w
                                    || td.Height != copy_h
                                    || td.Format != src_desc.Format
                            }
                            None => true,
                        };
                        if need_new {
                            // Clear stale texture/SRV before reallocating so a failure never copies into wrong-sized storage
                            self.dup_tex = None;
                            self.dup_srv = None;
                            self.dup_has_frame = false;
                            let desc = D3D11_TEXTURE2D_DESC {
                                Width: copy_w,
                                Height: copy_h,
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
                            let src_box = D3D11_BOX {
                                left: bx0 as u32,
                                top: by0 as u32,
                                front: 0,
                                right: bx1 as u32,
                                bottom: by1 as u32,
                                back: 1,
                            };
                            unsafe {
                                d3d_ctx.CopySubresourceRegion(
                                    dst_tex,
                                    0,
                                    0,
                                    0,
                                    0,
                                    &src_tex,
                                    0,
                                    Some(&src_box),
                                );
                            }
                            self.dup_crop_origin = (
                                self.dup_mon_rect.left + bx0,
                                self.dup_mon_rect.top + by0,
                            );
                            self.dup_crop_size = (copy_w, copy_h);
                            self.dup_has_frame = true;
                        }
                    }
                }
                unsafe {
                    let _ = dup.ReleaseFrame();
                }
            }
            Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                // Static desktop: keep cached cropped `dup_tex` (zero GPU copy!)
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

        if !self.dup_has_frame || self.dup_crop_size.0 == 0 || self.dup_crop_size.1 == 0 {
            return None;
        }
        // If static desktop timed out while user dragged/resized outside the cached crop,
        // let caller use cropped GDI BitBlt for this frame so backdrop stays fresh!
        let (cx, cy) = self.dup_crop_origin;
        let (cw, ch) = self.dup_crop_size;
        let off_x = win_x - cx;
        let off_y = win_y - cy;
        if off_x < -8
            || off_y < -8
            || off_x + phys_w as i32 > cw as i32 + 8
            || off_y + phys_h as i32 > ch as i32 + 8
        {
            return None;
        }
        let srv = self.dup_srv.as_ref()?;
        let cap_rect = [off_x as f32, off_y as f32, cw as f32, ch as f32];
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
                let old_bitmap = SelectObject(mem_dc, bitmap);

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
                    SelectObject(mem_dc, old_bitmap);
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                }
                let Some(tex) = tex_opt else {
                    SelectObject(mem_dc, old_bitmap);
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                };
                let mut srv_opt = None;
                if d3d_device.CreateShaderResourceView(&tex, None, Some(&mut srv_opt)).is_err() {
                    SelectObject(mem_dc, old_bitmap);
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                }
                let Some(srv) = srv_opt else {
                    SelectObject(mem_dc, old_bitmap);
                    let _ = DeleteObject(bitmap);
                    let _ = DeleteDC(mem_dc);
                    return None;
                };

                self.gdi = Some(GdiFallback {
                    mem_dc,
                    bitmap,
                    old_bitmap,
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
            self.update_dxgi_backdrop(d3d_device, d3d_ctx, dxgi_adapter, (win_x, win_y, p.phys_w, p.phys_h))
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
    use super::{GlassCB, PS_DXBC, VS_DXBC};

    #[test]
    fn liquid_glass_hlsl_compiles_and_cb_aligned() {
        assert_eq!(std::mem::size_of::<GlassCB>() % 16, 0);
        assert!(VS_DXBC.starts_with(b"DXBC"), "invalid precompiled VS DXBC");
        assert!(PS_DXBC.starts_with(b"DXBC"), "invalid precompiled PS DXBC");
    }
}
