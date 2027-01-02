use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::core::{w, GUID, PCSTR, PCWSTR};
use windows::Win32::Foundation::{FreeLibrary, BOOL, COLORREF, HMODULE, HWND, RECT};
use windows::Win32::Graphics::Gdi::HRGN;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, SetLayeredWindowAttributes, SetWindowDisplayAffinity,
    SetWindowPos, HWND_BOTTOM, LWA_ALPHA, SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW,
    WDA_EXCLUDEFROMCAPTURE, WS_CHILD, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT, WS_POPUP, WS_VISIBLE,
};

const MW_FILTERMODE_EXCLUDE: u32 = 0;
const CAPTURE_PAD_PX: i32 = 48;
const REFRESH_INTERVAL_MS: u64 = 28;
const IDLE_SLEEP_MS: u64 = 150;
const IDLE_RELEASE_SESSION_MS: u64 = 8_000;

#[repr(C)]
#[derive(Clone, Copy)]
struct MagImageHeader {
    width: u32,
    height: u32,
    format: GUID,
    stride: u32,
    offset: u32,
    cb_size: usize,
}

type MagImageScalingCallbackFn = unsafe extern "system" fn(
    hwnd: HWND,
    srcdata: *mut c_void,
    srcheader: MagImageHeader,
    destdata: *mut c_void,
    destheader: MagImageHeader,
    unclipped: RECT,
    clipped: RECT,
    dirty: HRGN,
) -> BOOL;

type MagInitializeFn = unsafe extern "system" fn() -> BOOL;
type MagUninitializeFn = unsafe extern "system" fn() -> BOOL;
type MagSetWindowSourceFn = unsafe extern "system" fn(HWND, RECT) -> BOOL;
type MagSetWindowFilterListFn = unsafe extern "system" fn(HWND, u32, i32, *const HWND) -> BOOL;
type MagSetImageScalingCallbackFn =
    unsafe extern "system" fn(HWND, Option<MagImageScalingCallbackFn>) -> BOOL;

struct MagApi {
    module: HMODULE,
    initialize: MagInitializeFn,
    uninitialize: MagUninitializeFn,
    set_window_source: MagSetWindowSourceFn,
    set_window_filter_list: MagSetWindowFilterListFn,
    set_image_scaling_callback: MagSetImageScalingCallbackFn,
}

impl MagApi {
    unsafe fn load() -> Option<Self> {
        let module = LoadLibraryW(w!("magnification.dll")).ok()?;
        let load_fn = |name: &'static [u8]| -> Option<unsafe extern "system" fn() -> isize> {
            GetProcAddress(module, PCSTR(name.as_ptr()))
        };
        let Some(p_init) = load_fn(b"MagInitialize\0") else {
            let _ = FreeLibrary(module);
            return None;
        };
        let Some(p_uninit) = load_fn(b"MagUninitialize\0") else {
            let _ = FreeLibrary(module);
            return None;
        };
        let Some(p_src) = load_fn(b"MagSetWindowSource\0") else {
            let _ = FreeLibrary(module);
            return None;
        };
        let Some(p_filter) = load_fn(b"MagSetWindowFilterList\0") else {
            let _ = FreeLibrary(module);
            return None;
        };
        let Some(p_cb) = load_fn(b"MagSetImageScalingCallback\0") else {
            let _ = FreeLibrary(module);
            return None;
        };
        Some(Self {
            module,
            initialize: std::mem::transmute::<unsafe extern "system" fn() -> isize, MagInitializeFn>(
                p_init,
            ),
            uninitialize: std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                MagUninitializeFn,
            >(p_uninit),
            set_window_source: std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                MagSetWindowSourceFn,
            >(p_src),
            set_window_filter_list: std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                MagSetWindowFilterListFn,
            >(p_filter),
            set_image_scaling_callback: std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                MagSetImageScalingCallbackFn,
            >(p_cb),
        })
    }
}

