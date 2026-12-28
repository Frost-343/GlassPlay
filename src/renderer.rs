use crate::config::PillSize;
use crate::theme::{
    ArtStyle, BgStyle, ButtonStyle, EqStyle, ProgressStyle, ThemeId, ThemePalette,
};
use crate::ui_layout::{
    compute_layout, extract_dual_palette_from_bgra, format_time, lerp, smoothstep, ChipId,
    DragSlider, HitTarget, Layout, RectF, Rgb, SettingsTab, UiMode, UiState, CARD_W,
};
use std::f32::consts::PI;
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
    D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Bitmap1, ID2D1DeviceContext, ID2D1Factory,
    ID2D1Factory1, ID2D1LinearGradientBrush, ID2D1RadialGradientBrush, ID2D1RenderTarget,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES,
    D2D1_BITMAP_PROPERTIES1, D2D1_CAP_STYLE_ROUND, D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2,
    D2D1_INTERPOLATION_MODE_LINEAR, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_LINE_JOIN_ROUND,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteFactory5, IDWriteFontCollection,
    IDWriteFontSetBuilder1, IDWriteInMemoryFontFileLoader, IDWriteTextFormat,
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_REGULAR,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_PRESENT,
    DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG,
    DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Foundation::Numerics::Matrix3x2;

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
fn rgba_arr(c: [f32; 4]) -> D2D1_COLOR_F {
    rgba(c[0], c[1], c[2], c[3])
}

#[inline]
fn rgb_a(c: Rgb, a: f32) -> D2D1_COLOR_F {
    rgba(c.r, c.g, c.b, a)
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
fn rounded_rect(r: RectF, rad: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: d2d_rect(r),
        radiusX: rad,
        radiusY: rad,
    }
}

#[inline]
fn pt(x: f32, y: f32) -> D2D_POINT_2F {
    D2D_POINT_2F { x, y }
}

fn bytes_sig(bytes: &[u8]) -> (usize, u64) {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    (bytes.len(), hash)
}

static MC_FONT_REGULAR: &[u8] = include_bytes!("../assets/Minecraft.otf");
static MC_FONT_BOLD: &[u8] = include_bytes!("../assets/Minecraft-Bold.otf");

struct TextFormats {
    pill_title: IDWriteTextFormat,
    pill_artist: IDWriteTextFormat,
    card_title: IDWriteTextFormat,
    card_artist: IDWriteTextFormat,
    small_left: IDWriteTextFormat,
    small_right: IDWriteTextFormat,
    chip: IDWriteTextFormat,
    btn_label: IDWriteTextFormat,
    wm_left: IDWriteTextFormat,
    wm_right: IDWriteTextFormat,
    toast: IDWriteTextFormat,
}

pub struct GlassRenderer {
    _d3d_device: ID3D11Device,
    d2d_factory: ID2D1Factory1,
    d2d_ctx: ID2D1DeviceContext,
    swap_chain: IDXGISwapChain1,
    _dcomp_device: IDCompositionDevice,
    _dcomp_target: IDCompositionTarget,
    _dcomp_visual: IDCompositionVisual,
    target_bmp: Option<ID2D1Bitmap1>,
    dwrite: IDWriteFactory,
    wic: IWICImagingFactory,
    round_stroke: ID2D1StrokeStyle,
    solid_brush: ID2D1SolidColorBrush,
    icon_brush: ID2D1SolidColorBrush,

    // Cached text formats (default Segoe UI + lazy-loaded embedded Minecraft pixel font)
    fmts_default: TextFormats,
    fmts_mc: Option<TextFormats>,
    mc_font_loader: Option<IDWriteInMemoryFontFileLoader>,
    _mc_font_collection: Option<IDWriteFontCollection>,
    mc_font_attempted: bool,
    cached_text_is_mc: bool,

    // Cached album artwork & layouts/text metrics (zero per-frame heap/COM allocs)
    art_track_key: String,
    art_bytes_sig: Option<(usize, u64)>,
    art_bitmap: Option<ID2D1Bitmap>,
    prev_art_bitmap: Option<ID2D1Bitmap>,
    pill_layouts: [Layout; 3],
    card_layout: Layout,
    cached_title: String,
    cached_title_w: f32,
    cached_pill_text: String,
    cached_pill_w: f32,

    pub phys_w: u32,
    pub phys_h: u32,
    pub dpi: f32,
}

