//! Dedicated native Dark-Fluent Direct2D Theme Studio ("Editor de Temas — GlassPlay").
//!
//! Redesigned for effortless visual mixing:
//! - Live dual studio preview showing BOTH the Mini Card and Mini Pill with real theme geometry & motifs
//! - 6 tactile Part Selector Blocks (`Colores`, `Fondo`, `Carátula`, `Botones`, `Barra`, `Espectro`) with quick ‹/› steppers
//! - Visual 4-column Theme Picker Grid with category filter pills (`Todos`, `DMC5`, `Vocaloid`, `Juego`, `App/OS`, `Retro`, `Cristal`)
//! - 1-click assignment to the selected part, double-click / right-click to apply across all 6 parts
//! - Compact "Mis Mezclas" visual cards + single seamless borderless dark `EDIT` control for naming mixes
//! - Zero RAM retained when closed (`DestroyWindow` drops the D2D render target + working-set trim).

mod layout;
mod panels;
mod preview;
mod render;

pub(crate) use layout::*;

use crate::app::{Mailbox, WM_APP_EDITOR};
use crate::theme::{CustomTheme, ThemeId};
use crate::ui_layout::RectF;
use render::EditorD2d;
use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, EndPaint, InvalidateRect, SetBkColor,
    SetTextColor, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH,
    FF_DONTCARE, FW_SEMIBOLD, HBRUSH, HDC, HFONT, HGDIOBJ, OUT_DEFAULT_PRECIS, PAINTSTRUCT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetSystemMetrics, GetWindowTextLengthW,
    GetWindowTextW, LoadCursorW, LoadImageW, PostMessageW, RegisterClassExW, SendMessageW,
    SetCursor, SetForegroundWindow, SetWindowTextW, ShowWindow, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW,
    EN_CHANGE, EN_KILLFOCUS, EN_SETFOCUS, ES_AUTOHSCROLL, HICON, HMENU, IDC_ARROW, IDC_HAND,
    IMAGE_ICON, LR_DEFAULTCOLOR, SM_CXSCREEN, SM_CYSCREEN, SW_RESTORE, SW_SHOW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_CAPTURECHANGED, WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT, WM_DESTROY,
    WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONDOWN, WM_SETCURSOR, WM_SETFONT, WNDCLASSEXW, WS_CAPTION,
    WS_CHILD, WS_CLIPCHILDREN, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};

const ID_EDIT_NAME: i32 = 101;
const COL_INPUT: COLORREF = COLORREF(0x0024_1B16); // RGB(22, 27, 36)
const COL_TEXT: COLORREF = COLORREF(0x00FC_F6F2); // RGB(242, 246, 252)
const COL_BG: COLORREF = COLORREF(0x0015_0F0B); // RGB(11, 15, 21)

#[derive(Debug, Clone)]
pub enum EditorEvent {
    Preview(CustomTheme),
    SaveAndApply {
        index: Option<usize>,
        theme: CustomTheme,
    },
    Delete(usize),
    ApplyBuiltIn(ThemeId),
    Closed,
}


pub(crate) struct EditorState {
    pub(crate) hwnd: HWND,
    main_hwnd_raw: isize,
    mailbox: Arc<Mutex<Mailbox>>,
    pub(crate) dpi: f32,
    pub(crate) scale: f32,
    pub(crate) presets: Vec<CustomTheme>,
    pub(crate) selected_idx: Option<usize>,
    pub(crate) active_idx: Option<usize>,
    pub(crate) draft: CustomTheme,
    pub(crate) live_preview: bool,
    pub(crate) active_part: usize,
    pub(crate) category: ThemeCategory,
    pub(crate) grid_scroll: f32,
    pub(crate) presets_scroll: f32,
    pub(crate) advanced_mode: bool,
    pub(crate) color_slot: ColorSlot,
    pub(crate) wheel_hsv: (f32, f32, f32),
    pub(crate) tint_base_on_gradient: bool,
    pub(crate) adv_drag: Option<AdvDrag>,
    pub(crate) hovered: EditorHit,
    pub(crate) last_mouse: (f32, f32),
    pub(crate) tracking_mouse: bool,
    pub(crate) edit_focused: bool,
    suppress_events: bool,
    rng_state: u64,
    // Single native child control for mix name input
    edit_name: HWND,
    font_input: HFONT,
    br_input: HBRUSH,
    // Hardware-accelerated Direct2D studio renderer
    d2d: Option<EditorD2d>,
}

