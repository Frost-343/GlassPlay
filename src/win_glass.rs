use std::ffi::c_void;
use std::sync::OnceLock;
use std::thread;
use windows::core::{w, PCSTR};
use windows::Win32::Foundation::{GlobalFree, BOOL, COLORREF, HANDLE, HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmFlush, DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateRectRgn, DeleteObject, EnumDisplaySettingsW, SetWindowRgn, DEVMODEW,
    ENUM_CURRENT_SETTINGS, HRGN, RGN_OR,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, SetLayeredWindowAttributes,
    SetWindowDisplayAffinity, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_NOTOPMOST,
    HWND_TOP, HWND_TOPMOST, LWA_ALPHA, MSG, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WM_HOTKEY,
    WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_DISABLED: u32 = 0;
const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;
const CF_UNICODETEXT_FMT: u32 = 13;

type SetWindowCompositionAttributeFn =
    unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> BOOL;

pub fn configure_overlay_window(hwnd: HWND, always_on_top: bool) {
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new_ex_style =
            (ex_style | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);

        let no_border: u32 = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &no_border as *const _ as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );

        set_always_on_top(hwnd, always_on_top);
    }
}

pub fn set_always_on_top(hwnd: HWND, enabled: bool) {
    let insert_after = if enabled {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            insert_after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Toggle real-time Windows 11 Acrylic backdrop blur behind the DirectComposition surface.
pub fn apply_backdrop_blur(hwnd: HWND, enabled: bool, acrylic_tint: u32) {
    unsafe {
        let corner = if enabled {
            DWMWCP_ROUND
        } else {
            DWMWCP_DONOTROUND
        };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const c_void,
            std::mem::size_of_val(&corner) as u32,
        );

        static SET_WCA: OnceLock<Option<SetWindowCompositionAttributeFn>> = OnceLock::new();
        let Some(&set_wca) = SET_WCA
            .get_or_init(|| {
                let module = GetModuleHandleW(w!("user32.dll")).ok()?;
                let proc = GetProcAddress(
                    module,
                    PCSTR(c"SetWindowCompositionAttribute".as_ptr() as *const u8),
                )?;
                Some(std::mem::transmute::<
                    unsafe extern "system" fn() -> isize,
                    SetWindowCompositionAttributeFn,
                >(proc))
            })
            .as_ref()
        else {
            return;
        };

        let mut policy = if enabled {
            AccentPolicy {
                accent_state: ACCENT_ENABLE_ACRYLICBLURBEHIND,
                accent_flags: 2,
                gradient_color: acrylic_tint,
                animation_id: 0,
            }
        } else {
            AccentPolicy {
                accent_state: ACCENT_DISABLED,
                accent_flags: 0,
                gradient_color: 0,
                animation_id: 0,
            }
        };

        let mut data = WindowCompositionAttribData {
            attrib: WCA_ACCENT_POLICY,
            pv_data: &mut policy as *mut _ as *mut c_void,
            cb_data: std::mem::size_of::<AccentPolicy>(),
        };

        let _ = set_wca(hwnd, &mut data);
    }
}

pub fn set_click_through(hwnd: HWND, enabled: bool) {
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let flags = (WS_EX_LAYERED | WS_EX_TRANSPARENT).0 as isize;
        let new_ex_style = if enabled {
            ex_style | flags
        } else {
            ex_style & !flags
        };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);
        if enabled {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
        }
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Exclude/include this window from desktop capture APIs so real-time Liquid Glass
/// refraction samples what lies strictly behind the widget without recursive feedback.
pub fn set_exclude_from_capture(hwnd: HWND, exclude: bool) {
    unsafe {
        let affinity = if exclude {
            WDA_EXCLUDEFROMCAPTURE
        } else {
            WDA_NONE
        };
        let _ = SetWindowDisplayAffinity(hwnd, affinity);
    }
}

/// Restrict cross-process hit-testing to `rect` (client physical px), or clear with `None`.
/// Applied one-shot only while resting in Pill mode (never per-frame during morphs).
pub fn set_window_hit_region(hwnd: HWND, rect: Option<(i32, i32, i32, i32)>) {
    unsafe {
        match rect {
            Some((left, top, right, bottom)) => {
                let hrgn = CreateRectRgn(left, top, right.max(left + 1), bottom.max(top + 1));
                if SetWindowRgn(hwnd, hrgn, false) == 0 {
                    let _ = DeleteObject(hrgn);
                }
            }
            None => {
                let _ = SetWindowRgn(hwnd, HRGN::default(), false);
            }
        }
    }
}

/// Configure the invisible ghost-mode button hit-proxy HWND so DWM never draws any border or shadow.
pub fn configure_ghost_proxy_window(hwnd: HWND) {
    unsafe {
        let no_border: u32 = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &no_border as *const _ as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
        let corner = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const c_void,
            std::mem::size_of_val(&corner) as u32,
        );
    }
}