impl Drop for MagApi {
    fn drop(&mut self) {
        unsafe {
            let _ = FreeLibrary(self.module);
        }
    }
}

struct CallbackSink {
    w: u32,
    h: u32,
    pixels: Vec<u8>,
    captured: bool,
}

thread_local! {
    static WORKER_SINK: RefCell<CallbackSink> = const {
        RefCell::new(CallbackSink {
            w: 0,
            h: 0,
            pixels: Vec::new(),
            captured: false,
        })
    };
}

unsafe extern "system" fn mag_image_callback(
    _hwnd: HWND,
    srcdata: *mut c_void,
    srcheader: MagImageHeader,
    _destdata: *mut c_void,
    _destheader: MagImageHeader,
    _unclipped: RECT,
    _clipped: RECT,
    _dirty: HRGN,
) -> BOOL {
    if srcdata.is_null() || srcheader.width == 0 || srcheader.height == 0 {
        return BOOL(1);
    }
    let w = srcheader.width as usize;
    let h = srcheader.height as usize;
    let row_bytes = w.saturating_mul(4);
    let stride = srcheader.stride as usize;
    if row_bytes == 0 || stride < row_bytes {
        return BOOL(1);
    }
    let total = row_bytes.saturating_mul(h);
    // Sanity cap (~32 MB) against malformed headers
    if total == 0 || total > 32 * 1024 * 1024 {
        return BOOL(1);
    }

    WORKER_SINK.with(|cell| {
        if let Ok(mut sink) = cell.try_borrow_mut() {
            sink.pixels.resize(total, 0);
            let src = srcdata as *const u8;
            if stride == row_bytes {
                std::ptr::copy_nonoverlapping(src, sink.pixels.as_mut_ptr(), total);
            } else {
                for row in 0..h {
                    std::ptr::copy_nonoverlapping(
                        src.add(row * stride),
                        sink.pixels.as_mut_ptr().add(row * row_bytes),
                        row_bytes,
                    );
                }
            }
            sink.w = srcheader.width;
            sink.h = srcheader.height;
            sink.captured = true;
        }
    });
    BOOL(1)
}

/// Computes a padded, 32px-quantized desktop capture rect enclosing the widget.
/// Padding avoids resizing the helper window on small morphs and gives smooth VSync
/// panning headroom while the background Magnification worker refreshes.
pub(super) fn padded_capture_rect(
    win_x: i32,
    win_y: i32,
    phys_w: u32,
    phys_h: u32,
) -> (i32, i32, u32, u32) {
    let raw_w = phys_w.saturating_add((CAPTURE_PAD_PX * 2) as u32).max(64);
    let raw_h = phys_h.saturating_add((CAPTURE_PAD_PX * 2) as u32).max(64);
    let cap_w = ((raw_w + 31) & !31).min(4096);
    let cap_h = ((raw_h + 31) & !31).min(4096);
    let cap_x = win_x.saturating_sub(CAPTURE_PAD_PX);
    let cap_y = win_y.saturating_sub(CAPTURE_PAD_PX);
    (cap_x, cap_y, cap_w, cap_h)
}

struct SharedState {
    active: bool,
    shutdown: bool,
    req_bounds: (i32, i32, u32, u32), // (cap_x, cap_y, cap_w, cap_h)
    req_version: u64,
    last_demand: Instant,
    // Latest completed frame (top-down 32bpp BGRA)
    frame_seq: u64,
    frame_origin: (i32, i32),
    frame_size: (u32, u32),
    frame_pixels: Vec<u8>,
}

struct ActiveMagSession {
    host: HWND,
    mag: HWND,
    size: (u32, u32),
}