impl EditorState {
    fn emit(&self, ev: EditorEvent) {
        if let Ok(mut mb) = self.mailbox.lock() {
            mb.editor_events.push(ev);
        }
        unsafe {
            let _ = PostMessageW(
                HWND(self.main_hwnd_raw as *mut _),
                WM_APP_EDITOR,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }

    fn next_rand_u64(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    fn next_rand_theme(&mut self) -> ThemeId {
        let x = self.next_rand_u64();
        ThemeId::ALL[(x as usize) % ThemeId::ALL.len()]
    }

    pub(crate) fn effective_slot_rgb(&self, slot: ColorSlot) -> [u8; 3] {
        let pal = self.draft.palette();
        let c = match slot {
            ColorSlot::Base => pal.base_rgb,
            ColorSlot::Accent1 => pal.accent1,
            ColorSlot::Accent2 => pal.accent2,
            ColorSlot::Text => {
                crate::ui_layout::Rgb::new(pal.text_main[0], pal.text_main[1], pal.text_main[2])
            }
        };
        [
            (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        ]
    }

    pub(crate) fn slot_is_custom(&self, slot: ColorSlot) -> bool {
        match slot {
            ColorSlot::Base => self.draft.custom_base.is_some(),
            ColorSlot::Accent1 => self.draft.custom_accent1.is_some(),
            ColorSlot::Accent2 => self.draft.custom_accent2.is_some(),
            ColorSlot::Text => self.draft.custom_text.is_some(),
        }
    }

    fn set_slot_rgb(&mut self, slot: ColorSlot, rgb: [u8; 3]) {
        match slot {
            ColorSlot::Base => self.draft.custom_base = Some(rgb),
            ColorSlot::Accent1 => self.draft.custom_accent1 = Some(rgb),
            ColorSlot::Accent2 => self.draft.custom_accent2 = Some(rgb),
            ColorSlot::Text => self.draft.custom_text = Some(rgb),
        }
    }

    pub(crate) fn sync_wheel_from_active_slot(&mut self) {
        let rgb = self.effective_slot_rgb(self.color_slot);
        self.wheel_hsv = rgb_to_hsv(rgb);
    }

    fn apply_adv_drag(&mut self, drag: AdvDrag, x: f32, y: f32) {
        match drag {
            AdvDrag::Wheel => {
                let (cx, cy, r) = adv_wheel_center();
                let dx = x - cx;
                let dy = y - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let s = (dist / r).clamp(0.0, 1.0);
                let h = dy.atan2(dx).to_degrees().rem_euclid(360.0);
                // Keep reasonable brightness if picking a hue from pure black on accent slots
                let v = if self.wheel_hsv.2 < 0.08
                    && matches!(self.color_slot, ColorSlot::Accent1 | ColorSlot::Accent2)
                {
                    0.92
                } else {
                    self.wheel_hsv.2.max(0.04)
                };
                self.wheel_hsv = (h, s, v);
                let rgb = hsv_to_rgb(h, s, v);
                self.set_slot_rgb(self.color_slot, rgb);
            }
            AdvDrag::ValSlider => {
                let tr = rect_adv_val_slider();
                let v = ((x - tr.x) / tr.w).clamp(0.0, 1.0);
                self.wheel_hsv.2 = v;
                let rgb = hsv_to_rgb(self.wheel_hsv.0, self.wheel_hsv.1, v);
                self.set_slot_rgb(self.color_slot, rgb);
            }
            AdvDrag::SatSlider => {
                let tr = rect_adv_sat_slider();
                let s = ((x - tr.x) / tr.w).clamp(0.0, 1.0);
                self.wheel_hsv.1 = s;
                let rgb = hsv_to_rgb(self.wheel_hsv.0, s, self.wheel_hsv.2);
                self.set_slot_rgb(self.color_slot, rgb);
            }
            AdvDrag::RadSlider => {
                let tr = rect_adv_rad_slider();
                let t = ((x - tr.x) / tr.w).clamp(0.0, 1.0);
                let r = (4.0 + t * 26.0).round().clamp(4.0, 30.0) as u8;
                self.draft.custom_radius = Some(r);
            }
        }
    }

    pub(crate) fn part_theme(&self, part: usize) -> ThemeId {
        match part {
            0 => self.draft.palette,
            1 => self.draft.bg,
            2 => self.draft.art,
            3 => self.draft.button,
            4 => self.draft.progress,
            _ => self.draft.eq,
        }
    }

    fn set_part_theme(&mut self, part: usize, id: ThemeId) {
        match part {
            0 => {
                self.draft.palette = id;
                self.draft.custom_base = None;
                self.draft.custom_accent1 = None;
                self.draft.custom_accent2 = None;
                self.draft.custom_text = None;
                self.sync_wheel_from_active_slot();
            }
            1 => self.draft.bg = id,
            2 => self.draft.art = id,
            3 => self.draft.button = id,
            4 => self.draft.progress = id,
            _ => self.draft.eq = id,
        }
    }

    fn set_all_parts(&mut self, id: ThemeId) {
        self.draft.palette = id;
        self.draft.bg = id;
        self.draft.art = id;
        self.draft.button = id;
        self.draft.progress = id;
        self.draft.eq = id;
        self.draft.pixel_font = id == ThemeId::Minecraft;
        self.draft.custom_base = None;
        self.draft.custom_accent1 = None;
        self.draft.custom_accent2 = None;
        self.draft.custom_text = None;
        self.draft.custom_radius = None;
        self.sync_wheel_from_active_slot();
    }

    pub(crate) fn filtered_themes(&self) -> Vec<ThemeId> {
        ThemeId::ALL
            .iter()
            .copied()
            .filter(|&id| self.category.matches(id))
            .collect()
    }

    pub(crate) fn max_grid_scroll(&self) -> f32 {
        let count = self.filtered_themes().len();
        let rows = count.div_ceil(4);
        let content_h = if rows == 0 {
            0.0
        } else {
            rows as f32 * 60.0 - 6.0
        };
        (content_h - rect_grid_viewport().h).max(0.0)
    }

    pub(crate) fn max_presets_scroll(&self) -> f32 {
        let content_h = if self.presets.is_empty() {
            0.0
        } else {
            self.presets.len() as f32 * 36.0 - 4.0
        };
        (content_h - rect_presets_viewport().h).max(0.0)
    }

    fn read_name_from_edit(&self) -> String {
        unsafe {
            let len = GetWindowTextLengthW(self.edit_name);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; len as usize + 1];
            let got = GetWindowTextW(self.edit_name, &mut buf);
            String::from_utf16_lossy(&buf[..got as usize])
                .trim()
                .to_string()
        }
    }

    fn sync_edit_name_from_draft(&mut self) {
        self.suppress_events = true;
        unsafe {
            let wname = to_wide(&self.draft.name);
            let _ = SetWindowTextW(self.edit_name, PCWSTR(wname.as_ptr()));
        }
        self.suppress_events = false;
    }

    fn push_preview(&self) {
        if !self.live_preview {
            return;
        }
        let mut d = self.draft.clone();
        let typed = self.read_name_from_edit();
        if !typed.is_empty() {
            d.name = typed;
        }
        self.emit(EditorEvent::Preview(d));
    }

    fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, BOOL(0));
        }
    }