unsafe fn build_text_formats(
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
    pub fn new(hwnd: HWND, phys_w: u32, phys_h: u32, dpi: f32) -> Result<Self, String> {
        unsafe {
            let mut d3d_device_opt: Option<ID3D11Device> = None;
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
                None,
            )
            .map_err(|e| format!("D3D11CreateDevice failed: {e}"))?;
            let d3d_device = d3d_device_opt.ok_or("D3D11Device was null")?;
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

            let default_family: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
            let fmts_default = build_text_formats(&dwrite, &default_family, None, 1.0)?;

            let mut renderer = Self {
                _d3d_device: d3d_device,
                d2d_factory,
                d2d_ctx,
                swap_chain,
                _dcomp_device: dcomp_device,
                _dcomp_target: dcomp_target,
                _dcomp_visual: dcomp_visual,
                target_bmp: None,
                dwrite,
                wic,
                round_stroke,
                solid_brush,
                icon_brush,
                fmts_default,
                fmts_mc: None,
                mc_font_loader: None,
                _mc_font_collection: None,
                mc_font_attempted: false,
                cached_text_is_mc: false,
                art_track_key: String::new(),
                art_bytes_sig: None,
                art_bitmap: None,
                prev_art_bitmap: None,
                pill_layouts: [
                    compute_layout(UiMode::Pill, PillSize::Nano),
                    compute_layout(UiMode::Pill, PillSize::Mini),
                    compute_layout(UiMode::Pill, PillSize::Normal),
                ],
                card_layout: compute_layout(UiMode::Settings, PillSize::Normal),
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
            self.target_bmp = None;
            self.d2d_ctx.SetTarget(None);
            let _ = self
                .swap_chain
                .ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0));
        }
        let _ = self.recreate_target();
    }

    /// Decode artwork via WIC when `track_key` or delayed artwork bytes change; returns extracted dual HSL palette.
    pub fn update_artwork(&mut self, track_key: &str, bytes: Option<&[u8]>) -> Option<(Rgb, Rgb)> {
        let sig = bytes.map(bytes_sig);
        if track_key == self.art_track_key
            && (sig == self.art_bytes_sig || (sig.is_none() && self.art_bitmap.is_some()))
        {
            return None;
        }
        let track_changed = track_key != self.art_track_key;
        if track_changed {
            if let Some(old) = self.art_bitmap.take() {
                self.prev_art_bitmap = Some(old);
            }
        }
        self.art_track_key = track_key.to_string();
        self.art_bytes_sig = sig;
        if !track_changed {
            if let Some(old) = self.art_bitmap.take() {
                self.prev_art_bitmap = Some(old);
            }
        }

        let raw = bytes?;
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
            if w == 0 || h == 0 || w > 4096 || h > 4096 {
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
            self.art_bitmap = Some(bmp);
            Some(extract_dual_palette_from_bgra(&pixels, out_w, out_h))
        }
    }

    #[inline]
    unsafe fn brush(&self, c: D2D1_COLOR_F) -> &ID2D1SolidColorBrush {
        self.solid_brush.SetColor(&c);
        &self.solid_brush
    }

    #[inline]
    unsafe fn push_opacity(&self, w: f32, h: f32, opacity: f32) {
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

    pub fn render(&mut self, ui: &mut UiState, vsync: bool) {
        if ui.cfg.theme == ThemeId::Minecraft && !self.mc_font_attempted {
            self.ensure_mc_font();
        }
        let glass = ui.glass_rect();
        let gx = glass.x;
        let gw = glass.w.max(1.0);
        let gh = glass.h.max(1.0);
        let (pill_w, _) = ui.cfg.pill_size.logical_size();
        let pill_idx = ui.cfg.pill_size.index();
        let pill_ox = gx + (gw - pill_w) * 0.5;
        let card_ox = gx + (gw - CARD_W) * 0.5;

        let op = ui.cfg.opacity;
        let pal = ui.cfg.theme.palette();
        let design = ui.cfg.theme.design();
        let light = pal.is_light;
        let tint_on = ui.cfg.adaptive_tint;
        let (c1, c2) = ui.effective_palette();
        let ts = pal.tint_scale;
        let raw_r = lerp(design.pill_radius, design.card_radius, ui.expand_t).min(gh * 0.5);
        let corner_r = if ui.cfg.backdrop_blur {
            raw_r.min(8.0)
        } else {
            raw_r
        };

        // Invalidate cached marquee text widths when toggling the Minecraft font
        let is_mc = ui.cfg.theme == ThemeId::Minecraft && self.fmts_mc.is_some();
        if is_mc != self.cached_text_is_mc {
            self.cached_title.clear();
            self.cached_pill_text.clear();
            self.cached_text_is_mc = is_mc;
        }
        // Check if card/pill title needs horizontal marquee (cached width — 0 DWrite allocs/frame)
        let card_marquee = if ui.expand_t > 0.25 && ui.media.connected && !ui.media.title.is_empty()
        {
            if self.cached_title != ui.media.title {
                self.cached_title.clear();
                self.cached_title.push_str(&ui.media.title);
                let w = self.measure_text_width(
                    &self.cached_title,
                    &self.fmts(ui.cfg.theme).card_title,
                );
                self.cached_title_w = w;
            }
            self.cached_title_w > self.card_layout.card_title.w + 4.0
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
                    &self.fmts(ui.cfg.theme).pill_title,
                );
                self.cached_pill_w = w;
            }
            self.cached_pill_w > self.pill_layouts[pill_idx].pill_title.w + 2.0
        } else {
            false
        };
        ui.marquee_needed = card_marquee || pill_marquee;

        unsafe {
            self.d2d_ctx.BeginDraw();
            self.d2d_ctx.Clear(Some(&rgba(0.0, 0.0, 0.0, 0.0)));

            let outer_rect = RectF::new(gx + 0.5, 0.5, gw - 1.0, gh - 1.0);
            let outer_rr = rounded_rect(outer_rect, corner_r);
            let Ok(clip_geom) = self.d2d_factory.CreateRoundedRectangleGeometry(&outer_rr) else {
                let _ = self.d2d_ctx.EndDraw(None, None);
                return;
            };

            let mut layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: d2d_rect(glass),
                geometricMask: std::mem::ManuallyDrop::new(Some(clip_geom.into())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.d2d_ctx.PushLayer(&layer_params, None);
            std::mem::ManuallyDrop::drop(&mut layer_params.geometricMask);

            // 1. Base Crystal Fill
            let base_alpha = (op * pal.base_alpha_scale + pal.base_alpha_bias)
                .clamp(pal.base_alpha_min, pal.base_alpha_max);
            let base_col = rgb_a(pal.base_rgb, base_alpha);
            self.d2d_ctx.FillRoundedRectangle(&outer_rr, self.brush(base_col));

                    // 2. Theme-Specific Background & Surface Architecture
            let anim_t = if ui.media.playing {
                ui.anim_epoch.elapsed().as_secs_f32()
            } else {
                0.0
            };
            let breath = if ui.media.playing {
                0.90 + 0.16 * (anim_t * 0.75).sin() + 0.14 * ui.beat_pulse
            } else {
                0.92
            };
            match design.bg {
                BgStyle::Aurora | BgStyle::Bento => {
                    let alpha_tl = (if light {
                        0.22 + op * 0.18
                    } else {
                        0.24 + op * 0.24
                    }) * ts;
                    let alpha_mid = (if light {
                        0.08 + op * 0.06
                    } else {
                        0.10 + op * 0.12
                    }) * ts;
                    let alpha_br = (if light {
                        0.18 + op * 0.14
                    } else {
                        0.19 + op * 0.18
                    }) * ts;
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, alpha_tl),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.48,
                            color: rgb_a(c1.lerp(c2, 0.5), alpha_mid),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, alpha_br),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let o1x = gx + gw * (0.18 + 0.13 * (anim_t * 0.42).sin());
                    let o1y = gh * (0.30 + 0.16 * (anim_t * 0.31).cos());
                    let g1_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.36 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(rad1) = self.create_radial_brush(
                        pt(o1x, o1y),
                        gw * 0.54,
                        gh * 0.88,
                        &g1_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad1);
                    }
                    let o2x = gx + gw * (0.84 + 0.11 * (anim_t * 0.37).cos());
                    let o2y = gh * (0.76 + 0.15 * (anim_t * 0.27).sin());
                    let g2_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, 0.30 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(rad2) = self.create_radial_brush(
                        pt(o2x, o2y),
                        gw * 0.52,
                        gh * 0.85,
                        &g2_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad2);
                    }
                    if ui.media.playing {
                        let o3x = gx + gw * (0.50 + 0.18 * (anim_t * 0.29 + 1.3).sin());
                        let o3y = gh * (0.22 + 0.12 * (anim_t * 0.36).sin());
                        let blend = c1.lerp(c2, 0.5 + 0.3 * (anim_t * 0.5).sin());
                        let g3_stops = [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: rgb_a(blend, (0.14 + 0.12 * ui.beat_pulse) * ts),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgb_a(blend, 0.0),
                            },
                        ];
                        if let Ok(rad3) = self.create_radial_brush(
                            pt(o3x, o3y),
                            gw * 0.42,
                            gh * 0.65,
                            &g3_stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad3);
                        }
                    }
                    // Bento inner sub-card framing Row 1 & Row 3 + Catppuccin pastel window dots
                    if design.bg == BgStyle::Bento {
                        // 3 Catppuccin pastel macOS dots centered at top
                        let dcx = gx + gw * 0.5;
                        let dcy = 6.5f32;
                        let dot_colors = [
                            rgba(0.953, 0.545, 0.659, 0.90), // Red #F38BA8
                            rgba(0.980, 0.702, 0.529, 0.90), // Peach #FAB387
                            rgba(0.651, 0.890, 0.631, 0.90), // Green #A6E3A1
                        ];
                        for (i, dc) in dot_colors.into_iter().enumerate() {
                            let d = D2D1_ELLIPSE {
                                point: pt(dcx + (i as f32 - 1.0) * 7.0, dcy),
                                radiusX: 2.2,
                                radiusY: 2.2,
                            };
                            self.d2d_ctx.FillEllipse(&d, self.brush(dc));
                        }
                        if ui.expand_t > 0.15 {
                            let ba = smoothstep(0.15, 0.85, ui.expand_t);
                            let bento_r = RectF::new(card_ox + 8.0, 7.0, CARD_W - 16.0, 68.0);
                            let bento_rr = rounded_rect(bento_r, 16.0);
                            self.d2d_ctx.FillRoundedRectangle(
                                &bento_rr,
                                self.brush(rgb_a(c1, 0.10 * ba)),
                            );
                            self.d2d_ctx.DrawRoundedRectangle(
                                &bento_rr,
                                self.brush(rgb_a(c1, 0.26 * ba)),
                                1.0,
                                None,
                            );
                            // Matching cozy Row 3 Pastel Bento Dock
                            let dock_r = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                            let dock_rr = rounded_rect(dock_r, 16.0);
                            self.d2d_ctx.FillRoundedRectangle(
                                &dock_rr,
                                self.brush(rgb_a(c2, 0.10 * ba)),
                            );
                            self.d2d_ctx.DrawRoundedRectangle(
                                &dock_rr,
                                self.brush(rgb_a(c2, 0.28 * ba)),
                                1.0,
                                None,
                            );
                        }
                    }
                }
                BgStyle::VinylDeck => {
                    // Studio dark vertical deck + subtle emerald spotlight behind album art
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.22 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.45,
                            color: rgb_a(c2, 0.08 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.02, 0.04, 0.03, 0.35),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.30 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 42.0, 36.0),
                        115.0,
                        95.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Ghosted vinyl record grooves peeking from right edge
                    let vcx = gx + gw + 8.0;
                    let vcy = gh * 0.55;
                    let g_br = self.brush(rgba(1.0, 1.0, 1.0, 0.055));
                    for r in [30.0f32, 42.0, 54.0, 66.0] {
                        let ring = D2D1_ELLIPSE { point: pt(vcx, vcy), radiusX: r, radiusY: r };
                        self.d2d_ctx.DrawEllipse(&ring, g_br, 1.0, None);
                    }
                    let lbl_ring = D2D1_ELLIPSE { point: pt(vcx, vcy), radiusX: 18.0, radiusY: 18.0 };
                    self.d2d_ctx.DrawEllipse(&lbl_ring, self.brush(rgb_a(c1, 0.14)), 1.6, None);
                    // Crisp vertical Spotify Green active strip on left edge
                    let sh = (gh * 0.40).max(10.0);
                    let sy = (gh - sh) * 0.5;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(gx + 1.5, sy, 3.0, sh), 1.5),
                        self.brush(rgb_a(c1, 0.88)),
                    );
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        // Sleek dark #141815 Now-Playing Card framing Row 1
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.078, 0.094, 0.082, 0.68 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.24 * va)),
                            1.0,
                            None,
                        );
                        // Subtle emerald 3-bar Spotify sound-wave arc lines top-right
                        let wbr = self.brush(rgb_a(c1, 0.72 * va));
                        let wx = plaque.right() - 16.0;
                        let wy = plaque.y + 8.0;
                        for (i, len) in [10.0f32, 8.0, 6.0].into_iter().enumerate() {
                            let yy = wy + i as f32 * 2.8;
                            self.d2d_ctx.DrawLine(
                                pt(wx, yy + 0.6),
                                pt(wx + len, yy - 0.6),
                                wbr,
                                1.25,
                                Some(&self.round_stroke),
                            );
                        }
                        // Sleek dark #0D120F Studio Player Bar framing Row 3
                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let drr = rounded_rect(dock, 10.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.051, 0.071, 0.059, 0.78 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.12, 0.84, 0.38, 0.22 * va)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::FrostSlab => {
                    // Matte Scandinavian frosted wash + top frost accent bar
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.16 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.12 * ts),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Top architectural frost accent strip
                    let bar_rect = RectF::new(gx + 14.0, 2.0, (gw - 28.0).max(12.0), 2.5);
                    let bar_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.0),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.5,
                            color: rgb_a(c1, 0.85),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(bbr) = self.create_linear_brush(
                        pt(bar_rect.x, 2.0),
                        pt(bar_rect.right(), 2.0),
                        &bar_stops,
                    ) {
                        self.d2d_ctx
                            .FillRoundedRectangle(&rounded_rect(bar_rect, 1.25), &bbr);
                    }
                    // Geometric Arctic ice-crystal / snowflake prism in bottom-right corner
                    let scx = gx + gw - 24.0;
                    let scy = gh - 20.0;
                    let sbr = self.brush(rgb_a(c1, 0.13));
                    let hex_r = 6.5f32;
                    for i in 0..6 {
                        let a = i as f32 * (PI / 3.0);
                        let a2 = (i + 1) as f32 * (PI / 3.0);
                        self.d2d_ctx.DrawLine(
                            pt(scx, scy),
                            pt(scx + a.cos() * 15.0, scy + a.sin() * 15.0),
                            sbr,
                            1.0,
                            None,
                        );
                        // Tiny V-branches halfway along spoke
                        let mx = scx + a.cos() * 8.5;
                        let my = scy + a.sin() * 8.5;
                        for off in [-0.55f32, 0.55f32] {
                            let ba = a + off;
                            self.d2d_ctx.DrawLine(
                                pt(mx, my),
                                pt(mx + ba.cos() * 4.5, my + ba.sin() * 4.5),
                                sbr,
                                0.85,
                                None,
                            );
                        }
                        // Inner hexagon ring
                        self.d2d_ctx.DrawLine(
                            pt(scx + a.cos() * hex_r, scy + a.sin() * hex_r),
                            pt(scx + a2.cos() * hex_r, scy + a2.sin() * hex_r),
                            sbr,
                            0.85,
                            None,
                        );
                    }
                    // Architectural inner frost frame + tiny corner notch ticks
                    let ins = 5.0f32;
                    let ifr = RectF::new(gx + ins, ins, (gw - ins * 2.0).max(8.0), (gh - ins * 2.0).max(8.0));
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(ifr, (outer_rr.radiusX - 3.5).max(2.0)),
                        self.brush(rgb_a(c1, 0.20)),
                        0.9,
                        None,
                    );
                    let nbr = self.brush(rgb_a(c1, 0.45));
                    for (nx, ny, sx, sy) in [
                        (ifr.x, ifr.y, 1.0, 1.0),
                        (ifr.right(), ifr.y, -1.0, 1.0),
                        (ifr.x, ifr.bottom(), 1.0, -1.0),
                        (ifr.right(), ifr.bottom(), -1.0, -1.0),
                    ] {
                        self.d2d_ctx.DrawLine(pt(nx, ny), pt(nx + sx * 4.0, ny), nbr, 1.1, None);
                        self.d2d_ctx.DrawLine(pt(nx, ny), pt(nx, ny + sy * 4.0), nbr, 1.1, None);
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        // Recessed Polar-Night Row 1 data slab with frost left bar
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 5.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.18, 0.20, 0.25, 0.62 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.26 * va)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 4.0, 2.5, plaque.h - 8.0)),
                            self.brush(rgb_a(c1, 0.90 * va)),
                        );
                        // Frosted Row 3 console tray
                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let drr = rounded_rect(dock, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.16, 0.19, 0.24, 0.56 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c1, 0.24 * va)),
                            0.9,
                            None,
                        );
                    }
                }
                BgStyle::CyberHud => {
                    // Deep neon gradient + subtle CRT/HUD scanlines
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.24 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.5,
                            color: rgb_a(c2, 0.08 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.26 * ts),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Subtle horizontal scanlines (4px pitch)
                    let scan_br = self.brush(rgba(0.65, 0.78, 1.0, 0.045));
                    let mut sy = 3.0f32;
                    while sy < gh {
                        self.d2d_ctx
                            .DrawLine(pt(gx, sy), pt(gx + gw, sy), scan_br, 1.0, None);
                        sy += 4.0;
                    }
                    // Top technical telemetry scale ticks
                    let tick_br = self.brush(rgb_a(c1, 0.42));
                    let mut tx = gx + 18.0;
                    while tx < gx + gw - 16.0 {
                        self.d2d_ctx.DrawLine(pt(tx, 2.0), pt(tx, 4.0), tick_br, 1.0, None);
                        tx += 12.0;
                    }
                    // Subtle neon PCB circuit traces on right side
                    let pcb1 = self.brush(rgb_a(c1, 0.18));
                    let pcb2 = self.brush(rgb_a(c2, 0.16));
                    let rx = gx + gw;
                    self.d2d_ctx.DrawLine(pt(rx - 44.0, 12.0), pt(rx - 22.0, 12.0), pcb1, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(rx - 22.0, 12.0), pt(rx - 14.0, 20.0), pcb1, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(rx - 14.0, 20.0), pt(rx - 14.0, (gh * 0.48).max(24.0)), pcb1, 1.0, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rx - 44.0, 12.0), radiusX: 2.0, radiusY: 2.0 }, pcb1);
                    self.d2d_ctx.DrawLine(pt(rx - 52.0, gh - 12.0), pt(rx - 26.0, gh - 12.0), pcb2, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(rx - 26.0, gh - 12.0), pt(rx - 18.0, gh - 20.0), pcb2, 1.0, None);
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(rx - 52.0, gh - 12.0), radiusX: 2.0, radiusY: 2.0 }, pcb2);
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        // Cyberdeck terminal display framing Row 1
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.04, 0.05, 0.11, 0.72 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.52 * va)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.right() - 14.0, plaque.y + 4.0, 10.0, 2.0)),
                            self.brush(rgb_a(c2, 0.90 * va)),
                        );
                        // Chamfered tech-deck dock framing Row 3
                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let drr = rounded_rect(dock, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.04, 0.05, 0.10, 0.72 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c2, 0.38 * va)),
                            1.0,
                            None,
                        );
                        let tbr = self.brush(rgb_a(c1, 0.75 * va));
                        self.d2d_ctx.DrawLine(pt(dock.x + 2.0, dock.y + 2.0), pt(dock.x + 8.0, dock.y + 2.0), tbr, 1.2, None);
                        self.d2d_ctx.DrawLine(pt(dock.right() - 8.0, dock.bottom() - 2.0), pt(dock.right() - 2.0, dock.bottom() - 2.0), tbr, 1.2, None);
                    }
                }
                BgStyle::Horizon => {
                    // Warm vertical twilight gradient + glowing top sun arc
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.34 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c1.lerp(c2, 0.5), 0.14 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.26 * ts),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let sun_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, 0.42 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c1, 0.18 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(sun) = self.create_radial_brush(
                        pt(gx + gw * 0.5, 0.0),
                        gw * 0.55,
                        gh * 0.65,
                        &sun_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &sun);
                    }
                    // Iconic sliced retro synthwave sun on right side
                    let scx = gx + gw * 0.80;
                    let scy = gh * 0.42;
                    let sr = 24.0f32.min(gh * 0.38);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(scx, scy), radiusX: sr, radiusY: sr },
                        self.brush(rgb_a(c2, 0.24)),
                    );
                    let slice_br = self.brush(rgb_a(pal.base_rgb, 0.78));
                    for (i, sh) in [1.4f32, 2.0, 2.6, 3.2].into_iter().enumerate() {
                        let sy = scy + sr * (0.14 + i as f32 * 0.21);
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(scx - sr - 1.0, sy, sr * 2.0 + 2.0, sh)),
                            slice_br,
                        );
                    }
                    // Perspective neon horizon grid along bottom strip
                    let grid_h = if ui.expand_t > 0.25 { 22.0 } else { 10.0 };
                    let gy0 = (gh - grid_h).max(gh * 0.5);
                    let hbr = self.brush(rgb_a(c1, 0.30));
                    let rbr = self.brush(rgb_a(c1, 0.12));
                    self.d2d_ctx.DrawLine(pt(gx, gy0), pt(gx + gw, gy0), hbr, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(gx, gy0 + grid_h * 0.38), pt(gx + gw, gy0 + grid_h * 0.38), rbr, 0.8, None);
                    self.d2d_ctx.DrawLine(pt(gx, gy0 + grid_h * 0.72), pt(gx + gw, gy0 + grid_h * 0.72), rbr, 0.8, None);
                    for i in -3..=3 {
                        let top_x = gx + gw * 0.5 + i as f32 * (gw * 0.08);
                        let bot_x = gx + gw * 0.5 + i as f32 * (gw * 0.20);
                        self.d2d_ctx.DrawLine(pt(top_x, gy0), pt(bot_x, gh), rbr, 0.8, None);
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 10.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.14, 0.07, 0.11, 0.56 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.38 * va)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::Stealth => {
                    // Pure OLED pitch-black: zero aurora, only ultra-subtle adaptive whisper if enabled
                    if tint_on {
                        let whisper = [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: rgb_a(c1, 0.08),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgb_a(c2, 0.0),
                            },
                        ];
                        if let Ok(rad) = self.create_radial_brush(
                            pt(gx + 36.0, 32.0),
                            90.0,
                            80.0,
                            &whisper,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                        }
                    }
                    // Precision monochrome hairline frame + 4 corner registration crosshairs (+)
                    let ins = 5.0f32;
                    let ifr = RectF::new(gx + ins, ins, (gw - ins * 2.0).max(8.0), (gh - ins * 2.0).max(8.0));
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(ifr, (outer_rr.radiusX - 3.0).max(2.0)),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.10)),
                        0.8,
                        None,
                    );
                    let cbr = self.brush(rgba(1.0, 1.0, 1.0, 0.36));
                    let cl = 3.2f32;
                    for (px, py) in [(ifr.x, ifr.y), (ifr.right(), ifr.y), (ifr.x, ifr.bottom()), (ifr.right(), ifr.bottom())] {
                        self.d2d_ctx.DrawLine(pt(px - cl, py), pt(px + cl, py), cbr, 0.85, None);
                        self.d2d_ctx.DrawLine(pt(px, py - cl), pt(px, py + cl), cbr, 0.85, None);
                    }
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(plaque, 4.0),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.14 * va)),
                            0.85,
                            None,
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 7.0, plaque.y + 7.0), radiusX: 1.5, radiusY: 1.5 },
                            self.brush(rgba(1.0, 1.0, 1.0, 0.90 * va)),
                        );
                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        self.d2d_ctx.DrawRoundedRectangle(
                            &rounded_rect(dock, 4.0),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.12 * va)),
                            0.85,
                            None,
                        );
                    }
                }
                BgStyle::HyperOs => {
                    // Xiaomi HyperOS frosted graphite + warm Mi Orange ambient glow
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.24 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.45,
                            color: rgb_a(c2, 0.08 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.055, 0.07, 0.25),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx + gw, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let glow_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.30 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(rad) = self.create_radial_brush(
                        pt(gx + 46.0, 32.0),
                        130.0,
                        100.0,
                        &glow_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &rad);
                    }
                    // HyperOS Control Center pill-dock framing the bottom playback row
                    if ui.expand_t > 0.20 {
                        let da = smoothstep(0.20, 0.90, ui.expand_t);
                        let dock = RectF::new(card_ox + 9.0, 114.0, CARD_W - 18.0, 52.0);
                        let dock_rr = rounded_rect(dock, 22.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &dock_rr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.065 * da)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &dock_rr,
                            self.brush(rgb_a(c1, 0.22 * da)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::VintageDeck => {
                    // Warm espresso/walnut brushed Hi-Fi faceplate gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.16 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.5,
                            color: rgb_a(c2, 0.08 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.03, 0.02, 0.42),
                        },
                    ];
                    if let Ok(lin) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops)
                    {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Subtle horizontal brushed-metal texture lines
                    let brush_line = self.brush(rgba(0.95, 0.80, 0.55, 0.04));
                    let mut sy = 4.0f32;
                    while sy < gh {
                        self.d2d_ctx
                            .DrawLine(pt(gx, sy), pt(gx + gw, sy), brush_line, 1.0, None);
                        sy += 5.0;
                    }
                    // Recessed warm-amber VFD display window behind title/artist when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let vfd = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let vfd_rr = rounded_rect(vfd, 4.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &vfd_rr,
                            self.brush(rgba(0.06, 0.045, 0.03, 0.62 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &vfd_rr,
                            self.brush(rgb_a(c1, 0.38 * va)),
                            1.0,
                            None,
                        );
                    }
                    // 4 Brass corner rivets / screws
                    let inset = 7.0f32;
                    let screw_pts = [
                        (gx + inset, inset),
                        (gx + gw - inset, inset),
                        (gx + inset, gh - inset),
                        (gx + gw - inset, gh - inset),
                    ];
                    for (sx, sy) in screw_pts {
                        let ell = D2D1_ELLIPSE {
                            point: pt(sx, sy),
                            radiusX: 2.5,
                            radiusY: 2.5,
                        };
                        self.d2d_ctx
                            .FillEllipse(&ell, self.brush(rgba(0.76, 0.58, 0.30, 0.65)));
                        self.d2d_ctx
                            .DrawEllipse(&ell, self.brush(rgba(0.20, 0.14, 0.08, 0.85)), 0.7, None);
                        self.d2d_ctx.DrawLine(
                            pt(sx - 1.5, sy - 1.2),
                            pt(sx + 1.5, sy + 1.2),
                            self.brush(rgba(0.16, 0.10, 0.06, 0.85)),
                            0.75,
                            None,
                        );
                    }
                }
                BgStyle::AeroGlass => {
                    // Windows 7 Frutiger Aero sky-glass vertical gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.26 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.48,
                            color: rgb_a(c2, 0.18 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.16, 0.26, 0.20),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }

                    // Classic Windows 7 diagonal translucent Aero light streaks
                    self.d2d_ctx.DrawLine(
                        pt(gx + gw * 0.15, -10.0),
                        pt(gx + gw * 0.45, gh + 10.0),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.085)),
                        26.0,
                        None,
                    );
                    self.d2d_ctx.DrawLine(
                        pt(gx + gw * 0.58, -10.0),
                        pt(gx + gw * 0.82, gh + 10.0),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.06)),
                        14.0,
                        None,
                    );

                    // Iconic upper-half white specular gloss reflection
                    let gloss_h = (gh * 0.46).max(1.0);
                    let gloss_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(1.0, 1.0, 1.0, 0.22),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(1.0, 1.0, 1.0, 0.04),
                        },
                    ];
                    if let Ok(gl) =
                        self.create_linear_brush(pt(gx, 0.0), pt(gx, gloss_h), &gloss_stops)
                    {
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(gx, 0.0, gw, gloss_h)), &gl);
                    }
                    // Subtle glass horizon reflection line
                    self.d2d_ctx.DrawLine(
                        pt(gx, gloss_h),
                        pt(gx + gw, gloss_h),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.14)),
                        0.8,
                        None,
                    );
                }
                BgStyle::WhatsApp => {
                    // Subtle dark WhatsApp chat-teal gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.0, 0.36, 0.29, 0.28 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.04, 0.08, 0.10, 0.35),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Faint WhatsApp chat-wallpaper micro-dot pattern (staggered 16px grid)
                    let dot_br = self.brush(rgba(0.91, 0.95, 0.94, 0.045));
                    let mut row = 0i32;
                    let mut sy = 8.0f32;
                    while sy < gh {
                        let off = if row % 2 == 1 { 8.0 } else { 0.0 };
                        let mut sx = gx + 8.0 + off;
                        while sx < gx + gw {
                            let d = D2D1_ELLIPSE {
                                point: pt(sx, sy),
                                radiusX: 1.0,
                                radiusY: 1.0,
                            };
                            self.d2d_ctx.FillEllipse(&d, dot_br);
                            sx += 16.0;
                        }
                        sy += 16.0;
                        row += 1;
                    }
                    // Outgoing WhatsApp voice-note bubble framing Row 1 & Row 2 when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let bubble = RectF::new(card_ox + 8.0, 7.0, CARD_W - 16.0, 106.0);
                        let brr = rounded_rect(bubble, 12.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &brr,
                            self.brush(rgba(0.0, 0.36, 0.29, 0.40 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &brr,
                            self.brush(rgb_a(c1, 0.24 * ba)),
                            1.0,
                            None,
                        );
                        // Iconic WhatsApp blue double checkmarks (✓✓) next to total timestamp
                        let chk_br = self.brush(rgb_a(c2, 0.95 * ba));
                        let bx = card_ox + 252.0;
                        let by = 102.0;
                        // First check
                        self.d2d_ctx.DrawLine(
                            pt(bx, by),
                            pt(bx + 2.4, by + 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(bx + 2.4, by + 2.6),
                            pt(bx + 6.8, by - 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                        // Second check (shifted +4.2px)
                        self.d2d_ctx.DrawLine(
                            pt(bx + 4.2, by),
                            pt(bx + 6.6, by + 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(bx + 6.6, by + 2.6),
                            pt(bx + 11.0, by - 2.6),
                            chk_br,
                            1.25,
                            Some(&self.round_stroke),
                        );
                    }
                }
                BgStyle::YtMusic => {
                    // Dark studio YouTube Music vertical gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.14, 0.03, 0.06, 0.34 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.03, 0.03, 0.04, 0.48),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Radial crimson glow behind album art
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c1, 0.26 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c1, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 44.0, 38.0),
                        110.0,
                        90.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Iconic YouTube Music Red Play-Disc watermark on right background
                    let dcx = gx + gw - 28.0;
                    let dcy = gh * 0.56;
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(dcx, dcy), radiusX: 22.0, radiusY: 22.0 },
                        self.brush(rgb_a(c1, 0.11)),
                    );
                    self.d2d_ctx.DrawEllipse(
                        &D2D1_ELLIPSE { point: pt(dcx, dcy), radiusX: 14.0, radiusY: 14.0 },
                        self.brush(rgba(1.0, 1.0, 1.0, 0.12)),
                        1.0,
                        None,
                    );
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(dcx - 3.5, dcy - 5.2),
                        pt(dcx + 5.8, dcy),
                        pt(dcx - 3.5, dcy + 5.2),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.16)),
                    );
                    // Crisp 2.0px YouTube Red top hairline bar
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx + 14.0, 1.0, (gw - 28.0).max(12.0), 2.0)),
                        self.brush(rgb_a(c1, 0.88)),
                    );
                    // Dark charcoal bottom player bar + Now Playing Row 1 capsule when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.08, 0.08, 0.09, 0.68 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.12 * ba)),
                            0.95,
                            None,
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.right() - 15.0, plaque.y + 5.0, 10.0, 2.5), 1.25),
                            self.brush(rgb_a(c1, 0.90 * ba)),
                        );

                        let bar = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let brr = rounded_rect(bar, 10.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &brr,
                            self.brush(rgba(0.10, 0.10, 0.11, 0.72 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &brr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.12 * ba)),
                            1.0,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(bar.x + 12.0, bar.y, bar.w - 24.0, 1.3)),
                            self.brush(rgb_a(c1, 0.42 * ba)),
                        );
                    }
                }
                BgStyle::SilverFiligree => {
                    // Midnight-silver vertical gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.18, 0.22, 0.30, 0.36 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.06, 0.10, 0.46),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Warm golden gaslamp glow behind artwork
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, 0.22 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 44.0, 38.0),
                        105.0,
                        85.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Interlocking animated Victorian clockwork gears (counter-rotating with tooth mesh)
                    let gear_br = self.brush(rgba(0.86, 0.90, 0.96, 0.105));
                    let gear_g_br = self.brush(rgb_a(c2, 0.125));
                    let phase0 = anim_t * 0.45;
                    let gears = [
                        (gx + gw - 26.0, gh - 20.0, 18.0f32, 10usize, phase0, gear_br),
                        (gx + gw - 52.0, gh - 10.0, 12.0f32, 8usize, -phase0 * (10.0 / 8.0) + 0.39, gear_g_br),
                        (gx + gw - 14.0, gh - 46.0, 7.5f32, 6usize, -phase0 * (10.0 / 6.0) + 0.26, gear_g_br),
                    ];
                    for (gcx, gcy, gr, teeth, phase, gbr) in gears {
                        let ring = D2D1_ELLIPSE { point: pt(gcx, gcy), radiusX: gr, radiusY: gr };
                        self.d2d_ctx.DrawEllipse(&ring, gbr, 2.0, None);
                        let inner_r = gr * 0.56;
                        let iring = D2D1_ELLIPSE { point: pt(gcx, gcy), radiusX: inner_r, radiusY: inner_r };
                        self.d2d_ctx.DrawEllipse(&iring, gbr, 1.0, None);
                        let hub = D2D1_ELLIPSE { point: pt(gcx, gcy), radiusX: gr * 0.20, radiusY: gr * 0.20 };
                        self.d2d_ctx.FillEllipse(&hub, gbr);
                        for t in 0..teeth {
                            let a = phase + t as f32 * (2.0 * PI / teeth as f32);
                            self.d2d_ctx.DrawLine(
                                pt(gcx + a.cos() * (gr - 1.0), gcy + a.sin() * (gr - 1.0)),
                                pt(gcx + a.cos() * (gr + 3.2), gcy + a.sin() * (gr + 3.2)),
                                gbr,
                                2.2,
                                None,
                            );
                        }
                        for sp in 0..4 {
                            let a = phase + sp as f32 * (PI * 0.5);
                            self.d2d_ctx.DrawLine(
                                pt(gcx + a.cos() * (gr * 0.20), gcy + a.sin() * (gr * 0.20)),
                                pt(gcx + a.cos() * (gr - 1.0), gcy + a.sin() * (gr - 1.0)),
                                gbr,
                                1.0,
                                None,
                            );
                        }
                    }
                    // Double baroque filigree border
                    let inset = 4.5f32;
                    let inner = RectF::new(
                        gx + inset,
                        inset,
                        (gw - inset * 2.0).max(8.0),
                        (gh - inset * 2.0).max(8.0),
                    );
                    let irr = rounded_rect(inner, (outer_rr.radiusX - 3.5).max(3.0));
                    self.d2d_ctx.DrawRoundedRectangle(
                        &irr,
                        self.brush(rgba(0.86, 0.90, 0.96, 0.30)),
                        0.95,
                        None,
                    );
                    if gh >= 90.0 {
                        let ins2 = 7.5f32;
                        let inner2 = RectF::new(
                            gx + ins2,
                            ins2,
                            (gw - ins2 * 2.0).max(8.0),
                            (gh - ins2 * 2.0).max(8.0),
                        );
                        let irr2 = rounded_rect(inner2, (outer_rr.radiusX - 5.5).max(2.0));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &irr2,
                            self.brush(rgb_a(c2, 0.24)),
                            0.8,
                            None,
                        );
                    }
                    // Top center Victorian crest flourish (diamond + tapering silver wings)
                    let mcx = gx + gw * 0.5;
                    let mcy = 4.5f32;
                    let wing_br = self.brush(rgba(0.88, 0.92, 0.98, 0.48));
                    let crest_br = self.brush(rgb_a(c2, 0.86));
                    self.d2d_ctx.DrawLine(pt(mcx - 18.0, mcy), pt(mcx - 5.0, mcy), wing_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(mcx + 5.0, mcy), pt(mcx + 18.0, mcy), wing_br, 1.0, None);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, mcy - 2.6), pt(mcx + 3.4, mcy), pt(mcx, mcy + 2.6), crest_br);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, mcy - 2.6), pt(mcx, mcy + 2.6), pt(mcx - 3.4, mcy), crest_br);
                    // Ornate 4-corner Victorian rosettes
                    if gh >= 44.0 {
                        let dbr = self.brush(rgb_a(c2, 0.82));
                        let pbr = self.brush(rgba(0.95, 0.97, 1.0, 0.90));
                        let dr = 3.2f32;
                        let corners = [
                            (inner.x + 2.5, inner.y + 2.5, 1.0, 1.0),
                            (inner.right() - 2.5, inner.y + 2.5, -1.0, 1.0),
                            (inner.x + 2.5, inner.bottom() - 2.5, 1.0, -1.0),
                            (inner.right() - 2.5, inner.bottom() - 2.5, -1.0, -1.0),
                        ];
                        for (dx, dy, sx, sy) in corners {
                            self.d2d_ctx.DrawLine(pt(dx, dy - dr), pt(dx + dr, dy), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx + dr, dy), pt(dx, dy + dr), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx, dy + dr), pt(dx - dr, dy), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx - dr, dy), pt(dx, dy - dr), dbr, 1.0, None);
                            self.d2d_ctx.DrawLine(pt(dx + sx * dr, dy + sy * dr), pt(dx + sx * (dr + 3.2), dy + sy * (dr + 3.2)), dbr, 0.85, None);
                            let pearl = D2D1_ELLIPSE { point: pt(dx, dy), radiusX: 1.0, radiusY: 1.0 };
                            self.d2d_ctx.FillEllipse(&pearl, pbr);
                        }
                    }
                    // Case-file velvet nameplate plaque framing Row 1 when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.05, 0.07, 0.13, 0.62 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.86, 0.90, 0.96, 0.36 * va)),
                            0.95,
                            None,
                        );
                        let gdbr = self.brush(rgb_a(c2, 0.85 * va));
                        let py_mid = plaque.y + plaque.h * 0.5;
                        for px in [plaque.x, plaque.right()] {
                            self.fill_triangle(&self.d2d_ctx, pt(px, py_mid - 2.4), pt(px + 2.4, py_mid), pt(px, py_mid + 2.4), gdbr);
                            self.fill_triangle(&self.d2d_ctx, pt(px, py_mid - 2.4), pt(px, py_mid + 2.4), pt(px - 2.4, py_mid), gdbr);
                        }
                    }
                }
                BgStyle::ZzzStreet => {
                    // Asphalt dark gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.14, 0.14, 0.15, 0.34),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.05, 0.06, 0.48),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Subtle CRT horizontal scanlines every 4px
                    let scan_br = self.brush(rgba(1.0, 1.0, 1.0, 0.028));
                    let mut sy = 4.0f32;
                    while sy < gh {
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(gx + 2.0, sy, (gw - 4.0).max(2.0), 1.0)),
                            scan_br,
                        );
                        sy += 4.0;
                    }
                    // Bold top caution-tape banner (black strip + slanted acid-lime hazard stripes + orange line)
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx, 0.0, gw, 6.0)),
                        self.brush(rgba(0.03, 0.03, 0.04, 0.90)),
                    );
                    let tape_br = self.brush(rgb_a(c1, 0.82));
                    let mut tx = gx - 4.0;
                    while tx < gx + gw + 6.0 {
                        self.d2d_ctx.DrawLine(pt(tx + 4.0, 0.0), pt(tx, 6.0), tape_br, 3.6, None);
                        tx += 11.0;
                    }
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx, 6.0, gw, 1.5)),
                        self.brush(rgb_a(c2, 0.92)),
                    );
                    // 4 industrial corner bolts
                    let bolt_in = 7.5f32;
                    let bolts = [
                        (gx + bolt_in, 10.0),
                        (gx + gw - bolt_in, 10.0),
                        (gx + bolt_in, gh - bolt_in),
                        (gx + gw - bolt_in, gh - bolt_in),
                    ];
                    let bolt_br = self.brush(rgba(0.18, 0.19, 0.21, 0.92));
                    let dot_br = self.brush(rgb_a(c1, 0.92));
                    for (bx, by) in bolts {
                        let b = D2D1_ELLIPSE { point: pt(bx, by), radiusX: 2.4, radiusY: 2.4 };
                        self.d2d_ctx.FillEllipse(&b, bolt_br);
                        let d = D2D1_ELLIPSE { point: pt(bx, by), radiusX: 1.0, radiusY: 1.0 };
                        self.d2d_ctx.FillEllipse(&d, dot_br);
                    }
                    // Recessed CRT monitor screen framing Row 1 & street-punk bottom control deck when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let crt = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let crr = rounded_rect(crt, 5.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &crr,
                            self.brush(rgba(0.03, 0.03, 0.04, 0.80 * ba)),
                        );
                        // Faint inner phosphor top sheen
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(crt.x + 1.5, crt.y + 1.5, crt.w - 3.0, 12.0), 3.5),
                            self.brush(rgba(0.85, 0.98, 0.0, 0.06 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &crr,
                            self.brush(rgb_a(c1, 0.78 * ba)),
                            1.4,
                            None,
                        );
                        // Glowing orange REC status dot top-right of CRT screen
                        let rec = D2D1_ELLIPSE { point: pt(crt.right() - 7.0, crt.y + 7.0), radiusX: 2.0, radiusY: 2.0 };
                        self.d2d_ctx.FillEllipse(&rec, self.brush(rgb_a(c2, 0.96 * ba)));

                        let bar = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let brr = rounded_rect(bar, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &brr,
                            self.brush(rgba(0.09, 0.09, 0.10, 0.86 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &brr,
                            self.brush(rgb_a(c1, 0.68 * ba)),
                            1.5,
                            None,
                        );
                        // 3 bold slanted orange chevron slashes (///) near bottom-right
                        let sl_br = self.brush(rgb_a(c2, 0.85 * ba));
                        for i in 0..3 {
                            let sx = bar.right() - 28.0 + i as f32 * 7.5;
                            self.d2d_ctx.DrawLine(
                                pt(sx + 4.0, bar.bottom() - 12.0),
                                pt(sx, bar.bottom() - 3.0),
                                sl_br,
                                2.4,
                                None,
                            );
                        }
                    }
                }
                BgStyle::AstralExpress => {
                    // Deep nebula vertical gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.08, 0.14, 0.28, 0.42 * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.03, 0.05, 0.12, 0.50),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Cyan/gold radial warp glow behind artwork
                    let spot_stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgb_a(c2, 0.24 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 0.55,
                            color: rgb_a(c1, 0.12 * breath * ts),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgb_a(c2, 0.0),
                        },
                    ];
                    if let Ok(spot) = self.create_radial_brush(
                        pt(gx + 52.0, 36.0),
                        120.0,
                        95.0,
                        &spot_stops,
                    ) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Sweeping celestial astrolabe orbit arcs
                    let gold_arc = D2D1_ELLIPSE {
                        point: pt(gx + gw * 0.82, gh * 0.35),
                        radiusX: gw * 0.48,
                        radiusY: gh * 0.85,
                    };
                    self.d2d_ctx.DrawEllipse(&gold_arc, self.brush(rgb_a(c1, 0.18)), 1.0, None);
                    let cyan_arc = D2D1_ELLIPSE {
                        point: pt(gx + gw * 0.68, gh * 0.88),
                        radiusX: gw * 0.55,
                        radiusY: gh * 0.72,
                    };
                    self.d2d_ctx.DrawEllipse(&cyan_arc, self.brush(rgb_a(c2, 0.15)), 0.9, None);
                    // Glowing golden orbital bead orbiting smoothly along the gold arc
                    let bead_a = -2.2f32 + anim_t * 0.38;
                    let bead_pt = pt(
                        gold_arc.point.x + bead_a.cos() * gold_arc.radiusX,
                        gold_arc.point.y + bead_a.sin() * gold_arc.radiusY,
                    );
                    let bead_halo = D2D1_ELLIPSE { point: bead_pt, radiusX: 4.5, radiusY: 4.5 };
                    self.d2d_ctx.FillEllipse(&bead_halo, self.brush(rgb_a(c1, 0.24)));
                    let bead = D2D1_ELLIPSE {
                        point: bead_pt,
                        radiusX: 2.0,
                        radiusY: 2.0,
                    };
                    self.d2d_ctx.FillEllipse(&bead, self.brush(rgb_a(c1, 0.96)));
                    // Constellation network in upper-right sky
                    let nodes = [
                        pt(gx + gw * 0.64, (gh * 0.22).max(8.0)),
                        pt(gx + gw * 0.72, (gh * 0.14).max(6.0)),
                        pt(gx + gw * 0.81, (gh * 0.26).max(10.0)),
                        pt(gx + gw * 0.88, (gh * 0.18).max(7.0)),
                        pt(gx + gw * 0.93, (gh * 0.34).max(13.0)),
                    ];
                    let net_br = self.brush(rgb_a(c2, 0.18));
                    for w in nodes.windows(2) {
                        self.d2d_ctx.DrawLine(w[0], w[1], net_br, 0.7, None);
                    }
                    let star_br = self.brush(rgba(0.96, 0.98, 1.0, 0.55));
                    for n in nodes {
                        let d = D2D1_ELLIPSE { point: n, radiusX: 1.2, radiusY: 1.2 };
                        self.d2d_ctx.FillEllipse(&d, star_br);
                    }
                    // 3 sleek twinkling 4-point tapered Honkai starbursts (✦)
                    let sparkles = [
                        (gx + gw * 0.74, 18.0f32.min(gh * 0.34), 5.2f32, c1, 0.0f32),
                        (gx + gw * 0.89, 26.0f32.min(gh * 0.62), 4.0f32, c2, 2.1f32),
                        (gx + gw * 0.60, (gh - 20.0).max(12.0), 3.6f32, c1, 4.2f32),
                    ];
                    for (sx, sy, base_len, col, ph) in sparkles {
                        let pulse = 0.78 + 0.40 * (0.5 + 0.5 * (anim_t * 2.2 + ph).sin());
                        let len = base_len * pulse;
                        let sbr = self.brush(rgb_a(col, 0.62 + 0.32 * pulse * 0.8));
                        let tw = len * 0.24;
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx + tw, sy), pt(sx, sy + len), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx, sy + len), pt(sx - tw, sy), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx, sy - tw), pt(sx + len, sy), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx + len, sy), pt(sx, sy + tw), sbr);
                        let core = D2D1_ELLIPSE { point: pt(sx, sy), radiusX: 1.2 * pulse, radiusY: 1.2 * pulse };
                        self.d2d_ctx.FillEllipse(&core, self.brush(rgba(1.0, 0.98, 0.92, 0.95)));
                    }
                    // Astral Express golden ticket rails with diamond end nodes
                    let trim_br = self.brush(rgb_a(c1, 0.48));
                    let rail_l = gx + 16.0;
                    let rail_r = (gx + gw - 16.0).max(rail_l + 8.0);
                    for ry in [2.0f32, gh - 2.5] {
                        self.d2d_ctx.DrawLine(pt(rail_l, ry), pt(rail_r, ry), trim_br, 1.1, None);
                        for rx in [rail_l, rail_r] {
                            self.fill_triangle(&self.d2d_ctx, pt(rx, ry - 2.0), pt(rx + 2.0, ry), pt(rx, ry + 2.0), trim_br);
                            self.fill_triangle(&self.d2d_ctx, pt(rx, ry - 2.0), pt(rx, ry + 2.0), pt(rx - 2.0, ry), trim_br);
                        }
                    }
                    // Golden boarding-pass ticket display plaque + Starlight cabin console dock when expanded
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.04, 0.07, 0.16, 0.66 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.46 * va)),
                            1.0,
                            None,
                        );
                        // Crimson Astral Express livery bar on left edge of ticket
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 5.0, 2.5, plaque.h - 10.0)),
                            self.brush(rgba(0.85, 0.23, 0.31, 0.92 * va)),
                        );
                        // Semicircular boarding-pass ticket punch notches on left/right mid-edges
                        let notch_y = plaque.y + plaque.h * 0.5;
                        for nx in [plaque.x, plaque.right()] {
                            let nell = D2D1_ELLIPSE { point: pt(nx, notch_y), radiusX: 3.4, radiusY: 3.4 };
                            self.d2d_ctx.FillEllipse(&nell, self.brush(rgba(0.04, 0.06, 0.14, 0.92 * va)));
                            self.d2d_ctx.DrawEllipse(&nell, self.brush(rgb_a(c1, 0.48 * va)), 0.9, None);
                        }
                        let ct_br = self.brush(rgb_a(c2, 0.58 * va));
                        let cl = 5.0f32;
                        self.d2d_ctx.DrawLine(pt(plaque.x + 2.0, plaque.y + 2.0), pt(plaque.x + 2.0 + cl, plaque.y + 2.0), ct_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(plaque.x + 2.0, plaque.y + 2.0), pt(plaque.x + 2.0, plaque.y + 2.0 + cl), ct_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(plaque.right() - 2.0, plaque.bottom() - 2.0), pt(plaque.right() - 2.0 - cl, plaque.bottom() - 2.0), ct_br, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(plaque.right() - 2.0, plaque.bottom() - 2.0), pt(plaque.right() - 2.0, plaque.bottom() - 2.0 - cl), ct_br, 1.0, None);
                        // Tiny golden 4-point star top-right of plaque
                        let sx = plaque.right() - 8.0;
                        let sy = plaque.y + 8.0;
                        let sl = 3.6f32;
                        let stbr = self.brush(rgb_a(c1, 0.90 * va));
                        self.d2d_ctx.DrawLine(pt(sx - sl, sy), pt(sx + sl, sy), stbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(sx, sy - sl), pt(sx, sy + sl), stbr, 1.0, None);

                        // Starlight cabin console dock framing Row 3
                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let drr = rounded_rect(dock, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.05, 0.08, 0.19, 0.68 * va)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &drr,
                            self.brush(rgb_a(c1, 0.30 * va)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(dock.x + 10.0, dock.y + 0.8),
                            pt(dock.right() - 10.0, dock.y + 0.8),
                            self.brush(rgb_a(c2, 0.42 * va)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::DiscordClient => {
                    // Subtle slate top-to-bottom fill
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.20, 0.21, 0.23, 0.22),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.12, 0.12, 0.13, 0.34),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Authentic darker #1E1F22 left server rail + active-server pill indicator
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(gx, 0.0, 7.5, gh)),
                        self.brush(rgba(0.118, 0.122, 0.133, 0.85)),
                    );
                    let ind_h = (gh * 0.50).min(34.0).max(12.0);
                    let ind_y = (gh - ind_h) * 0.5;
                    let ind_rr = rounded_rect(RectF::new(gx + 1.5, ind_y, 3.5, ind_h), 1.75);
                    self.d2d_ctx
                        .FillRoundedRectangle(&ind_rr, self.brush(rgba(0.95, 0.96, 0.98, 0.92)));
                    // Discord Rich Presence embed + #1E1F22 bottom user-control dock when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.137, 0.141, 0.157, 0.84 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgba(1.0, 1.0, 1.0, 0.08 * ba)),
                            0.9,
                            None,
                        );
                        // Bold Discord Online-Green (#23A55A) vertical embed bar on left inner edge
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(plaque.x + 1.0, plaque.y + 3.0, 3.0, plaque.h - 6.0), 1.5),
                            self.brush(rgb_a(c2, 0.96 * ba)),
                        );
                        // 3 subtle green voice-activity dots top-right
                        let vbr = self.brush(rgb_a(c2, 0.86 * ba));
                        for i in 0..3 {
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(plaque.right() - 16.0 + i as f32 * 4.5, plaque.y + 7.5), radiusX: 1.4, radiusY: 1.4 },
                                vbr,
                            );
                        }

                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let drr = rounded_rect(dock, 8.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &drr,
                            self.brush(rgba(0.118, 0.122, 0.133, 0.84 * ba)),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(dock.x + 10.0, dock.y, 64.0, 1.5)),
                            self.brush(rgb_a(c2, 0.55 * ba)),
                        );
                    }
                }
                BgStyle::MinecraftGui => {
                    // Deepslate brick staggered texture below the grass overhang
                    let bw = 16.0f32;
                    let bh = 10.0f32;
                    let b_hi = self.brush(rgba(0.20, 0.20, 0.22, 0.30));
                    let b_lo = self.brush(rgba(0.11, 0.11, 0.13, 0.34));
                    let mortar = self.brush(rgba(0.05, 0.05, 0.06, 0.40));
                    let mut row = 0i32;
                    let mut py = 10.0f32;
                    while py < gh {
                        let off = if row % 2 == 1 { bw * 0.5 } else { 0.0 };
                        let mut px = gx - off;
                        let mut col = 0i32;
                        while px < gx + gw {
                            let x0 = px.max(gx);
                            let x1 = (px + bw - 1.0).min(gx + gw);
                            let y1 = (py + bh - 1.0).min(gh);
                            if x1 > x0 && y1 > py {
                                let br = if (row + col) % 2 == 0 { b_hi } else { b_lo };
                                self.d2d_ctx.FillRectangle(
                                    &d2d_rect(RectF::new(x0, py, x1 - x0, y1 - py)),
                                    br,
                                );
                            }
                            px += bw;
                            col += 1;
                        }
                        self.d2d_ctx.DrawLine(pt(gx, py + bh - 0.5), pt(gx + gw, py + bh - 0.5), mortar, 1.0, None);
                        py += bh;
                        row += 1;
                    }
                    // Embedded subtle pixel ore flecks tucked in bottom-right bricks
                    if gh >= 46.0 && gw >= 120.0 {
                        let diam_br = self.brush(rgba(0.290, 0.929, 0.851, 0.55));
                        let ox = gx + gw - 26.0;
                        let oy = gh - 18.0;
                        for (dx, dy) in [(0.0, 0.0), (3.0, 1.5), (1.0, 3.5)] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(ox + dx, oy + dy, 2.5, 2.5)), diam_br);
                        }
                        let emer_br = self.brush(rgba(0.090, 0.867, 0.384, 0.55));
                        let ex = gx + gw - 44.0;
                        let ey = gh - 12.0;
                        for (dx, dy) in [(0.0, 0.0), (3.0, 2.0)] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(ex + dx, ey + dy, 2.5, 2.5)), emer_br);
                        }
                    }
                    // Stepped pixel-art Grass Block overhang along the top edge (max depth <= 10.5px)
                    let g_main = self.brush(rgba(0.369, 0.616, 0.204, 0.96));
                    let g_dark = self.brush(rgba(0.275, 0.478, 0.145, 0.95));
                    let g_hi = self.brush(rgba(0.475, 0.753, 0.353, 0.92));
                    let dirt = self.brush(rgba(0.24, 0.17, 0.11, 0.85));
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx, 0.0, gw, 4.5)), g_main);
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx, 0.0, gw, 1.5)), g_hi);
                    const OVERHANG: [f32; 10] = [2.5, 5.0, 2.0, 4.0, 6.0, 2.5, 4.5, 1.5, 5.5, 3.0];
                    let col_w = 6.0f32;
                    let mut idx = 0usize;
                    let mut cx_g = gx;
                    while cx_g < gx + gw {
                        let cw = col_w.min(gx + gw - cx_g);
                        let drop = OVERHANG[idx % OVERHANG.len()].min(6.0);
                        let gbr = if idx % 2 == 0 { g_main } else { g_dark };
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(cx_g, 4.5, cw, drop)), gbr);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(cx_g, 4.5 + drop, cw, 2.0)), dirt);
                        cx_g += col_w;
                        idx += 1;
                    }
                    // Authentic 3D Minecraft panel frame
                    let hi = self.brush(rgba(0.76, 0.76, 0.78, 0.42));
                    let lo = self.brush(rgba(0.0, 0.0, 0.0, 0.62));
                    let blk = self.brush(rgba(0.0, 0.0, 0.0, 0.88));
                    self.d2d_ctx.DrawLine(pt(gx + 1.8, 10.5), pt(gx + 1.8, gh - 1.8), hi, 1.8, None);
                    self.d2d_ctx.DrawLine(pt(gx + 1.8, gh - 2.0), pt(gx + gw - 1.8, gh - 2.0), lo, 2.0, None);
                    self.d2d_ctx.DrawLine(pt(gx + gw - 2.0, 10.5), pt(gx + gw - 2.0, gh - 1.8), lo, 2.0, None);
                    self.d2d_ctx.DrawRectangle(&d2d_rect(RectF::new(gx + 0.75, 0.75, (gw - 1.5).max(2.0), (gh - 1.5).max(2.0))), blk, 1.5, None);
                    // Expanded Card/Settings: Jukebox dark-oak nameplate & Hotbar dock
                    if ui.expand_t > 0.20 {
                        let va = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        self.d2d_ctx.FillRectangle(&d2d_rect(plaque), self.brush(rgba(0.09, 0.08, 0.07, 0.78 * va)));
                        let dk_in = self.brush(rgba(0.094, 0.094, 0.094, 0.90 * va));
                        let lt_in = self.brush(rgba(0.549, 0.549, 0.549, 0.78 * va));
                        self.d2d_ctx.DrawLine(pt(plaque.x, plaque.y + 0.75), pt(plaque.right(), plaque.y + 0.75), dk_in, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(plaque.x + 0.75, plaque.y), pt(plaque.x + 0.75, plaque.bottom()), dk_in, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(plaque.x, plaque.bottom() - 0.6), pt(plaque.right(), plaque.bottom() - 0.6), lt_in, 1.2, None);
                        self.d2d_ctx.DrawLine(pt(plaque.right() - 0.6, plaque.y), pt(plaque.right() - 0.6, plaque.bottom()), lt_in, 1.2, None);
                        // Tiny pixel Note Block eighth-note (♪) at top-right of nameplate
                        let nx = plaque.right() - 10.0;
                        let ny = plaque.y + 6.0;
                        let n_lime = self.brush(rgb_a(c1, 0.92 * va));
                        let n_cyan = self.brush(rgb_a(c2, 0.92 * va));
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx + 2.0, ny, 2.0, 6.0)), n_lime);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx + 4.0, ny, 2.0, 2.0)), n_cyan);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx, ny + 4.0, 2.0, 2.0)), n_lime);
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(nx, ny + 6.0, 2.0, 2.0)), n_cyan);

                        // Recessed Minecraft Hotbar trough framing Row 3
                        let hotbar = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        self.d2d_ctx.FillRectangle(&d2d_rect(hotbar), self.brush(rgba(0.14, 0.14, 0.16, 0.86 * va)));
                        self.d2d_ctx.DrawLine(pt(hotbar.x + 1.0, hotbar.y + 1.0), pt(hotbar.right() - 1.0, hotbar.y + 1.0), dk_in, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(hotbar.x + 1.0, hotbar.y + 1.0), pt(hotbar.x + 1.0, hotbar.bottom() - 1.0), dk_in, 1.5, None);
                        self.d2d_ctx.DrawLine(pt(hotbar.x + 1.0, hotbar.bottom() - 1.0), pt(hotbar.right() - 1.0, hotbar.bottom() - 1.0), lt_in, 1.2, None);
                        self.d2d_ctx.DrawLine(pt(hotbar.right() - 1.0, hotbar.y + 1.0), pt(hotbar.right() - 1.0, hotbar.bottom() - 1.0), lt_in, 1.2, None);
                        self.d2d_ctx.DrawRectangle(&d2d_rect(hotbar), self.brush(rgba(0.0, 0.0, 0.0, 0.90 * va)), 1.5, None);
                    }
                }
                BgStyle::TacticalHud => {
                    // Matte tactical dark gradient
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: rgba(0.11, 0.14, 0.12, 0.36),
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(0.05, 0.06, 0.05, 0.50),
                        },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Faint tactical cross-grid lines every 24px
                    let grid_br = self.brush(rgba(0.65, 0.72, 0.66, 0.04));
                    let mut px = gx + 24.0;
                    while px < gx + gw {
                        self.d2d_ctx.DrawLine(pt(px, 2.0), pt(px, gh - 2.0), grid_br, 1.0, None);
                        px += 24.0;
                    }
                    let mut py = 24.0f32;
                    while py < gh {
                        self.d2d_ctx.DrawLine(pt(gx + 2.0, py), pt(gx + gw - 2.0, py), grid_br, 1.0, None);
                        py += 24.0;
                    }
                    // Top tactical compass bearing strip + glowing amber heading caret
                    let c_mid = gx + gw * 0.5;
                    let tk_br = self.brush(rgba(0.85, 0.90, 0.85, 0.34));
                    let mut c_idx = 0i32;
                    let mut cx_t = gx + 18.0;
                    while cx_t < gx + gw - 18.0 {
                        let th_tick = if c_idx % 3 == 0 { 3.5 } else { 2.0 };
                        self.d2d_ctx.DrawLine(pt(cx_t, 2.0), pt(cx_t, 2.0 + th_tick), tk_br, 0.9, None);
                        cx_t += 9.0;
                        c_idx += 1;
                    }
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(c_mid - 3.2, 2.0),
                        pt(c_mid + 3.2, 2.0),
                        pt(c_mid, 6.2),
                        self.brush(rgb_a(c1, 0.92)),
                    );
                    // Circular UAV radar sweep rings etched bottom-right
                    let rcx = gx + gw - 28.0;
                    let rcy = gh - 22.0;
                    let rbr = self.brush(rgb_a(c2, 0.14));
                    for rr_val in [10.0f32, 19.0] {
                        self.d2d_ctx.DrawEllipse(&D2D1_ELLIPSE { point: pt(rcx, rcy), radiusX: rr_val, radiusY: rr_val }, rbr, 0.9, None);
                    }
                    self.d2d_ctx.DrawLine(pt(rcx - 20.0, rcy), pt(rcx + 20.0, rcy), rbr, 0.7, None);
                    self.d2d_ctx.DrawLine(pt(rcx, rcy - 20.0), pt(rcx, rcy + 20.0), rbr, 0.7, None);
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: pt(rcx + 9.0, rcy - 6.0), radiusX: 1.8, radiusY: 1.8 },
                        self.brush(rgba(1.0, 0.24, 0.20, 0.72)),
                    );
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(rcx, rcy - 2.6),
                        pt(rcx + 2.4, rcy + 2.2),
                        pt(rcx - 2.4, rcy + 2.2),
                        self.brush(rgb_a(c2, 0.72)),
                    );
                    // Crisp top-right UAV radar green status dot
                    let uav = D2D1_ELLIPSE {
                        point: pt(gx + gw - 9.0, 9.0),
                        radiusX: 2.3,
                        radiusY: 2.3,
                    };
                    self.d2d_ctx
                        .FillEllipse(&uav, self.brush(rgba(0.224, 0.827, 0.325, 0.92)));
                    // Amber tactical corner L-brackets
                    let bbr = self.brush(rgb_a(c1, 0.85));
                    let l = 10.0f32;
                    let m = 2.0f32;
                    let x0 = gx + m;
                    let y0 = m;
                    let x1 = gx + gw - m;
                    let y1 = gh - m;
                    self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + l, y0), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0, y0 + l), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1 - l, y0), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + l), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + l, y1), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0, y1 - l), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1 - l, y1), bbr, 1.4, None);
                    self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1, y1 - l), bbr, 1.4, None);
                    // Tactical intel Row 1 comms display + armored bottom tray when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &prr,
                            self.brush(rgba(0.06, 0.08, 0.07, 0.72 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &prr,
                            self.brush(rgb_a(c1, 0.34 * ba)),
                            0.9,
                            None,
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 3.0, 2.5, plaque.h - 6.0)),
                            self.brush(rgb_a(c1, 0.90 * ba)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 12.0, plaque.y + 7.0), radiusX: 1.6, radiusY: 1.6 },
                            self.brush(rgba(1.0, 0.24, 0.20, 0.85 * ba)),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(plaque.right() - 6.5, plaque.y + 7.0), radiusX: 1.6, radiusY: 1.6 },
                            self.brush(rgb_a(c2, 0.92 * ba)),
                        );

                        let tray = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let trr = rounded_rect(tray, 3.0);
                        self.d2d_ctx.FillRoundedRectangle(
                            &trr,
                            self.brush(rgba(0.11, 0.13, 0.12, 0.82 * ba)),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(
                            &trr,
                            self.brush(rgba(0.55, 0.60, 0.56, 0.28 * ba)),
                            1.0,
                            None,
                        );
                    }
                }
                BgStyle::LifeHud => {
                    // Clean bright sky-white life-sim frosted gradient
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.96, 0.985, 1.0, 0.56) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.88, 0.94, 0.99, 0.66) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    // Subtle top emerald crystal glow
                    let glow_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.20 * breath * ts) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(spot) = self.create_radial_brush(pt(gx + gw * 0.80, gh * 0.28), 110.0, 80.0, &glow_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // 6-facet floating green crystal diamond watermark on right background
                    let dcx = gx + gw - 30.0;
                    let dcy = gh * 0.52;
                    let dh = (gh * 0.30).clamp(11.0, 26.0);
                    let dw = dh * 0.54;
                    let p_top = pt(dcx, dcy - dh);
                    let p_bot = pt(dcx, dcy + dh);
                    let p_l = pt(dcx - dw, dcy);
                    let p_r = pt(dcx + dw, dcy);
                    let p_ml = pt(dcx - dw * 0.36, dcy);
                    let p_mr = pt(dcx + dw * 0.36, dcy);
                    self.fill_triangle(&self.d2d_ctx, p_top, p_l, p_ml, self.brush(rgba(0.46, 0.96, 0.42, 0.26)));
                    self.fill_triangle(&self.d2d_ctx, p_top, p_ml, p_mr, self.brush(rgba(0.24, 0.88, 0.34, 0.28)));
                    self.fill_triangle(&self.d2d_ctx, p_top, p_mr, p_r, self.brush(rgba(0.08, 0.62, 0.22, 0.24)));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_ml, p_l, self.brush(rgba(0.18, 0.78, 0.28, 0.24)));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_mr, p_ml, self.brush(rgba(0.09, 0.64, 0.22, 0.28)));
                    self.fill_triangle(&self.d2d_ctx, p_bot, p_r, p_mr, self.brush(rgba(0.05, 0.46, 0.16, 0.24)));
                    self.d2d_ctx.DrawLine(p_top, p_ml, self.brush(rgba(1.0, 1.0, 1.0, 0.40)), 0.9, None);
                    // Crisp white Row 1 status plaque + bottom frosted control dock when expanded
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 10.0);
                        self.d2d_ctx.FillRoundedRectangle(&prr, self.brush(rgba(1.0, 1.0, 1.0, 0.66 * ba)));
                        self.d2d_ctx.DrawRoundedRectangle(&prr, self.brush(rgb_a(c2, 0.34 * ba)), 1.0, None);
                        // Tiny faceted emerald diamond badge top-right of plaque
                        let bx = plaque.right() - 10.0;
                        let by = plaque.y + 10.0;
                        self.fill_triangle(&self.d2d_ctx, pt(bx, by - 5.2), pt(bx - 3.2, by), pt(bx, by + 5.2), self.brush(rgba(0.32, 0.94, 0.36, 0.95 * ba)));
                        self.fill_triangle(&self.d2d_ctx, pt(bx, by - 5.2), pt(bx, by + 5.2), pt(bx + 3.2, by), self.brush(rgba(0.08, 0.64, 0.20, 0.95 * ba)));

                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let drr = rounded_rect(dock, 12.0);
                        self.d2d_ctx.FillRoundedRectangle(&drr, self.brush(rgba(1.0, 1.0, 1.0, 0.72 * ba)));
                        self.d2d_ctx.DrawRoundedRectangle(&drr, self.brush(rgb_a(c2, 0.30 * ba)), 1.0, None);
                    }
                }
                BgStyle::MythicCrest => {
                    // MLBB Mythical Glory / Project NEXT: obsidian-violet + crimson-magenta + blazing gold
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.11, 0.08, 0.20, 0.66) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.05, 0.04, 0.10, 0.80) },
                    ];
                    if let Ok(lin) = self.create_linear_brush(pt(gx, 0.0), pt(gx, gh), &stops) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &lin);
                    }
                    let crimson_glow = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.24 * breath * ts) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                    ];
                    if let Ok(spot) = self.create_radial_brush(pt(gx + gw * 0.84, gh * 0.22), 112.0, 84.0, &crimson_glow) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    let gold_glow = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.18 * breath * ts) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                    ];
                    if let Ok(spot) = self.create_radial_brush(pt(gx + gw * 0.18, gh * 0.82), 112.0, 74.0, &gold_glow) {
                        self.d2d_ctx.FillRoundedRectangle(&outer_rr, &spot);
                    }
                    // Inner ornate gold filigree frame + 4 corner diamond studs
                    let ins = 4.5;
                    let fr = RectF::new(gx + ins, ins, gw - ins * 2.0, gh - ins * 2.0);
                    let fr_r = (outer_rr.radiusX - 3.0).max(2.0);
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(fr, fr_r), self.brush(rgb_a(c1, 0.36)), 0.9, None);
                    let cd = 2.6;
                    for (cx, cy) in [
                        (fr.x + 1.0, fr.y + 1.0),
                        (fr.right() - 1.0, fr.y + 1.0),
                        (fr.x + 1.0, fr.bottom() - 1.0),
                        (fr.right() - 1.0, fr.bottom() - 1.0),
                    ] {
                        let gbr = self.brush(rgb_a(c1, 0.80));
                        self.fill_triangle(&self.d2d_ctx, pt(cx, cy - cd), pt(cx - cd, cy), pt(cx, cy + cd), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(cx, cy - cd), pt(cx, cy + cd), pt(cx + cd, cy), gbr);
                    }
                    // Top-center MLBB 5v5 Match Scoreboard + Mythical Glory Winged Crest
                    let mcx = gx + gw * 0.5;
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(mcx - 31.0, 2.8, 17.0, 3.0), 1.5),
                        self.brush(rgba(0.184, 0.608, 1.0, 0.82)),
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(RectF::new(mcx + 14.0, 2.8, 17.0, 3.0), 1.5),
                        self.brush(rgba(1.0, 0.231, 0.361, 0.82)),
                    );
                    let wing_br = self.brush(rgb_a(c1, 0.92));
                    self.fill_triangle(&self.d2d_ctx, pt(mcx - 12.5, 2.2), pt(mcx - 3.6, 6.2), pt(mcx - 5.2, 3.0), wing_br);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx + 12.5, 2.2), pt(mcx + 5.2, 3.0), pt(mcx + 3.6, 6.2), wing_br);
                    let jbr = self.brush(rgb_a(c2, 0.98));
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, 1.8), pt(mcx - 2.9, 5.1), pt(mcx, 8.4), jbr);
                    self.fill_triangle(&self.d2d_ctx, pt(mcx, 1.8), pt(mcx, 8.4), pt(mcx + 2.9, 5.1), jbr);
                    self.d2d_ctx.DrawLine(pt(mcx, 1.8), pt(mcx - 2.9, 5.1), self.brush(rgba(1.0, 0.94, 0.78, 0.90)), 0.8, None);
                    // Right-side UPRIGHT square MLBB Land of Dawn minimap watermark
                    let ms = (gh * 0.52).clamp(20.0, 44.0);
                    let mx = gx + gw - ms - 12.0;
                    let my = (gh - ms) * 0.52;
                    let mrect = RectF::new(mx, my, ms, ms);
                    let mrr = rounded_rect(mrect, 4.0);
                    self.d2d_ctx.FillRoundedRectangle(&mrr, self.brush(rgba(0.05, 0.05, 0.11, 0.52)));
                    self.d2d_ctx.DrawRoundedRectangle(&mrr, self.brush(rgb_a(c1, 0.34)), 0.95, None);
                    // Outer EXP (top/left) & Gold (right/bottom) lanes + Mid diagonal
                    let lane_br = self.brush(rgb_a(c1, 0.24));
                    let pad = 3.5;
                    self.d2d_ctx.DrawLine(pt(mx + pad, my + ms - pad), pt(mx + pad, my + pad), lane_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(mx + pad, my + pad), pt(mx + ms - pad, my + pad), lane_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(mx + pad, my + ms - pad), pt(mx + ms - pad, my + ms - pad), lane_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(mx + ms - pad, my + ms - pad), pt(mx + ms - pad, my + pad), lane_br, 1.0, None);
                    self.d2d_ctx.DrawLine(pt(mx + pad, my + ms - pad), pt(mx + ms - pad, my + pad), self.brush(rgb_a(c1, 0.22)), 0.95, None);
                    // River diagonal (top-left -> bottom-right)
                    self.d2d_ctx.DrawLine(
                        pt(mx + pad, my + pad),
                        pt(mx + ms - pad, my + ms - pad),
                        self.brush(rgba(0.24, 0.72, 0.96, 0.26)),
                        1.8,
                        None,
                    );
                    // Lord Pit (violet diamond upper-left river) & Turtle Pit (emerald lower-right river)
                    let pd = (ms * 0.068).max(2.0);
                    let lpx = mx + ms * 0.32;
                    let lpy = my + ms * 0.32;
                    let lord_br = self.brush(rgba(0.61, 0.24, 1.0, 0.85));
                    self.fill_triangle(&self.d2d_ctx, pt(lpx, lpy - pd), pt(lpx - pd, lpy), pt(lpx, lpy + pd), lord_br);
                    self.fill_triangle(&self.d2d_ctx, pt(lpx, lpy - pd), pt(lpx, lpy + pd), pt(lpx + pd, lpy), lord_br);
                    let tpx = mx + ms * 0.68;
                    let tpy = my + ms * 0.68;
                    let turt_br = self.brush(rgba(0.06, 0.76, 0.52, 0.85));
                    self.fill_triangle(&self.d2d_ctx, pt(tpx, tpy - pd), pt(tpx - pd, tpy), pt(tpx, tpy + pd), turt_br);
                    self.fill_triangle(&self.d2d_ctx, pt(tpx, tpy - pd), pt(tpx, tpy + pd), pt(tpx + pd, tpy), turt_br);
                    // Purple & Orange jungle buff dots
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * 0.30, my + ms * 0.60), radiusX: 1.25, radiusY: 1.25 }, self.brush(rgba(0.64, 0.32, 1.0, 0.78)));
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * 0.60, my + ms * 0.78), radiusX: 1.25, radiusY: 1.25 }, self.brush(rgba(1.0, 0.47, 0.16, 0.78)));
                    // Blue Base + 3 turrets (bottom-left)
                    let blue_br = self.brush(rgba(0.18, 0.66, 1.0, 0.86));
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + pad + 1.0, my + ms - pad - 1.0), radiusX: 2.2, radiusY: 2.2 }, blue_br);
                    for (fx, fy) in [(0.14, 0.58), (0.36, 0.64), (0.44, 0.86)] {
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * fx, my + ms * fy), radiusX: 1.05, radiusY: 1.05 }, blue_br);
                    }
                    // Red Base + 3 turrets (top-right)
                    let red_br = self.brush(rgba(1.0, 0.23, 0.36, 0.86));
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms - pad - 1.0, my + pad + 1.0), radiusX: 2.2, radiusY: 2.2 }, red_br);
                    for (fx, fy) in [(0.56, 0.14), (0.64, 0.36), (0.86, 0.42)] {
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms * fx, my + ms * fy), radiusX: 1.05, radiusY: 1.05 }, red_br);
                    }
                    // Gold Lane coin dot (bottom-right)
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(mx + ms - pad - 0.6, my + ms - pad - 0.6), radiusX: 1.75, radiusY: 1.75 }, self.brush(rgb_a(c1, 0.96)));
                    // Expanded Hero Info plaque (5 Mythic Stars) + Right-Thumb Curved Skill-Wheel Dock
                    if ui.expand_t > 0.20 {
                        let ba = smoothstep(0.20, 0.88, ui.expand_t);
                        let plaque = RectF::new(card_ox + 75.0, 13.0, 191.0, 54.0);
                        let prr = rounded_rect(plaque, 6.0);
                        self.d2d_ctx.FillRoundedRectangle(&prr, self.brush(rgba(0.08, 0.06, 0.16, 0.78 * ba)));
                        self.d2d_ctx.DrawRoundedRectangle(&prr, self.brush(rgb_a(c1, 0.48 * ba)), 1.0, None);
                        // Gold-to-crimson vertical accent bar on left edge
                        let ab_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.96 * ba) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.94 * ba) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(plaque.x, plaque.y + 5.0), pt(plaque.x, plaque.bottom() - 5.0), &ab_stops) {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(plaque.x + 1.0, plaque.y + 5.0, 2.6, plaque.h - 10.0)), &lin);
                        }
                        // 5 glowing golden MLBB Rank Stars top-right of plaque
                        let sbr = self.brush(rgb_a(c1, 0.96 * ba));
                        for (ox, sr) in [(-34.0, 2.1), (-27.0, 2.1), (-20.0, 2.8), (-13.0, 2.1), (-6.0, 2.1)] {
                            let sx = plaque.right() + ox;
                            let sy = plaque.y + 9.0;
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sr), pt(sx - sr * 0.72, sy), pt(sx, sy + sr), sbr);
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sr), pt(sx, sy + sr), pt(sx + sr * 0.72, sy), sbr);
                        }

                        let dock = RectF::new(card_ox + 8.0, 114.0, CARD_W - 16.0, 52.0);
                        let drr = rounded_rect(dock, 7.0);
                        self.d2d_ctx.FillRoundedRectangle(&drr, self.brush(rgba(0.06, 0.05, 0.14, 0.82 * ba)));
                        self.d2d_ctx.DrawRoundedRectangle(&drr, self.brush(rgb_a(c1, 0.40 * ba)), 1.0, None);
                        self.d2d_ctx.DrawLine(pt(dock.x + 8.0, dock.y + 0.8), pt(dock.right() - 8.0, dock.y + 0.8), self.brush(rgb_a(c1, 0.62 * ba)), 1.0, None);
                        self.d2d_ctx.DrawLine(pt(dock.x + 14.0, dock.bottom() - 0.8), pt(dock.right() - 14.0, dock.bottom() - 0.8), self.brush(rgb_a(c2, 0.46 * ba)), 0.95, None);
                        // Miniature MLBB Right-Thumb Curved Skill-Wheel watermark
                        let wx = dock.right() - 9.5;
                        let wy = dock.bottom() - 8.5;
                        self.d2d_ctx.DrawEllipse(&D2D1_ELLIPSE { point: pt(wx, wy), radiusX: 4.2, radiusY: 4.2 }, self.brush(rgb_a(c1, 0.50 * ba)), 1.0, None);
                        for (ox, oy, col) in [
                            (-9.0, 0.5, rgba(0.22, 0.85, 1.0, 0.78 * ba)),   // Recall / Skill 1
                            (-6.8, -6.5, rgba(0.18, 0.91, 0.42, 0.78 * ba)), // Regen / Skill 2
                            (-0.5, -9.2, rgb_a(c2, 0.88 * ba)),              // Ultimate crimson
                        ] {
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(wx + ox, wy + oy), radiusX: 1.9, radiusY: 1.9 }, self.brush(col));
                        }
                    }
                }
            }

            // 2b. Theme-specific ambient particles & living Liquid Glass optics
            self.draw_theme_ambient_fx(glass, ui, &pal, c1, c2, anim_t);
            self.draw_living_optics(glass, &outer_rr, ui, &pal, c1, c2, anim_t);

            // 3. Shared-Element Morphing Album Art (shape & frame adapted per theme)
            let t_art = smoothstep(0.0, 0.92, ui.expand_t);
            let p_art = self.pill_layouts[pill_idx].pill_art;
            let c_art = self.card_layout.card_art;
            let base_w = lerp(p_art.w, c_art.w, t_art);
            let base_h = lerp(p_art.h, c_art.h, t_art);
            let base_x = lerp(p_art.x + pill_ox, c_art.x + card_ox, t_art);
            let base_y = lerp(p_art.y, c_art.y, t_art);
            let beat_scale = if ui.cfg.audio_reactive && ui.media.playing {
                0.025 * ui.beat_pulse
            } else {
                0.0
            };
            let art_scale = 1.0
                + beat_scale
                + 0.06 * ui.pre_hover_t * (1.0 - ui.expand_t)
                + 0.05 * ui.hover_amount(HitTarget::CardArt) * ui.expand_t;
            let draw_w = base_w * art_scale;
            let draw_h = base_h * art_scale;
            let morph_art_rect = RectF::new(
                base_x - (draw_w - base_w) * 0.5,
                base_y - (draw_h - base_h) * 0.5,
                draw_w,
                draw_h,
            );
            let (art_radius, art_is_circle) = match design.art {
                ArtStyle::Circle => (draw_w * 0.5, true),
                ArtStyle::Vinyl | ArtStyle::CassetteReel => {
                    (lerp(draw_w * 0.5, 4.5 * art_scale, t_art), t_art < 0.25)
                }
                ArtStyle::Framed => (lerp(draw_w * 0.5, 6.0 * art_scale, t_art), t_art < 0.08),
                ArtStyle::NeonFrame => (lerp(draw_w * 0.5, 4.0 * art_scale, t_art), t_art < 0.08),
                ArtStyle::HyperSquircle => {
                    (lerp(draw_w * 0.5, 17.5 * art_scale, t_art), t_art < 0.08)
                }
                ArtStyle::AeroJewel => (lerp(draw_w * 0.5, 6.0 * art_scale, t_art), t_art < 0.08),
                ArtStyle::WaAvatar => (draw_w * 0.5, true),
                ArtStyle::YtDisc => (lerp(draw_w * 0.5, 8.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::PocketWatch => (draw_w * 0.5, true),
                ArtStyle::ZzzTape => (lerp(draw_w * 0.5, 6.0 * art_scale, t_art), t_art < 0.18),
                ArtStyle::StellarOrb => (lerp(draw_w * 0.5, 8.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::DiscordAvatar => (draw_w * 0.5, true),
                ArtStyle::ItemSlot => (0.0, false),
                ArtStyle::TacReticle => (lerp(draw_w * 0.5, 3.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::CrystalPortrait => (lerp(draw_w * 0.5, 11.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::HeroFrame => (lerp(draw_w * 0.5, 7.0 * art_scale, t_art), t_art < 0.15),
                ArtStyle::Squircle => (lerp(draw_w * 0.5, 13.0 * art_scale, t_art), t_art < 0.08),
            };
            let angle_deg = if self.art_bitmap.is_some() && art_is_circle {
                ui.art_angle_deg
            } else {
                0.0
            };
            self.draw_artwork(
                morph_art_rect,
                art_radius,
                angle_deg,
                ui,
                art_is_circle,
                design.art,
            );

            // 3a. Pill Content Crossfade
            if ui.expand_t < 0.45 {
                let pill_alpha = (1.0 - ui.expand_t / 0.40).clamp(0.0, 1.0);
                let pill_dy = -4.0 * ui.expand_t;
                self.push_opacity(ui.surface_w, ui.surface_h, pill_alpha);
                self.d2d_ctx.SetTransform(&Matrix3x2::translation(pill_ox, pill_dy));
                self.draw_pill_content(&self.pill_layouts[pill_idx], ui);
                self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                self.d2d_ctx.PopLayer();
            }

            // 3b. Card Staggered Liquid Entrance with elastic spring overshoot
            let bounce = (ui.expand_h_spring.val - 1.0).clamp(-0.04, 0.06) * 28.0;
            if ui.expand_t > 0.06 {
                let t1 = smoothstep(0.10, 0.72, ui.expand_t);
                if t1 > 0.01 {
                    let dy1 = (1.0 - t1) * 7.0 - bounce * 0.45;
                    self.push_opacity(ui.surface_w, ui.surface_h, t1);
                    self.d2d_ctx.SetTransform(&Matrix3x2::translation(card_ox, dy1));
                    self.draw_card_row1(&self.card_layout, ui);
                    self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    self.d2d_ctx.PopLayer();
                }

                let t2 = smoothstep(0.22, 0.86, ui.expand_t);
                if t2 > 0.01 {
                    let dy2 = (1.0 - t2) * 9.0 - bounce * 0.75;
                    self.push_opacity(ui.surface_w, ui.surface_h, t2);
                    self.d2d_ctx.SetTransform(&Matrix3x2::translation(card_ox, dy2));
                    self.draw_card_row2(&self.card_layout, ui);
                    self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    self.d2d_ctx.PopLayer();
                }

                let t3 = smoothstep(0.34, 1.0, ui.expand_t);
                if t3 > 0.01 {
                    let dy3 = (1.0 - t3) * 11.0 - bounce;
                    self.push_opacity(ui.surface_w, ui.surface_h, t3);
                    self.d2d_ctx.SetTransform(&Matrix3x2::translation(card_ox, dy3));
                    self.draw_card_row3(&self.card_layout, ui);
                    self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    self.d2d_ctx.PopLayer();
                }
            }

            // 3c. Settings Drawer Smooth Slide
            if ui.settings_t > 0.02 {
                let ts = smoothstep(0.08, 1.0, ui.settings_t);
                if ts > 0.01 {
                    let dys = (1.0 - ts) * -10.0;
                    self.push_opacity(ui.surface_w, ui.surface_h, ts);
                    self.d2d_ctx.SetTransform(&Matrix3x2::translation(card_ox, dys));
                    self.draw_settings(&self.card_layout, ui);
                    self.d2d_ctx.SetTransform(&Matrix3x2::identity());
                    self.d2d_ctx.PopLayer();
                }
            }

            // 3d. Interactive Glass Tap Ripples & Live Scrub Preview Bubbles
            self.draw_ripples(ui);
            self.draw_scrub_preview(glass, card_ox, ui, &pal);

            // 4. Floating HUD Toast (top-right pill with elastic spring slide)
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

            // 5. Authentic iPhone iOS 26 Dual-Corner Specular Glass Rim (PERIMETER ONLY)
            let inner_rect = RectF::new(gx + 1.3, 1.3, gw - 2.6, gh - 2.6);
            let inner_rr = rounded_rect(inner_rect, (corner_r - 0.8).max(2.0));
            let rim_boost = (ui.beat_pulse * 0.12 + ui.theme_pulse_t * 0.25).min(0.35);
            let bevel_boost = 0.06 * ui.pre_hover_t + rim_boost * 0.45;
            let bevel_col = rgba(
                pal.rim_bevel[0],
                pal.rim_bevel[1],
                pal.rim_bevel[2],
                pal.rim_bevel[3] + bevel_boost,
            );
            self.d2d_ctx
                .DrawRoundedRectangle(&inner_rr, self.brush(bevel_col), 0.8, None);

            let rim_stops = if tint_on || ts > 0.5 {
                [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: rgba(1.0, 1.0, 1.0, (lerp(0.92, 0.99, ui.glint_alpha) + rim_boost * 0.2).min(1.0)),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.18,
                        color: rgb_a(c1, (0.72 + rim_boost).min(1.0)),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.44,
                        color: rgba(1.0, 1.0, 1.0, 0.10 + rim_boost * 0.35),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.74,
                        color: rgb_a(c2, (0.54 + rim_boost).min(1.0)),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: rgba(1.0, 1.0, 1.0, (0.84 + rim_boost * 0.2).min(1.0)),
                    },
                ]
            } else {
                [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: rgba(1.0, 1.0, 1.0, (lerp(0.92, 0.99, ui.glint_alpha) + rim_boost * 0.2).min(1.0)),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.18,
                        color: rgba(
                            pal.rim_mid_hi[0],
                            pal.rim_mid_hi[1],
                            pal.rim_mid_hi[2],
                            (pal.rim_mid_hi[3] + rim_boost * 0.6).min(1.0),
                        ),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.44,
                        color: rgba(1.0, 1.0, 1.0, 0.08 + rim_boost * 0.35),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.74,
                        color: rgba(
                            pal.rim_mid_lo[0],
                            pal.rim_mid_lo[1],
                            pal.rim_mid_lo[2],
                            (pal.rim_mid_lo[3] + rim_boost * 0.6).min(1.0),
                        ),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: rgba(1.0, 1.0, 1.0, (0.82 + rim_boost * 0.2).min(1.0)),
                    },
                ]
            };
            if let Ok(rim_br) = self.create_linear_brush(
                pt(gx, 0.0),
                pt(gx + gw, gh),
                &rim_stops,
            ) {
                let rim_w = if design.bg == BgStyle::Stealth {
                    1.0
                } else {
                    1.35 + ui.theme_pulse_t * 0.35
                };
                self.d2d_ctx
                    .DrawRoundedRectangle(&outer_rr, &rim_br, rim_w, None);
            }

            // 5b. Cyberpunk HUD Corner L-Brackets (Tokyo theme)
            if design.bg == BgStyle::CyberHud {
                let arm = 12.0f32;
                let pad = 2.0f32;
                let x0 = gx + pad;
                let y0 = pad;
                let x1 = gx + gw - pad;
                let y1 = gh - pad;
                let br1 = self.brush(rgb_a(c1, 0.96));
                // Top-left bracket
                self.d2d_ctx.DrawLine(pt(x0, y0 + arm), pt(x0, y0), br1, 2.0, None);
                self.d2d_ctx.DrawLine(pt(x0, y0), pt(x0 + arm, y0), br1, 2.0, None);
                // Bottom-right bracket
                self.d2d_ctx.DrawLine(pt(x1 - arm, y1), pt(x1, y1), br1, 2.0, None);
                self.d2d_ctx.DrawLine(pt(x1, y1), pt(x1, y1 - arm), br1, 2.0, None);
                let br2 = self.brush(rgb_a(c2, 0.96));
                // Top-right bracket
                self.d2d_ctx.DrawLine(pt(x1 - arm, y0), pt(x1, y0), br2, 2.0, None);
                self.d2d_ctx.DrawLine(pt(x1, y0), pt(x1, y0 + arm), br2, 2.0, None);
                // Bottom-left bracket
                self.d2d_ctx.DrawLine(pt(x0, y1 - arm), pt(x0, y1), br2, 2.0, None);
                self.d2d_ctx.DrawLine(pt(x0, y1), pt(x0 + arm, y1), br2, 2.0, None);
            }

            // 6. Interactive Cursor-Following Rim Glint (smooth fade in/out)
            if ui.glint_alpha > 0.01 {
                let ga = ui.glint_alpha;
                let glint_stops = [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: rgba(1.0, 1.0, 1.0, 0.98 * ga),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.42,
                        color: if tint_on {
                            rgb_a(c1, 0.65 * ga)
                        } else {
                            rgba(0.86, 0.94, 1.0, 0.45 * ga)
                        },
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: rgba(1.0, 1.0, 1.0, 0.0),
                    },
                ];
                if let Ok(glint_br) = self.create_radial_brush(
                    pt(ui.smooth_mouse_x, ui.smooth_mouse_y),
                    135.0,
                    135.0,
                    &glint_stops,
                ) {
                    self.d2d_ctx
                        .DrawRoundedRectangle(&outer_rr, &glint_br, 1.7, None);
                }
            }

            // 7. Diagonal Perimeter Sheen Sweep on Expand
            if let Some(st) = ui.sheen_start {
                let t = (st.elapsed().as_secs_f32() / 0.54).clamp(0.0, 1.0);
                let sx = gx - gw * 0.4 + t * gw * 1.8;
                let sweep_stops = [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: rgba(1.0, 1.0, 1.0, 0.0),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.5,
                        color: rgba(1.0, 1.0, 1.0, (1.0 - t * 0.4) * 0.95),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: rgba(1.0, 1.0, 1.0, 0.0),
                    },
                ];
                if let Ok(sw_br) = self.create_linear_brush(
                    pt(sx - 60.0, 0.0),
                    pt(sx + 60.0, gh * 0.7),
                    &sweep_stops,
                ) {
                    self.d2d_ctx
                        .DrawRoundedRectangle(&outer_rr, &sw_br, 1.65, None);
                }
            }

            let _ = self.d2d_ctx.EndDraw(None, None);
            let _ = self.swap_chain.Present(if vsync { 1 } else { 0 }, DXGI_PRESENT(0));
        }
    }

    fn draw_pill_content(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.cfg.theme.palette();
        let light = pal.is_light;
        let text_main = rgba_arr(pal.text_main);
        let text_sub = rgba_arr(pal.text_sub);

        // Title & Artist (album art is rendered as the shared morphing element)
        let title = if ui.media.connected && !ui.media.title.is_empty() {
            if ui.cfg.pill_size == PillSize::Nano {
                self.cached_pill_text.as_str()
            } else {
                ui.media.title.as_str()
            }
        } else {
            "En espera"
        };
        let artist = if ui.media.connected {
            if ui.media.artist.is_empty() {
                "Música"
            } else {
                ui.media.artist.as_str()
            }
        } else {
            "Pasa el cursor"
        };
        if ui.media.connected
            && !ui.media.title.is_empty()
            && self.cached_pill_w > layout.pill_title.w + 2.0
        {
            let text_w = self.cached_pill_w;
            let overflow = (text_w - layout.pill_title.w + 8.0).max(0.0);
            let pause_init = 1.3f32;
            let pause_end = 1.1f32;
            let pause_restart = 10.0f32;
            let travel = (overflow / 28.0).max(1.6);
            let total_cycle = pause_init + travel + pause_end + travel + pause_restart;
            let elapsed = ui.marquee_start.elapsed().as_secs_f32() % total_cycle;
            let frac = if elapsed < pause_init {
                0.0
            } else if elapsed < pause_init + travel {
                smoothstep(0.0, 1.0, (elapsed - pause_init) / travel)
            } else if elapsed < pause_init + travel + pause_end {
                1.0
            } else if elapsed < pause_init + travel + pause_end + travel {
                1.0 - smoothstep(0.0, 1.0, (elapsed - pause_init - travel - pause_end) / travel)
            } else {
                0.0
            };
            unsafe {
                self.d2d_ctx.PushAxisAlignedClip(
                    &d2d_rect(layout.pill_title),
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
            }
            let shifted = RectF::new(
                layout.pill_title.x - overflow * frac,
                layout.pill_title.y,
                text_w + 16.0,
                layout.pill_title.h,
            );
            let fmts = self.fmts(ui.cfg.theme);
            self.draw_text(title, shifted, &fmts.pill_title, text_main, !light);
            unsafe {
                self.d2d_ctx.PopAxisAlignedClip();
            }
        } else {
            let fmts = self.fmts(ui.cfg.theme);
            self.draw_text(
                title,
                layout.pill_title,
                &fmts.pill_title,
                text_main,
                !light,
            );
        }
        if ui.cfg.pill_size != PillSize::Nano {
            let fmts = self.fmts(ui.cfg.theme);
            self.draw_text(
                artist,
                layout.pill_artist,
                &fmts.pill_artist,
                text_sub,
                ui.cfg.theme == ThemeId::Minecraft,
            );
        }

        // Click-through amber indicator dot
        if ui.click_through {
            let (cx, cy) = layout.pill_ct_dot.center();
            let ell = D2D1_ELLIPSE {
                point: pt(cx, cy),
                radiusX: 3.0,
                radiusY: 3.0,
            };
            unsafe {
                self.d2d_ctx
                    .FillEllipse(&ell, self.brush(rgba(0.98, 0.75, 0.14, 1.0)));
            }
        }

        // Equalizer (driven by real Spotify WASAPI stereo audio peaks)
        let design = ui.cfg.theme.design();
        let eq_color = rgb_a(ui.effective_accent(), 0.98);
        let lv = ui.eq_levels;
        unsafe {
            let br = self.brush(eq_color);
            match design.eq {
                EqStyle::Bars3 => {
                    let bars = [lv[0], lv[2], lv[4]];
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.6 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 5.5;
                        let y = layout.pill_eq.bottom() - h;
                        let rr = rounded_rect(RectF::new(x, y, 2.8, h), 1.4);
                        self.d2d_ctx.FillRoundedRectangle(&rr, br);
                    }
                }
                EqStyle::Bars5 => {
                    for (i, &lvl) in lv.iter().enumerate() {
                        let h = 2.2 + 11.8 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let y = layout.pill_eq.bottom() - h;
                        let rr = rounded_rect(RectF::new(x, y, 2.0, h), 1.0);
                        self.d2d_ctx.FillRoundedRectangle(&rr, br);
                    }
                }
                EqStyle::Bars4Flat => {
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.4 + 11.2 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 2.4, h)), br);
                    }
                }
                EqStyle::Dots3 => {
                    let bars = [lv[0], lv[2], lv[4]];
                    for (i, &lvl) in bars.iter().enumerate() {
                        let lift = 7.5 * lvl;
                        let cx = layout.pill_eq.x + 2.5 + i as f32 * 5.6;
                        let cy = layout.pill_eq.bottom() - 2.8 - lift;
                        let ell = D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: 2.2,
                            radiusY: 2.2,
                        };
                        self.d2d_ctx.FillEllipse(&ell, br);
                    }
                }
                EqStyle::ThinLines => {
                    let bars = [lv[0], lv[2], lv[4]];
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.4 + 11.6 * lvl;
                        let x = layout.pill_eq.x + 1.5 + i as f32 * 5.5;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 1.4, h)), br);
                    }
                }
                EqStyle::HyperCapsules => {
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 3.0 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let rr = rounded_rect(RectF::new(x, cy - h * 0.5, 2.6, h), 1.3);
                        self.d2d_ctx.FillRoundedRectangle(&rr, br);
                    }
                }
                EqStyle::VuMeter => {
                    // Classic 3-column segmented amber-to-red analog VU meter (L / Center / R)
                    let segs = 5usize;
                    let seg_h = 1.9f32;
                    let seg_gap = 1.0f32;
                    let cols = [lv[0], lv[2], lv[4]];
                    for (col, &lvl) in cols.iter().enumerate() {
                        let level = if ui.media.playing {
                            (lvl * segs as f32).round().clamp(0.0, segs as f32) as usize
                        } else {
                            0
                        };
                        let x = layout.pill_eq.x + col as f32 * 5.4;
                        for s in 0..segs {
                            let y = layout.pill_eq.bottom() - (s as f32 + 1.0) * (seg_h + seg_gap) + seg_gap;
                            let r = RectF::new(x, y, 3.6, seg_h);
                            let col_c = if s < level {
                                if s == segs - 1 {
                                    rgba(0.92, 0.28, 0.18, 0.98) // Peak red LED
                                } else if s == segs - 2 {
                                    rgba(0.98, 0.78, 0.34, 0.98) // Bright gold
                                } else {
                                    rgb_a(ui.effective_accent(), 0.96) // Warm amber
                                }
                            } else {
                                rgba(0.91, 0.66, 0.28, 0.14)
                            };
                            self.d2d_ctx.FillRectangle(&d2d_rect(r), self.brush(col_c));
                        }
                    }
                }
                EqStyle::AeroBars => {
                    // 4 glossy Aero cyan bars with crisp white specular cap
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let cap_br = self.brush(rgba(1.0, 1.0, 1.0, 0.90));
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 3.0 + 10.8 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 2.6, h), 0.9),
                            self.brush(eq_color),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(x, y, 2.6, 1.6)),
                            cap_br,
                        );
                    }
                }
                EqStyle::WaWave => {
                    // 5 centered symmetric WhatsApp voice-recording waveform pills
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    for (i, &lvl) in lv.iter().enumerate() {
                        let h = 2.8 + 10.8 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let rr = rounded_rect(RectF::new(x, cy - h * 0.5, 2.0, h), 1.0);
                        self.d2d_ctx.FillRoundedRectangle(&rr, br);
                    }
                }
                EqStyle::YtBars => {
                    // 3 YouTube Red bars with crisp white top peak caps
                    let bars = [lv[0], lv[2], lv[4]];
                    let cap_br = self.brush(rgba(1.0, 1.0, 1.0, 0.92));
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.6 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 5.5;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 2.8, h), 1.1),
                            self.brush(eq_color),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(x, y, 2.8, 1.5)),
                            cap_br,
                        );
                    }
                }
                EqStyle::SilverChimes => {
                    // 4 slender silver bars topped with golden dot finials
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let fin_br = self.brush(rgb_a(c2, 0.95));
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.4 + 9.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 2.0, h), 1.0),
                            br,
                        );
                        let ell = D2D1_ELLIPSE {
                            point: pt(x + 1.0, y - 2.0),
                            radiusX: 1.3,
                            radiusY: 1.3,
                        };
                        self.d2d_ctx.FillEllipse(&ell, fin_br);
                    }
                }
                EqStyle::ZzzBlocks => {
                    // 4 chunky ZZZ acid-lime blocks with orange peak caps
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let cap_br = self.brush(rgb_a(c2, 0.98));
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.8 + 11.0 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = layout.pill_eq.bottom() - h;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, y, 3.0, h), 0.8),
                            self.brush(eq_color),
                        );
                        if lvl > 0.68 {
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(x, y, 3.0, 3.0)),
                                cap_br,
                            );
                        }
                    }
                }
                EqStyle::StarlightSpikes => {
                    // 5 vertically-centered alternating gold/cyan starlight needles
                    let c2 = ui.effective_palette().1;
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    for (i, &lvl) in lv.iter().enumerate() {
                        let h = 2.6 + 11.4 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 3.3;
                        let col = if i % 2 == 0 {
                            eq_color
                        } else {
                            rgb_a(c2, 0.92)
                        };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, cy - h * 0.5, 1.8, h), 0.9),
                            self.brush(col),
                        );
                    }
                }
                EqStyle::DiscordVoice => {
                    // 4 smooth rounded voice-activity capsules in Discord Online Green
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    let vbr = self.brush(rgb_a(c2, 0.96));
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 3.0 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, cy - h * 0.5, 2.4, h), 1.2),
                            vbr,
                        );
                    }
                }
                EqStyle::PixelBars => {
                    // 4 stepped blocky Minecraft XP Lime -> Emerald -> Diamond Cyan pixel columns
                    let c2 = ui.effective_palette().1;
                    let cols = [lv[0], lv[1], lv[3], lv[4]];
                    let segs = 5usize;
                    let block = 2.2f32;
                    let gap = 0.8f32;
                    let off_col = rgba(0.18, 0.22, 0.18, 0.35);
                    let emer_col = rgba(0.090, 0.867, 0.384, 0.96);
                    for (col, &lvl) in cols.iter().enumerate() {
                        let active = if ui.media.playing {
                            (lvl * segs as f32).round().clamp(1.0, segs as f32) as usize
                        } else {
                            1
                        };
                        let x = layout.pill_eq.x + col as f32 * 4.2;
                        for s in 0..segs {
                            let y = layout.pill_eq.bottom() - (s as f32 + 1.0) * (block + gap) + gap;
                            let col_c = if s < active {
                                if s >= 3 {
                                    rgb_a(c2, 0.98)
                                } else if s == 2 {
                                    emer_col
                                } else {
                                    eq_color
                                }
                            } else {
                                off_col
                            };
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(x, y, block + 0.6, block)),
                                self.brush(col_c),
                            );
                        }
                    }
                }
                EqStyle::RadarPing => {
                    // 4 tactical UAV-green bars with amber top target pips & baseline
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let base_y = layout.pill_eq.bottom();
                    self.d2d_ctx.DrawLine(
                        pt(layout.pill_eq.x, base_y + 0.5),
                        pt(layout.pill_eq.x + 15.0, base_y + 0.5),
                        self.brush(rgb_a(c2, 0.45)),
                        1.0,
                        None,
                    );
                    let uav_br = self.brush(rgb_a(c2, 0.94));
                    let pip_br = self.brush(eq_color);
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 2.6 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let y = base_y - h;
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 2.2, h)), uav_br);
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(RectF::new(x, y, 2.2, 1.5)), pip_br);
                    }
                }
                EqStyle::MoodBars => {
                    // 4 rounded emerald-to-mint vertical mood capsules with top highlight
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 3.2 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let col = if i % 2 == 0 { eq_color } else { rgb_a(c2, 0.90) };
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(x, cy - h * 0.5, 2.6, h), 1.3),
                            self.brush(col),
                        );
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(x + 1.3, cy - h * 0.5 + 1.2), radiusX: 0.9, radiusY: 0.7 },
                            self.brush(rgba(1.0, 1.0, 1.0, 0.72)),
                        );
                    }
                }
                EqStyle::MythicBlades => {
                    // 4 Mythic Glory Wing-Blades (Blazing Gold, Crimson-Magenta, Royal Violet, Fiery Amber)
                    let c2 = ui.effective_palette().1;
                    let bars = [lv[0], lv[1], lv[3], lv[4]];
                    let palette = [eq_color, rgb_a(c2, 0.96), rgba(0.61, 0.24, 1.0, 0.96), rgba(1.0, 0.47, 0.16, 0.96)];
                    let cy = layout.pill_eq.y + layout.pill_eq.h * 0.5;
                    for (i, &lvl) in bars.iter().enumerate() {
                        let h = 4.0 + 10.6 * lvl;
                        let x = layout.pill_eq.x + i as f32 * 4.2;
                        let br = self.brush(palette[i]);
                        let half = h * 0.5;
                        let mid = x + 1.3;
                        self.fill_triangle(&self.d2d_ctx, pt(mid, cy - half), pt(x, cy), pt(mid, cy + half), br);
                        self.fill_triangle(&self.d2d_ctx, pt(mid, cy - half), pt(mid, cy + half), pt(x + 2.6, cy), br);
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(mid, cy), radiusX: 0.72, radiusY: 0.72 },
                            self.brush(rgba(1.0, 0.98, 0.90, 0.90)),
                        );
                    }
                }
            }
        }
    }

    fn draw_card_row1(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.cfg.theme.palette();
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

        let fmts = self.fmts(ui.cfg.theme);
        let tc_ease = smoothstep(0.0, 1.0, ui.track_change_t);
        let slide_dx = (1.0 - tc_ease) * 14.0 * ui.track_slide_dir;
        let tc_alpha = if ui.track_change_t < 0.999 {
            tc_ease
        } else {
            1.0
        };
        let tm_anim = rgba(text_main.r, text_main.g, text_main.b, text_main.a * tc_alpha);
        let ts_anim = rgba(text_sub.r, text_sub.g, text_sub.b, text_sub.a * tc_alpha);

        if ui.marquee_needed {
            let text_w = self.cached_title_w;
            let overflow = (text_w - layout.card_title.w + 14.0).max(0.0);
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
                    .PushAxisAlignedClip(&d2d_rect(layout.card_title), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            }
            let shifted = RectF::new(
                layout.card_title.x + offset + slide_dx,
                layout.card_title.y,
                text_w + 20.0,
                layout.card_title.h,
            );
            self.draw_text(title, shifted, &fmts.card_title, tm_anim, !light && tc_alpha > 0.35);
            unsafe {
                self.d2d_ctx.PopAxisAlignedClip();
            }
        } else {
            let shifted = RectF::new(
                layout.card_title.x + slide_dx,
                layout.card_title.y,
                layout.card_title.w,
                layout.card_title.h,
            );
            self.draw_text(
                title,
                shifted,
                &fmts.card_title,
                tm_anim,
                !light && tc_alpha > 0.35,
            );
        }
        let artist_rect = RectF::new(
            layout.card_artist.x + slide_dx * 0.65,
            layout.card_artist.y,
            layout.card_artist.w,
            layout.card_artist.h,
        );
        self.draw_text(
            artist,
            artist_rect,
            &fmts.card_artist,
            ts_anim,
            ui.cfg.theme == ThemeId::Minecraft && tc_alpha > 0.35,
        );

        // Top-right Action Buttons (Copy, Pin & Settings)
        if ui.media.connected {
            let copy_ok = ui.copy_confirm_t > 0.02;
            let accent = ui.effective_accent();
            self.draw_circle_btn(
                layout.copy_btn,
                copy_ok,
                ui.hover_amount(HitTarget::CopyBtn),
                ui.button_scale(HitTarget::CopyBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    if copy_ok {
                        let ck_alpha = (ui.copy_confirm_t * 3.0).min(1.0);
                        let ck_br = self.brush(rgb_a(accent, ck_alpha.max(0.85)));
                        ctx.DrawLine(
                            pt(cx - 4.2, cy + 0.4),
                            pt(cx - 1.2, cy + 3.4),
                            ck_br,
                            1.85,
                            Some(&self.round_stroke),
                        );
                        ctx.DrawLine(
                            pt(cx - 1.2, cy + 3.4),
                            pt(cx + 4.6, cy - 3.4),
                            ck_br,
                            1.85,
                            Some(&self.round_stroke),
                        );
                    } else {
                        // Minimal two-sheet copy icon
                        let back = rounded_rect(RectF::new(cx - 4.2, cy - 4.5, 6.2, 7.2), 1.2);
                        ctx.DrawRoundedRectangle(&back, br, 1.2, None);
                        let front = rounded_rect(RectF::new(cx - 1.6, cy - 2.0, 6.2, 7.2), 1.2);
                        ctx.DrawRoundedRectangle(&front, br, 1.35, None);
                    }
                },
            );
        }
        let pin_rot = -0.45 * ui.pin_t;
        let (ps, pc) = pin_rot.sin_cos();
        let rot_pt = |cx: f32, cy: f32, dx: f32, dy: f32| -> D2D_POINT_2F {
            pt(cx + dx * pc - dy * ps, cy + dx * ps + dy * pc)
        };
        self.draw_circle_btn(
            layout.pin_btn,
            ui.cfg.pinned_expanded,
            ui.hover_amount(HitTarget::PinBtn),
            ui.button_scale(HitTarget::PinBtn),
            ui,
            |ctx, cx, cy, br| unsafe {
                // Analytically rotated pushpin icon (preserves active row transform)
                ctx.DrawLine(rot_pt(cx, cy, -3.5, 3.5), rot_pt(cx, cy, 0.5, -0.5), br, 1.5, Some(&self.round_stroke));
                ctx.DrawLine(rot_pt(cx, cy, -2.0, -3.0), rot_pt(cx, cy, 3.0, 2.0), br, 1.5, Some(&self.round_stroke));
                ctx.DrawLine(rot_pt(cx, cy, 0.5, -0.5), rot_pt(cx, cy, 3.2, -3.2), br, 2.1, Some(&self.round_stroke));
            },
        );
        let gear_rot = ui.settings_t * (PI * 0.5);
        self.draw_circle_btn(
            layout.settings_btn,
            ui.mode == UiMode::Settings,
            ui.hover_amount(HitTarget::SettingsBtn),
            ui.button_scale(HitTarget::SettingsBtn),
            ui,
            |ctx, cx, cy, br| unsafe {
                // Analytically rotated gear icon (preserves active row transform)
                let ell = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 3.1,
                    radiusY: 3.1,
                };
                ctx.DrawEllipse(&ell, br, 1.45, None);
                for i in 0..6 {
                    let a = gear_rot + i as f32 * (PI / 3.0);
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

    fn draw_card_row2(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.cfg.theme.palette();
        let design = ui.cfg.theme.design();
        let text_muted = rgba_arr(pal.text_muted);

        // Progress Bar + Timestamps (styled per theme design)
        let pos_ms = ui.extrapolated_position_ms();
        let dur_ms = ui.media.duration_ms;
        let ratio = if dur_ms > 0 {
            (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let ph = ui.prog_hover_t;
        let (c1, c2) = ui.effective_palette();
        let track_bg = rgba_arr(pal.rail_bg);

        unsafe {
            match design.progress {
                ProgressStyle::LedSegments => {
                    let count = 24usize;
                    let gap = 2.6f32;
                    let seg_w = (layout.progress_rail.w - gap * (count as f32 - 1.0)) / count as f32;
                    let seg_h = lerp(5.5, 7.5, ph);
                    let sy = layout.progress_hit.y + (layout.progress_hit.h - seg_h) * 0.5;
                    let lit = (ratio * count as f32).round() as usize;
                    for i in 0..count {
                        let sx = layout.progress_rail.x + i as f32 * (seg_w + gap);
                        let sr = rounded_rect(RectF::new(sx, sy, seg_w, seg_h), 1.5);
                        if i < lit {
                            let frac = i as f32 / (count as f32 - 1.0);
                            let col = rgb_a(c1.lerp(c2, frac), 0.96);
                            self.d2d_ctx.FillRoundedRectangle(&sr, self.brush(col));
                        } else {
                            self.d2d_ctx.FillRoundedRectangle(&sr, self.brush(track_bg));
                        }
                    }
                }
                ProgressStyle::HairlineTick => {
                    let rail_h = lerp(2.0, 3.0, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx
                        .FillRectangle(&d2d_rect(rail_rect), self.brush(track_bg));
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(2.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(fill_rect), self.brush(rgb_a(c1, 0.98)));
                        // Crisp vertical cursor tick
                        let tick_h = lerp(9.0, 12.0, ph);
                        let tick = RectF::new(fill_rect.right() - 1.0, cy - tick_h * 0.5, 2.0, tick_h);
                        self.d2d_ctx
                            .FillRectangle(&d2d_rect(tick), self.brush(rgba(1.0, 1.0, 1.0, 0.98)));
                    }
                }
                ProgressStyle::Ticked => {
                    let rail_h = lerp(4.2, 6.0, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, 2.0),
                        self.brush(track_bg),
                    );
                    // Subtle architectural tick marks
                    let tick_br = self.brush(rgba(1.0, 1.0, 1.0, 0.18));
                    for i in 1..8 {
                        let tx = rail_rect.x + rail_rect.w * (i as f32 / 8.0);
                        self.d2d_ctx.DrawLine(
                            pt(tx, cy - 4.5),
                            pt(tx, cy + 4.5),
                            tick_br,
                            1.0,
                            None,
                        );
                    }
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, 2.0),
                            self.brush(rgb_a(c1, 0.96)),
                        );
                        if ph > 0.02 {
                            let s = 8.5 * ph;
                            let thumb = RectF::new(fill_rect.right() - s * 0.5, cy - s * 0.5, s, s);
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(thumb, 2.5),
                                self.brush(rgba_arr(pal.thumb)),
                            );
                        }
                    }
                }
                ProgressStyle::SolidSpotify => {
                    let rail_h = lerp(4.0, 6.0, ph);
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        layout.progress_hit.y + (layout.progress_hit.h - rail_h) * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, rail_h * 0.5),
                            self.brush(rgb_a(c1, 0.98)),
                        );
                        if ph > 0.02 {
                            let dr = 5.5 * ph;
                            let ell = D2D1_ELLIPSE {
                                point: pt(fill_rect.right(), rail_rect.y + rail_h * 0.5),
                                radiusX: dr,
                                radiusY: dr,
                            };
                            self.d2d_ctx.FillEllipse(
                                &ell,
                                self.brush(rgba(1.0, 1.0, 1.0, 0.98 * ph.min(1.0))),
                            );
                        }
                    }
                }
                ProgressStyle::HyperWave => {
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_h = lerp(3.4, 4.6, ph);
                    let fill_x = layout.progress_rail.x + layout.progress_rail.w * ratio;

                    // Unplayed straight track from playhead to right edge
                    if fill_x < layout.progress_rail.right() - 1.0 {
                        let rem = RectF::new(
                            fill_x,
                            cy - rail_h * 0.5,
                            layout.progress_rail.right() - fill_x,
                            rail_h,
                        );
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(rem, rail_h * 0.5),
                            self.brush(track_bg),
                        );
                    }

                    // Played HyperOS squiggly sine wave (amplitude pulses with real Spotify audio)
                    let played_w = (fill_x - layout.progress_rail.x).max(0.0);
                    if played_w > 1.5 {
                        let amp = if ui.media.playing {
                            lerp(2.6, 3.2, ph) * (0.35 + 0.95 * ui.audio_peak)
                        } else {
                            0.0
                        };
                        let phase = ui.anim_epoch.elapsed().as_secs_f32() * 6.0;
                        let step = 3.0f32;
                        let stroke_w = lerp(2.8, 3.6, ph);
                        let br = self.brush(rgb_a(c1, 0.98));
                        let mut x = layout.progress_rail.x;
                        let mut prev_y = cy + amp * ((x - layout.progress_rail.x) * 0.24 - phase).sin();
                        while x < fill_x {
                            let nx = (x + step).min(fill_x);
                            let ny = cy + amp * ((nx - layout.progress_rail.x) * 0.24 - phase).sin();
                            self.d2d_ctx.DrawLine(
                                pt(x, prev_y),
                                pt(nx, ny),
                                br,
                                stroke_w,
                                Some(&self.round_stroke),
                            );
                            x = nx;
                            prev_y = ny;
                        }
                    }

                    // Signature HyperOS vertical capsule thumb
                    let cap_w = lerp(4.2, 5.2, ph);
                    let cap_h = lerp(11.0, 14.0, ph);
                    let cap = RectF::new(
                        fill_x - cap_w * 0.5,
                        cy - cap_h * 0.5,
                        cap_w,
                        cap_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(cap, cap_w * 0.5),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.99)),
                    );
                }
                ProgressStyle::AnalogScale => {
                    // Retro AM/FM radio tuning dial scale with brass ticks & red needle
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_h = lerp(3.6, 4.8, ph);
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    // Recessed dark trough
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, 1.8),
                        self.brush(track_bg),
                    );
                    // 15 alternating tall/short brass calibration tick marks
                    let ticks = 14usize;
                    let tick_br = self.brush(rgba(0.91, 0.72, 0.40, 0.40));
                    for i in 0..=ticks {
                        let tx = rail_rect.x + rail_rect.w * (i as f32 / ticks as f32);
                        let half = if i % 2 == 0 { 5.5 } else { 3.2 };
                        self.d2d_ctx.DrawLine(
                            pt(tx, cy - half),
                            pt(tx, cy + half),
                            tick_br,
                            0.9,
                            None,
                        );
                    }
                    // Warm amber elapsed glow bar
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(2.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, 1.8),
                            self.brush(rgb_a(c1, 0.94)),
                        );
                    }
                    // Classic vintage red-orange tuning needle
                    let nx = rail_rect.x + rail_rect.w * ratio;
                    let nh = lerp(12.5, 15.0, ph);
                    let needle = RectF::new(nx - 1.2, cy - nh * 0.5, 2.4, nh);
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(needle, 1.0),
                        self.brush(rgba(0.92, 0.27, 0.16, 0.98)),
                    );
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(needle, 1.0),
                        self.brush(rgba(1.0, 0.85, 0.65, 0.55)),
                        0.6,
                        None,
                    );
                }
                ProgressStyle::AeroGloss => {
                    // Classic Windows 7 3D split-gloss cylindrical glass progress bar
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_h = lerp(5.5, 7.2, ph);
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    let rr = rounded_rect(rail_rect, rail_h * 0.5);
                    self.d2d_ctx.FillRoundedRectangle(&rr, self.brush(track_bg));
                    self.d2d_ctx
                        .DrawRoundedRectangle(&rr, self.brush(rgba(1.0, 1.0, 1.0, 0.36)), 0.8, None);
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        // Full deep cobalt bottom half
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, rail_h * 0.5),
                            self.brush(rgb_a(c2, 0.95)),
                        );
                        // Bright sky-cyan top half for 3D split-gloss depth
                        let top_rect =
                            RectF::new(fill_rect.x, fill_rect.y, fill_rect.w, rail_h * 0.48);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(top_rect, rail_h * 0.24),
                            self.brush(rgb_a(c1, 0.95)),
                        );
                        if fill_rect.w > rail_h {
                            self.d2d_ctx.DrawLine(
                                pt(fill_rect.x + rail_h * 0.4, fill_rect.y + 0.9),
                                pt(fill_rect.right() - rail_h * 0.4, fill_rect.y + 0.9),
                                self.brush(rgba(1.0, 1.0, 1.0, 0.45)),
                                0.8,
                                None,
                            );
                        }
                        if ph > 0.02 {
                            let tx = fill_rect.right();
                            let glow_r = 7.0 * ph;
                            let glow = D2D1_ELLIPSE {
                                point: pt(tx, cy),
                                radiusX: glow_r,
                                radiusY: glow_r,
                            };
                            self.d2d_ctx
                                .FillEllipse(&glow, self.brush(rgb_a(c1, 0.38 * ph)));
                            let core_r = 5.0 * ph;
                            let core = D2D1_ELLIPSE {
                                point: pt(tx, cy),
                                radiusX: core_r,
                                radiusY: core_r,
                            };
                            self.d2d_ctx
                                .FillEllipse(&core, self.brush(rgba_arr(pal.thumb)));
                            let spec = D2D1_ELLIPSE {
                                point: pt(tx, cy - core_r * 0.35),
                                radiusX: core_r * 0.52,
                                radiusY: core_r * 0.28,
                            };
                            self.d2d_ctx
                                .FillEllipse(&spec, self.brush(rgba(1.0, 1.0, 1.0, 0.92 * ph)));
                        }
                    }
                }
                ProgressStyle::WaVoiceWave => {
                    // Iconic WhatsApp Voice Note waveform scrubber with blue circular thumb
                    const WA_WAVE: [f32; 28] = [
                        0.30, 0.52, 0.85, 0.45, 0.68, 0.95, 0.72, 0.38, 0.60, 0.88, 1.00, 0.64,
                        0.42, 0.78, 0.92, 0.55, 0.35, 0.70, 0.86, 0.50, 0.94, 0.76, 0.40, 0.62,
                        0.84, 0.58, 0.36, 0.26,
                    ];
                    let count = WA_WAVE.len();
                    let gap = 2.6f32;
                    let bar_w =
                        ((layout.progress_rail.w - gap * (count as f32 - 1.0)) / count as f32)
                            .max(1.5);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    for (i, &h_frac) in WA_WAVE.iter().enumerate() {
                        let frac = i as f32 / (count as f32 - 1.0);
                        let bx = layout.progress_rail.x + i as f32 * (bar_w + gap);
                        let bh = 3.0 + 10.5 * h_frac;
                        let brr = rounded_rect(RectF::new(bx, cy - bh * 0.5, bar_w, bh), bar_w * 0.5);
                        let col = if frac <= ratio {
                            rgb_a(c1, 0.96)
                        } else {
                            track_bg
                        };
                        self.d2d_ctx.FillRoundedRectangle(&brr, self.brush(col));
                    }
                    // Signature WhatsApp blue read-receipt scrubber dot
                    let tx = layout.progress_rail.x + layout.progress_rail.w * ratio;
                    let tr = lerp(4.6, 6.0, ph);
                    let thumb_ell = D2D1_ELLIPSE {
                        point: pt(tx, cy),
                        radiusX: tr,
                        radiusY: tr,
                    };
                    self.d2d_ctx
                        .FillEllipse(&thumb_ell, self.brush(rgb_a(c2, 0.99)));
                    self.d2d_ctx.DrawEllipse(
                        &thumb_ell,
                        self.brush(rgba(0.04, 0.08, 0.10, 0.65)),
                        1.0,
                        None,
                    );
                }
                ProgressStyle::YtRedBar => {
                    // Signature YouTube Music thin red progress bar + always-visible red scrub dot
                    let rail_h = lerp(3.0, 4.5, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(
                            &rounded_rect(fill_rect, rail_h * 0.5),
                            self.brush(rgb_a(c1, 0.98)),
                        );
                    }
                    let fill_x = rail_rect.x + rail_rect.w * ratio;
                    if ph > 0.01 {
                        let halo = D2D1_ELLIPSE {
                            point: pt(fill_x, cy),
                            radiusX: 9.0 * ph,
                            radiusY: 9.0 * ph,
                        };
                        self.d2d_ctx
                            .FillEllipse(&halo, self.brush(rgb_a(c1, 0.28 * ph)));
                    }
                    let dot_r = lerp(4.4, 6.2, ph);
                    let dot = D2D1_ELLIPSE {
                        point: pt(fill_x, cy),
                        radiusX: dot_r,
                        radiusY: dot_r,
                    };
                    self.d2d_ctx.FillEllipse(&dot, self.brush(rgb_a(c1, 0.99)));
                }
                ProgressStyle::OrnateRail => {
                    let rail_h = lerp(3.0, 4.5, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.95) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.98) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, fill_rect.y),
                            pt(fill_rect.right(), fill_rect.y),
                            &stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), &lin);
                        }
                    }
                    // Silver diamond end-caps on rail
                    let cap_br = self.brush(rgb_a(c1, 0.80));
                    for ex in [rail_rect.x, rail_rect.right()] {
                        self.fill_triangle(&self.d2d_ctx, pt(ex, cy - 2.6), pt(ex + 2.4, cy), pt(ex, cy + 2.6), cap_br);
                        self.fill_triangle(&self.d2d_ctx, pt(ex, cy - 2.6), pt(ex, cy + 2.6), pt(ex - 2.4, cy), cap_br);
                    }
                    // Rotated 4-point golden diamond thumb with crisp white outline glint
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dr = lerp(4.2, 5.6, ph);
                    let gold_br = self.brush(rgb_a(c2, 0.99));
                    let p_top = pt(tx, cy - dr);
                    let p_right = pt(tx + dr, cy);
                    let p_bot = pt(tx, cy + dr);
                    let p_left = pt(tx - dr, cy);
                    self.fill_triangle(&self.d2d_ctx, p_top, p_right, p_bot, gold_br);
                    self.fill_triangle(&self.d2d_ctx, p_top, p_bot, p_left, gold_br);
                    let wbr = self.brush(rgba(1.0, 0.98, 0.92, 0.72));
                    self.d2d_ctx.DrawLine(p_top, p_right, wbr, 0.8, None);
                    self.d2d_ctx.DrawLine(p_right, p_bot, wbr, 0.8, None);
                    self.d2d_ctx.DrawLine(p_bot, p_left, wbr, 0.8, None);
                    self.d2d_ctx.DrawLine(p_left, p_top, wbr, 0.8, None);
                    let glint = D2D1_ELLIPSE { point: pt(tx, cy), radiusX: 1.3, radiusY: 1.3 };
                    self.d2d_ctx.FillEllipse(&glint, self.brush(rgba(1.0, 0.97, 0.88, 0.95)));
                }
                ProgressStyle::ZzzHazard => {
                    let rail_h = lerp(5.5, 7.5, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, 2.0), self.brush(track_bg));
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, 2.0), self.brush(rgb_a(c1, 0.98)));
                        // Slanted dark hazard notches along played bar
                        let notch_br = self.brush(rgba(0.08, 0.08, 0.09, 0.55));
                        let mut nx = fill_rect.x + 6.0;
                        while nx < fill_rect.right() - 2.0 {
                            self.d2d_ctx.DrawLine(
                                pt(nx, fill_rect.y),
                                pt(nx - 3.0, fill_rect.bottom()),
                                notch_br,
                                1.8,
                                None,
                            );
                            nx += 9.0;
                        }
                    }
                    // Pitch-black outer housing border around full rail
                    self.d2d_ctx.DrawRoundedRectangle(
                        &rounded_rect(rail_rect, 2.0),
                        self.brush(rgba(0.0, 0.0, 0.0, 0.88)),
                        1.2,
                        None,
                    );
                    // Bold orange rectangular vertical needle block with white center hairline
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let th = lerp(10.5, 13.0, ph);
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(tx - 2.25, cy - th * 0.5, 4.5, th)),
                        self.brush(rgb_a(c2, 0.99)),
                    );
                    self.d2d_ctx.DrawLine(
                        pt(tx, cy - th * 0.5 + 1.0),
                        pt(tx, cy + th * 0.5 - 1.0),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.88)),
                        1.0,
                        None,
                    );
                }
                ProgressStyle::WarpTrail => {
                    // Upgraded Astral Express Train on Starlight Railway Track
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rx = layout.progress_rail.x;
                    let rw = layout.progress_rail.w;
                    let rail_top_y = cy + 2.8;
                    let rail_bot_y = cy + 4.3;
                    let t = ui.anim_epoch.elapsed().as_secs_f32();
                    let shimmer = if ui.media.playing {
                        0.88 + 0.12 * (t * 5.0).sin()
                    } else {
                        0.92
                    };

                    // 1. Subtle starlight railway cross-ties + twin tracks + 0%/100% station star nodes
                    let tie_br = self.brush(rgb_a(c1, 0.16));
                    let mut tx_tie = rx + 4.0;
                    while tx_tie < rx + rw - 3.0 {
                        self.d2d_ctx.DrawLine(
                            pt(tx_tie, rail_top_y - 0.3),
                            pt(tx_tie, rail_bot_y + 0.3),
                            tie_br,
                            0.8,
                            None,
                        );
                        tx_tie += 11.0;
                    }
                    self.d2d_ctx.DrawLine(
                        pt(rx, rail_top_y),
                        pt(rx + rw, rail_top_y),
                        self.brush(rgb_a(c1, 0.44)),
                        0.95,
                        None,
                    );
                    self.d2d_ctx.DrawLine(
                        pt(rx, rail_bot_y),
                        pt(rx + rw, rail_bot_y),
                        self.brush(rgb_a(c2, 0.28)),
                        0.85,
                        None,
                    );
                    let st_y = (rail_top_y + rail_bot_y) * 0.5;
                    for sx in [rx, rx + rw] {
                        let d = 2.2f32;
                        let sbr = self.brush(rgb_a(c1, 0.78));
                        self.fill_triangle(&self.d2d_ctx, pt(sx, st_y - d), pt(sx + d, st_y), pt(sx, st_y + d), sbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx, st_y - d), pt(sx, st_y + d), pt(sx - d, st_y), sbr);
                    }

                    // Compute train geometry first so comet tail locks precisely to the rear car
                    let tx = rx + rw * ratio;
                    let loco_w = 23.0f32;
                    let loco_h = lerp(7.6, 8.6, ph);
                    let loco_right = tx.clamp(rx + 8.0, rx + rw);
                    let loco_left = (loco_right - loco_w).max(rx);
                    let body_w = (loco_right - loco_left).max(6.0);
                    let body_top = rail_top_y - loco_h - 0.8;

                    let car_w = 15.5f32;
                    let car_h = lerp(6.6, 7.6, ph);
                    let car_gap = 2.4f32;
                    let car_top = rail_top_y - car_h - 0.8;

                    let mut visible_cars = 0usize;
                    let mut probe_right = loco_left - car_gap;
                    for _ in 0..3 {
                        if probe_right - car_w < rx {
                            break;
                        }
                        visible_cars += 1;
                        probe_right -= car_w + car_gap;
                    }
                    let tail_x = if visible_cars > 0 {
                        probe_right + car_gap
                    } else {
                        loco_left
                    };

                    // 2. Tapered comet warp exhaust trail + animated starlight sparks behind the train
                    let trail_y = rail_top_y - 2.6;
                    if tail_x > rx + 2.0 {
                        let aura_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.45, 0.32, 0.88, 0.0) },
                            D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(c2, 0.24 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.36 * shimmer) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(rx, trail_y), pt(tail_x, trail_y), &aura_stops) {
                            self.fill_triangle(&self.d2d_ctx, pt(rx, trail_y), pt(tail_x, trail_y - 3.2), pt(tail_x, trail_y + 3.2), &lin);
                        }
                        let core_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.55, 0.40, 0.96, 0.08) },
                            D2D1_GRADIENT_STOP { position: 0.52, color: rgb_a(c2, 0.78 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.98 * shimmer) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(rx, trail_y), pt(tail_x, trail_y), &core_stops) {
                            self.fill_triangle(&self.d2d_ctx, pt(rx, trail_y - 0.2), pt(tail_x, trail_y - 1.2), pt(tail_x, trail_y + 1.1), &lin);
                        }
                        // Drifting sparks fading backward along comet trail
                        let trail_len = tail_x - rx;
                        for si in 0..5usize {
                            let phase = if ui.media.playing {
                                (t * 0.65 + si as f32 * 0.20).fract()
                            } else {
                                0.12 + si as f32 * 0.19
                            };
                            let sx = tail_x - phase * trail_len;
                            let y_off = ((si as f32 * 2.3 + 0.8).sin()) * (1.2 + phase * 1.4);
                            let fade = (1.0 - phase).clamp(0.0, 1.0);
                            let col = if si % 2 == 0 {
                                rgb_a(c1, fade * 0.92 * shimmer)
                            } else {
                                rgb_a(c2, fade * 0.88 * shimmer)
                            };
                            let sr = 0.65 + fade * 0.75;
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: pt(sx, trail_y + y_off), radiusX: sr, radiusY: sr },
                                self.brush(col),
                            );
                        }
                    }

                    let hull_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.082, 0.133, 0.271, 0.99) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.024, 0.035, 0.078, 0.99) },
                    ];
                    let crimson = rgba(0.863, 0.196, 0.282, 0.98);
                    let ivory_cream = rgba(0.98, 0.94, 0.84, 0.96);
                    let win_glow = rgba(1.0, 0.90, 0.56, 0.94 * shimmer);
                    let rail_win_glow = rgba(1.0, 0.88, 0.50, 0.16 * shimmer);
                    let bogie_dark = rgba(0.05, 0.07, 0.14, 0.95);

                    // 3. Coupled passenger carriages (navy->black gradient, ivory roof, crimson stripe, warm rail glow & double bogies)
                    let mut c_right = loco_left - car_gap;
                    for _ in 0..visible_cars {
                        let c_left = c_right - car_w;
                        // Dark shadow gap + golden coupler bar + roof connector
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(c_right, car_top + 1.4, car_gap, car_h - 2.0)),
                            self.brush(rgba(0.02, 0.03, 0.07, 0.65)),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(c_right, rail_top_y - 2.2),
                            pt(c_right + car_gap, rail_top_y - 2.2),
                            self.brush(rgb_a(c1, 0.90)),
                            1.15,
                            None,
                        );
                        self.d2d_ctx.DrawLine(
                            pt(c_right + 0.2, car_top + 1.2),
                            pt(c_right + car_gap - 0.2, car_top + 1.2),
                            self.brush(rgb_a(c1, 0.45)),
                            0.8,
                            None,
                        );

                        // Warm window glow spilled onto rail
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: pt(c_left + car_w * 0.5, rail_top_y + 0.2), radiusX: car_w * 0.44, radiusY: 1.5 },
                            self.brush(rail_win_glow),
                        );

                        let crect = RectF::new(c_left, car_top, car_w, car_h);
                        if let Ok(hull) = self.create_linear_brush(pt(c_left, car_top), pt(c_left, car_top + car_h), &hull_stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(crect, 1.3), &hull);
                        } else {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(crect, 1.3), self.brush(rgba(0.06, 0.10, 0.22, 0.98)));
                        }
                        // Ivory-cream roof band + golden hairline trim
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(c_left + 0.8, car_top, car_w - 1.6, 1.35)),
                            self.brush(ivory_cream),
                        );
                        self.d2d_ctx.DrawLine(pt(c_left + 0.8, car_top + 1.4), pt(c_right - 0.8, car_top + 1.4), self.brush(rgb_a(c1, 0.85)), 0.7, None);
                        // Crisp crimson waist stripe
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(c_left + 0.5, car_top + car_h * 0.62, car_w - 1.0, 1.2)),
                            self.brush(crimson),
                        );
                        self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(crect, 1.3), self.brush(rgb_a(c1, 0.65)), 0.65, None);
                        // 3 warm-amber cabin windows
                        for wi in 0..3 {
                            let wx = c_left + 2.2 + wi as f32 * 4.2;
                            self.d2d_ctx.FillRectangle(
                                &d2d_rect(RectF::new(wx, car_top + 2.1, 2.7, 1.9)),
                                self.brush(win_glow),
                            );
                        }
                        // Twin dark-frame double bogies (2 pairs of wheels per car)
                        for b_x in [c_left + 1.8, c_right - 5.8] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(b_x, rail_top_y - 1.1, 4.0, 1.0)), self.brush(bogie_dark));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 0.9, rail_top_y - 0.15), radiusX: 0.82, radiusY: 0.82 }, self.brush(rgb_a(c1, 0.95)));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 3.1, rail_top_y - 0.15), radiusX: 0.82, radiusY: 0.82 }, self.brush(rgb_a(c1, 0.95)));
                        }
                        c_right = c_left - car_gap;
                    }

                    // 4. Refined Two-Tier Astral Express Locomotive
                    let nose_tip_x = (loco_right + 5.8).min(rx + rw + 6.0);
                    let hl_y = body_top + loco_h * 0.56;
                    let beam_end = (nose_tip_x + 20.0).min(rx + rw + 14.0);
                    if beam_end > nose_tip_x + 2.0 {
                        let beam_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.42 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 0.55, color: rgb_a(c1, 0.16 * shimmer) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                        ];
                        if let Ok(beam_br) = self.create_linear_brush(pt(nose_tip_x - 1.0, hl_y), pt(beam_end, hl_y), &beam_stops) {
                            self.fill_triangle(
                                &self.d2d_ctx,
                                pt(nose_tip_x - 0.5, hl_y - 0.6),
                                pt(beam_end, hl_y - 5.2),
                                pt(beam_end, hl_y + 4.4),
                                &beam_br,
                            );
                        }
                    }

                    // Lower aerodynamic front hood + raised rear cab (two-tier silhouette)
                    let hood_top = body_top + 1.5;
                    let lrect = RectF::new(loco_left, hood_top, body_w, loco_h - 1.5);
                    if let Ok(hull) = self.create_linear_brush(pt(loco_left, body_top), pt(loco_left, rail_top_y - 0.8), &hull_stops) {
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(lrect, 1.4), &hull);
                        if body_w >= 11.0 {
                            let cab_w = (body_w * 0.56).min(13.2);
                            let cab_rect = RectF::new(loco_left, body_top, cab_w, loco_h);
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(cab_rect, 1.5), &hull);
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(loco_left + 0.8, body_top, cab_w - 1.6, 1.35)), self.brush(ivory_cream));
                            self.d2d_ctx.DrawLine(pt(loco_left + 0.8, body_top + 1.4), pt(loco_left + cab_w - 0.4, body_top + 1.4), self.brush(rgb_a(c1, 0.88)), 0.75, None);
                            // Angled panoramic cyan windshield + white specular glint
                            let ws_l = loco_left + cab_w - 3.6;
                            let ws_r = loco_left + cab_w + 1.6;
                            let ws_t = body_top + 1.8;
                            let ws_b = hood_top + 2.4;
                            self.fill_triangle(&self.d2d_ctx, pt(ws_l, ws_t), pt(ws_r, ws_b), pt(ws_l, ws_b), self.brush(rgb_a(c2, 0.96)));
                            self.fill_triangle(&self.d2d_ctx, pt(ws_l, ws_t), pt(ws_l + 2.6, ws_t), pt(ws_r, ws_b), self.brush(rgb_a(c2, 0.96)));
                            self.d2d_ctx.DrawLine(pt(ws_l + 0.5, ws_t + 0.3), pt(ws_l + 2.1, ws_t + 0.3), self.brush(rgba(1.0, 1.0, 1.0, 0.82)), 0.75, None);
                        }
                    }

                    // Aerodynamic ivory-gold nose cone
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(loco_right - 1.2, hood_top + 0.3),
                        pt(nose_tip_x, rail_top_y - 2.3),
                        pt(loco_right - 1.2, rail_top_y - 0.9),
                        self.brush(ivory_cream),
                    );
                    self.d2d_ctx.DrawLine(
                        pt(loco_left + 0.8, hood_top + 0.4),
                        pt(loco_right - 0.4, hood_top + 0.4),
                        self.brush(rgb_a(c1, 0.90)),
                        0.8,
                        None,
                    );
                    // Bold crimson waist stripe across locomotive
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(loco_left + 0.6, rail_top_y - 3.6, body_w - 0.4, 1.3)),
                        self.brush(crimson),
                    );
                    // Golden front cowcatcher / bumper wedge
                    self.fill_triangle(
                        &self.d2d_ctx,
                        pt(loco_right - 0.8, rail_top_y - 2.4),
                        pt(nose_tip_x + 0.8, rail_top_y - 0.5),
                        pt(loco_right - 0.8, rail_top_y - 0.5),
                        self.brush(rgb_a(c1, 0.96)),
                    );
                    // Tiny golden steam-star funnel & soft floating spark above front hood
                    let fx = (loco_right - 2.4).max(loco_left + 3.0);
                    self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(fx - 1.0, hood_top - 1.2, 2.0, 1.4)), self.brush(rgb_a(c1, 0.90)));
                    let sp_y = hood_top - 2.7 - (if ui.media.playing { (t * 6.0).sin() * 0.5 } else { 0.0 });
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(fx, sp_y), radiusX: 1.25, radiusY: 1.25 }, self.brush(rgb_a(c1, 0.96 * shimmer)));
                    self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(fx - 3.2, sp_y - 0.9), radiusX: 0.75, radiusY: 0.75 }, self.brush(rgb_a(c2, 0.65 * shimmer)));
                    // Twin double bogies on locomotive
                    if body_w >= 14.0 {
                        for b_x in [loco_left + 2.2, loco_right - 6.2] {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(b_x, rail_top_y - 1.15, 4.4, 1.05)), self.brush(bogie_dark));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 1.0, rail_top_y - 0.15), radiusX: 0.9, radiusY: 0.9 }, self.brush(rgb_a(c1, 0.96)));
                            self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(b_x + 3.4, rail_top_y - 0.15), radiusX: 0.9, radiusY: 0.9 }, self.brush(rgb_a(c1, 0.96)));
                        }
                    } else {
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(loco_left + 2.8, rail_top_y - 0.15), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgb_a(c1, 0.96)));
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(loco_right - 2.4, rail_top_y - 0.15), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgb_a(c1, 0.96)));
                    }
                }
                ProgressStyle::DiscordBar => {
                    let rail_h = lerp(4.0, 5.6, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, rail_h * 0.5), self.brush(track_bg));
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), self.brush(rgb_a(c1, 0.98)));
                    }
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dot_r = lerp(4.2, 5.8, ph);
                    let dot = D2D1_ELLIPSE { point: pt(tx, cy), radiusX: dot_r, radiusY: dot_r };
                    self.d2d_ctx.FillEllipse(&dot, self.brush(rgba(1.0, 1.0, 1.0, 0.99)));
                }
                ProgressStyle::XpBar => {
                    // Authentic Minecraft Experience (XP) Bar
                    let rail_h = lerp(6.5, 8.0, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        cy - rail_h * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRectangle(&d2d_rect(rail_rect), self.brush(rgba(0.075, 0.133, 0.063, 0.95)));
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(2.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        self.d2d_ctx.FillRectangle(&d2d_rect(fill_rect), self.brush(rgb_a(c1, 0.98)));
                        // Bright lime top highlight & dark green bottom shade strips
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(fill_rect.x, fill_rect.y, fill_w, 2.0)),
                            self.brush(rgba(0.72, 1.0, 0.42, 0.72)),
                        );
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(fill_rect.x, fill_rect.bottom() - 1.8, fill_w, 1.8)),
                            self.brush(rgba(0.30, 0.66, 0.09, 0.85)),
                        );
                    }
                    // 18 crisp 1px black vertical segment notches
                    let tick_br = self.brush(rgba(0.0, 0.0, 0.0, 0.80));
                    for i in 1..18 {
                        let tx = rail_rect.x + rail_rect.w * (i as f32 / 18.0);
                        self.d2d_ctx.DrawLine(pt(tx, rail_rect.y), pt(tx, rail_rect.bottom()), tick_br, 1.0, None);
                    }
                    self.d2d_ctx.DrawRectangle(&d2d_rect(rail_rect), self.brush(rgba(0.0, 0.0, 0.0, 0.96)), 1.2, None);
                    // Glowing pixel XP Orb square at progress tip
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let orb = RectF::new(tx - 2.5, cy - 2.5, 5.0, 5.0);
                    self.d2d_ctx.FillRectangle(&d2d_rect(orb), self.brush(rgb_a(c1, 1.0)));
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(orb.x + 1.0, orb.y + 1.0, 2.0, 2.0)),
                        self.brush(rgba(1.0, 1.0, 0.84, 0.96)),
                    );
                    self.d2d_ctx.DrawRectangle(&d2d_rect(orb), self.brush(rgba(0.0, 0.0, 0.0, 0.95)), 1.0, None);
                }
                ProgressStyle::ArmorPlates => {
                    let rail_h = lerp(5.0, 6.8, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let gap = 4.0f32;
                    let seg_w = (layout.progress_rail.w - gap * 2.0) / 3.0;
                    for i in 0..3 {
                        let sx = layout.progress_rail.x + i as f32 * (seg_w + gap);
                        let srect = RectF::new(sx, cy - rail_h * 0.5, seg_w, rail_h);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(srect, 1.5), self.brush(track_bg));
                        let seg_frac = ((ratio * 3.0) - i as f32).clamp(0.0, 1.0);
                        if seg_frac > 0.005 {
                            let frect = RectF::new(sx, srect.y, seg_w * seg_frac, rail_h);
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(frect, 1.5), self.brush(rgb_a(c1, 0.98)));
                        }
                    }
                    let tx = layout.progress_rail.x + layout.progress_rail.w * ratio;
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(tx - 1.3, cy - 5.5, 2.6, 11.0)),
                        self.brush(rgb_a(c2, 0.98)),
                    );
                }
                ProgressStyle::MoodBar => {
                    let rail_h = lerp(6.0, 7.6, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5;
                    let rail_rect = RectF::new(layout.progress_rail.x, cy - rail_h * 0.5, layout.progress_rail.w, rail_h);
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, rail_h * 0.5), self.brush(track_bg));
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(rail_rect, rail_h * 0.5), self.brush(rgb_a(c2, 0.28)), 0.9, None);
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.45, 0.95, 0.34, 0.98) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(fill_rect.x, fill_rect.y), pt(fill_rect.right(), fill_rect.y), &stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, rail_h * 0.5), &lin);
                        }
                        // Glossy top-half highlight
                        let gloss = RectF::new(fill_rect.x + 1.5, fill_rect.y + 0.8, (fill_w - 3.0).max(1.0), rail_h * 0.42);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(gloss, gloss.h * 0.5), self.brush(rgba(1.0, 1.0, 1.0, 0.40)));
                    }
                    // 3 subtle quarter-tick dividers
                    for qi in 1..4 {
                        let qx = rail_rect.x + rail_rect.w * (qi as f32 * 0.25);
                        self.d2d_ctx.DrawLine(pt(qx, rail_rect.y + 0.8), pt(qx, rail_rect.bottom() - 0.8), self.brush(rgba(1.0, 1.0, 1.0, 0.55)), 0.9, None);
                    }
                    // Faceted green crystal diamond thumb
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dh = lerp(6.6, 8.2, ph);
                    let dw = dh * 0.58;
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx - dw, cy), pt(tx, cy + dh), self.brush(rgba(0.36, 0.95, 0.38, 1.0)));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx, cy + dh), pt(tx + dw, cy), self.brush(rgba(0.08, 0.62, 0.20, 1.0)));
                    self.d2d_ctx.DrawLine(pt(tx, cy - dh), pt(tx - dw, cy), self.brush(rgba(1.0, 1.0, 1.0, 0.85)), 0.9, None);
                }
                ProgressStyle::ManaBar => {
                    // MLBB 5-Tier Mythic / Kill-Streak Progress Bar (Royal Violet -> Crimson-Magenta -> Blazing Gold)
                    let rail_h = lerp(5.4, 6.8, ph);
                    let cy = layout.progress_hit.y + layout.progress_hit.h * 0.5 - 0.8;
                    let rail_rect = RectF::new(layout.progress_rail.x, cy - rail_h * 0.5, layout.progress_rail.w, rail_h);
                    self.d2d_ctx.FillRoundedRectangle(&rounded_rect(rail_rect, 2.2), self.brush(track_bg));
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(rail_rect, 2.2), self.brush(rgb_a(c1, 0.54)), 0.9, None);
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(4.0);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.545, 0.239, 1.0, 0.98) },
                            D2D1_GRADIENT_STOP { position: 0.54, color: rgb_a(c2, 0.98) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.99) },
                        ];
                        if let Ok(lin) = self.create_linear_brush(pt(fill_rect.x, fill_rect.y), pt(fill_rect.right(), fill_rect.y), &stops) {
                            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(fill_rect, 2.0), &lin);
                        }
                        let gloss = RectF::new(fill_rect.x + 1.0, fill_rect.y + 0.7, (fill_w - 2.0).max(1.0), rail_h * 0.35);
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(gloss, 0.9), self.brush(rgba(1.0, 0.96, 0.86, 0.36)));
                    }
                    // 4 golden milestone ticks (First Blood / Double / Triple / Maniac / SAVAGE)
                    for si in 1..5 {
                        let sx = rail_rect.x + rail_rect.w * (si as f32 * 0.20);
                        self.d2d_ctx.DrawLine(pt(sx, rail_rect.y + 0.6), pt(sx, rail_rect.bottom() - 0.6), self.brush(rgba(1.0, 0.85, 0.45, 0.55)), 0.9, None);
                    }
                    // Thin blazing gold rank-glow underline
                    self.d2d_ctx.DrawLine(
                        pt(rail_rect.x + 1.0, rail_rect.bottom() + 1.8),
                        pt(rail_rect.x + rail_rect.w * ratio.max(0.08), rail_rect.bottom() + 1.8),
                        self.brush(rgb_a(c1, 0.62)),
                        1.0,
                        None,
                    );
                    // Winged Mythical Glory crest cursor
                    let tx = rail_rect.x + rail_rect.w * ratio;
                    let dh = lerp(7.0, 8.6, ph);
                    let dw = dh * 0.64;
                    let gbr = self.brush(rgb_a(c1, 1.0));
                    self.fill_triangle(&self.d2d_ctx, pt(tx - dw - 3.2, cy - 0.6), pt(tx - dw + 0.2, cy - 2.2), pt(tx - dw + 0.2, cy + 1.8), gbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx + dw + 3.2, cy - 0.6), pt(tx + dw - 0.2, cy - 2.2), pt(tx + dw - 0.2, cy + 1.8), gbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx - dw, cy), pt(tx, cy + dh), gbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - dh), pt(tx, cy + dh), pt(tx + dw, cy), gbr);
                    let idh = dh * 0.54;
                    let idw = dw * 0.54;
                    let cbr = self.brush(rgb_a(c2, 0.98));
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idh), pt(tx - idw, cy), pt(tx, cy + idh), cbr);
                    self.fill_triangle(&self.d2d_ctx, pt(tx, cy - idh), pt(tx, cy + idh), pt(tx + idw, cy), cbr);
                    self.d2d_ctx.DrawLine(pt(tx, cy - dh), pt(tx - dw, cy), self.brush(rgba(1.0, 0.96, 0.84, 0.92)), 0.9, None);
                }
                ProgressStyle::ThickPill | ProgressStyle::SmoothGradient => {
                    let rail_h = if design.progress == ProgressStyle::ThickPill {
                        lerp(6.5, 8.5, ph)
                    } else {
                        lerp(4.5, 6.5, ph)
                    };
                    let rail_rect = RectF::new(
                        layout.progress_rail.x,
                        layout.progress_hit.y + (layout.progress_hit.h - rail_h) * 0.5,
                        layout.progress_rail.w,
                        rail_h,
                    );
                    self.d2d_ctx.FillRoundedRectangle(
                        &rounded_rect(rail_rect, rail_h * 0.5),
                        self.brush(track_bg),
                    );
                    if ratio > 0.002 {
                        let fill_w = (rail_rect.w * ratio).max(rail_h);
                        let fill_rect = RectF::new(rail_rect.x, rail_rect.y, fill_w, rail_h);
                        let start_col = if design.progress == ProgressStyle::ThickPill {
                            rgb_a(c2, 0.92)
                        } else {
                            rgba(1.0, 1.0, 1.0, 0.90)
                        };
                        let stops = [
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: start_col,
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: rgb_a(c1, 0.98),
                            },
                        ];
                        if let Ok(lin) = self.create_linear_brush(
                            pt(fill_rect.x, fill_rect.y),
                            pt(fill_rect.right(), fill_rect.y),
                            &stops,
                        ) {
                            self.d2d_ctx.FillRoundedRectangle(
                                &rounded_rect(fill_rect, rail_h * 0.5),
                                &lin,
                            );
                        }
                        if ph > 0.02 {
                            let dr = 5.5 * ph;
                            let ell = D2D1_ELLIPSE {
                                point: pt(fill_rect.right(), rail_rect.y + rail_h * 0.5),
                                radiusX: dr,
                                radiusY: dr,
                            };
                            self.d2d_ctx.FillEllipse(
                                &ell,
                                self.brush(rgba(1.0, 1.0, 1.0, 0.98 * ph.min(1.0))),
                            );
                        }
                    }
                }
            }
        }
        let fmts = self.fmts(ui.cfg.theme);
        self.draw_text(
            &format_time(pos_ms),
            layout.time_elapsed,
            &fmts.small_left,
            text_muted,
            false,
        );
        self.draw_text(
            &format_time(dur_ms),
            layout.time_total,
            &fmts.small_right,
            text_muted,
            false,
        );
    }

    fn draw_card_row3(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.cfg.theme.palette();
        let text_sub = rgba_arr(pal.text_sub);

        // Playback Controls OR "Abrir música" button
        if ui.media.connected {
            let prev_dx = -3.2 * (ui.prev_kick_t * PI).sin();
            self.draw_circle_btn(
                layout.prev_btn,
                false,
                ui.hover_amount(HitTarget::PrevBtn),
                ui.button_scale(HitTarget::PrevBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    let cx = cx + prev_dx;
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
            let morph = ui.play_morph_t.clamp(0.0, 1.0);
            self.draw_circle_btn(
                layout.play_pause_btn,
                true,
                ui.hover_amount(HitTarget::PlayPauseBtn),
                ui.button_scale(HitTarget::PlayPauseBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    if morph <= 0.01 {
                        self.fill_triangle(
                            ctx,
                            pt(cx - 4.0, cy - 6.2),
                            pt(cx + 6.4, cy),
                            pt(cx - 4.0, cy + 6.2),
                            br,
                        );
                    } else if morph >= 0.99 {
                        ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(cx - 5.0, cy - 6.0, 3.5, 12.0), 1.2),
                            br,
                        );
                        ctx.FillRoundedRectangle(
                            &rounded_rect(RectF::new(cx + 1.5, cy - 6.0, 3.5, 12.0), 1.2),
                            br,
                        );
                    } else {
                        // Geometric 2-quad morph: Play triangle split horizontally <-> two Pause bars
                        let m = smoothstep(0.0, 1.0, morph);
                        // Left quad: top half of triangle -> left pause bar
                        let l_p1 = pt(lerp(cx - 4.0, cx - 5.0, m), lerp(cy - 6.2, cy - 6.0, m));
                        let l_p2 = pt(lerp(cx + 1.2, cx - 1.5, m), lerp(cy - 3.1, cy - 6.0, m));
                        let l_p3 = pt(lerp(cx + 1.2, cx - 1.5, m), lerp(cy + 3.1, cy + 6.0, m));
                        let l_p4 = pt(lerp(cx - 4.0, cx - 5.0, m), lerp(cy + 6.2, cy + 6.0, m));
                        self.fill_quad(ctx, l_p1, l_p2, l_p3, l_p4, br);
                        // Right quad: triangle tip -> right pause bar
                        let r_p1 = pt(lerp(cx + 1.2, cx + 1.5, m), lerp(cy - 3.1, cy - 6.0, m));
                        let r_p2 = pt(lerp(cx + 6.4, cx + 5.0, m), lerp(cy, cy - 6.0, m));
                        let r_p3 = pt(lerp(cx + 6.4, cx + 5.0, m), lerp(cy, cy + 6.0, m));
                        let r_p4 = pt(lerp(cx + 1.2, cx + 1.5, m), lerp(cy + 3.1, cy + 6.0, m));
                        self.fill_quad(ctx, r_p1, r_p2, r_p3, r_p4, br);
                    }
                },
            );
            let next_dx = 3.2 * (ui.next_kick_t * PI).sin();
            self.draw_circle_btn(
                layout.next_btn,
                false,
                ui.hover_amount(HitTarget::NextBtn),
                ui.button_scale(HitTarget::NextBtn),
                ui,
                |ctx, cx, cy, br| unsafe {
                    let cx = cx + next_dx;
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
            let sc = ui.button_scale(HitTarget::OpenSpotifyBtn);
            let r = layout.open_spotify_btn;
            let (rcx, rcy) = r.center();
            let sw = r.w * (1.0 + (sc - 1.0) * 0.65);
            let sh = r.h * (1.0 + (sc - 1.0) * 0.65);
            let lifted = RectF::new(rcx - sw * 0.5, rcy - sh * 0.5 - 1.2 * hov, sw, sh);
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
                &self.fmts(ui.cfg.theme).btn_label,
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
            pal.surface_bg[3] * cap_alpha,
        );
        let cap_bd = rgba(
            pal.surface_bd[0],
            pal.surface_bd[1],
            pal.surface_bd[2],
            pal.surface_bd[3] * cap_alpha,
        );
        let cap_rr = rounded_rect(layout.vol_capsule, ui.cfg.theme.design().capsule_radius);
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
                    let w1_a = (ui.audio.volume / 0.35).clamp(0.25, 1.0);
                    let w1_br = self.brush(rgba(pal.text_main[0], pal.text_main[1], pal.text_main[2], 0.92 * cap_alpha * w1_a));
                    let w1_h = lerp(1.6, 2.5, w1_a);
                    self.d2d_ctx.DrawLine(
                        pt(mcx + 2.6, mcy - w1_h),
                        pt(mcx + 3.5, mcy),
                        w1_br,
                        1.2,
                        Some(&self.round_stroke),
                    );
                    self.d2d_ctx.DrawLine(
                        pt(mcx + 3.5, mcy),
                        pt(mcx + 2.6, mcy + w1_h),
                        w1_br,
                        1.2,
                        Some(&self.round_stroke),
                    );
                    let w2_a = ((ui.audio.volume - 0.35) / 0.45).clamp(0.0, 1.0);
                    if w2_a > 0.04 {
                        let w2_br = self.brush(rgba(pal.text_main[0], pal.text_main[1], pal.text_main[2], 0.92 * cap_alpha * w2_a));
                        let w2_h = lerp(2.8, 4.3, w2_a);
                        self.d2d_ctx.DrawLine(
                            pt(mcx + 5.0, mcy - w2_h),
                            pt(mcx + 6.2, mcy),
                            w2_br,
                            1.2,
                            Some(&self.round_stroke),
                        );
                        self.d2d_ctx.DrawLine(
                            pt(mcx + 6.2, mcy),
                            pt(mcx + 5.0, mcy + w2_h),
                            w2_br,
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
        let pct_str = if !ui.audio.available {
            "--".to_string()
        } else if ui.audio.muted {
            "0%".to_string()
        } else {
            format!("{}%", (ui.audio.volume * 100.0).round() as i32)
        };
        self.draw_text(
            &pct_str,
            layout.vol_pct,
            &self.fmts(ui.cfg.theme).small_right,
            text_sub,
            false,
        );
    }

    fn draw_settings(&self, layout: &Layout, ui: &UiState) {
        let pal = ui.cfg.theme.palette();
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

        let fmts = self.fmts(ui.cfg.theme);
        let design = ui.cfg.theme.design();
        let accent = ui.effective_accent();

        // Segmented tab bar (Ajustes | Temas) with sliding spring indicator
        let tab_r = design.chip_radius.min(13.0);
        let inner_r = (tab_r - 2.0).max(1.5);
        unsafe {
            let track_bg = rgba(
                pal.surface_bg[0],
                pal.surface_bg[1],
                pal.surface_bg[2],
                pal.surface_bg[3] * 0.72,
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
            // Single sliding luminous pill driven by tab_slide_spring
            let slide_t = ui.tab_slide_spring.val.clamp(-0.08, 1.08);
            let ind_x = lerp(layout.tab_general.x, layout.tab_themes.x, slide_t);
            let ind_rect = RectF::new(
                ind_x,
                layout.tab_general.y,
                layout.tab_general.w,
                layout.tab_general.h,
            );
            let ind_rr = rounded_rect(ind_rect, inner_r);
            let ind_hov = ui.hover_amount(HitTarget::SettingsTab(ui.settings_tab));
            self.d2d_ctx.FillRoundedRectangle(
                &ind_rr,
                self.brush(rgb_a(accent, lerp(0.36, 0.50, ind_hov))),
            );
            self.d2d_ctx.DrawRoundedRectangle(
                &ind_rr,
                self.brush(rgb_a(accent, 0.90)),
                1.15,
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
            if !active && hov > 0.01 {
                unsafe {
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
                let op_str = format!("{}%", (ui.cfg.opacity * 100.0).round() as i32);
                self.draw_text(
                    &op_str,
                    layout.opacity_val,
                    &fmts.small_right,
                    text_sub,
                    false,
                );

                // 12 Settings Chips with tactile press bounce
                for chip in &layout.chips {
                    let active = ui.chip_is_active(chip.id);
                    let hov = ui.hover_amount(HitTarget::Chip(chip.id));
                    let sc = ui.button_scale(HitTarget::Chip(chip.id));
                    let (ccx, ccy) = chip.rect.center();
                    let cw = chip.rect.w * (1.0 + (sc - 1.0) * 0.45);
                    let ch = chip.rect.h * (1.0 + (sc - 1.0) * 0.45);
                    let lifted =
                        RectF::new(ccx - cw * 0.5, ccy - ch * 0.5 - 1.2 * hov, cw, ch);
                    let rr = rounded_rect(lifted, design.chip_radius);
                    let bg = if active {
                        rgb_a(accent, lerp(0.34, 0.50, hov))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hov),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hov),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hov),
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hov),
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
                    let label = if chip.id == ChipId::PillSize {
                        ui.cfg.pill_size.chip_label()
                    } else {
                        chip.id.label()
                    };
                    self.draw_text(label, lifted, &fmts.chip, fg, false);
                }
            }
            SettingsTab::Themes => {
                // 21 Theme Chips with swatch dots & tactile press bounce
                for tchip in &layout.theme_chips {
                    let active = ui.cfg.theme == tchip.id;
                    let tp = tchip.id.palette();
                    let hov = ui.hover_amount(HitTarget::Theme(tchip.id));
                    let sc = ui.button_scale(HitTarget::Theme(tchip.id));
                    let (tcx, tcy) = tchip.rect.center();
                    let tw = tchip.rect.w * (1.0 + (sc - 1.0) * 0.45);
                    let th = tchip.rect.h * (1.0 + (sc - 1.0) * 0.45);
                    let lifted = RectF::new(
                        tcx - tw * 0.5,
                        tcy - th * 0.5 - 1.2 * hov,
                        tw,
                        th,
                    );
                    let rr = rounded_rect(lifted, design.chip_radius.min(11.0));
                    let bg = if active {
                        rgb_a(tp.accent1, lerp(0.30, 0.44, hov))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hov),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hov),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hov),
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hov),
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

        // Corner watermark — visible ONLY in Settings drawer
        let wm_col = rgba_arr(pal.wm_col);
        let wm_text = format!("Frost_343 · v{}", env!("CARGO_PKG_VERSION"));
        self.draw_text(
            "Ctrl+Alt+S / G",
            layout.wm_left,
            &fmts.wm_left,
            wm_col,
            false,
        );
        self.draw_text(&wm_text, layout.wm_right, &fmts.wm_right, wm_col, false);
    }

    fn draw_toast(&self, glass: RectF, text: &str, alpha: f32, ui: &UiState, pal: &ThemePalette) {
        let ease = smoothstep(0.0, 1.0, alpha);
        let pop = ui.toast_spring.val.clamp(0.0, 1.15);
        let dy = (1.0 - pop) * 7.0 + (1.0 - ease) * 3.0;
        let is_vol = text.starts_with("Vol ") || text == "Silencio";
        let base_th = if is_vol { 25.0 } else { 22.0 };
        let fmts = self.fmts(ui.cfg.theme);
        let base_tw = (self.measure_text_width(text, &fmts.toast) + 30.0)
            .clamp(66.0, 176.0)
            .min((glass.w - 16.0).max(56.0));
        let sc = lerp(0.88, 1.0, pop).clamp(0.85, 1.08);
        let tw = base_tw * sc;
        let th = base_th * sc;
        let x = glass.x + (glass.w - tw) * 0.5;
        let y = if ui.expand_t > 0.35 {
            94.0 + dy
        } else {
            (glass.h - th) * 0.5 + dy * 0.4
        };
        let rect = RectF::new(x, y, tw, th);
        let design = ui.cfg.theme.design();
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

    fn draw_slider(&self, hit: RectF, ratio: f32, pal: &ThemePalette, hover_amt: f32) {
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
            if hover_amt > 0.05 {
                let aura_r = thumb_r + 6.0 * hover_amt;
                let aura_stops = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgba(pal.thumb[0], pal.thumb[1], pal.thumb[2], 0.34 * hover_amt) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgba(pal.thumb[0], pal.thumb[1], pal.thumb[2], 0.0) },
                ];
                if let Ok(aura) = self.create_radial_brush(pt(tx, cy), aura_r, aura_r, &aura_stops) {
                    let aura_ell = D2D1_ELLIPSE { point: pt(tx, cy), radiusX: aura_r, radiusY: aura_r };
                    self.d2d_ctx.FillEllipse(&aura_ell, &aura);
                }
            }
            let ell = D2D1_ELLIPSE {
                point: pt(tx, cy),
                radiusX: thumb_r,
                radiusY: thumb_r,
            };
            self.d2d_ctx
                .FillEllipse(&ell, self.brush(rgba_arr(pal.thumb)));
        }
    }

    fn draw_circle_btn<F>(
        &self,
        rect: RectF,
        active: bool,
        hover_amt: f32,
        scale: f32,
        ui: &UiState,
        icon_fn: F,
    ) where
        F: FnOnce(&ID2D1DeviceContext, f32, f32, &ID2D1SolidColorBrush),
    {
        let pal = ui.cfg.theme.palette();
        let design = ui.cfg.theme.design();
        let (cx, cy) = rect.center();
        let is_play = rect.w > 34.0;
        let accent = ui.effective_accent();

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
                        lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                        lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                        rgb_a(accent, 1.0),
                        rgba(0.06, 0.06, 0.07, 0.99),
                        1.5,
                    )
                } else {
                    let bg = if active {
                        rgb_a(c2, lerp(0.32, 0.48, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                            0.92,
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
                        rgba(0.235, 0.522, 0.153, lerp(0.95, 1.0, hover_amt)),
                        rgba(0.05, 0.05, 0.05, 0.96),
                        rgba(1.0, 1.0, 1.0, 0.99),
                        1.4,
                    )
                } else {
                    let bg = if active {
                        rgb_a(c2, lerp(0.38, 0.56, hover_amt))
                    } else {
                        rgba(
                            lerp(pal.surface_bg[0], pal.surface_bg_hover[0], hover_amt),
                            lerp(pal.surface_bg[1], pal.surface_bg_hover[1], hover_amt),
                            lerp(pal.surface_bg[2], pal.surface_bg_hover[2], hover_amt),
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
                        )
                    };
                    (bg, rgba(0.05, 0.05, 0.05, 0.96), rgba(1.0, 1.0, 1.0, 0.99), 1.3)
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
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                        rgba(1.0, 1.0, 1.0, lerp(0.76, 0.94, hover_amt))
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
                        rgba(0.11, 0.08, 0.20, lerp(0.84, 0.96, hover_amt))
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
                            lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                        lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                        lerp(pal.surface_bg[3], pal.surface_bg_hover[3], hover_amt),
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
                    if design.button == ButtonStyle::ZzzChunky && is_play {
                        self.d2d_ctx.DrawLine(
                            pt(r.x + 6.0, r.y + 1.8),
                            pt(r.right() - 6.0, r.y + 1.8),
                            self.brush(rgba(1.0, 1.0, 1.0, 0.48)),
                            1.2,
                            None,
                        );
                    }
                    if design.button == ButtonStyle::StoneBlock {
                        let (hi_c, hi_w, lo_c, lo_w) = if is_play {
                            (rgba(0.45, 0.82, 0.30, 0.85), 1.8, rgba(0.10, 0.28, 0.06, 0.90), 2.2)
                        } else {
                            (rgba(1.0, 1.0, 1.0, 0.42), 1.6, rgba(0.0, 0.0, 0.0, 0.56), 2.0)
                        };
                        let hi = self.brush(hi_c);
                        let lo = self.brush(lo_c);
                        self.d2d_ctx.DrawLine(pt(r.x + 1.5, r.y + 1.6), pt(r.right() - 1.5, r.y + 1.6), hi, hi_w, None);
                        self.d2d_ctx.DrawLine(pt(r.x + 1.6, r.y + 1.5), pt(r.x + 1.6, r.bottom() - 1.5), hi, hi_w, None);
                        self.d2d_ctx.DrawLine(pt(r.x + 1.5, r.bottom() - 1.8), pt(r.right() - 1.5, r.bottom() - 1.8), lo, lo_w, None);
                        self.d2d_ctx.DrawLine(pt(r.right() - 1.8, r.y + 1.5), pt(r.right() - 1.8, r.bottom() - 1.5), lo, lo_w, None);
                    } else if design.button == ButtonStyle::TacSwitch && !is_play {
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(r.x + 2.5, r.y + 6.0, 2.0, (r.h - 12.0).max(4.0))),
                            self.brush(rgb_a(accent, 0.85)),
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
                    }
                }
            }
            self.icon_brush.SetColor(&fg);
            icon_fn(&self.d2d_ctx, cx, cy, &self.icon_brush);
        }
    }

    fn draw_artwork(
        &self,
        rect: RectF,
        radius: f32,
        angle_deg: f32,
        ui: &UiState,
        is_circle: bool,
        art_style: ArtStyle,
    ) {
        let (cx, cy) = rect.center();
        let design = ui.cfg.theme.design();
        unsafe {
            // Soft beat-reactive ambient halo behind artwork (skipped on OLED Stealth)
            if design.bg != BgStyle::Stealth && (ui.media.playing || ui.beat_pulse > 0.02) {
                let (c1, _) = ui.effective_palette();
                let halo_r = rect.w * 0.78;
                let halo_a = (0.16 + 0.24 * ui.beat_pulse).clamp(0.0, 0.45);
                let halo_stops = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, halo_a) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                ];
                if let Ok(hbr) = self.create_radial_brush(pt(cx, cy), halo_r, halo_r, &halo_stops) {
                    let hell = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: halo_r, radiusY: halo_r };
                    self.d2d_ctx.FillEllipse(&hell, &hbr);
                }
            }

            let geom: Option<windows::Win32::Graphics::Direct2D::ID2D1Geometry> = if is_circle {
                let ell = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.5,
                    radiusY: rect.h * 0.5,
                };
                self.d2d_factory
                    .CreateEllipseGeometry(&ell)
                    .ok()
                    .and_then(|g| g.cast().ok())
            } else {
                self.d2d_factory
                    .CreateRoundedRectangleGeometry(&rounded_rect(rect, radius))
                    .ok()
                    .and_then(|g| g.cast().ok())
            };

            let tc_ease = smoothstep(0.0, 1.0, ui.track_change_t);
            let fading = ui.track_change_t < 0.999;

            if self.art_bitmap.is_some() || (fading && self.prev_art_bitmap.is_some()) {
                if let Some(g) = geom {
                    let mut layer = D2D1_LAYER_PARAMETERS1 {
                        contentBounds: d2d_rect(rect),
                        geometricMask: std::mem::ManuallyDrop::new(Some(g)),
                        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        maskTransform: Matrix3x2::identity(),
                        opacity: 1.0,
                        opacityBrush: std::mem::ManuallyDrop::new(None),
                        layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                    };
                    self.d2d_ctx.PushLayer(&layer, None);
                    std::mem::ManuallyDrop::drop(&mut layer.geometricMask);

                    let prev_xf = Matrix3x2::identity();
                    if angle_deg.abs() > 0.1 {
                        let rad = angle_deg * (PI / 180.0);
                        let (s, c) = rad.sin_cos();
                        let m = Matrix3x2 {
                            M11: c,
                            M12: s,
                            M21: -s,
                            M22: c,
                            M31: cx - cx * c + cy * s,
                            M32: cy - cx * s - cy * c,
                        };
                        self.d2d_ctx.SetTransform(&m);
                    }
                    if fading {
                        if let Some(old_bmp) = &self.prev_art_bitmap {
                            let s_old = lerp(1.0, 0.88, tc_ease);
                            let ow = rect.w * s_old;
                            let oh = rect.h * s_old;
                            let orect = RectF::new(cx - ow * 0.5, cy - oh * 0.5, ow, oh);
                            self.d2d_ctx.DrawBitmap(
                                old_bmp,
                                Some(&d2d_rect(orect)),
                                (1.0 - tc_ease).clamp(0.0, 1.0),
                                D2D1_INTERPOLATION_MODE_LINEAR,
                                None,
                                None,
                            );
                        }
                    }
                    if let Some(bmp) = &self.art_bitmap {
                        let (draw_rect, bmp_alpha) = if fading {
                            let s_new = lerp(1.10, 1.0, tc_ease);
                            let nw = rect.w * s_new;
                            let nh = rect.h * s_new;
                            (
                                RectF::new(cx - nw * 0.5, cy - nh * 0.5, nw, nh),
                                tc_ease.clamp(0.0, 1.0),
                            )
                        } else {
                            (rect, 1.0)
                        };
                        self.d2d_ctx.DrawBitmap(
                            bmp,
                            Some(&d2d_rect(draw_rect)),
                            bmp_alpha,
                            D2D1_INTERPOLATION_MODE_LINEAR,
                            None,
                            None,
                        );
                    }
                    if angle_deg.abs() > 0.1 {
                        self.d2d_ctx.SetTransform(&prev_xf);
                    }
                    self.d2d_ctx.PopLayer();
                }
            } else {
                // Clean translucent fallback tile with GlassPlay ring + play triangle emblem
                let (c1, c2) = ui.effective_palette();
                let bg_br = self.brush(rgba(1.0, 1.0, 1.0, 0.14));
                if is_circle {
                    let ell = D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: rect.w * 0.5,
                        radiusY: rect.h * 0.5,
                    };
                    self.d2d_ctx.FillEllipse(&ell, bg_br);
                } else {
                    self.d2d_ctx
                        .FillRoundedRectangle(&rounded_rect(rect, radius), bg_br);
                }
                let s = rect.w / 32.0;
                let ring = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.34,
                    radiusY: rect.h * 0.34,
                };
                self.d2d_ctx.DrawEllipse(
                    &ring,
                    self.brush(rgb_a(c2, 0.78)),
                    (1.3 * s).max(0.8),
                    None,
                );
                let tw = rect.w * 0.16;
                let th = rect.h * 0.19;
                let ox = rect.w * 0.03;
                self.fill_triangle(
                    &self.d2d_ctx,
                    pt(cx - tw * 0.72 + ox, cy - th),
                    pt(cx + tw * 1.15 + ox, cy),
                    pt(cx - tw * 0.72 + ox, cy + th),
                    self.brush(rgb_a(c1, 0.96)),
                );
            }

            // Theme-specific artwork decorations & border
            if (art_style == ArtStyle::Vinyl || art_style == ArtStyle::CassetteReel) && is_circle {
                // Subtle groove ring & center spindle hub
                let groove = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.36,
                    radiusY: rect.h * 0.36,
                };
                self.d2d_ctx
                    .DrawEllipse(&groove, self.brush(rgba(0.0, 0.0, 0.0, 0.36)), 1.0, None);
                let hole = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 3.4,
                    radiusY: 3.4,
                };
                self.d2d_ctx
                    .FillEllipse(&hole, self.brush(rgba(0.08, 0.06, 0.04, 0.92)));
                self.d2d_ctx
                    .DrawEllipse(&hole, self.brush(rgba(0.95, 0.80, 0.52, 0.68)), 0.8, None);
                if art_style == ArtStyle::CassetteReel {
                    // 3 vintage tape-reel radial spokes
                    let base_a = angle_deg * (PI / 180.0);
                    let spoke_br = self.brush(rgba(0.95, 0.80, 0.52, 0.72));
                    for i in 0..3 {
                        let a = base_a + i as f32 * (2.0 * PI / 3.0);
                        self.d2d_ctx.DrawLine(
                            pt(cx + a.cos() * 3.4, cy + a.sin() * 3.4),
                            pt(cx + a.cos() * (rect.w * 0.27), cy + a.sin() * (rect.h * 0.27)),
                            spoke_br,
                            1.1,
                            None,
                        );
                    }
                }
            }

            // Thin white concentric inner disc ring for YouTube Music spinning disc
            if art_style == ArtStyle::YtDisc && is_circle {
                let inner_ring = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.34,
                    radiusY: rect.h * 0.34,
                };
                self.d2d_ctx.DrawEllipse(
                    &inner_ring,
                    self.brush(rgba(1.0, 1.0, 1.0, 0.55)),
                    1.1,
                    None,
                );
            }

            // Subtle glossy top-half reflection overlay for Windows 7 Aero jewel cover
            if art_style == ArtStyle::AeroJewel {
                let gloss_rect = RectF::new(
                    rect.x + 1.0,
                    rect.y + 1.0,
                    (rect.w - 2.0).max(1.0),
                    (rect.h * 0.46).max(1.0),
                );
                let gr = if is_circle {
                    gloss_rect.h * 0.5
                } else {
                    radius.min(gloss_rect.h * 0.5)
                };
                self.d2d_ctx.FillRoundedRectangle(
                    &rounded_rect(gloss_rect, gr),
                    self.brush(rgba(1.0, 1.0, 1.0, 0.20)),
                );
            }

            let (border_col, border_w) = match art_style {
                ArtStyle::NeonFrame => (rgb_a(ui.effective_accent(), 0.92), 1.5),
                ArtStyle::HyperSquircle => (rgb_a(ui.effective_accent(), 0.72), 1.35),
                ArtStyle::CassetteReel => (rgba(0.88, 0.68, 0.36, 0.82), 1.45),
                ArtStyle::AeroJewel => (rgba(0.92, 0.98, 1.0, 0.85), 1.4),
                ArtStyle::WaAvatar => (rgb_a(ui.effective_accent(), 0.72), 1.3),
                ArtStyle::YtDisc => (rgb_a(ui.effective_accent(), 0.78), 1.35),
                ArtStyle::PocketWatch => (rgb_a(ui.effective_palette().1, 0.82), 1.4),
                ArtStyle::ZzzTape => (rgb_a(ui.effective_accent(), 0.90), 1.55),
                ArtStyle::StellarOrb => (rgb_a(ui.effective_accent(), 0.82), 1.35),
                ArtStyle::DiscordAvatar => (
                    if ui.media.playing {
                        rgb_a(ui.effective_palette().1, 0.88)
                    } else {
                        rgba(1.0, 1.0, 1.0, 0.25)
                    },
                    if ui.media.playing { 1.65 } else { 1.1 },
                ),
                ArtStyle::ItemSlot => (rgba(0.545, 0.545, 0.545, 0.92), 1.5),
                ArtStyle::TacReticle => (rgb_a(ui.effective_accent(), 0.75), 1.3),
                ArtStyle::CrystalPortrait => (rgba(1.0, 1.0, 1.0, 0.92), 1.65),
                ArtStyle::HeroFrame => (rgb_a(ui.effective_accent(), 0.92), 1.75),
                ArtStyle::Circle => (rgba(1.0, 1.0, 1.0, 0.82), 1.5),
                ArtStyle::Vinyl => (rgb_a(ui.effective_accent(), 0.65), 1.3),
                ArtStyle::Framed => (rgba(1.0, 1.0, 1.0, 0.32), 1.0),
                ArtStyle::Squircle => (
                    if ui.cfg.light_glass {
                        rgba(1.0, 1.0, 1.0, 0.72)
                    } else {
                        rgba(1.0, 1.0, 1.0, 0.42)
                    },
                    1.15,
                ),
            };
            let bbr = self.brush(border_col);
            if is_circle {
                let ell = D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: rect.w * 0.5,
                    radiusY: rect.h * 0.5,
                };
                self.d2d_ctx.DrawEllipse(&ell, bbr, border_w, None);
            } else {
                self.d2d_ctx
                    .DrawRoundedRectangle(&rounded_rect(rect, radius), bbr, border_w, None);
            }
            if ui.track_change_t < 0.999 {
                let flash = (ui.track_change_t * PI).sin();
                let (fc, _) = ui.effective_palette();
                let fbr = self.brush(rgb_a(fc, 0.85 * flash));
                if is_circle {
                    let fell = D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: rect.w * 0.5 + 1.5 * (1.0 - ui.track_change_t),
                        radiusY: rect.h * 0.5 + 1.5 * (1.0 - ui.track_change_t),
                    };
                    self.d2d_ctx.DrawEllipse(&fell, fbr, 1.8 * flash + 0.5, None);
                } else {
                    let pad = 1.5 * (1.0 - ui.track_change_t);
                    let frect = RectF::new(rect.x - pad, rect.y - pad, rect.w + pad * 2.0, rect.h + pad * 2.0);
                    self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(frect, radius + pad * 0.5), fbr, 1.8 * flash + 0.5, None);
                }
            }
            // Signature WhatsApp green online/voice badge dot at bottom-right of avatar
            if (art_style == ArtStyle::WaAvatar || art_style == ArtStyle::DiscordAvatar) && rect.w >= 26.0 {
                let r = rect.w * 0.5;
                let bx = rect.right() - r * 0.22;
                let by = rect.bottom() - r * 0.22;
                let br_dot = (rect.w * 0.12).clamp(3.0, 6.5);
                let dot = D2D1_ELLIPSE {
                    point: pt(bx, by),
                    radiusX: br_dot,
                    radiusY: br_dot,
                };
                let (fill_c, cut_c) = if art_style == ArtStyle::DiscordAvatar {
                    (rgb_a(ui.effective_palette().1, 1.0), rgba(0.169, 0.176, 0.192, 1.0))
                } else {
                    (rgb_a(ui.effective_accent(), 1.0), rgba(0.043, 0.078, 0.102, 1.0))
                };
                self.d2d_ctx.FillEllipse(&dot, self.brush(fill_c));
                self.d2d_ctx.DrawEllipse(&dot, self.brush(cut_c), 1.6, None);
            }
            // Extra theme-specific artwork overlays
            match art_style {
                ArtStyle::PocketWatch if is_circle => {
                    let c2 = ui.effective_palette().1;
                    let ring_r = rect.w * 0.42;
                    let inner = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: ring_r, radiusY: ring_r };
                    let gbr = self.brush(rgb_a(c2, 0.78));
                    let sbr = self.brush(rgba(0.88, 0.92, 0.98, 0.80));
                    self.d2d_ctx.DrawEllipse(&inner, gbr, 0.95, None);
                    // 12 clock-face hour tick marks (longer gold at 12,3,6,9; silver dots otherwise)
                    for h_idx in 0..12 {
                        let a = h_idx as f32 * (2.0 * PI / 12.0);
                        if h_idx % 3 == 0 {
                            let r0 = rect.w * 0.35;
                            let r1 = rect.w * 0.46;
                            self.d2d_ctx.DrawLine(
                                pt(cx + a.cos() * r0, cy + a.sin() * r0),
                                pt(cx + a.cos() * r1, cy + a.sin() * r1),
                                gbr,
                                1.2,
                                None,
                            );
                        } else {
                            let r_dot = rect.w * 0.415;
                            let hd = D2D1_ELLIPSE {
                                point: pt(cx + a.cos() * r_dot, cy + a.sin() * r_dot),
                                radiusX: 0.9,
                                radiusY: 0.9,
                            };
                            self.d2d_ctx.FillEllipse(&hd, sbr);
                        }
                    }
                    // Delicate gold pocket-watch winder crown at 12 o'clock on Card size
                    if rect.w >= 40.0 {
                        self.d2d_ctx.FillRectangle(
                            &d2d_rect(RectF::new(cx - 2.2, rect.y - 3.6, 4.4, 3.8)),
                            gbr,
                        );
                        let bow = D2D1_ELLIPSE { point: pt(cx, rect.y - 5.2), radiusX: 3.4, radiusY: 2.2 };
                        self.d2d_ctx.DrawEllipse(&bow, gbr, 1.0, None);
                    }
                }
                ArtStyle::ZzzTape => {
                    let c2 = ui.effective_palette().1;
                    if is_circle {
                        let groove = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: rect.w * 0.36, radiusY: rect.h * 0.36 };
                        self.d2d_ctx.DrawEllipse(&groove, self.brush(rgba(0.0, 0.0, 0.0, 0.42)), 1.2, None);
                        let base_a = angle_deg * (PI / 180.0);
                        let obr = self.brush(rgb_a(c2, 0.94));
                        for i in 0..3 {
                            let a = base_a + i as f32 * (2.0 * PI / 3.0);
                            self.d2d_ctx.DrawLine(
                                pt(cx + a.cos() * 4.5, cy + a.sin() * 4.5),
                                pt(cx + a.cos() * (rect.w * 0.34), cy + a.sin() * (rect.h * 0.34)),
                                obr,
                                1.8,
                                None,
                            );
                        }
                        let hub = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: 4.4, radiusY: 4.4 };
                        self.d2d_ctx.DrawEllipse(&hub, self.brush(rgb_a(ui.effective_accent(), 0.95)), 1.7, None);
                        let dot = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: 1.9, radiusY: 1.9 };
                        self.d2d_ctx.FillEllipse(&dot, self.brush(rgba(0.06, 0.06, 0.07, 0.96)));
                    } else {
                        // Bold orange L-brackets on top-left & bottom-right corners
                        let obr = self.brush(rgb_a(c2, 0.95));
                        let l = 6.0f32;
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x + l, rect.y), obr, 1.8, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x, rect.y + l), obr, 1.8, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right() - l, rect.bottom()), obr, 1.8, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right(), rect.bottom() - l), obr, 1.8, None);
                    }
                }
                ArtStyle::StellarOrb => {
                    let c2 = ui.effective_palette().1;
                    if is_circle {
                        let or = rect.w * 0.39;
                        let orb = D2D1_ELLIPSE { point: pt(cx, cy), radiusX: or, radiusY: or };
                        self.d2d_ctx.DrawEllipse(&orb, self.brush(rgb_a(c2, 0.62)), 1.0, None);
                        let base_a = angle_deg * (PI / 180.0);
                        let gbr = self.brush(rgb_a(ui.effective_accent(), 0.96));
                        for i in 0..2 {
                            let a = base_a + i as f32 * PI;
                            let sd = D2D1_ELLIPSE {
                                point: pt(cx + a.cos() * or, cy + a.sin() * or),
                                radiusX: 1.5,
                                radiusY: 1.5,
                            };
                            self.d2d_ctx.FillEllipse(&sd, gbr);
                        }
                    } else {
                        // Light Cone frame: inner cyan corner ticks + golden 4-point starburst top-right
                        let cbr = self.brush(rgb_a(c2, 0.68));
                        let tk = 4.5f32;
                        self.d2d_ctx.DrawLine(pt(rect.x + 2.5, rect.y + 2.5), pt(rect.x + 2.5 + tk, rect.y + 2.5), cbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(rect.x + 2.5, rect.y + 2.5), pt(rect.x + 2.5, rect.y + 2.5 + tk), cbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(rect.right() - 2.5, rect.bottom() - 2.5), pt(rect.right() - 2.5 - tk, rect.bottom() - 2.5), cbr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(rect.right() - 2.5, rect.bottom() - 2.5), pt(rect.right() - 2.5, rect.bottom() - 2.5 - tk), cbr, 1.0, None);
                        let sx = rect.right() - 2.0;
                        let sy = rect.y + 2.0;
                        let len = 4.6f32;
                        let tw = 1.1f32;
                        let gbr = self.brush(rgb_a(ui.effective_accent(), 0.96));
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx + tw, sy), pt(sx, sy + len), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx, sy - len), pt(sx, sy + len), pt(sx - tw, sy), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx, sy - tw), pt(sx + len, sy), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(sx - len, sy), pt(sx + len, sy), pt(sx, sy + tw), gbr);
                        let core = D2D1_ELLIPSE { point: pt(sx, sy), radiusX: 1.1, radiusY: 1.1 };
                        self.d2d_ctx.FillEllipse(&core, self.brush(rgba(1.0, 0.99, 0.94, 1.0)));
                    }
                }
                ArtStyle::TacReticle => {
                    let abr = self.brush(rgb_a(ui.effective_accent(), 0.78));
                    if is_circle {
                        let r = rect.w * 0.42;
                        self.d2d_ctx.DrawLine(pt(cx - r, cy), pt(cx - r * 0.52, cy), abr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(cx + r * 0.52, cy), pt(cx + r, cy), abr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(cx, cy - r), pt(cx, cy - r * 0.52), abr, 1.0, None);
                        self.d2d_ctx.DrawLine(pt(cx, cy + r * 0.52), pt(cx, cy + r), abr, 1.0, None);
                    } else {
                        let t = 5.0f32;
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x + t, rect.y), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.y), pt(rect.x, rect.y + t), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.y), pt(rect.right() - t, rect.y), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.y), pt(rect.right(), rect.y + t), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.bottom()), pt(rect.x + t, rect.bottom()), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.x, rect.bottom()), pt(rect.x, rect.bottom() - t), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right() - t, rect.bottom()), abr, 1.4, None);
                        self.d2d_ctx.DrawLine(pt(rect.right(), rect.bottom()), pt(rect.right(), rect.bottom() - t), abr, 1.4, None);
                    }
                }
                ArtStyle::CrystalPortrait => {
                    // Hovering miniature faceted green crystal diamond on top corner
                    let dx = rect.right() - 4.0;
                    let dy = rect.y + 4.0;
                    let dh = if is_circle { 4.8 } else { 6.6 };
                    let dw = dh * 0.56;
                    self.fill_triangle(&self.d2d_ctx, pt(dx, dy - dh), pt(dx - dw, dy), pt(dx, dy + dh), self.brush(rgba(0.38, 0.96, 0.40, 0.98)));
                    self.fill_triangle(&self.d2d_ctx, pt(dx, dy - dh), pt(dx, dy + dh), pt(dx + dw, dy), self.brush(rgba(0.08, 0.62, 0.20, 0.98)));
                    self.d2d_ctx.DrawLine(pt(dx, dy - dh), pt(dx - dw, dy), self.brush(rgba(1.0, 1.0, 1.0, 0.88)), 0.9, None);
                }
                ArtStyle::HeroFrame => {
                    let (c1, c2) = ui.effective_palette();
                    if ui.media.playing {
                        if is_circle {
                            let halo = D2D1_ELLIPSE {
                                point: pt(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5),
                                radiusX: rect.w * 0.5 + 1.8,
                                radiusY: rect.h * 0.5 + 1.8,
                            };
                            self.d2d_ctx.DrawEllipse(&halo, self.brush(rgb_a(c2, 0.45)), 1.0, None);
                        } else {
                            let outer = RectF::new(rect.x - 1.6, rect.y - 1.6, rect.w + 3.2, rect.h + 3.2);
                            self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(outer, 8.2), self.brush(rgb_a(c2, 0.45)), 1.0, None);
                        }
                    }
                    let cx = rect.x + rect.w * 0.5;
                    if is_circle {
                        let ty = rect.y + 1.0;
                        let gbr = self.brush(rgb_a(c1, 0.96));
                        self.fill_triangle(&self.d2d_ctx, pt(cx - 3.6, ty + 1.8), pt(cx, ty - 2.6), pt(cx + 3.6, ty + 1.8), gbr);
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, ty + 0.5), radiusX: 0.95, radiusY: 0.95 }, self.brush(rgb_a(c2, 0.98)));
                    } else {
                        let sd = 2.4;
                        let gbr = self.brush(rgb_a(c1, 0.96));
                        for (sx, sy) in [
                            (rect.x + 1.0, rect.y + 1.0),
                            (rect.right() - 1.0, rect.y + 1.0),
                            (rect.x + 1.0, rect.bottom() - 1.0),
                            (rect.right() - 1.0, rect.bottom() - 1.0),
                        ] {
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sd), pt(sx - sd, sy), pt(sx, sy + sd), gbr);
                            self.fill_triangle(&self.d2d_ctx, pt(sx, sy - sd), pt(sx, sy + sd), pt(sx + sd, sy), gbr);
                        }
                        let ty = rect.y;
                        self.fill_triangle(&self.d2d_ctx, pt(cx - 6.0, ty + 1.6), pt(cx - 2.0, ty - 3.8), pt(cx, ty + 0.8), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(cx, ty + 0.8), pt(cx + 2.0, ty - 3.8), pt(cx + 6.0, ty + 1.6), gbr);
                        let cbr = self.brush(rgb_a(c2, 0.98));
                        self.fill_triangle(&self.d2d_ctx, pt(cx, ty - 4.4), pt(cx - 2.1, ty - 0.6), pt(cx, ty + 2.6), cbr);
                        self.fill_triangle(&self.d2d_ctx, pt(cx, ty - 4.4), pt(cx, ty + 2.6), pt(cx + 2.1, ty - 0.6), cbr);
                        // Emerald-Green Ultimate-Ready indicator dot at top-right corner
                        let ux = rect.right() - 3.5;
                        let uy = rect.y + 3.5;
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(ux, uy), radiusX: 3.4, radiusY: 3.4 }, gbr);
                        self.d2d_ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(ux, uy), radiusX: 2.3, radiusY: 2.3 }, self.brush(rgba(0.18, 0.91, 0.42, 0.99)));
                        // Lv. 15 beveled gold Hero Shield badge at bottom-right corner
                        let lx = rect.right() - 4.5;
                        let ly = rect.bottom() - 4.5;
                        let ld = 4.6;
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ld), pt(lx - ld * 0.88, ly), pt(lx, ly + ld), self.brush(rgba(0.05, 0.08, 0.18, 0.96)));
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ld), pt(lx, ly + ld), pt(lx + ld * 0.88, ly), self.brush(rgba(0.05, 0.08, 0.18, 0.96)));
                        let ldi = 2.6;
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ldi), pt(lx - ldi * 0.8, ly), pt(lx, ly + ldi), gbr);
                        self.fill_triangle(&self.d2d_ctx, pt(lx, ly - ldi), pt(lx, ly + ldi), pt(lx + ldi * 0.8, ly), gbr);
                        // Mini crimson-gold dual underline along bottom inner edge of portrait
                        let bw = (rect.w - 14.0).max(16.0);
                        let bx = rect.x + 5.0;
                        let by = rect.bottom() - 5.6;
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(RectF::new(bx, by, bw, 2.0), 1.0), self.brush(rgb_a(c2, 0.95)));
                        self.d2d_ctx.FillRoundedRectangle(&rounded_rect(RectF::new(bx, by + 2.4, bw * 0.80, 1.4), 0.7), self.brush(rgb_a(c1, 0.95)));
                    }
                }
                ArtStyle::ItemSlot => {
                    // Active/Selected Minecraft Hotbar slot frame
                    let dk = self.brush(rgba(0.18, 0.18, 0.18, 0.90));
                    let lt = self.brush(rgba(1.0, 1.0, 1.0, 0.72));
                    self.d2d_ctx.DrawLine(pt(rect.x + 1.2, rect.y + 1.2), pt(rect.right() - 1.2, rect.y + 1.2), dk, 1.2, None);
                    self.d2d_ctx.DrawLine(pt(rect.x + 1.2, rect.y + 1.2), pt(rect.x + 1.2, rect.bottom() - 1.2), dk, 1.2, None);
                    self.d2d_ctx.DrawLine(pt(rect.x + 1.2, rect.bottom() - 1.2), pt(rect.right() - 1.2, rect.bottom() - 1.2), lt, 1.2, None);
                    self.d2d_ctx.DrawLine(pt(rect.right() - 1.2, rect.y + 1.2), pt(rect.right() - 1.2, rect.bottom() - 1.2), lt, 1.2, None);
                    self.d2d_ctx.DrawRectangle(
                        &d2d_rect(RectF::new(rect.x - 1.0, rect.y - 1.0, rect.w + 2.0, rect.h + 2.0)),
                        self.brush(rgba(0.91, 0.91, 0.91, 0.95)),
                        2.0,
                        None,
                    );
                    self.d2d_ctx.DrawRectangle(
                        &d2d_rect(RectF::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0)),
                        self.brush(rgba(0.0, 0.0, 0.0, 0.92)),
                        1.0,
                        None,
                    );
                }
                _ => {}
            }
        }
    }

    fn draw_theme_ambient_fx(
        &self,
        glass: RectF,
        ui: &UiState,
        _pal: &ThemePalette,
        c1: Rgb,
        c2: Rgb,
        t: f32,
    ) {
        let gx = glass.x;
        let gw = glass.w.max(1.0);
        let gh = glass.h.max(1.0);
        let design = ui.cfg.theme.design();
        let dense = ui.cfg.high_fps;
        let playing = ui.media.playing;
        let beat = ui.beat_pulse;
        unsafe {
            match design.bg {
                BgStyle::Aurora => {
                    let count = if dense { 6 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * (0.07 + 0.015 * (i % 3) as f32) + fi * 0.19).fract();
                        let px = gx + gw * (0.12 + ((fi * 0.27 + 0.15) % 0.78)) + (t * 0.6 + fi * 2.1).sin() * 6.0;
                        let py = gh * (1.08 - prog * 1.18);
                        let fade = (prog * PI).sin().max(0.0);
                        let col = if i % 2 == 0 { c1 } else { c2 };
                        let r = 2.0 + (i % 3) as f32 * 1.3 + beat * 0.8;
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: r, radiusY: r };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(col, fade * (0.18 + beat * 0.12))));
                    }
                }
                BgStyle::Bento => {
                    let count = if dense { 6 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let px = gx + gw * (0.10 + ((fi * 0.16 + 0.08) % 0.82)) + (t * 0.4 + fi).sin() * 4.0;
                        let py = gh * (0.20 + ((fi * 0.29 + 0.12) % 0.68)) + (t * 0.9 + fi * 1.7).cos() * 5.0;
                        let twinkle = 0.45 + 0.55 * (0.5 + 0.5 * (t * 2.1 + fi * 1.9).sin());
                        let col = if i % 3 == 0 {
                            rgba(0.953, 0.545, 0.659, 0.22 * twinkle)
                        } else if i % 3 == 1 {
                            rgba(0.980, 0.702, 0.529, 0.22 * twinkle)
                        } else {
                            rgba(0.651, 0.890, 0.631, 0.22 * twinkle)
                        };
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.8 * twinkle + 0.8, radiusY: 1.8 * twinkle + 0.8 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(col));
                    }
                }
                BgStyle::VinylDeck => {
                    if playing {
                        let ang = t * 0.35;
                        let lx = gx + gw * 0.5 + ang.cos() * gw * 0.45;
                        let sheen_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(1.0, 1.0, 1.0, 0.0) },
                            D2D1_GRADIENT_STOP { position: 0.5, color: rgb_a(c1, 0.06 + beat * 0.05) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(1.0, 1.0, 1.0, 0.0) },
                        ];
                        if let Ok(sb) = self.create_linear_brush(pt(lx - 45.0, 0.0), pt(lx + 45.0, gh), &sheen_stops) {
                            self.d2d_ctx.FillRectangle(&d2d_rect(glass), &sb);
                        }
                    }
                    let count = if dense { 5 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * 0.055 + fi * 0.23).fract();
                        let px = gx + gw * (0.15 + ((fi * 0.31) % 0.72));
                        let py = gh * (1.05 - prog * 1.12);
                        let fade = (prog * PI).sin().max(0.0);
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.1, radiusY: 1.1 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(c1, 0.20 * fade)));
                    }
                }
                BgStyle::FrostSlab => {
                    let count = if dense { 7 } else { 4 };
                    let shimmer = 0.5 + 0.5 * (t * 1.8).sin();
                    self.d2d_ctx.DrawLine(
                        pt(gx + 16.0, 2.5),
                        pt(gx + gw - 16.0, 2.5),
                        self.brush(rgb_a(c1, 0.20 + 0.22 * shimmer)),
                        1.4,
                        None,
                    );
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * (0.08 + 0.012 * (i % 3) as f32) + fi * 0.17).fract();
                        let px = gx + ((fi * 0.19 + prog * 0.14) % 0.96 + 0.02) * gw;
                        let py = -4.0 + prog * (gh + 10.0);
                        let fade = (prog * PI).sin().max(0.0);
                        let d = 1.6 + (i % 2) as f32 * 0.8;
                        let sbr = self.brush(rgba(0.90, 0.97, 1.0, 0.32 * fade));
                        self.fill_quad(
                            &self.d2d_ctx,
                            pt(px, py - d),
                            pt(px + d * 0.75, py),
                            pt(px, py + d),
                            pt(px - d * 0.75, py),
                            sbr,
                        );
                    }
                }
                BgStyle::CyberHud => {
                    if playing {
                        let sy = (t * 0.38).fract() * (gh + 16.0) - 8.0;
                        let scan_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.0) },
                            D2D1_GRADIENT_STOP { position: 0.5, color: rgb_a(c1, 0.14 + beat * 0.10) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                        ];
                        if let Ok(sb) = self.create_linear_brush(pt(gx, sy - 10.0), pt(gx, sy + 10.0), &scan_stops) {
                            self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx, sy - 10.0, gw, 20.0)), &sb);
                        }
                    }
                    let ticks = if dense { 5 } else { 3 };
                    for i in 0..ticks {
                        let ty = 12.0 + i as f32 * ((gh - 24.0).max(12.0) / ticks as f32);
                        let on = (t * 4.5 + i as f32 * 1.7).sin() > 0.15;
                        let col = if on { rgb_a(if i % 2 == 0 { c1 } else { c2 }, 0.42) } else { rgba(1.0, 1.0, 1.0, 0.08) };
                        self.d2d_ctx.FillRectangle(&d2d_rect(RectF::new(gx + gw - 5.0, ty, 3.0, 1.6)), self.brush(col));
                    }
                }
                BgStyle::Horizon => {
                    let bars = 4;
                    for i in 0..bars {
                        let fi = i as f32;
                        let phase = 0.5 + 0.5 * (t * 2.4 + fi * 1.2).sin();
                        let y = gh * (0.64 + fi * 0.08);
                        let hw = gw * (0.28 - fi * 0.04) * (0.85 + 0.25 * phase);
                        self.d2d_ctx.DrawLine(
                            pt(gx + gw * 0.5 - hw, y),
                            pt(gx + gw * 0.5 + hw, y),
                            self.brush(rgb_a(c1, 0.10 + 0.10 * phase)),
                            1.0,
                            None,
                        );
                    }
                    let embers = if dense { 5 } else { 3 };
                    for i in 0..embers {
                        let fi = i as f32;
                        let prog = (t * 0.11 + fi * 0.21).fract();
                        let px = gx + gw * (0.18 + ((fi * 0.22) % 0.66)) + (t * 1.2 + fi).sin() * 4.0;
                        let py = gh * (0.95 - prog * 0.9);
                        let fade = (prog * PI).sin().max(0.0);
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.5, radiusY: 1.5 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(c2, 0.28 * fade)));
                    }
                }
                BgStyle::Stealth => {
                    // Ultra-minimal OLED stealth micro-glints at opposite corners only
                    let br = 0.04 + 0.04 * (0.5 + 0.5 * (t * 1.4).sin()) + beat * 0.04;
                    let tl = D2D1_ELLIPSE { point: pt(gx + 10.0, 10.0), radiusX: 1.2, radiusY: 1.2 };
                    let br_d = D2D1_ELLIPSE { point: pt(gx + gw - 10.0, gh - 10.0), radiusX: 1.2, radiusY: 1.2 };
                    self.d2d_ctx.FillEllipse(&tl, self.brush(rgb_a(c1, br)));
                    self.d2d_ctx.FillEllipse(&br_d, self.brush(rgb_a(c2, br)));
                }
                BgStyle::HyperOs => {
                    if gh >= 36.0 {
                        let segs = if dense { 18 } else { 10 };
                        let step = gw / segs as f32;
                        let base_y = gh * 0.72;
                        let amp = 4.5 + beat * 4.0;
                        let rbr = self.brush(rgb_a(c1, 0.14 + beat * 0.08));
                        let mut prev_x = gx;
                        let mut prev_y = base_y + (t * 2.2).sin() * amp;
                        for s in 1..=segs {
                            let sx = gx + s as f32 * step;
                            let sy = base_y + (s as f32 * 0.45 - t * 2.2).sin() * amp;
                            self.d2d_ctx.DrawLine(pt(prev_x, prev_y), pt(sx, sy), rbr, 1.35, Some(&self.round_stroke));
                            prev_x = sx;
                            prev_y = sy;
                        }
                    }
                }
                BgStyle::VintageDeck => {
                    let glow = 0.08 + 0.05 * (0.5 + 0.5 * (t * 2.0).sin()) + beat * 0.06;
                    let tube_stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(1.0, 0.62, 0.18, glow) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(1.0, 0.62, 0.18, 0.0) },
                    ];
                    if let Ok(tb) = self.create_radial_brush(pt(gx + gw * 0.5, gh * 0.88), gw * 0.42, gh * 0.48, &tube_stops) {
                        self.d2d_ctx.FillRectangle(&d2d_rect(glass), &tb);
                    }
                }
                BgStyle::AeroGlass => {
                    // Drifting glossy diagonal streak
                    let sx = gx - gw * 0.25 + ((t * 0.09).fract()) * (gw * 1.5);
                    self.d2d_ctx.DrawLine(
                        pt(sx, -10.0),
                        pt(sx + gw * 0.22, gh + 10.0),
                        self.brush(rgba(1.0, 1.0, 1.0, 0.075)),
                        18.0,
                        None,
                    );
                    // Rising Frutiger Aero translucent glass bubbles
                    let count = if dense { 7 } else { 4 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * (0.09 + 0.02 * (i % 3) as f32) + fi * 0.16).fract();
                        let bx = gx + gw * (0.10 + ((fi * 0.23 + 0.07) % 0.82)) + (t * 1.4 + fi * 1.8).sin() * 5.0;
                        let by = gh * (1.08 - prog * 1.2);
                        let br = 3.0 + (i % 3) as f32 * 1.8;
                        let fade = (prog * PI).sin().max(0.0);
                        let bell = D2D1_ELLIPSE { point: pt(bx, by), radiusX: br, radiusY: br };
                        self.d2d_ctx.FillEllipse(&bell, self.brush(rgba(0.75, 0.96, 1.0, 0.10 * fade)));
                        self.d2d_ctx.DrawEllipse(&bell, self.brush(rgba(1.0, 1.0, 1.0, 0.34 * fade)), 0.85, None);
                        let dot = D2D1_ELLIPSE { point: pt(bx - br * 0.34, by - br * 0.34), radiusX: (br * 0.24).max(0.6), radiusY: (br * 0.24).max(0.6) };
                        self.d2d_ctx.FillEllipse(&dot, self.brush(rgba(1.0, 1.0, 1.0, 0.56 * fade)));
                    }
                }
                BgStyle::WhatsApp => {
                    let count = if dense { 5 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * 0.08 + fi * 0.22).fract();
                        let px = gx + gw * (0.16 + ((fi * 0.25) % 0.72));
                        let py = gh * (0.98 - prog * 0.96);
                        let fade = (prog * PI).sin().max(0.0);
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.4, radiusY: 1.4 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(c1, 0.22 * fade)));
                    }
                }
                BgStyle::YtMusic => {
                    if playing {
                        let sx = gx + gw * (0.5 + 0.35 * (t * 0.45).sin());
                        let spot_stops = [
                            D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.14 + beat * 0.10) },
                            D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                        ];
                        if let Ok(sp) = self.create_radial_brush(pt(sx, 0.0), gw * 0.36, gh * 0.85, &spot_stops) {
                            self.d2d_ctx.FillRectangle(&d2d_rect(glass), &sp);
                        }
                    }
                    let count = if dense { 5 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * 0.12 + fi * 0.21).fract();
                        let px = gx + gw * (0.12 + ((fi * 0.28) % 0.78));
                        let py = gh * (1.02 - prog * 1.08);
                        let fade = (prog * PI).sin().max(0.0);
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.3, radiusY: 1.3 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(c1, 0.28 * fade)));
                    }
                }
                BgStyle::SilverFiligree => {
                    let count = if dense { 5 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * 0.075 + fi * 0.23).fract();
                        let px = gx + gw * (0.14 + ((fi * 0.26) % 0.74)) + (t * 0.8 + fi).sin() * 3.5;
                        let py = gh * (1.02 - prog * 1.05);
                        let fade = (prog * PI).sin().max(0.0);
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.3, radiusY: 1.3 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(c2, 0.30 * fade)));
                    }
                    let mcx = gx + gw * 0.5;
                    let tw = 0.5 + 0.5 * (t * 3.2).sin();
                    let s = 2.0 + tw * 1.4;
                    let dbr = self.brush(rgba(1.0, 0.96, 0.82, 0.35 * tw));
                    self.d2d_ctx.DrawLine(pt(mcx - s, 4.5), pt(mcx + s, 4.5), dbr, 0.8, None);
                    self.d2d_ctx.DrawLine(pt(mcx, 4.5 - s), pt(mcx, 4.5 + s), dbr, 0.8, None);
                }
                BgStyle::ZzzStreet => {
                    if playing {
                        let off = (t * 28.0) % 10.0;
                        let sbr = self.brush(rgb_a(c1, 0.14));
                        let mut sx = gx - 10.0 + off;
                        while sx < gx + gw + 10.0 {
                            self.d2d_ctx.DrawLine(pt(sx + 3.0, 0.0), pt(sx, 5.5), sbr, 2.2, None);
                            sx += 10.0;
                        }
                        let spark_n = if dense { 4 } else { 2 };
                        for i in 0..spark_n {
                            let fi = i as f32;
                            let cyc = (t * 1.6 + fi * 0.37).fract();
                            if cyc < 0.25 {
                                let a = 1.0 - cyc / 0.25;
                                let px = gx + gw * (0.18 + ((fi * 0.29) % 0.68));
                                let py = gh * (0.25 + ((fi * 0.41) % 0.55));
                                let col = if i % 2 == 0 { c1 } else { c2 };
                                self.d2d_ctx.DrawLine(pt(px - 3.5, py + 1.5), pt(px + 3.5, py - 1.5), self.brush(rgb_a(col, 0.65 * a)), 1.4, None);
                            }
                        }
                    }
                }
                BgStyle::AstralExpress => {
                    // Background twinkling star dust
                    let stars = if dense { 6 } else { 3 };
                    for i in 0..stars {
                        let fi = i as f32;
                        let sx = gx + gw * (0.10 + ((fi * 0.19 + 0.07) % 0.84));
                        let sy = gh * (0.16 + ((fi * 0.31 + 0.11) % 0.72));
                        let tw = 0.25 + 0.75 * (0.5 + 0.5 * (t * (1.8 + 0.4 * (i % 3) as f32) + fi * 2.1).sin());
                        let ell = D2D1_ELLIPSE { point: pt(sx, sy), radiusX: 0.9 + tw * 0.6, radiusY: 0.9 + tw * 0.6 };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgba(0.95, 0.98, 1.0, 0.36 * tw)));
                    }
                    // Periodic diagonal shooting warp comets
                    if playing {
                        for i in 0..2 {
                            let fi = i as f32;
                            let cyc = (t * 0.28 + fi * 0.52).fract();
                            if cyc < 0.32 {
                                let p = cyc / 0.32;
                                let fade = (p * PI).sin();
                                let hx = gx + gw * (0.15 + fi * 0.35 + p * 0.58);
                                let hy = gh * (0.06 + fi * 0.18 + p * 0.52);
                                let col = if i == 0 { c1 } else { c2 };
                                self.d2d_ctx.DrawLine(
                                    pt(hx - 22.0, hy - 14.0),
                                    pt(hx, hy),
                                    self.brush(rgb_a(col, 0.52 * fade)),
                                    1.4,
                                    Some(&self.round_stroke),
                                );
                                let hd = D2D1_ELLIPSE { point: pt(hx, hy), radiusX: 1.4, radiusY: 1.4 };
                                self.d2d_ctx.FillEllipse(&hd, self.brush(rgba(1.0, 0.99, 0.94, 0.85 * fade)));
                            }
                        }
                    }
                }
                BgStyle::DiscordClient => {
                    if playing {
                        let p = (t * 0.65).fract();
                        let rx = gx + 3.5;
                        let ry = gh * 0.5;
                        let rad = 3.0 + p * 18.0;
                        let ell = D2D1_ELLIPSE { point: pt(rx, ry), radiusX: rad, radiusY: rad };
                        self.d2d_ctx.DrawEllipse(&ell, self.brush(rgb_a(c2, 0.26 * (1.0 - p))), 1.0, None);
                    }
                }
                BgStyle::MinecraftGui => {
                    // Authentic blocky axis-aligned pixel XP orbs bobbing upward
                    let count = if dense { 6 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * (0.10 + 0.02 * (i % 3) as f32) + fi * 0.19).fract();
                        let px = (gx + gw * (0.12 + ((fi * 0.24) % 0.78)) + (t * 1.5 + fi).sin() * 2.5).round();
                        let py = (gh * (1.04 - prog * 1.12)).round();
                        let sz = if i % 2 == 0 { 4.0 } else { 3.0 };
                        let fade = (prog * PI).sin().max(0.0);
                        let fill_c = if i % 3 == 0 {
                            rgba(0.62, 0.98, 0.22, 0.42 * fade)
                        } else if i % 3 == 1 {
                            rgb_a(c1, 0.42 * fade)
                        } else {
                            rgb_a(c2, 0.42 * fade)
                        };
                        let sq = d2d_rect(RectF::new(px, py, sz, sz));
                        self.d2d_ctx.FillRectangle(&sq, self.brush(fill_c));
                        self.d2d_ctx.DrawRectangle(&sq, self.brush(rgba(0.0, 0.0, 0.0, 0.36 * fade)), 0.8, None);
                    }
                }
                BgStyle::TacticalHud => {
                    let ms = (gh * 0.52).clamp(20.0, 44.0);
                    let rcx = gx + gw - ms * 0.5 - 12.0;
                    let rcy = gh * 0.52;
                    let rr = ms * 0.46;
                    let ang = t * 1.7;
                    for s in 0..4 {
                        let a = ang - s as f32 * 0.16;
                        let fa = 0.28 * (1.0 - s as f32 * 0.24);
                        self.d2d_ctx.DrawLine(
                            pt(rcx, rcy),
                            pt(rcx + a.cos() * rr, rcy + a.sin() * rr),
                            self.brush(rgb_a(c2, fa)),
                            if s == 0 { 1.3 } else { 1.0 },
                            None,
                        );
                    }
                    let ping = (t * 0.9).fract();
                    let px = rcx + rr * 0.42;
                    let py = rcy - rr * 0.28;
                    let pell = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.5 + ping * 4.5, radiusY: 1.5 + ping * 4.5 };
                    self.d2d_ctx.DrawEllipse(&pell, self.brush(rgb_a(c2, 0.45 * (1.0 - ping))), 0.9, None);
                    let pdot = D2D1_ELLIPSE { point: pt(px, py), radiusX: 1.4, radiusY: 1.4 };
                    self.d2d_ctx.FillEllipse(&pdot, self.brush(rgb_a(c2, 0.72)));
                }
                BgStyle::LifeHud => {
                    let count = if dense { 6 } else { 3 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * (0.09 + 0.015 * (i % 3) as f32) + fi * 0.18).fract();
                        let px = gx + gw * (0.12 + ((fi * 0.23) % 0.78)) + (t * 0.9 + fi).sin() * 4.0;
                        let py = gh * (1.05 - prog * 1.12);
                        let fade = (prog * PI).sin().max(0.0);
                        let dh = 3.2 + (i % 2) as f32 * 1.4;
                        let dw = dh * 0.56;
                        let col = if i % 2 == 0 { rgba(0.28, 0.90, 0.42, 0.22 * fade) } else { rgb_a(c2, 0.20 * fade) };
                        self.fill_quad(&self.d2d_ctx, pt(px, py - dh), pt(px + dw, py), pt(px, py + dh), pt(px - dw, py), self.brush(col));
                    }
                }
                BgStyle::MythicCrest => {
                    // Rising golden-crimson battle embers
                    let count = if dense { 7 } else { 4 };
                    for i in 0..count {
                        let fi = i as f32;
                        let prog = (t * (0.12 + 0.02 * (i % 3) as f32) + fi * 0.17).fract();
                        let px = gx + gw * (0.10 + ((fi * 0.24) % 0.80)) + (t * 1.5 + fi * 1.6).sin() * 4.5;
                        let py = gh * (1.04 - prog * 1.12);
                        let fade = (prog * PI).sin().max(0.0);
                        let col = if i % 2 == 0 { c1 } else { c2 };
                        let r = 1.2 + (i % 2) as f32 * 0.6 + beat * 0.5;
                        let ell = D2D1_ELLIPSE { point: pt(px, py), radiusX: r, radiusY: r };
                        self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(col, 0.36 * fade)));
                    }
                    // Pulsing Lord & Turtle objective rings on Land of Dawn minimap
                    let ms = (gh * 0.52).clamp(20.0, 44.0);
                    let mx = gx + gw - ms - 12.0;
                    let my = (gh - ms) * 0.52;
                    let pulse = (t * 1.1).fract();
                    let lr = 2.0 + pulse * 4.6;
                    let l_ell = D2D1_ELLIPSE { point: pt(mx + ms * 0.32, my + ms * 0.32), radiusX: lr, radiusY: lr };
                    self.d2d_ctx.DrawEllipse(&l_ell, self.brush(rgba(0.61, 0.24, 1.0, 0.55 * (1.0 - pulse))), 0.9, None);
                    let tp = (t * 1.1 + 0.5).fract();
                    let tr = 2.0 + tp * 4.6;
                    let t_ell = D2D1_ELLIPSE { point: pt(mx + ms * 0.68, my + ms * 0.68), radiusX: tr, radiusY: tr };
                    self.d2d_ctx.DrawEllipse(&t_ell, self.brush(rgba(0.06, 0.76, 0.52, 0.55 * (1.0 - tp))), 0.9, None);
                }
            }
        }
    }

    fn draw_living_optics(
        &self,
        glass: RectF,
        outer_rr: &D2D1_ROUNDED_RECT,
        ui: &UiState,
        _pal: &ThemePalette,
        c1: Rgb,
        c2: Rgb,
        t: f32,
    ) {
        let design = ui.cfg.theme.design();
        unsafe {
            // Subtle drifting internal caustic light ribbon (skipped on OLED Stealth & Minecraft)
            if ui.media.playing && !matches!(design.bg, BgStyle::Stealth | BgStyle::MinecraftGui) {
                let cx = glass.x + glass.w * (0.20 + 0.60 * (0.5 + 0.5 * (t * 0.28).sin()));
                let c_stops = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgba(1.0, 1.0, 1.0, 0.0) },
                    D2D1_GRADIENT_STOP { position: 0.5, color: rgba(1.0, 1.0, 1.0, 0.055 + 0.03 * ui.beat_pulse) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgba(1.0, 1.0, 1.0, 0.0) },
                ];
                if let Ok(cb) = self.create_linear_brush(
                    pt(cx - 50.0, 0.0),
                    pt(cx + 50.0, glass.h * 0.55),
                    &c_stops,
                ) {
                    self.d2d_ctx.FillRectangle(
                        &d2d_rect(RectF::new(glass.x, 0.0, glass.w, glass.h * 0.55)),
                        &cb,
                    );
                }
            }

            // Cursor-reactive chromatic prism dispersion
            if ui.glint_alpha > 0.01 && design.bg != BgStyle::Stealth {
                let ga = ui.glint_alpha;
                let s1 = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c1, 0.10 * ga) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c1, 0.0) },
                ];
                if let Ok(b1) = self.create_radial_brush(
                    pt(ui.smooth_mouse_x - 8.0, ui.smooth_mouse_y - 4.0),
                    92.0,
                    92.0,
                    &s1,
                ) {
                    self.d2d_ctx.FillRoundedRectangle(outer_rr, &b1);
                }
                let s2 = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgb_a(c2, 0.09 * ga) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgb_a(c2, 0.0) },
                ];
                if let Ok(b2) = self.create_radial_brush(
                    pt(ui.smooth_mouse_x + 8.0, ui.smooth_mouse_y + 4.0),
                    92.0,
                    92.0,
                    &s2,
                ) {
                    self.d2d_ctx.FillRoundedRectangle(outer_rr, &b2);
                }
            }

            // Expanding theme-switch luminous wave
            if ui.theme_pulse_t > 0.01 {
                let p = 1.0 - ui.theme_pulse_t;
                let ease = 1.0 - (1.0 - p).powi(3);
                let max_r = (glass.w * glass.w + glass.h * glass.h).sqrt() * 0.65;
                let r = max_r * ease;
                let w_cx = glass.x + glass.w * 0.5;
                let w_cy = glass.h * 0.5;
                let a = ui.theme_pulse_t;
                let ell = D2D1_ELLIPSE { point: pt(w_cx, w_cy), radiusX: r, radiusY: r };
                self.d2d_ctx.FillEllipse(&ell, self.brush(rgb_a(c1, 0.09 * a)));
                self.d2d_ctx.DrawEllipse(&ell, self.brush(rgba(1.0, 1.0, 1.0, 0.36 * a)), 2.0 * a + 0.5, None);
            }
        }
    }

    fn draw_ripples(&self, ui: &UiState) {
        unsafe {
            for r in &ui.ripples {
                if !r.active {
                    continue;
                }
                let p = (r.age / r.duration).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - p).powi(3);
                let fade = (1.0 - p).powf(1.4);
                let rad = (r.max_r * ease).max(1.0);
                let ell = D2D1_ELLIPSE {
                    point: pt(r.x, r.y),
                    radiusX: rad,
                    radiusY: rad,
                };
                self.d2d_ctx
                    .FillEllipse(&ell, self.brush(rgb_a(r.color, 0.14 * fade)));
                self.d2d_ctx
                    .DrawEllipse(&ell, self.brush(rgba(1.0, 1.0, 1.0, 0.32 * fade)), 1.15, None);
            }
        }
    }

    fn draw_scrub_preview(&self, glass: RectF, card_ox: f32, ui: &UiState, pal: &ThemePalette) {
        if ui.expand_t <= 0.70 {
            return;
        }
        let accent = ui.effective_accent();
        let fmts = self.fmts(ui.cfg.theme);

        // Progress time preview bubble on hover/drag
        let prog_vis = if ui.active_drag == Some(DragSlider::Progress) {
            1.0
        } else {
            ui.prog_hover_t
        };
        if prog_vis > 0.15 && ui.media.connected && ui.media.duration_ms > 0 {
            let hit = self.card_layout.progress_hit;
            let gx_hit = card_ox + hit.x;
            let ratio = if ui.active_drag == Some(DragSlider::Progress) {
                (ui.extrapolated_position_ms() as f32 / ui.media.duration_ms as f32).clamp(0.0, 1.0)
            } else {
                ((ui.mouse_x - gx_hit) / hit.w).clamp(0.0, 1.0)
            };
            let ms = (ratio * ui.media.duration_ms as f32).round() as u64;
            let label = format_time(ms);
            let bw = 42.0;
            let bh = 18.0;
            let cx = (gx_hit + hit.w * ratio).clamp(glass.x + bw * 0.5 + 4.0, glass.right() - bw * 0.5 - 4.0);
            let by = hit.y - bh - 3.0;
            let brect = RectF::new(cx - bw * 0.5, by, bw, bh);
            let brr = rounded_rect(brect, 6.0);
            unsafe {
                self.d2d_ctx.FillRoundedRectangle(
                    &brr,
                    self.brush(rgba(pal.toast_bg[0], pal.toast_bg[1], pal.toast_bg[2], 0.94 * prog_vis)),
                );
                self.d2d_ctx.DrawRoundedRectangle(
                    &brr,
                    self.brush(rgb_a(accent, 0.78 * prog_vis)),
                    0.95,
                    None,
                );
                self.fill_triangle(
                    &self.d2d_ctx,
                    pt(cx - 3.5, brect.bottom()),
                    pt(cx + 3.5, brect.bottom()),
                    pt(cx, brect.bottom() + 3.5),
                    self.brush(rgb_a(accent, 0.85 * prog_vis)),
                );
            }
            self.draw_text(&label, brect, &fmts.toast, rgba(1.0, 1.0, 1.0, 0.98 * prog_vis), false);
        }

        // Volume or Opacity percentage preview bubble during active drag
        let drag_info = match ui.active_drag {
            Some(DragSlider::Volume) if ui.audio.available => {
                let ratio = if ui.audio.muted { 0.0 } else { ui.audio.volume.clamp(0.0, 1.0) };
                Some((self.card_layout.vol_slider_hit, ratio, format!("{}%", (ratio * 100.0).round() as i32)))
            }
            Some(DragSlider::Opacity) => {
                let ratio = ((ui.cfg.opacity - 0.10) / (0.95 - 0.10)).clamp(0.0, 1.0);
                Some((self.card_layout.opacity_slider_hit, ratio, format!("{}%", (ui.cfg.opacity * 100.0).round() as i32)))
            }
            _ => None,
        };
        if let Some((hit, ratio, label)) = drag_info {
            let gx_hit = card_ox + hit.x;
            let bw = 40.0;
            let bh = 18.0;
            let cx = (gx_hit + hit.w * ratio).clamp(glass.x + bw * 0.5 + 4.0, glass.right() - bw * 0.5 - 4.0);
            let by = hit.y - bh - 4.0;
            let brect = RectF::new(cx - bw * 0.5, by, bw, bh);
            let brr = rounded_rect(brect, 6.0);
            unsafe {
                self.d2d_ctx.FillRoundedRectangle(
                    &brr,
                    self.brush(rgba(pal.toast_bg[0], pal.toast_bg[1], pal.toast_bg[2], 0.95)),
                );
                self.d2d_ctx.DrawRoundedRectangle(&brr, self.brush(rgb_a(accent, 0.85)), 1.0, None);
            }
            self.draw_text(&label, brect, &fmts.toast, rgba(1.0, 1.0, 1.0, 0.99), false);
        }
    }

    fn fill_quad<B: windows::core::Param<windows::Win32::Graphics::Direct2D::ID2D1Brush>>(
        &self,
        ctx: &ID2D1DeviceContext,
        p1: D2D_POINT_2F,
        p2: D2D_POINT_2F,
        p3: D2D_POINT_2F,
        p4: D2D_POINT_2F,
        br: B,
    ) {
        unsafe {
            let Ok(path) = self.d2d_factory.CreatePathGeometry() else {
                return;
            };
            let Ok(sink) = path.Open() else { return };
            sink.BeginFigure(
                p1,
                windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED,
            );
            sink.AddLine(p2);
            sink.AddLine(p3);
            sink.AddLine(p4);
            sink.EndFigure(windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED);
            let _ = sink.Close();
            ctx.FillGeometry(&path, br, None);
        }
    }

    fn fill_triangle<B: windows::core::Param<windows::Win32::Graphics::Direct2D::ID2D1Brush>>(
        &self,
        ctx: &ID2D1DeviceContext,
        p1: D2D_POINT_2F,
        p2: D2D_POINT_2F,
        p3: D2D_POINT_2F,
        br: B,
    ) {
        unsafe {
            let Ok(path) = self.d2d_factory.CreatePathGeometry() else {
                return;
            };
            let Ok(sink) = path.Open() else { return };
            sink.BeginFigure(
                p1,
                windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_BEGIN_FILLED,
            );
            sink.AddLine(p2);
            sink.AddLine(p3);
            sink.EndFigure(windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_CLOSED);
            let _ = sink.Close();
            ctx.FillGeometry(&path, br, None);
        }
    }

    fn draw_text(
        &self,
        text: &str,
        rect: RectF,
        fmt: &IDWriteTextFormat,
        color: D2D1_COLOR_F,
        shadow: bool,
    ) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        if wide.is_empty() {
            return;
        }
        unsafe {
            if shadow {
                let sh_rect = RectF::new(rect.x, rect.y + 1.0, rect.w, rect.h);
                self.d2d_ctx.DrawText(
                    &wide,
                    fmt,
                    &d2d_rect(sh_rect),
                    self.brush(rgba(0.0, 0.0, 0.0, 0.42)),
                    D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            self.d2d_ctx.DrawText(
                &wide,
                fmt,
                &d2d_rect(rect),
                self.brush(color),
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn measure_text_width(&self, text: &str, fmt: &IDWriteTextFormat) -> f32 {
        let wide: Vec<u16> = text.encode_utf16().collect();
        if wide.is_empty() {
            return 0.0;
        }
        unsafe {
            let Ok(layout) = self.dwrite.CreateTextLayout(&wide, fmt, 2000.0, 40.0) else {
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
    fn fmts(&self, theme: ThemeId) -> &TextFormats {
        if theme == ThemeId::Minecraft {
            self.fmts_mc.as_ref().unwrap_or(&self.fmts_default)
        } else {
            &self.fmts_default
        }
    }

    unsafe fn create_linear_brush(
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

    unsafe fn create_radial_brush(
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

impl Drop for GlassRenderer {
    fn drop(&mut self) {
        if let Some(loader) = self.mc_font_loader.take() {
            unsafe {
                let _ = self.dwrite.UnregisterFontFileLoader(&loader);
            }
        }
    }
}