impl ActiveMagSession {
    unsafe fn create(api: &MagApi, target_hwnd: HWND, w: u32, h: u32) -> Option<Self> {
        if !(api.initialize)().as_bool() {
            return None;
        }
        let host_class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let mag_class: Vec<u16> = "Magnifier\0".encode_utf16().collect();

        let host = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            PCWSTR(host_class.as_ptr()),
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            w as i32,
            h as i32,
            None,
            None,
            None,
            None,
        )
        .ok();
        let Some(host) = host else {
            let _ = (api.uninitialize)();
            return None;
        };
        let _ = SetLayeredWindowAttributes(host, COLORREF(0), 1, LWA_ALPHA);
        // Exclude only the invisible helper window from screen shares; GlassPlayNative stays WDA_NONE!
        let _ = SetWindowDisplayAffinity(host, WDA_EXCLUDEFROMCAPTURE);
        let _ = SetWindowPos(
            host,
            HWND_BOTTOM,
            0,
            0,
            w as i32,
            h as i32,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );

        let mag = CreateWindowExW(
            Default::default(),
            PCWSTR(mag_class.as_ptr()),
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE,
            0,
            0,
            w as i32,
            h as i32,
            host,
            None,
            None,
            None,
        )
        .ok();
        let Some(mag) = mag else {
            let _ = DestroyWindow(host);
            let _ = (api.uninitialize)();
            return None;
        };

        if !(api.set_image_scaling_callback)(mag, Some(mag_image_callback)).as_bool() {
            let _ = DestroyWindow(host);
            let _ = (api.uninitialize)();
            return None;
        }
        let excluded = [target_hwnd, host];
        let _ = (api.set_window_filter_list)(
            mag,
            MW_FILTERMODE_EXCLUDE,
            excluded.len() as i32,
            excluded.as_ptr(),
        );