    pub(crate) fn contextual_hint(&self) -> Option<String> {
        match self.hovered {
            EditorHit::None => None,
            EditorHit::TabMixer => Some("Mezcla las 6 piezas independientes entre los 26 temas".to_string()),
            EditorHit::TabColors => Some("Personaliza Base, Acentos, Fuente, degradados y redondeo".to_string()),
            EditorHit::PreviewSwatch(slot) => Some(format!(
                "Clic para editar '{}' directamente en la rueda de color",
                slot.label()
            )),
            EditorHit::HeaderRandom => Some(if self.advanced_mode {
                "Genera una combinación armónica de colores al azar".to_string()
            } else {
                "Mezcla aleatoriamente las 6 piezas del tema".to_string()
            }),
            EditorHit::HeaderPixelFont => Some("Activa o desactiva la tipografía pixelada estilo Voxel".to_string()),
            EditorHit::HeaderLivePreview => Some("Muestra los cambios al instante en el widget flotante".to_string()),
            EditorHit::PartCard(p) => Some(format!(
                "Seleccionar '{}' para asignarle otro tema abajo",
                PART_META[p].1
            )),
            EditorHit::PartPrev(p) | EditorHit::PartNext(p) => Some(format!(
                "Cambiar rápido al tema anterior o siguiente en '{}'",
                PART_META[p].1
            )),
            EditorHit::ApplyAllFromActive => Some(format!(
                "Aplica '{}' a las 6 piezas del tema a la vez",
                self.part_theme(self.active_part).label()
            )),
            EditorHit::CategoryTab(i) => ThemeCategory::ALL
                .get(i)
                .map(|c| format!("Filtrar temas de la categoría '{}'", c.label())),
            EditorHit::ThemeCard(tid) => Some(format!(
                "Clic = asignar {} a {} · Doble clic = aplicar a las 6 piezas",
                tid.label(),
                PART_META[self.active_part].1
            )),
            EditorHit::AdvSlot(slot) => Some(format!(
                "Editando '{}' — usa la rueda o los sliders para ajustarlo",
                slot.label()
            )),
            EditorHit::AdvWheel => Some("Haz clic o arrastra para elegir tono y saturación".to_string()),
            EditorHit::AdvValSlider => Some("Arrastra para ajustar el brillo del color seleccionado".to_string()),
            EditorHit::AdvSatSlider => Some("Arrastra para ajustar la intensidad de color".to_string()),
            EditorHit::AdvRadSlider => Some("Ajusta qué tan redondeadas son las esquinas del widget".to_string()),
            EditorHit::AdvSwap => Some("Intercambia los colores de Acento 1 y Acento 2".to_string()),
            EditorHit::AdvComplement => Some("Calcula un Acento 2 opuesto (alto contraste) desde Acento 1".to_string()),
            EditorHit::AdvAnalogous => Some("Calcula un Acento 2 cercano y armónico desde Acento 1".to_string()),
            EditorHit::AdvAutoBase => Some("Adapta automáticamente el fondo Base al tono de Acento 1".to_string()),
            EditorHit::AdvResetColors => Some("Restaura los colores y el redondeo originales del tema base".to_string()),
            EditorHit::AdvFlipLightDark => Some("Cambia rápido entre fondo oscuro y fondo claro con contraste auto".to_string()),
            EditorHit::AdvTintBaseToggle => Some(if self.tint_base_on_gradient {
                "Al elegir degradado también adapta el fondo (clic para solo acentos)".to_string()
            } else {
                "Solo cambia acentos sin tocar tu fondo actual (clic para incluir fondo)".to_string()
            }),
            EditorHit::AdvGradient(i) => GRADIENT_PRESETS.get(i).map(|g| {
                if self.tint_base_on_gradient {
                    format!("Aplicar degradado '{}' (acentos + fondo)", g.name)
                } else {
                    format!("Aplicar degradado '{}' (solo acentos)", g.name)
                }
            }),
            EditorHit::PresetRow(idx) => self
                .presets
                .get(idx)
                .map(|p| format!("Cargar tu mezcla guardada '{}'", p.name)),
            EditorHit::PresetNew => Some("Empezar una mezcla nueva desde el tema actual".to_string()),
            EditorHit::PresetDup => Some("Crear una copia guardada de la mezcla actual".to_string()),
            EditorHit::PresetDel => Some("Eliminar la mezcla seleccionada de tu lista".to_string()),
            EditorHit::BtnReset => Some("Volver al tema base sin usar mezclas personalizadas".to_string()),
            EditorHit::BtnClose => Some("Cerrar el editor (tecla Esc)".to_string()),
            EditorHit::BtnSave => Some("Guardar esta mezcla en Mis Mezclas y aplicarla al widget".to_string()),
        }
    }

