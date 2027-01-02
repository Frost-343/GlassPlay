mod artwork;
mod background;
mod card;
mod controls;
mod liquid_glass;
mod mag_capture;
mod pill;
mod primitives;
mod progress;
mod settings;

use crate::config::{GlassLevel, PillSize};
use crate::theme::{BgStyle, ThemeDesign, ThemePalette};
use crate::ui_layout::{
    compute_layout, extract_cover_palette_from_bgra, lerp, smoothstep, CoverPalette, Layout, RectF,
    Rgb, UiMode, UiState, CARD_H, CARD_W,
};
use primitives::{build_text_formats, bytes_sig, d2d_rect, rgb_a, rgba, rounded_rect, TextFormats};
use windows::core::Interface;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Bitmap1, ID2D1BitmapBrush, ID2D1DeviceContext,
    ID2D1Factory, ID2D1Factory1, ID2D1Geometry, ID2D1PathGeometry, ID2D1RenderTarget,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_BITMAP_BRUSH_PROPERTIES, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES,
    D2D1_BITMAP_PROPERTIES1, D2D1_CAP_STYLE_ROUND, D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_EXTEND_MODE_WRAP, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, D2D1_LINE_JOIN_ROUND, D2D1_ROUNDED_RECT,
    D2D1_STROKE_STYLE_PROPERTIES, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11RenderTargetView, ID3D11Texture2D,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteFactory5, IDWriteFontCollection,
    IDWriteFontSetBuilder1, IDWriteInMemoryFontFileLoader, DWRITE_FACTORY_TYPE_SHARED,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIDevice3, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_PRESENT,
    DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG,
    DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

static MC_FONT_REGULAR: &[u8] = include_bytes!("../../assets/Minecraft.otf");
static MC_FONT_BOLD: &[u8] = include_bytes!("../../assets/Minecraft-Bold.otf");


#[derive(Clone, Copy)]
pub(super) struct FrameCtx {
    pub gx: f32,
    pub gw: f32,
    pub gh: f32,
    pub pill_idx: usize,
    pub pill_ox: f32,
    pub card_ox: f32,
    pub card_w: f32,
    pub card_h: f32,
    pub plaque_rect: RectF,
    pub dock_y: f32,
    pub dock_h: f32,
    pub op: f32,
    pub pal: ThemePalette,
    pub design: ThemeDesign,
    pub light: bool,
    pub tint_on: bool,
    pub c1: Rgb,
    pub c2: Rgb,
    pub ts: f32,
    pub corner_r: f32,
    pub outer_rr: D2D1_ROUNDED_RECT,
    pub refract_active: bool,
}

pub struct GlassRenderer {
    hwnd: HWND,
    d3d_device: ID3D11Device,
    d3d_ctx: ID3D11DeviceContext,
    d2d_factory: ID2D1Factory1,
    d2d_ctx: ID2D1DeviceContext,
    swap_chain: IDXGISwapChain1,
    dcomp_device: IDCompositionDevice,
    _dcomp_target: IDCompositionTarget,
    _dcomp_visual: IDCompositionVisual,
    target_bmp: Option<ID2D1Bitmap1>,
    target_rtv: Option<ID3D11RenderTargetView>,
    liquid_glass: Option<liquid_glass::LiquidGlassEngine>,
    liquid_glass_attempted: bool,
    dwrite: IDWriteFactory,
    wic: IWICImagingFactory,
    round_stroke: ID2D1StrokeStyle,
    solid_brush: ID2D1SolidColorBrush,
    icon_brush: ID2D1SolidColorBrush,
    unit_triangle: ID2D1PathGeometry,
    wa_dots_brush: Option<ID2D1BitmapBrush>,
    cached_clip_key: Option<(u32, u32, u32, u32)>,
    cached_clip_geom: Option<ID2D1Geometry>,

    // Cached text formats (default Segoe UI + lazy-loaded embedded Minecraft pixel font)
    fmts_default: TextFormats,
    fmts_mc: Option<TextFormats>,
    mc_font_loader: Option<IDWriteInMemoryFontFileLoader>,
    _mc_font_collection: Option<IDWriteFontCollection>,
    mc_font_attempted: bool,
    cached_text_is_mc: bool,

    // Cached album artwork & layouts/text metrics (zero per-frame heap/COM allocs)
    art_track_key: String,
    art_arc_ptr: Option<(usize, usize)>,
    art_bytes_sig: Option<(usize, u64)>,
    art_bitmap: Option<ID2D1Bitmap>,
    art_brush: Option<ID2D1BitmapBrush>,
    art_size: (f32, f32),
    art_cover_palette: Option<CoverPalette>,
    pill_layouts: [Layout; 4],
    card_layout: Layout,
    cached_pill_controls: bool,
    cached_card_w: f32,
    cached_card_h: f32,
    cached_title: String,
    cached_title_w: f32,
    cached_pill_text: String,
    cached_pill_w: f32,