        Some(Self {
            host,
            mag,
            size: (w, h),
        })
    }

    unsafe fn resize(&mut self, w: u32, h: u32) {
        if self.size == (w, h) {
            return;
        }
        let _ = SetWindowPos(
            self.host,
            HWND_BOTTOM,
            0,
            0,
            w as i32,
            h as i32,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = SetWindowPos(
            self.mag,
            HWND::default(),
            0,
            0,
            w as i32,
            h as i32,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        self.size = (w, h);
    }

    unsafe fn destroy(self, api: &MagApi) {
        let _ = (api.set_image_scaling_callback)(self.mag, None);
        let _ = DestroyWindow(self.host);
        let _ = (api.uninitialize)();
    }
}

/// Asynchronous desktop backdrop capturer backed by Windows `Magnification.dll`
/// (`MagSetWindowFilterList` excluding only `GlassPlayNative`).
/// Keeps `GlassPlayNative` at `WDA_NONE` so it stays 100% visible in Discord/OBS/Teams/Zoom
/// while delivering true top-down BGRA desktop pixels for optical Liquid Glass refraction.
pub(super) struct MagBackdropCapturer {
    shared: Arc<(Mutex<SharedState>, Condvar)>,
    worker: Option<JoinHandle<()>>,
}

impl MagBackdropCapturer {
    pub(super) fn new(target_hwnd: HWND) -> Self {
        let shared = Arc::new((
            Mutex::new(SharedState {
                active: false,
                shutdown: false,
                req_bounds: (0, 0, 64, 64),
                req_version: 0,
                last_demand: Instant::now() - Duration::from_secs(10),
                frame_seq: 0,
                frame_origin: (0, 0),
                frame_size: (0, 0),
                frame_pixels: Vec::new(),
            }),
            Condvar::new(),
        ));

        let target_raw = target_hwnd.0 as isize;
        let shared_bg = shared.clone();
        let worker = thread::Builder::new()
            .name("glassplay-mag-capture".into())
            .spawn(move || {
                Self::worker_loop(HWND(target_raw as *mut c_void), shared_bg);
            })
            .ok();

        Self { shared, worker }
    }

    fn worker_loop(target_hwnd: HWND, shared: Arc<(Mutex<SharedState>, Condvar)>) {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let Some(api) = MagApi::load() else {
                CoUninitialize();
                return;
            };
            let mut session: Option<ActiveMagSession> = None;
            let mut last_req_ver = 0u64;
            let mut last_capture = Instant::now() - Duration::from_secs(1);

            let (lock, cvar) = &*shared;
            loop {
                let (active, shutdown, bounds, req_ver, recent_demand) = {
                    let mut guard = match lock.lock() {
                        Ok(g) => g,
                        Err(e) => e.into_inner(),
                    };
                    loop {
                        if guard.shutdown {
                            break (false, true, guard.req_bounds, guard.req_version, false);
                        }
                        if !guard.active {
                            if let Some(s) = session.take() {
                                drop(guard);
                                s.destroy(&api);
                                WORKER_SINK.with(|cell| {
                                    if let Ok(mut sink) = cell.try_borrow_mut() {
                                        sink.pixels = Vec::new();
                                        sink.captured = false;
                                    }
                                });
                                guard = match lock.lock() {
                                    Ok(g) => g,
                                    Err(e) => e.into_inner(),
                                };
                                guard.frame_pixels = Vec::new();
                                guard.frame_seq = 0;
                                guard.frame_size = (0, 0);
                                continue;
                            }
                            guard = match cvar.wait(guard) {
                                Ok(g) => g,
                                Err(e) => e.into_inner(),
                            };
                            continue;
                        }
                        let demand_age = guard.last_demand.elapsed();
                        let bounds_changed = guard.req_version != last_req_ver;
                        let refresh_due = last_capture.elapsed()
                            >= Duration::from_millis(REFRESH_INTERVAL_MS);
                        if bounds_changed {
                            // Always honor a new requested rect so `last_req_ver` advances and never spins
                            break (true, false, guard.req_bounds, guard.req_version, true);
                        }
                        if demand_age <= Duration::from_millis(IDLE_SLEEP_MS) && refresh_due {
                            break (true, false, guard.req_bounds, guard.req_version, true);
                        }
                        if demand_age > Duration::from_millis(IDLE_SLEEP_MS) {
                            // Release DWM Magnifier surfaces after prolonged idle/pause to reclaim ~15-20 MB RAM
                            // while LiquidGlassEngine keeps its last GPU texture cached for instant repaints.
                            if session.is_some()
                                && demand_age >= Duration::from_millis(IDLE_RELEASE_SESSION_MS)
                            {
                                if let Some(s) = session.take() {
                                    drop(guard);
                                    s.destroy(&api);
                                    WORKER_SINK.with(|cell| {
                                        if let Ok(mut sink) = cell.try_borrow_mut() {
                                            sink.pixels = Vec::new();
                                            sink.captured = false;
                                        }
                                    });
                                    guard = match lock.lock() {
                                        Ok(g) => g,
                                        Err(e) => e.into_inner(),
                                    };
                                    guard.frame_pixels = Vec::new();
                                    continue;
                                }
                            }
                            if session.is_some() {
                                let rem = Duration::from_millis(IDLE_RELEASE_SESSION_MS)
                                    .saturating_sub(demand_age)
                                    .max(Duration::from_millis(50));
                                let (g, _) = match cvar.wait_timeout(guard, rem) {
                                    Ok(res) => res,
                                    Err(e) => e.into_inner(),
                                };
                                guard = g;
                            } else {
                                // Fully idle with session released: sleep with 0% CPU until next frame demand
                                guard = match cvar.wait(guard) {
                                    Ok(g) => g,
                                    Err(e) => e.into_inner(),
                                };
                            }
                        } else {
                            let wait_ms = REFRESH_INTERVAL_MS
                                .saturating_sub(last_capture.elapsed().as_millis() as u64)
                                .max(2);
                            let (g, _) = match cvar
                                .wait_timeout(guard, Duration::from_millis(wait_ms))
                            {
                                Ok(res) => res,
                                Err(e) => e.into_inner(),
                            };
                            guard = g;
                        }
                    }
                };

                if shutdown {
                    break;
                }
                if !active || !recent_demand {
                    continue;
                }

                let (cap_x, cap_y, cap_w, cap_h) = bounds;
                if session.is_none() {
                    session = ActiveMagSession::create(&api, target_hwnd, cap_w, cap_h);
                    if session.is_none() {
                        thread::sleep(Duration::from_millis(250));
                        continue;
                    }
                }
                if let Some(s) = session.as_mut() {
                    s.resize(cap_w, cap_h);
                    WORKER_SINK.with(|cell| {
                        if let Ok(mut sink) = cell.try_borrow_mut() {
                            sink.captured = false;
                        }
                    });
                    let src_rect = RECT {
                        left: cap_x,
                        top: cap_y,
                        right: cap_x.saturating_add(cap_w as i32),
                        bottom: cap_y.saturating_add(cap_h as i32),
                    };
                    let ok = (api.set_window_source)(s.mag, src_rect).as_bool();
                    last_req_ver = req_ver;
                    last_capture = Instant::now();

                    if ok {
                        WORKER_SINK.with(|cell| {
                            if let Ok(mut sink) = cell.try_borrow_mut() {
                                if sink.captured && sink.w > 0 && sink.h > 0 {
                                    let mut guard = match lock.lock() {
                                        Ok(g) => g,
                                        Err(e) => e.into_inner(),
                                    };
                                    if guard.active && !guard.shutdown {
                                        // Swap Vec buffers to avoid cloning 300KB+ on every frame
                                        std::mem::swap(&mut guard.frame_pixels, &mut sink.pixels);
                                        guard.frame_origin = (cap_x, cap_y);
                                        guard.frame_size = (sink.w, sink.h);
                                        guard.frame_seq = guard.frame_seq.wrapping_add(1).max(1);
                                        cvar.notify_all();
                                    }
                                }
                            }
                        });
                    }
                }
            }

            if let Some(s) = session.take() {
                s.destroy(&api);
            }
            WORKER_SINK.with(|cell| {
                if let Ok(mut sink) = cell.try_borrow_mut() {
                    sink.pixels = Vec::new();
                    sink.captured = false;
                }
            });
            drop(api);
            CoUninitialize();
        }
    }

    /// Requests a backdrop capture covering `(win_x, win_y, phys_w, phys_h)` and, if a newer
    /// frame than `last_seq` is available, invokes `on_frame(seq, origin, size, bgra_pixels)`.
    /// Only waits briefly (up to 45 ms) for the very first frame (`last_seq == 0`); never blocks
    /// on subsequent VSync frames.
    pub(super) fn request_and_visit<F>(
        &self,
        win_bounds: (i32, i32, u32, u32),
        last_seq: u64,
        on_frame: F,
    ) where
        F: FnOnce(u64, (i32, i32), (u32, u32), &[u8]),
    {
        let (win_x, win_y, phys_w, phys_h) = win_bounds;
        let desired = padded_capture_rect(win_x, win_y, phys_w, phys_h);
        let (lock, cvar) = &*self.shared;
        let mut guard = match lock.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };

        let was_inactive = !guard.active;
        let idle_before = guard.last_demand.elapsed() > Duration::from_millis(IDLE_SLEEP_MS / 2);
        guard.active = true;
        guard.last_demand = Instant::now();

        let bounds_drifted = {
            let (ox, oy, ow, oh) = guard.req_bounds;
            (ox - desired.0).abs() > 8
                || (oy - desired.1).abs() > 8
                || ow != desired.2
                || oh != desired.3
        };
        if was_inactive || bounds_drifted || guard.req_version == 0 {
            guard.req_bounds = desired;
            guard.req_version = guard.req_version.wrapping_add(1).max(1);
            cvar.notify_all();
        } else if idle_before {
            cvar.notify_all();
        }

        // Wait briefly only for the very first frame so startup/toggle has zero blank flash
        if last_seq == 0 && guard.frame_seq == 0 {
            let deadline = Instant::now() + Duration::from_millis(45);
            while guard.frame_seq == 0 {
                let rem = deadline.saturating_duration_since(Instant::now());
                if rem.is_zero() {
                    break;
                }
                let (g, res) = match cvar.wait_timeout(guard, rem) {
                    Ok(r) => r,
                    Err(e) => e.into_inner(),
                };
                guard = g;
                if res.timed_out() {
                    break;
                }
            }
        }

        if guard.frame_seq != 0
            && guard.frame_seq != last_seq
            && guard.frame_size.0 > 0
            && guard.frame_size.1 > 0
            && !guard.frame_pixels.is_empty()
        {
            on_frame(
                guard.frame_seq,
                guard.frame_origin,
                guard.frame_size,
                &guard.frame_pixels,
            );
        }
    }

    /// Destroys the helper magnifier window, frees capture buffers, and puts the worker to sleep.
    pub(super) fn pause(&self) {
        let (lock, cvar) = &*self.shared;
        let mut guard = match lock.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        if guard.active {
            guard.active = false;
            cvar.notify_all();
        }
    }
}