    pub(crate) fn hit_test(&self, x: f32, y: f32) -> EditorHit {
        if rect_header_random().contains(x, y) {
            return EditorHit::HeaderRandom;
        }
        if rect_header_pixel().contains(x, y) {
            return EditorHit::HeaderPixelFont;
        }
        if rect_header_live().contains(x, y) {
            return EditorHit::HeaderLivePreview;
        }
        if rect_tab_mixer().contains(x, y) {
            return EditorHit::TabMixer;
        }
        if rect_tab_colors().contains(x, y) {
            return EditorHit::TabColors;
        }
        for (i, slot) in ColorSlot::ALL.iter().enumerate() {
            if rect_preview_swatch(i).contains(x, y) {
                return EditorHit::PreviewSwatch(*slot);
            }
        }
        if self.advanced_mode {
            for slot in ColorSlot::ALL {
                if rect_adv_slot(slot).contains(x, y) {
                    return EditorHit::AdvSlot(slot);
                }
            }
            let (cx, cy, r) = adv_wheel_center();
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= (r + 6.0) * (r + 6.0) {
                return EditorHit::AdvWheel;
            }
            let hit_slider = |tr: RectF| -> bool {
                RectF::new(tr.x - 6.0, tr.y - 7.0, tr.w + 12.0, tr.h + 14.0).contains(x, y)
            };
            if hit_slider(rect_adv_val_slider()) {
                return EditorHit::AdvValSlider;
            }
            if hit_slider(rect_adv_sat_slider()) {
                return EditorHit::AdvSatSlider;
            }
            if hit_slider(rect_adv_rad_slider()) {
                return EditorHit::AdvRadSlider;
            }
            if rect_adv_extra(0).contains(x, y) {
                return EditorHit::AdvSwap;
            }
            if rect_adv_extra(1).contains(x, y) {
                return EditorHit::AdvComplement;
            }
            if rect_adv_extra(2).contains(x, y) {
                return EditorHit::AdvAnalogous;
            }
            if rect_adv_extra(3).contains(x, y) {
                return EditorHit::AdvAutoBase;
            }
            if rect_adv_extra(4).contains(x, y) {
                return EditorHit::AdvResetColors;
            }
            if rect_adv_flip_mode().contains(x, y) {
                return EditorHit::AdvFlipLightDark;
            }
            if rect_adv_tint_base().contains(x, y) {
                return EditorHit::AdvTintBaseToggle;
            }
            for i in 0..GRADIENT_PRESETS.len() {
                if rect_adv_gradient(i).contains(x, y) {
                    return EditorHit::AdvGradient(i);
                }
            }
        } else {
            if rect_apply_all_btn().contains(x, y) {
                return EditorHit::ApplyAllFromActive;
            }
            for i in 0..6 {
                if rect_part_prev(i).contains(x, y) {
                    return EditorHit::PartPrev(i);
                }
                if rect_part_next(i).contains(x, y) {
                    return EditorHit::PartNext(i);
                }
                if rect_part_card(i).contains(x, y) {
                    return EditorHit::PartCard(i);
                }
            }
            for i in 0..ThemeCategory::ALL.len() {
                if rect_category_tab(i).contains(x, y) {
                    return EditorHit::CategoryTab(i);
                }
            }
            let gv = rect_grid_viewport();
            if gv.contains(x, y) {
                let themes = self.filtered_themes();
                for (idx, &tid) in themes.iter().enumerate() {
                    let col = (idx % 4) as f32;
                    let row = (idx / 4) as f32;
                    let tr = RectF::new(
                        gv.x + col * 113.0,
                        gv.y + row * 60.0 - self.grid_scroll,
                        107.0,
                        54.0,
                    );
                    if tr.contains(x, y) {
                        return EditorHit::ThemeCard(tid);
                    }
                }
            }
        }
        if rect_preset_new().contains(x, y) {
            return EditorHit::PresetNew;
        }
        if rect_preset_dup().contains(x, y) {
            return EditorHit::PresetDup;
        }
        if rect_preset_del().contains(x, y) {
            return EditorHit::PresetDel;
        }
        let pv = rect_presets_viewport();
        if pv.contains(x, y) {
            for idx in 0..self.presets.len() {
                let rr = RectF::new(pv.x, pv.y + idx as f32 * 36.0 - self.presets_scroll, pv.w, 32.0);
                if rr.contains(x, y) {
                    return EditorHit::PresetRow(idx);
                }
            }
        }
        if rect_btn_save().contains(x, y) {
            return EditorHit::BtnSave;
        }
        if rect_btn_reset().contains(x, y) {
            return EditorHit::BtnReset;
        }
        if rect_btn_close().contains(x, y) {
            return EditorHit::BtnClose;
        }
        EditorHit::None
    }