/// Restrict cross-process hit-testing on the invisible ghost-mode proxy HWND strictly to
/// the union of two client-pixel rectangles (Play/Pause and Next buttons), leaving even the gap pass-through.
pub fn set_window_dual_hit_region(
    hwnd: HWND,
    r1: (i32, i32, i32, i32),
    r2: (i32, i32, i32, i32),
) {
    unsafe {
        let h1 = CreateRectRgn(r1.0, r1.1, r1.2.max(r1.0 + 1), r1.3.max(r1.1 + 1));
        let h2 = CreateRectRgn(r2.0, r2.1, r2.2.max(r2.0 + 1), r2.3.max(r2.1 + 1));
        let _ = CombineRgn(h1, h1, h2, RGN_OR);
        let _ = DeleteObject(h2);
        if SetWindowRgn(hwnd, h1, false) == 0 {
            let _ = DeleteObject(h1);
        }
    }
}

/// Position and show the invisible ghost-mode button proxy without stealing focus.
pub fn position_ghost_proxy_window(
    hwnd: HWND,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    always_on_top: bool,
) {
    let z = if always_on_top {
        HWND_TOPMOST
    } else {
        HWND_TOP
    };
    unsafe {
        let _ = SetWindowPos(hwnd, z, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

pub fn get_window_bounds(hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let mut r = RECT::default();
        if GetWindowRect(hwnd, &mut r).is_ok() {
            Some((
                r.left,
                r.top,
                (r.right - r.left).max(1),
                (r.bottom - r.top).max(1),
            ))
        } else {
            None
        }
    }
}

/// Wait for the start of a fresh DWM composition frame so subsequent
/// `SetWindowPos` + `Present(0)` + `DComposition::Commit` land on the same VSync.
pub fn flush_dwm() {
    unsafe {
        let _ = DwmFlush();
    }
}

pub fn set_window_bounds(hwnd: HWND, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

pub fn set_window_pos_only(hwnd: HWND, x: i32, y: i32) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

/// Query current desktop display refresh rate in Hz (fallback 60).
pub fn current_refresh_hz() -> u32 {
    unsafe {
        let mut dm = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        if EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut dm).as_bool()
            && dm.dmDisplayFrequency >= 30
            && dm.dmDisplayFrequency <= 480
        {
            dm.dmDisplayFrequency
        } else {
            60
        }
    }
}

pub fn default_top_center_pos(phys_w: i32, scale: f32) -> (i32, i32) {
    unsafe {
        let screen_w = GetSystemMetrics(SM_CXSCREEN).max(800);
        let x = (screen_w - phys_w) / 2;
        let y = (12.0 * scale).round() as i32;
        (x.max(0), y.max(0))
    }
}

pub fn clamp_visible_to_virtual_screen(
    x: i32,
    y: i32,
    vis_left: i32,
    vis_w: i32,
    vis_h: i32,
) -> (i32, i32) {
    unsafe {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(800);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(600);

        let min_x = vx - vis_left;
        let max_x = (vx + vw - vis_left - vis_w.min(vw)).max(min_x);
        let max_y = (vy + vh - vis_h.min(vh)).max(vy);
        (x.clamp(min_x, max_x), y.clamp(vy, max_y))
    }
}

/// Copy UTF-16 text directly to the Windows clipboard (zero external crates).
pub fn copy_to_clipboard(hwnd: HWND, text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) else {
            let _ = CloseClipboard();
            return false;
        };
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            let _ = GlobalFree(hmem);
            let _ = CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(hmem);

        let ok = SetClipboardData(CF_UNICODETEXT_FMT, HANDLE(hmem.0)).is_ok();
        if !ok {
            let _ = GlobalFree(hmem);
        }
        let _ = CloseClipboard();
        ok
    }
}

pub const HOTKEY_TOGGLE_VISIBILITY: i32 = 1;
pub const HOTKEY_TOGGLE_CLICK_THROUGH: i32 = 2;

pub fn start_global_hotkeys<F>(on_hotkey: F)
where
    F: Fn(i32) + Send + 'static,
{
    thread::spawn(move || unsafe {
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        let _ = RegisterHotKey(HWND::default(), HOTKEY_TOGGLE_VISIBILITY, mods, b'S' as u32);
        let _ = RegisterHotKey(
            HWND::default(),
            HOTKEY_TOGGLE_CLICK_THROUGH,
            mods,
            b'G' as u32,
        );

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, HWND::default(), 0, 0);
            if !ret.as_bool() || ret.0 == -1 {
                break;
            }
            if msg.message == WM_HOTKEY {
                on_hotkey(msg.wParam.0 as i32);
            }
        }

        let _ = UnregisterHotKey(HWND::default(), HOTKEY_TOGGLE_VISIBILITY);
        let _ = UnregisterHotKey(HWND::default(), HOTKEY_TOGGLE_CLICK_THROUGH);
    });
}

/// Hints Windows to trim idle/transient pages (e.g. GPU shader JIT scratch buffers or closed editor pages)
/// from the process working set without hurting active frame latency.
pub fn trim_working_set() {
    type EmptyWorkingSetFn = unsafe extern "system" fn(HANDLE) -> BOOL;
    static FN: OnceLock<Option<EmptyWorkingSetFn>> = OnceLock::new();
    let f = *FN.get_or_init(|| unsafe {
        let k32 = GetModuleHandleW(w!("kernel32.dll")).ok()?;
        let proc = GetProcAddress(k32, PCSTR(c"K32EmptyWorkingSet".as_ptr().cast()))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            EmptyWorkingSetFn,
        >(proc))
    });
    if let Some(empty_ws) = f {
        unsafe {
            let _ = empty_ws(windows::Win32::System::Threading::GetCurrentProcess());
        }
    }
}