impl Drop for MagBackdropCapturer {
    fn drop(&mut self) {
        {
            let (lock, cvar) = &*self.shared;
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(e) => e.into_inner(),
            };
            guard.active = false;
            guard.shutdown = true;
            cvar.notify_all();
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{padded_capture_rect, MagBackdropCapturer, MagImageHeader, CAPTURE_PAD_PX};
    use std::mem::{align_of, offset_of, size_of};
    use windows::Win32::Foundation::HWND;

    #[test]
    fn mag_image_header_layout_matches_sdk() {
        assert_eq!(offset_of!(MagImageHeader, width), 0);
        assert_eq!(offset_of!(MagImageHeader, height), 4);
        assert_eq!(offset_of!(MagImageHeader, format), 8);
        assert_eq!(offset_of!(MagImageHeader, stride), 24);
        assert_eq!(offset_of!(MagImageHeader, offset), 28);
        assert_eq!(offset_of!(MagImageHeader, cb_size), 32);
        assert_eq!(size_of::<MagImageHeader>(), 32 + size_of::<usize>());
        assert!(align_of::<MagImageHeader>() >= 4);
    }

    #[test]
    fn padded_capture_rect_rounds_and_encloses_window() {
        let (cx, cy, cw, ch) = padded_capture_rect(200, 100, 344, 52);
        assert_eq!(cx, 200 - CAPTURE_PAD_PX);
        assert_eq!(cy, 100 - CAPTURE_PAD_PX);
        assert_eq!(cw % 32, 0);
        assert_eq!(ch % 32, 0);
        assert!(cx + cw as i32 >= 200 + 344 + CAPTURE_PAD_PX);
        assert!(cy + ch as i32 >= 100 + 52 + CAPTURE_PAD_PX);
    }

    #[test]
    fn mag_backdrop_capturer_acquires_live_bgra_frame() {
        let cap = MagBackdropCapturer::new(HWND::default());
        let mut got_seq = 0u64;
        let mut got_size = (0u32, 0u32);
        let mut got_len = 0usize;
        // Allow up to 200ms total on first cold load of magnification.dll
        for _ in 0..5 {
            cap.request_and_visit((100, 100, 256, 52), got_seq, |seq, _origin, size, pixels| {
                got_seq = seq;
                got_size = size;
                got_len = pixels.len();
            });
            if got_seq > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(35));
        }
        cap.pause();
        assert!(got_seq > 0, "Magnification worker failed to deliver a frame");
        assert!(got_size.0 >= 256 && got_size.1 >= 52);
        assert_eq!(got_len, (got_size.0 as usize) * (got_size.1 as usize) * 4);
    }
}