    fn handle_click(&mut self, hit: EditorHit, is_double_or_right: bool) {
        match hit {
            EditorHit::None => {}
            EditorHit::TabMixer => {
                if self.advanced_mode {
                    self.advanced_mode = false;
                    self.invalidate();
                }
            }
            EditorHit::TabColors => {
                if !self.advanced_mode {
                    self.advanced_mode = true;
                    self.sync_wheel_from_active_slot();
                    self.invalidate();
                }
            }
            EditorHit::PreviewSwatch(slot) => {
                self.advanced_mode = true;
                self.color_slot = slot;
                self.sync_wheel_from_active_slot();
                self.invalidate();
            }
            EditorHit::HeaderRandom => {
                if self.advanced_mode {
                    // Generate a harmonious random custom palette + accent gradient
                    let h1 = (self.next_rand_u64() % 360) as f32;
                    let delta = if self.next_rand_u64().is_multiple_of(2) {
                        48.0 + (self.next_rand_u64() % 40) as f32
                    } else {
                        150.0 + (self.next_rand_u64() % 60) as f32
                    };
                    let h2 = (h1 + delta).rem_euclid(360.0);
                    let s1 = 0.68 + (self.next_rand_u64() % 28) as f32 / 100.0;
                    let s2 = 0.62 + (self.next_rand_u64() % 34) as f32 / 100.0;
                    let light = self.draft.is_light();
                    let a1 = hsv_to_rgb(h1, s1, if light { 0.84 } else { 0.96 });
                    let a2 = hsv_to_rgb(h2, s2, if light { 0.78 } else { 0.94 });
                    let base = if light {
                        hsv_to_rgb(h1, 0.08, 0.96)
                    } else {
                        hsv_to_rgb(h1, 0.42, 0.09)
                    };
                    self.draft.custom_accent1 = Some(a1);
                    self.draft.custom_accent2 = Some(a2);
                    if self.tint_base_on_gradient {
                        self.draft.custom_base = Some(base);
                    }
                    self.sync_wheel_from_active_slot();
                } else {
                    for p in 0..6 {
                        let t = self.next_rand_theme();
                        self.set_part_theme(p, t);
                    }
                    self.draft.custom_radius = None;
                }
                self.push_preview();
                self.invalidate();
            }
            EditorHit::AdvSlot(slot) => {
                self.color_slot = slot;
                self.sync_wheel_from_active_slot();
                self.invalidate();
            }
            EditorHit::AdvWheel
            | EditorHit::AdvValSlider
            | EditorHit::AdvSatSlider
            | EditorHit::AdvRadSlider => {}
            EditorHit::AdvSwap => {
                let a1 = self.effective_slot_rgb(ColorSlot::Accent1);
                let a2 = self.effective_slot_rgb(ColorSlot::Accent2);
                self.draft.custom_accent1 = Some(a2);
                self.draft.custom_accent2 = Some(a1);
                self.sync_wheel_from_active_slot();
                self.push_preview();
                self.invalidate();
            }
            EditorHit::AdvComplement => {
                let (h, s, v) = rgb_to_hsv(self.effective_slot_rgb(ColorSlot::Accent1));
                let comp = hsv_to_rgb((h + 180.0).rem_euclid(360.0), s.max(0.55), v.max(0.75));
                self.draft.custom_accent2 = Some(comp);
                if self.color_slot == ColorSlot::Accent2 {
                    self.sync_wheel_from_active_slot();
                }
                self.push_preview();
                self.invalidate();
            }
            EditorHit::AdvAnalogous => {
                let (h, s, v) = rgb_to_hsv(self.effective_slot_rgb(ColorSlot::Accent1));
                let ana = hsv_to_rgb((h + 42.0).rem_euclid(360.0), (s * 0.94).max(0.50), v.max(0.78));
                self.draft.custom_accent2 = Some(ana);
                if self.color_slot == ColorSlot::Accent2 {
                    self.sync_wheel_from_active_slot();
                }
                self.push_preview();
                self.invalidate();
            }
            EditorHit::AdvAutoBase => {
                let (h, s, _) = rgb_to_hsv(self.effective_slot_rgb(ColorSlot::Accent1));
                let base = if self.draft.is_light() {
                    hsv_to_rgb(h, (s * 0.10).min(0.10), 0.96)
                } else {
                    hsv_to_rgb(h, (s * 0.50).clamp(0.22, 0.52), 0.09)
                };
                self.draft.custom_base = Some(base);
                if self.color_slot == ColorSlot::Base {
                    self.sync_wheel_from_active_slot();
                }
                self.push_preview();
                self.invalidate();
            }
            EditorHit::AdvResetColors => {
                self.draft.custom_base = None;
                self.draft.custom_accent1 = None;
                self.draft.custom_accent2 = None;
                self.draft.custom_text = None;
                self.draft.custom_radius = None;
                self.sync_wheel_from_active_slot();
                self.push_preview();
                self.invalidate();
            }
            EditorHit::AdvFlipLightDark => {
                let (h, s, _) = rgb_to_hsv(self.effective_slot_rgb(ColorSlot::Accent1));
                let base = if self.draft.is_light() {
                    hsv_to_rgb(h, (s * 0.45).clamp(0.18, 0.48), 0.09)
                } else {
                    hsv_to_rgb(h, (s * 0.08).min(0.09), 0.96)
                };
                self.draft.custom_base = Some(base);
                self.draft.custom_text = None;
                self.sync_wheel_from_active_slot();
                self.push_preview();
                self.invalidate();
            }
            EditorHit::AdvTintBaseToggle => {
                self.tint_base_on_gradient = !self.tint_base_on_gradient;
                self.invalidate();
            }
            EditorHit::AdvGradient(idx) => {
                if let Some(g) = GRADIENT_PRESETS.get(idx) {
                    self.draft.custom_accent1 = Some(g.accent1);
                    self.draft.custom_accent2 = Some(g.accent2);
                    if self.tint_base_on_gradient {
                        self.draft.custom_base = Some(g.base);
                    }
                    self.sync_wheel_from_active_slot();
                    self.push_preview();
                    self.invalidate();
                }
            }
            EditorHit::HeaderPixelFont => {
                self.draft.pixel_font = !self.draft.pixel_font;
                self.push_preview();
                self.invalidate();
            }
            EditorHit::HeaderLivePreview => {
                self.live_preview = !self.live_preview;
                if self.live_preview {
                    self.push_preview();
                } else {
                    self.emit(EditorEvent::Closed);
                }
                self.invalidate();
            }
            EditorHit::PartCard(p) => {
                self.active_part = p;
                self.invalidate();
            }
            EditorHit::PartPrev(p) => {
                self.active_part = p;
                let cur = self.part_theme(p);
                let idx = ThemeId::ALL.iter().position(|&t| t == cur).unwrap_or(0);
                let prev = ThemeId::ALL[(idx + ThemeId::ALL.len() - 1) % ThemeId::ALL.len()];
                self.set_part_theme(p, prev);
                self.push_preview();
                self.invalidate();
            }
            EditorHit::PartNext(p) => {
                self.active_part = p;
                let cur = self.part_theme(p);
                let idx = ThemeId::ALL.iter().position(|&t| t == cur).unwrap_or(0);
                let next = ThemeId::ALL[(idx + 1) % ThemeId::ALL.len()];
                self.set_part_theme(p, next);
                self.push_preview();
                self.invalidate();
            }
            EditorHit::ApplyAllFromActive => {
                let base = self.part_theme(self.active_part);
                self.set_all_parts(base);
                self.push_preview();
                self.invalidate();
            }
            EditorHit::CategoryTab(i) => {
                if let Some(&cat) = ThemeCategory::ALL.get(i) {
                    self.category = cat;
                    self.grid_scroll = 0.0;
                    self.invalidate();
                }
            }
            EditorHit::ThemeCard(tid) => {
                if is_double_or_right {
                    self.set_all_parts(tid);
                } else {
                    self.set_part_theme(self.active_part, tid);
                }
                self.push_preview();
                self.invalidate();
            }
            EditorHit::PresetRow(idx) => {
                if idx < self.presets.len() {
                    self.selected_idx = Some(idx);
                    self.draft = self.presets[idx].clone();
                    self.sync_wheel_from_active_slot();
                    self.sync_edit_name_from_draft();
                    self.push_preview();
                    self.invalidate();
                }
            }
            EditorHit::PresetNew => {
                let base = self.draft.palette;
                self.selected_idx = None;
                self.draft =
                    CustomTheme::from_base(format!("Mi Mix {}", self.presets.len() + 1), base);
                self.sync_wheel_from_active_slot();
                self.sync_edit_name_from_draft();
                self.push_preview();
                unsafe {
                    let _ = SetFocus(self.edit_name);
                }
                self.invalidate();
            }
            EditorHit::PresetDup => {
                let mut copy = self.draft.clone();
                let base_name = self.read_name_from_edit();
                copy.name = if base_name.is_empty() {
                    format!("Mi Mix {}", self.presets.len() + 1)
                } else {
                    format!("{} (copia)", base_name)
                };
                self.presets.push(copy.clone());
                let new_idx = self.presets.len() - 1;
                self.selected_idx = Some(new_idx);
                self.active_idx = Some(new_idx);
                self.draft = copy.clone();
                self.sync_edit_name_from_draft();
                self.presets_scroll = self.max_presets_scroll();
                self.emit(EditorEvent::SaveAndApply {
                    index: None,
                    theme: copy,
                });
                self.invalidate();
            }
            EditorHit::PresetDel => {
                if let Some(idx) = self.selected_idx.filter(|&i| i < self.presets.len()) {
                    self.presets.remove(idx);
                    if self.active_idx == Some(idx) {
                        self.active_idx = None;
                    } else if let Some(a) = self.active_idx {
                        if a > idx {
                            self.active_idx = Some(a - 1);
                        }
                    }
                    self.selected_idx = if self.presets.is_empty() {
                        None
                    } else {
                        Some(idx.min(self.presets.len() - 1))
                    };
                    if let Some(sel) = self.selected_idx {
                        self.draft = self.presets[sel].clone();
                    }
                    self.presets_scroll = self.presets_scroll.min(self.max_presets_scroll());
                    self.sync_edit_name_from_draft();
                    self.emit(EditorEvent::Delete(idx));
                    self.invalidate();
                }
            }
            EditorHit::BtnSave => {
                let mut to_save = self.draft.clone();
                let typed = self.read_name_from_edit();
                to_save.name = if typed.is_empty() {
                    format!("Mi Mix {}", self.presets.len() + 1)
                } else {
                    typed
                };
                let idx = if let Some(sel) = self.selected_idx.filter(|&i| i < self.presets.len()) {
                    self.presets[sel] = to_save.clone();
                    sel
                } else {
                    self.presets.push(to_save.clone());
                    self.presets.len() - 1
                };
                self.selected_idx = Some(idx);
                self.active_idx = Some(idx);
                self.draft = to_save.clone();
                self.sync_edit_name_from_draft();
                self.emit(EditorEvent::SaveAndApply {
                    index: Some(idx),
                    theme: to_save,
                });
                self.invalidate();
            }
            EditorHit::BtnReset => {
                let base = self.draft.palette;
                self.active_idx = None;
                self.emit(EditorEvent::ApplyBuiltIn(base));
                self.invalidate();
            }
            EditorHit::BtnClose => unsafe {
                let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            },
        }
    }
}