    pub phys_w: u32,
    pub phys_h: u32,
    pub dpi: f32,
}


impl GlassRenderer {
    pub fn new(hwnd: HWND, phys_w: u32, phys_h: u32, dpi: f32) -> Result<Self, String> {
        unsafe {
            let mut d3d_device_opt: Option<ID3D11Device> = None;
            let mut d3d_ctx_opt: Option<ID3D11DeviceContext> = None;
            let feature_levels = [D3D_FEATURE_LEVEL_11_0];
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut d3d_device_opt),
                None,
                Some(&mut d3d_ctx_opt),
            )
            .map_err(|e| format!("D3D11CreateDevice failed: {e}"))?;
            let d3d_device = d3d_device_opt.ok_or("D3D11Device was null")?;
            let d3d_ctx = d3d_ctx_opt.ok_or("D3D11DeviceContext was null")?;
            let dxgi_device: IDXGIDevice = d3d_device
                .cast()
                .map_err(|e| format!("cast IDXGIDevice failed: {e}"))?;

            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                    .map_err(|e| format!("D2D1CreateFactory failed: {e}"))?;
            let d2d_device = d2d_factory
                .CreateDevice(&dxgi_device)
                .map_err(|e| format!("CreateDevice failed: {e}"))?;
            let d2d_ctx = d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                .map_err(|e| format!("CreateDeviceContext failed: {e}"))?;
            d2d_ctx.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            d2d_ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);

            let dxgi_adapter = dxgi_device
                .GetAdapter()
                .map_err(|e| format!("GetAdapter failed: {e}"))?;
            let dxgi_factory: IDXGIFactory2 = dxgi_adapter
                .GetParent()
                .map_err(|e| format!("GetParent IDXGIFactory2 failed: {e}"))?;

            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: phys_w.max(1),
                Height: phys_h.max(1),
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                Stereo: false.into(),
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                Flags: 0,
            };

            let swap_chain = dxgi_factory
                .CreateSwapChainForComposition(&d3d_device, &desc, None)
                .map_err(|e| format!("CreateSwapChainForComposition failed: {e}"))?;

            let dcomp_device: IDCompositionDevice = DCompositionCreateDevice(&dxgi_device)
                .map_err(|e| format!("DCompositionCreateDevice failed: {e}"))?;
            let dcomp_target = dcomp_device
                .CreateTargetForHwnd(hwnd, true)
                .map_err(|e| format!("CreateTargetForHwnd failed: {e}"))?;
            let dcomp_visual = dcomp_device
                .CreateVisual()
                .map_err(|e| format!("CreateVisual failed: {e}"))?;
            dcomp_visual
                .SetContent(&swap_chain)
                .map_err(|e| format!("SetContent failed: {e}"))?;
            dcomp_target
                .SetRoot(&dcomp_visual)
                .map_err(|e| format!("SetRoot failed: {e}"))?;
            dcomp_device
                .Commit()
                .map_err(|e| format!("Commit failed: {e}"))?;

            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .map_err(|e| format!("DWriteCreateFactory failed: {e}"))?;
            let wic: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                    .map_err(|e| format!("WICImagingFactory failed: {e}"))?;

            let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                ..Default::default()
            };
            let round_stroke = ID2D1Factory::CreateStrokeStyle(&d2d_factory, &stroke_props, None)
                .map_err(|e| format!("CreateStrokeStyle failed: {e}"))?;
            let solid_brush = d2d_ctx
                .CreateSolidColorBrush(&rgba(1.0, 1.0, 1.0, 1.0), None)
                .map_err(|e| format!("CreateSolidColorBrush failed: {e}"))?;
            let icon_brush = d2d_ctx
                .CreateSolidColorBrush(&rgba(1.0, 1.0, 1.0, 1.0), None)
                .map_err(|e| format!("CreateSolidColorBrush failed: {e}"))?;

            // Build reusable unit triangle [(0,0), (1,0), (0,1)] once (eliminates 50+ CreatePathGeometry COM allocs/frame!)
            let unit_triangle = d2d_factory
                .CreatePathGeometry()
                .map_err(|e| format!("CreatePathGeometry(unit_triangle) failed: {e}"))?;
            {
                let sink = unit_triangle
                    .Open()
                    .map_err(|e| format!("Open(unit_triangle) failed: {e}"))?;
                sink.BeginFigure(
                    primitives::pt(0.0, 0.0),
                    windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED,
                );
                sink.AddLine(primitives::pt(1.0, 0.0));
                sink.AddLine(primitives::pt(0.0, 1.0));
                sink.EndFigure(
                    windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED,
                );
                let _ = sink.Close();
            }

            let default_family: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
            let fmts_default = build_text_formats(&dwrite, &default_family, None, 1.0)?;

            // Build tiny 32x32 repeating dot-wallpaper tile brush once (replaces 60-400 FillEllipse/frame in WhatsApp theme!)
            let wa_dots_brush = {
                let mut px = vec![0u8; 32 * 32 * 4];
                for &(cx, cy) in &[(8i32, 8i32), (24, 8), (16, 24), (0, 24)] {
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            let x = (cx + dx).rem_euclid(32) as usize;
                            let y = (cy + dy).rem_euclid(32) as usize;
                            let a = if dx == 0 && dy == 0 { 255u8 } else if dx == 0 || dy == 0 { 118 } else { 36 };
                            let i = (y * 32 + x) * 4;
                            let scale = a as f32 / 255.0;
                            px[i] = (0.94 * 255.0 * scale).round() as u8;
                            px[i + 1] = (0.95 * 255.0 * scale).round() as u8;
                            px[i + 2] = (0.91 * 255.0 * scale).round() as u8;
                            px[i + 3] = a;
                        }
                    }
                }
                let bprops = D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                };
                ID2D1RenderTarget::CreateBitmap(
                    &d2d_ctx,
                    windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U { width: 32, height: 32 },
                    Some(px.as_ptr() as *const _),
                    32 * 4,
                    &bprops,
                )
                .ok()
                .and_then(|bmp| {
                    let bb_props = D2D1_BITMAP_BRUSH_PROPERTIES {
                        extendModeX: D2D1_EXTEND_MODE_WRAP,
                        extendModeY: D2D1_EXTEND_MODE_WRAP,
                        interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    };
                    ID2D1RenderTarget::CreateBitmapBrush(&d2d_ctx, &bmp, Some(&bb_props), None).ok()
                })
            };

            let mut renderer = Self {
                hwnd,
                d3d_device,
                d3d_ctx,
                d2d_factory,
                d2d_ctx,
                swap_chain,
                dcomp_device,
                _dcomp_target: dcomp_target,
                _dcomp_visual: dcomp_visual,
                target_bmp: None,
                target_rtv: None,
                liquid_glass: None,
                liquid_glass_attempted: false,
                dwrite,
                wic,
                round_stroke,
                solid_brush,
                icon_brush,
                unit_triangle: unit_triangle.into(),
                wa_dots_brush,
                cached_clip_key: None,
                cached_clip_geom: None,
                fmts_default,
                fmts_mc: None,
                mc_font_loader: None,
                _mc_font_collection: None,
                mc_font_attempted: false,
                cached_text_is_mc: false,
                art_track_key: String::new(),
                art_arc_ptr: None,
                art_bytes_sig: None,
                art_bitmap: None,
                art_brush: None,
                art_size: (1.0, 1.0),
                art_cover_palette: None,
                pill_layouts: [
                    compute_layout(UiMode::Pill, PillSize::Nano, true, CARD_W, CARD_H),
                    compute_layout(UiMode::Pill, PillSize::Mini, true, CARD_W, CARD_H),
                    compute_layout(UiMode::Pill, PillSize::Normal, true, CARD_W, CARD_H),
                    compute_layout(UiMode::Pill, PillSize::Large, true, CARD_W, CARD_H),
                ],
                card_layout: compute_layout(UiMode::Settings, PillSize::Normal, true, CARD_W, CARD_H),
                cached_pill_controls: true,
                cached_card_w: CARD_W,
                cached_card_h: CARD_H,
                cached_title: String::new(),
                cached_title_w: 0.0,
                cached_pill_text: String::new(),
                cached_pill_w: 0.0,
                phys_w: phys_w.max(1),
                phys_h: phys_h.max(1),
                dpi: dpi.max(96.0),
            };
            renderer.recreate_target()?;
            Ok(renderer)
        }
    }

    fn recreate_target(&mut self) -> Result<(), String> {
        unsafe {
            let surface: IDXGISurface = self
                .swap_chain
                .GetBuffer(0)
                .map_err(|e| format!("GetBuffer failed: {e}"))?;
            let back_tex: ID3D11Texture2D = surface
                .cast()
                .map_err(|e| format!("cast ID3D11Texture2D failed: {e}"))?;
            let mut rtv_opt = None;
            let _ = self
                .d3d_device
                .CreateRenderTargetView(&back_tex, None, Some(&mut rtv_opt));
            self.target_rtv = rtv_opt;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: self.dpi,
                dpiY: self.dpi,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: std::mem::ManuallyDrop::new(None),
            };
            let bmp = self
                .d2d_ctx
                .CreateBitmapFromDxgiSurface(&surface, Some(&props))
                .map_err(|e| format!("CreateBitmapFromDxgiSurface failed: {e}"))?;
            self.d2d_ctx.SetDpi(self.dpi, self.dpi);
            self.d2d_ctx.SetTarget(&bmp);
            self.target_bmp = Some(bmp);
            Ok(())
        }
    }

    pub fn resize(&mut self, phys_w: u32, phys_h: u32, dpi: f32) {
        let w = phys_w.max(1);
        let h = phys_h.max(1);
        let d = dpi.max(96.0);
        if w == self.phys_w && h == self.phys_h && (d - self.dpi).abs() < 0.5 {
            return;
        }
        self.phys_w = w;
        self.phys_h = h;
        self.dpi = d;
        unsafe {
            self.d2d_ctx.SetTarget(None);
            self.target_bmp = None;
            self.d3d_ctx.OMSetRenderTargets(None, None);
            self.target_rtv = None;
            self.d3d_ctx.Flush();
            let _ = self
                .swap_chain
                .ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0));
        }
        let _ = self.recreate_target();
    }

    pub fn commit(&self) {
        unsafe {
            let _ = self.dcomp_device.Commit();
        }
    }

    #[inline]
    pub fn has_artwork(&self) -> bool {
        self.art_bitmap.is_some()
    }

    #[inline]
    pub fn cached_cover_palette(&self) -> Option<CoverPalette> {
        self.art_cover_palette
    }

    /// Decode artwork via WIC when `track_key` or delayed artwork bytes change; returns extracted perceptual palette.
    pub fn update_artwork(
        &mut self,
        track_key: &str,
        bytes: Option<&std::sync::Arc<[u8]>>,
    ) -> Option<CoverPalette> {
        let arc_ptr = bytes.map(|a| (a.as_ptr() as usize, a.len()));
        if track_key == self.art_track_key {
            // O(1) fast-path: identical Arc allocation (skips hashing 100-500 KB PNG/JPEG)
            if arc_ptr.is_some() && arc_ptr == self.art_arc_ptr && self.art_bitmap.is_some() {
                return None;
            }
            if arc_ptr.is_none() && self.art_bitmap.is_none() {
                return None;
            }
        }
        let sig = bytes.map(|b| bytes_sig(b));
        if track_key == self.art_track_key && sig == self.art_bytes_sig && self.art_bitmap.is_some()
        {
            self.art_arc_ptr = arc_ptr;
            return None;
        }
        self.art_track_key = track_key.to_string();
        self.art_arc_ptr = None;
        self.art_bytes_sig = None;
        self.art_bitmap = None;
        self.art_brush = None;
        self.art_size = (1.0, 1.0);
        self.art_cover_palette = None;

        let raw: &[u8] = bytes?;
        if raw.is_empty() {
            return None;
        }

        unsafe {
            let stream = self.wic.CreateStream().ok()?;
            stream.InitializeFromMemory(raw).ok()?;
            let decoder = self
                .wic
                .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad)
                .ok()?;
            let frame = decoder.GetFrame(0).ok()?;
            let converter = self.wic.CreateFormatConverter().ok()?;
            converter
                .Initialize(
                    &frame,
                    &GUID_WICPixelFormat32bppPBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeCustom,
                )
                .ok()?;

            let mut w = 0u32;
            let mut h = 0u32;
            converter.GetSize(&mut w, &mut h).ok()?;
            if w == 0 || h == 0 || w > 8192 || h > 8192 {
                return None;
            }

            // Downscale large cover art to max 128px using high-quality Fant resampling
            // (cuts decoded RAM/GPU VRAM by up to 25x while keeping artwork razor sharp).
            let max_dim = 128u32;
            let (out_w, out_h, pixels) = if w > max_dim || h > max_dim {
                let scale = max_dim as f32 / w.max(h) as f32;
                let tw = ((w as f32 * scale).round() as u32).max(1);
                let th = ((h as f32 * scale).round() as u32).max(1);
                let scaler = self.wic.CreateBitmapScaler().ok()?;
                scaler
                    .Initialize(&converter, tw, th, WICBitmapInterpolationModeFant)
                    .ok()?;
                let stride = tw * 4;
                let mut buf = vec![0u8; (stride * th) as usize];
                scaler.CopyPixels(std::ptr::null(), stride, &mut buf).ok()?;
                (tw, th, buf)
            } else {
                let stride = w * 4;
                let mut buf = vec![0u8; (stride * h) as usize];
                converter
                    .CopyPixels(std::ptr::null(), stride, &mut buf)
                    .ok()?;
                (w, h, buf)
            };
            let stride = out_w * 4;

            let props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            let bmp = ID2D1RenderTarget::CreateBitmap(
                &self.d2d_ctx,
                windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U {
                    width: out_w,
                    height: out_h,
                },
                Some(pixels.as_ptr() as *const _),
                stride,
                &props,
            )
            .ok()?;
            let bb_props = D2D1_BITMAP_BRUSH_PROPERTIES {
                extendModeX: D2D1_EXTEND_MODE_CLAMP,
                extendModeY: D2D1_EXTEND_MODE_CLAMP,
                interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            };
            self.art_brush =
                ID2D1RenderTarget::CreateBitmapBrush(&self.d2d_ctx, &bmp, Some(&bb_props), None)
                    .ok();
            self.art_arc_ptr = arc_ptr;
            self.art_bytes_sig = sig;
            self.art_size = (out_w as f32, out_h as f32);
            self.art_bitmap = Some(bmp);
            let extracted = extract_cover_palette_from_bgra(&pixels, out_w, out_h);
            self.art_cover_palette = Some(extracted);
            Some(extracted)
        }
    }

    fn ensure_mc_font(&mut self) {
        if self.mc_font_attempted {
            return;
        }
        self.mc_font_attempted = true;
        unsafe {
            if let Ok(factory5) = self.dwrite.cast::<IDWriteFactory5>() {
                if let Ok(loader) = factory5.CreateInMemoryFontFileLoader() {
                    if self.dwrite.RegisterFontFileLoader(&loader).is_ok() {
                        self.mc_font_loader = Some(loader.clone());
                        let f_reg = loader.CreateInMemoryFontFileReference(
                            &self.dwrite,
                            MC_FONT_REGULAR.as_ptr() as *const _,
                            MC_FONT_REGULAR.len() as u32,
                            None,
                        );
                        let f_bold = loader.CreateInMemoryFontFileReference(
                            &self.dwrite,
                            MC_FONT_BOLD.as_ptr() as *const _,
                            MC_FONT_BOLD.len() as u32,
                            None,
                        );
                        if let (Ok(f_reg), Ok(f_bold)) = (f_reg, f_bold) {
                            if let Ok(builder) = factory5.CreateFontSetBuilder() {
                                let builder1: Result<IDWriteFontSetBuilder1, _> = builder.cast();
                                if let Ok(b1) = builder1 {
                                    if b1.AddFontFile(&f_reg).is_ok()
                                        && b1.AddFontFile(&f_bold).is_ok()
                                    {
                                        if let Ok(font_set) = b1.CreateFontSet() {
                                            if let Ok(coll1) =
                                                factory5.CreateFontCollectionFromFontSet(&font_set)
                                            {
                                                let coll: Result<IDWriteFontCollection, _> =
                                                    coll1.cast();
                                                if let Ok(coll) = coll {
                                                    let mut mc_family: Vec<u16> =
                                                        "Minecraft\0".encode_utf16().collect();
                                                    if let Ok(fam) = coll.GetFontFamily(0) {
                                                        if let Ok(names) = fam.GetFamilyNames() {
                                                            if let Ok(len) =
                                                                names.GetStringLength(0)
                                                            {
                                                                let mut buf =
                                                                    vec![0u16; len as usize + 1];
                                                                if names
                                                                    .GetString(0, &mut buf)
                                                                    .is_ok()
                                                                {
                                                                    mc_family = buf;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if let Ok(fmts) = build_text_formats(
                                                        &self.dwrite,
                                                        &mc_family,
                                                        Some(&coll),
                                                        0.86,
                                                    ) {
                                                        self.fmts_mc = Some(fmts);
                                                        self._mc_font_collection = Some(coll);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if self.fmts_mc.is_none() {
                            let _ = self.dwrite.UnregisterFontFileLoader(&loader);
                            self.mc_font_loader = None;
                        }
                    }
                }
            }
        }
    }


    pub fn trim_gpu_memory(&self) {
        unsafe {
            if let Ok(dxgi_dev3) = self.d3d_device.cast::<IDXGIDevice3>() {
                dxgi_dev3.Trim();
            }
        }
    }

    pub fn release_backdrop_capture(&mut self) {
        if let Some(lg) = self.liquid_glass.as_mut() {
            if lg.release_capture() {
                self.trim_gpu_memory();
            }
        }
    }

    pub fn render(&mut self, ui: &mut UiState, sync_interval: u32) {
        self.draw_frame(ui);
        self.present(sync_interval);
    }

    pub fn present(&self, sync_interval: u32) {
        unsafe {
            let _ = self
                .swap_chain
                .Present(sync_interval.min(4), DXGI_PRESENT(0));
        }
    }

    pub fn draw_frame(&mut self, ui: &mut UiState) {
        if ui.active_uses_pixel_font() && !self.mc_font_attempted {
            self.ensure_mc_font();
        }
        let card_w = ui.card_w();
        let card_h = ui.card_h();
        if (card_w - self.cached_card_w).abs() > 0.25 || (card_h - self.cached_card_h).abs() > 0.25 {
            self.cached_card_w = card_w;
            self.cached_card_h = card_h;
            self.card_layout = compute_layout(
                UiMode::Settings,
                ui.cfg.pill_size,
                ui.cfg.pill_controls,
                card_w,
                card_h,
            );
        }
        if ui.cfg.pill_controls != self.cached_pill_controls {
            self.cached_pill_controls = ui.cfg.pill_controls;
            for sz in PillSize::ALL {
                self.pill_layouts[sz.index()] = compute_layout(
                    UiMode::Pill,
                    sz,
                    ui.cfg.pill_controls,
                    card_w,
                    card_h,
                );
            }
        }

        let glass = ui.glass_rect();
        let gx = glass.x;
        let gw = glass.w.max(1.0);
        let gh = glass.h.max(1.0);
        let (pill_w, _) = ui.cfg.pill_size.logical_size();
        let pill_idx = ui.cfg.pill_size.index();
        let pill_ox = gx + (gw - pill_w) * 0.5;
        let card_ox = gx + (gw - card_w) * 0.5;

        let op = ui.cfg.opacity;
        let pal = ui.effective_theme_palette();
        let design = ui.active_design();
        let light = pal.is_light;
        let tint_on = ui.cfg.tint_level.is_enabled();
        let (c1, c2) = ui.effective_palette();
        let ts = pal.tint_scale;
        let raw_r = lerp(design.pill_radius, design.card_radius, ui.expand_t).min(gh * 0.5);
        let corner_r = if ui.uses_dwm_acrylic() {
            raw_r.min(8.0)
        } else {
            raw_r
        };

        // Invalidate cached marquee text widths when toggling the Minecraft font
        let is_mc = ui.active_uses_pixel_font() && self.fmts_mc.is_some();
        if is_mc != self.cached_text_is_mc {
            self.cached_title.clear();
            self.cached_pill_text.clear();
            self.cached_text_is_mc = is_mc;
        }
        // Check if card/pill title needs horizontal marquee (cached width â€” 0 DWrite allocs/frame)
        let card_marquee = if ui.expand_t > 0.06 && ui.media.connected && !ui.media.title.is_empty()
        {
            if self.cached_title != ui.media.title {
                self.cached_title.clear();
                self.cached_title.push_str(&ui.media.title);
                let w = self.measure_text_width(
                    &self.cached_title,
                    &self.fmts(ui).card_title,
                );
                self.cached_title_w = w;
            }
            let (left_shift, title_r_pad, _) = Self::card_text_insets(&ui.active_design());
            let avail_w = (self.card_layout.card_title.w - left_shift - title_r_pad).max(64.0);
            self.cached_title_w > avail_w + 4.0
        } else {
            false
        };
        let pill_marquee = if ui.expand_t < 0.45 && ui.media.connected && !ui.media.title.is_empty()
        {
            let show_combined =
                ui.cfg.pill_size == PillSize::Nano && !ui.media.artist.is_empty();
            let same = if show_combined {
                let t = ui.media.title.as_bytes();
                let a = ui.media.artist.as_bytes();
                let c = self.cached_pill_text.as_bytes();
                c.len() == t.len() + 3 + a.len()
                    && c.starts_with(t)
                    && &c[t.len()..t.len() + 3] == b" - "
                    && c.ends_with(a)
            } else {
                self.cached_pill_text == ui.media.title
            };
            if !same {
                self.cached_pill_text.clear();
                self.cached_pill_text.push_str(&ui.media.title);
                if show_combined {
                    self.cached_pill_text.push_str(" - ");
                    self.cached_pill_text.push_str(&ui.media.artist);
                }
                let w = self.measure_text_width(
                    &self.cached_pill_text,
                    &self.fmts(ui).pill_title,
                );
                self.cached_pill_w = w;
            }
            self.cached_pill_w > self.pill_layouts[pill_idx].pill_title.w + 2.0
        } else {
            false
        };
        ui.marquee_needed = card_marquee || pill_marquee;

        // 0. Real-Time GPU Optical Backdrop Pass (Magnification.dll MagSetWindowFilterList):
        //    - Any theme (all 26 + custom) when Cristal FX != OFF: full optical Liquid Glass refraction
        //      tinted with each theme's authentic base_rgb (exact Aurora tuning for Oscuro/Claro)
        //    - Any theme when Cristal FX == OFF and Blur fondo == ON: smooth anti-aliased frosted blur
        //    - Never applies WDA_EXCLUDEFROMCAPTURE to GlassPlayNative, keeping it 100% visible in screen shares.
        let is_refract = ui.cfg.glass_level != GlassLevel::Off;
        let is_frosted_blur = !is_refract && ui.cfg.backdrop_blur;
        let want_gpu_backdrop = is_refract || is_frosted_blur;
        if want_gpu_backdrop && !self.liquid_glass_attempted {
            self.liquid_glass_attempted = true;
            self.liquid_glass = liquid_glass::LiquidGlassEngine::new(&self.d3d_device).ok();
            self.trim_gpu_memory();
            crate::win_glass::trim_working_set();
        }
        let mut released_capture = false;
        let gpu_backdrop_drawn = if let Some(lg) = self.liquid_glass.as_mut() {
            if want_gpu_backdrop {
                if let Some(rtv) = self.target_rtv.as_ref() {
                    let themed_body_t = if design.bg == BgStyle::Aurora {
                        -1.0
                    } else {
                        liquid_glass::themed_refract_alpha(op, &pal)
                    };
                    let lg_params = liquid_glass::LiquidGlassParams {
                        glass,
                        corner_r,
                        phys_w: self.phys_w,
                        phys_h: self.phys_h,
                        dpi_scale: (self.dpi / 96.0).max(0.5),
                        op,
                        is_light: light,
                        blur_on: ui.cfg.backdrop_blur,
                        time_s: if ui.media.playing {
                            ui.anim_epoch.elapsed().as_secs_f32()
                        } else {
                            0.0
                        },
                        mouse_dip: (ui.smooth_mouse_x, ui.smooth_mouse_y),
                        glint_alpha: ui.glint_alpha,
                        c1,
                        c2,
                        base_rgb: pal.base_rgb,
                        themed_body_t,
                        tint_scale: ts,
                        glass_level: ui.cfg.glass_level,
                        frosted_only: is_frosted_blur,
                        audio_bass: ui.audio_bass,
                        audio_beat: ui.audio_beat,
                        audio_treble: ui.audio_treble,
                        reactive_intensity: ui.reactive_intensity(),
                    };
                    lg.render_backdrop(self.hwnd, &self.d3d_device, &self.d3d_ctx, rtv, &lg_params)
                } else {
                    false
                }
            } else {
                released_capture = lg.release_capture();
                false
            }
        } else {
            false
        };
        if released_capture {
            self.trim_gpu_memory();
            crate::win_glass::trim_working_set();
        }
        let refract_active = gpu_backdrop_drawn && is_refract;

        unsafe {
            self.d2d_ctx.BeginDraw();
            if !gpu_backdrop_drawn {
                self.d2d_ctx.Clear(Some(&rgba(0.0, 0.0, 0.0, 0.0)));
            }

            let outer_rect = RectF::new(gx + 1.0, 1.0, (gw - 2.0).max(2.0), (gh - 2.0).max(2.0));
            let outer_rr = rounded_rect(outer_rect, corner_r.min((gh - 2.0).max(2.0) * 0.5));
            let clip_key = (
                (gx * 4.0).round() as i32 as u32,
                (gw * 4.0).round() as i32 as u32,
                (gh * 4.0).round() as i32 as u32,
                (corner_r * 4.0).round() as i32 as u32,
            );
            if self.cached_clip_key != Some(clip_key) || self.cached_clip_geom.is_none() {
                self.cached_clip_geom = self
                    .d2d_factory
                    .CreateRoundedRectangleGeometry(&outer_rr)
                    .ok()
                    .and_then(|g| g.cast().ok());
                self.cached_clip_key = Some(clip_key);
            }
            let Some(clip_geom) = self.cached_clip_geom.clone() else {
                let _ = self.d2d_ctx.EndDraw(None, None);
                return;
            };

            let mut layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: d2d_rect(glass),
                geometricMask: std::mem::ManuallyDrop::new(Some(clip_geom)),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.d2d_ctx.PushLayer(&layer_params, None);
            std::mem::ManuallyDrop::drop(&mut layer_params.geometricMask);

            // 1. Base Crystal Fill (skipped when GPU Liquid Glass shader already composited the refracted glass body)
            if !refract_active {
                let base_alpha = (op * pal.base_alpha_scale + pal.base_alpha_bias)
                    .clamp(pal.base_alpha_min, pal.base_alpha_max);
                let base_col = rgb_a(pal.base_rgb, base_alpha);
                self.d2d_ctx.FillRoundedRectangle(&outer_rr, self.brush(base_col));
            }

            let art = self.card_layout.card_art;
            let miku_pad = match design.art {
                crate::theme::ArtStyle::TwinRibbon => 6.0,
                crate::theme::ArtStyle::TwinDrills => 12.0,
                crate::theme::ArtStyle::SidePonytail => 2.5,
                _ => 0.0,
            };
            let plaque_x = card_ox + art.right() + 6.0 + miku_pad;
            let plaque_w = (card_ox + card_w - 78.0 - plaque_x).max(96.0);
            let plaque_rect = RectF::new(plaque_x, 12.5, plaque_w, art.h);
            let (dock_y, dock_h) = crate::ui_layout::card_dock_metrics(card_h);

            let frame = FrameCtx {
                gx,
                gw,
                gh,
                pill_idx,
                pill_ox,
                card_ox,
                card_w,
                card_h,
                plaque_rect,
                dock_y,
                dock_h,
                op,
                pal,
                design,
                light,
                tint_on,
                c1,
                c2,
                ts,
                corner_r,
                outer_rr,
                refract_active,
            };

            // 2. Theme-Specific Background & Surface Architecture
            self.draw_background(&frame, ui);

            // 3. Shared-Element Morphing Album Art
            self.draw_shared_artwork(&frame, ui);

            // 3a. Pill Content Crossfade (skip offscreen GPU PushLayer when fully opaque!)
            if ui.expand_t < 0.45 {
                let pill_alpha = (1.0 - ui.expand_t / 0.40).clamp(0.0, 1.0);
                let pill_dy = -4.0 * ui.expand_t;
                let use_layer = pill_alpha < 0.999;
                if use_layer {
                    self.push_opacity(ui.surface_w, ui.surface_h, pill_alpha);
                }
                if pill_ox.abs() > 0.01 || pill_dy.abs() > 0.01 {
                    self.d2d_ctx
                        .SetTransform(&Matrix3x2::translation(pill_ox, pill_dy));
                    self.draw_pill_content(&self.pill_layouts[pill_idx], ui);
                    self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                } else {
                    self.draw_pill_content(&self.pill_layouts[pill_idx], ui);
                }
                if use_layer {
                    self.d2d_ctx.PopLayer();
                }
            }

            // 3b. Card Staggered Liquid Entrance (skip offscreen GPU PushLayer when settled!)
            if ui.expand_t > 0.06 {
                let t1 = smoothstep(0.10, 0.72, ui.expand_t);
                if t1 > 0.01 {
                    let dy1 = (1.0 - t1) * 7.0;
                    let use_l = t1 < 0.999;
                    if use_l {
                        self.push_opacity(ui.surface_w, ui.surface_h, t1);
                    }
                    if card_ox.abs() > 0.01 || dy1.abs() > 0.01 {
                        self.d2d_ctx
                            .SetTransform(&Matrix3x2::translation(card_ox, dy1));
                        self.draw_card_row1(&self.card_layout, ui);
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    } else {
                        self.draw_card_row1(&self.card_layout, ui);
                    }
                    if use_l {
                        self.d2d_ctx.PopLayer();
                    }
                }

                let t2 = smoothstep(0.22, 0.86, ui.expand_t);
                if t2 > 0.01 {
                    let dy2 = (1.0 - t2) * 9.0;
                    let use_l = t2 < 0.999;
                    if use_l {
                        self.push_opacity(ui.surface_w, ui.surface_h, t2);
                    }
                    if card_ox.abs() > 0.01 || dy2.abs() > 0.01 {
                        self.d2d_ctx
                            .SetTransform(&Matrix3x2::translation(card_ox, dy2));
                        self.draw_card_row2(&self.card_layout, ui);
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    } else {
                        self.draw_card_row2(&self.card_layout, ui);
                    }
                    if use_l {
                        self.d2d_ctx.PopLayer();
                    }
                }

                let t3 = smoothstep(0.34, 1.0, ui.expand_t);
                if t3 > 0.01 {
                    let dy3 = (1.0 - t3) * 11.0;
                    let use_l = t3 < 0.999;
                    if use_l {
                        self.push_opacity(ui.surface_w, ui.surface_h, t3);
                    }
                    if card_ox.abs() > 0.01 || dy3.abs() > 0.01 {
                        self.d2d_ctx
                            .SetTransform(&Matrix3x2::translation(card_ox, dy3));
                        self.draw_card_row3(&self.card_layout, ui);
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    } else {
                        self.draw_card_row3(&self.card_layout, ui);
                    }
                    if use_l {
                        self.d2d_ctx.PopLayer();
                    }
                }
            }

            // 3c. Settings Drawer Smooth Slide (skip offscreen GPU PushLayer when settled!)
            if ui.settings_t > 0.02 {
                let ts = smoothstep(0.08, 1.0, ui.settings_t);
                if ts > 0.01 {
                    let dys = (1.0 - ts) * -10.0;
                    let use_l = ts < 0.999;
                    if use_l {
                        self.push_opacity(ui.surface_w, ui.surface_h, ts);
                    }
                    if card_ox.abs() > 0.01 || dys.abs() > 0.01 {
                        self.d2d_ctx
                            .SetTransform(&Matrix3x2::translation(card_ox, dys));
                        self.draw_settings(&self.card_layout, ui);
                        self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    } else {
                        self.draw_settings(&self.card_layout, ui);
                    }
                    if use_l {
                        self.d2d_ctx.PopLayer();
                    }
                }
            }

            // 4. Floating HUD Toast (top-right pill with gentle vertical slide)
            if let Some((text, start)) = &ui.toast {
                let age = start.elapsed().as_secs_f32();
                let alpha = if age < 0.12 {
                    age / 0.12
                } else if age > 0.90 {
                    ((1.15 - age) / 0.25).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                self.draw_toast(glass, text, alpha, ui, &pal);
            }

            self.d2d_ctx.PopLayer();

            // 5. Dual-Corner Specular Glass Rim, Hover Glint & Sweep Sheen
            self.draw_rim_and_effects(&frame, ui);

            let _ = self.d2d_ctx.EndDraw(None, None);
        }
    }

}

impl Drop for GlassRenderer {
    fn drop(&mut self) {
        // Release font formats & collection before unregistering the in-memory font loader
        self.fmts_mc = None;
        self._mc_font_collection = None;
        if let Some(loader) = self.mc_font_loader.take() {
            unsafe {
                let _ = self.dwrite.UnregisterFontFileLoader(&loader);
            }
        }
    }
}