thread_local! {
    static EDITOR_CLASS_REGISTERED: RefCell<bool> = const { RefCell::new(false) };
    static EDITOR: RefCell<Option<EditorState>> = const { RefCell::new(None) };
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn sc(v: f32, scale: f32) -> i32 {
    (v * scale).round() as i32
}

/// Opens the native Direct2D Theme Studio window, or focuses & syncs it if already open.
pub fn open_or_focus(
    main_hwnd: HWND,
    mailbox: Arc<Mutex<Mailbox>>,
    presets: Vec<CustomTheme>,
    active_custom: Option<usize>,
    fallback_theme: ThemeId,
) {
    let existing = EDITOR.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            if let Some(ed) = guard.as_mut() {
                ed.presets = presets.clone();
                ed.active_idx = active_custom;
                if let Some(idx) = active_custom.filter(|&i| i < ed.presets.len()) {
                    ed.selected_idx = Some(idx);
                    ed.draft = ed.presets[idx].clone();
                    ed.sync_wheel_from_active_slot();
                }
                ed.presets_scroll = ed.presets_scroll.min(ed.max_presets_scroll());
                ed.sync_edit_name_from_draft();
                ed.invalidate();
                return Some(ed.hwnd);
            }
        }
        None
    });
    if let Some(hwnd) = existing {
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
        return;
    }

    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("GlassPlayThemeEditorD2DClass");

        let need_reg = EDITOR_CLASS_REGISTERED.with(|c| !*c.borrow());
        if need_reg {
            let class_bg = CreateSolidBrush(COL_BG);
            let hicon_lg = LoadImageW(
                hinstance,
                PCWSTR(std::ptr::without_provenance(1)),
                IMAGE_ICON,
                32,
                32,
                LR_DEFAULTCOLOR,
            )
            .map(|h| HICON(h.0))
            .unwrap_or_default();
            let hicon_sm = LoadImageW(
                hinstance,
                PCWSTR(std::ptr::without_provenance(1)),
                IMAGE_ICON,
                16,
                16,
                LR_DEFAULTCOLOR,
            )
            .map(|h| HICON(h.0))
            .unwrap_or_default();
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
                lpfnWndProc: Some(editor_wnd_proc),
                hInstance: hinstance.into(),
                hIcon: hicon_lg,
                hIconSm: hicon_sm,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: class_bg,
                lpszClassName: class_name,
                ..Default::default()
            };
            if RegisterClassExW(&wc) != 0 {
                EDITOR_CLASS_REGISTERED.with(|c| *c.borrow_mut() = true);
            } else {
                let _ = DeleteObject(HGDIOBJ(class_bg.0));
            }
        }

        let raw_dpi = GetDpiForWindow(main_hwnd);
        let dpi = if raw_dpi > 0 { raw_dpi as f32 } else { 96.0 };
        let scale = dpi / 96.0;

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let mut wr = RECT {
            left: 0,
            top: 0,
            right: sc(CLIENT_W, scale),
            bottom: sc(CLIENT_H, scale),
        };
        let _ = AdjustWindowRectExForDpi(&mut wr, style, false, WINDOW_EX_STYLE(0), dpi as u32);
        let win_w = wr.right - wr.left;
        let win_h = wr.bottom - wr.top;

        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        let x = ((sx - win_w) / 2).max(20);
        let y = ((sy - win_h) / 2).max(20);

        let Ok(hwnd) = CreateWindowExW(
            Default::default(),
            class_name,
            w!("GlassPlay — Editor de Temas"),
            style,
            x,
            y,
            win_w,
            win_h,
            None,
            None,
            hinstance,
            None,
        ) else {
            return;
        };

        let dark_val: BOOL = BOOL(1);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const _ as *const c_void,
            std::mem::size_of::<BOOL>() as u32,
        );
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const c_void,
            std::mem::size_of_val(&corner) as u32,
        );

        let font_input = CreateFontW(
            -sc(13.0, scale),
            0,
            0,
            0,
            FW_SEMIBOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Segoe UI"),
        );
        let br_input = CreateSolidBrush(COL_INPUT);

        // Single borderless dark EDIT control embedded smoothly inside the D2D input pill
        let nb = rect_name_box();
        let edit_name = CreateWindowExW(
            Default::default(),
            w!("EDIT"),
            w!(""),
            WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | ES_AUTOHSCROLL as u32),
            sc(nb.x + 10.0, scale),
            sc(nb.y + 6.0, scale),
            sc(nb.w - 20.0, scale),
            sc(nb.h - 10.0, scale),
            hwnd,
            HMENU(ID_EDIT_NAME as isize as *mut _),
            hinstance,
            None,
        )
        .unwrap_or_default();
        SendMessageW(edit_name, WM_SETFONT, WPARAM(font_input.0 as usize), LPARAM(1));

        let selected_idx = active_custom.filter(|&i| i < presets.len());
        let draft = selected_idx
            .map(|i| presets[i].clone())
            .unwrap_or_else(|| {
                CustomTheme::from_base(format!("Mi Mix {}", presets.len() + 1), fallback_theme)
            });

        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;

        let d2d = EditorD2d::new(hwnd, sc(CLIENT_W, scale) as u32, sc(CLIENT_H, scale) as u32, dpi).ok();

        let mut st = EditorState {
            hwnd,
            main_hwnd_raw: main_hwnd.0 as isize,
            mailbox,
            dpi,
            scale,
            presets,
            selected_idx,
            active_idx: active_custom,
            draft,
            live_preview: true,
            active_part: 1, // Default active slot: Fondo
            category: ThemeCategory::All,
            grid_scroll: 0.0,
            presets_scroll: 0.0,
            advanced_mode: false,
            color_slot: ColorSlot::Accent1,
            wheel_hsv: (200.0, 0.70, 0.98),
            tint_base_on_gradient: true,
            adv_drag: None,
            hovered: EditorHit::None,
            last_mouse: (0.0, 0.0),
            tracking_mouse: false,
            edit_focused: false,
            suppress_events: false,
            rng_state: seed,
            edit_name,
            font_input,
            br_input,
            d2d,
        };
        st.sync_wheel_from_active_slot();
        st.sync_edit_name_from_draft();
        st.push_preview();

        EDITOR.with(|cell| {
            *cell.borrow_mut() = Some(st);
        });

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

/// Keeps the open Theme Studio's preset list and active `★` marker synced when the user
/// switches themes from GlassPlay's main widget or the system tray.
pub fn sync_if_open(presets: &[CustomTheme], active_custom: Option<usize>) {
    EDITOR.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            if let Some(ed) = guard.as_mut() {
                ed.presets = presets.to_vec();
                ed.active_idx = active_custom;
                if ed.selected_idx.is_some_and(|i| i >= ed.presets.len()) {
                    ed.selected_idx = active_custom.filter(|&i| i < ed.presets.len());
                }
                ed.presets_scroll = ed.presets_scroll.min(ed.max_presets_scroll());
                ed.invalidate();
            }
        }
    });
}

/// Closes the Theme Studio cleanly if open (called on app shutdown).
pub fn close_if_open() {
    let hwnd_opt = EDITOR.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|g| g.as_ref().map(|e| e.hwnd))
    });
    if let Some(h) = hwnd_opt {
        unsafe {
            let _ = DestroyWindow(h);
        }
    }
}

fn lparam_dip(lparam: LPARAM, scale: f32) -> (f32, f32) {
    let px = (lparam.0 & 0xFFFF) as i16 as f32;
    let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    (px / scale, py / scale)
}

unsafe extern "system" fn editor_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut ps);
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        ed.paint_d2d();
                    }
                }
            });
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let low = (lparam.0 & 0xFFFF) as u32;
            if low == 1 {
                // HTCLIENT
                let hand = EDITOR.with(|cell| {
                    cell.try_borrow()
                        .ok()
                        .and_then(|g| g.as_ref().map(|e| e.hovered.is_interactive()))
                        .unwrap_or(false)
                });
                let cur_id = if hand { IDC_HAND } else { IDC_ARROW };
                if let Ok(cur) = LoadCursorW(None, cur_id) {
                    SetCursor(cur);
                }
                return LRESULT(1);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        if !ed.tracking_mouse {
                            let mut tme = TRACKMOUSEEVENT {
                                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                                dwFlags: TME_LEAVE,
                                hwndTrack: hwnd,
                                dwHoverTime: 0,
                            };
                            let _ = TrackMouseEvent(&mut tme);
                            ed.tracking_mouse = true;
                        }
                        let (x, y) = lparam_dip(lparam, ed.scale);
                        ed.last_mouse = (x, y);
                        if let Some(drag) = ed.adv_drag {
                            ed.apply_adv_drag(drag, x, y);
                            ed.push_preview();
                            ed.invalidate();
                        } else {
                            let next_hit = ed.hit_test(x, y);
                            if next_hit != ed.hovered {
                                ed.hovered = next_hit;
                                ed.invalidate();
                            }
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        ed.tracking_mouse = false;
                        if ed.adv_drag.is_none() && ed.hovered != EditorHit::None {
                            ed.hovered = EditorHit::None;
                            ed.invalidate();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        let (x, y) = lparam_dip(lparam, ed.scale);
                        if rect_name_box().contains(x, y) {
                            let _ = SetFocus(ed.edit_name);
                            return;
                        }
                        let hit = ed.hit_test(x, y);
                        let drag_kind = match hit {
                            EditorHit::AdvWheel => Some(AdvDrag::Wheel),
                            EditorHit::AdvValSlider => Some(AdvDrag::ValSlider),
                            EditorHit::AdvSatSlider => Some(AdvDrag::SatSlider),
                            EditorHit::AdvRadSlider => Some(AdvDrag::RadSlider),
                            _ => None,
                        };
                        if let Some(drag) = drag_kind {
                            let _ = SetFocus(hwnd);
                            ed.adv_drag = Some(drag);
                            SetCapture(hwnd);
                            ed.apply_adv_drag(drag, x, y);
                            ed.push_preview();
                            ed.invalidate();
                        } else if hit != EditorHit::None {
                            let _ = SetFocus(hwnd);
                            ed.handle_click(hit, false);
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        if ed.adv_drag.take().is_some() {
                            let _ = ReleaseCapture();
                            let (x, y) = lparam_dip(lparam, ed.scale);
                            ed.hovered = ed.hit_test(x, y);
                            ed.invalidate();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        if ed.adv_drag.take().is_some() {
                            ed.invalidate();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK | WM_RBUTTONDOWN => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        let (x, y) = lparam_dip(lparam, ed.scale);
                        let hit = ed.hit_test(x, y);
                        if matches!(hit, EditorHit::ThemeCard(_)) {
                            ed.handle_click(hit, true);
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as f32;
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        let step = -(delta / 120.0) * 44.0;
                        // Scroll presets list if hovering left column or its viewport, else scroll visual theme grid
                        let over_presets = rect_presets_viewport()
                            .contains(ed.last_mouse.0, ed.last_mouse.1)
                            || matches!(
                                ed.hovered,
                                EditorHit::PresetRow(_)
                                    | EditorHit::PresetNew
                                    | EditorHit::PresetDup
                                    | EditorHit::PresetDel
                            );
                        if over_presets {
                            let max_s = ed.max_presets_scroll();
                            let next = (ed.presets_scroll + step).clamp(0.0, max_s);
                            if (next - ed.presets_scroll).abs() > 0.2 {
                                ed.presets_scroll = next;
                                ed.invalidate();
                            }
                        } else if !ed.advanced_mode {
                            let max_s = ed.max_grid_scroll();
                            let next = (ed.grid_scroll + step).clamp(0.0, max_s);
                            if (next - ed.grid_scroll).abs() > 0.2 {
                                ed.grid_scroll = next;
                                ed.invalidate();
                            }
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as *mut _);
            SetBkColor(hdc, COL_INPUT);
            SetTextColor(hdc, COL_TEXT);
            let br = EDITOR.with(|c| {
                c.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().map(|e| e.br_input))
                    .unwrap_or_default()
            });
            LRESULT(br.0 as isize)
        }
        WM_COMMAND => {
            let ctrl_id = (wparam.0 & 0xFFFF) as i32;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if ctrl_id == ID_EDIT_NAME {
                EDITOR.with(|cell| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        if let Some(ed) = guard.as_mut() {
                            if ed.suppress_events {
                                return;
                            }
                            if code == EN_CHANGE {
                                ed.draft.name = ed.read_name_from_edit();
                                ed.push_preview();
                                ed.invalidate();
                            } else if code == EN_SETFOCUS {
                                ed.edit_focused = true;
                                ed.invalidate();
                            } else if code == EN_KILLFOCUS {
                                ed.edit_focused = false;
                                ed.invalidate();
                            }
                        }
                    }
                });
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 == VK_ESCAPE.0 as usize {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.as_mut() {
                        if ed.adv_drag.take().is_some() {
                            let _ = ReleaseCapture();
                        }
                        ed.emit(EditorEvent::Closed);
                    }
                }
            });
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            EDITOR.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ed) = guard.take() {
                        let _ = DeleteObject(HGDIOBJ(ed.font_input.0));
                        let _ = DeleteObject(HGDIOBJ(ed.br_input.0));
                    }
                }
            });
            crate::win_glass::trim_working_set();
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

