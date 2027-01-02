use crate::app::{Mailbox, WM_APP_TRAY_MENU, WM_APP_TRAY_TOGGLE};
use crate::config::{PillSize, ReactiveLevel};
use crate::theme::{CustomTheme, ThemeId};
use crate::ui_layout::UiState;
use std::sync::{Arc, Mutex};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub struct TrayHandles {
    pub _tray: TrayIcon,
    pub item_clickthrough: CheckMenuItem,
    pub item_autohide: CheckMenuItem,
    pub item_autostart: CheckMenuItem,
    pub item_topmost: CheckMenuItem,
    pub reactive_items: Vec<(ReactiveLevel, CheckMenuItem)>,
    pub item_high_fps: CheckMenuItem,
    pub item_pill_controls: CheckMenuItem,
    pub theme_menu: Submenu,
    pub theme_items: Vec<(ThemeId, CheckMenuItem)>,
    pub custom_theme_sep: Option<PredefinedMenuItem>,
    pub custom_theme_items: Vec<(usize, CheckMenuItem)>,
    pub size_items: Vec<(PillSize, CheckMenuItem)>,
}

impl TrayHandles {
    /// Syncs built-in theme checkmarks and dynamically updates custom mix entries in the Tray submenu.
    pub fn sync_themes(
        &mut self,
        active_builtin: ThemeId,
        custom_themes: &[CustomTheme],
        active_custom: Option<usize>,
    ) {
        for (id, item) in &self.theme_items {
            item.set_checked(active_custom.is_none() && *id == active_builtin);
        }
        // Remove previous custom entries & separator
        for (_, item) in self.custom_theme_items.drain(..) {
            let _ = self.theme_menu.remove(&item);
        }
        if let Some(sep) = self.custom_theme_sep.take() {
            let _ = self.theme_menu.remove(&sep);
        }
        if !custom_themes.is_empty() {
            let sep = PredefinedMenuItem::separator();
            let _ = self.theme_menu.append(&sep);
            self.custom_theme_sep = Some(sep);
            for (idx, mix) in custom_themes.iter().enumerate() {
                let item = CheckMenuItem::with_id(
                    format!("custom_theme:{idx}"),
                    format!("★ {}", mix.name),
                    true,
                    active_custom == Some(idx),
                    None,
                );
                let _ = self.theme_menu.append(&item);
                self.custom_theme_items.push((idx, item));
            }
        }
    }
}

pub fn create_tray(
    hwnd_raw: isize,
    ui: &UiState,
    autostart: bool,
    mailbox: Arc<Mutex<Mailbox>>,
) -> TrayHandles {
    let item_toggle = MenuItem::with_id("toggle", "Mostrar / Ocultar (Ctrl+Alt+S)", true, None);
    let item_center = MenuItem::with_id("center", "Centrar arriba", true, None);
    let item_clickthrough = CheckMenuItem::with_id(
        "clickthrough",
        "Modo Juego / Pasar clics (Ctrl+Alt+G)",
        true,
        false,
        None,
    );
    let item_autohide = CheckMenuItem::with_id(
        "autohide",
        "Auto-ocultar sin música",
        true,
        ui.cfg.auto_hide_idle,
        None,
    );
    let item_autostart =
        CheckMenuItem::with_id("autostart", "Iniciar con Windows", true, autostart, None);
    let item_topmost = CheckMenuItem::with_id(
        "topmost",
        "Siempre visible",
        true,
        ui.cfg.always_on_top,
        None,
    );

    let reactive_menu = Submenu::new("Audio reactivo", true);
    let mut reactive_items = Vec::with_capacity(ReactiveLevel::ALL.len());
    for lv in ReactiveLevel::ALL {
        let item = CheckMenuItem::with_id(
            format!("reactive:{}", lv.config_key()),
            lv.label(),
            true,
            ui.cfg.reactive_level == lv,
            None,
        );
        let _ = reactive_menu.append(&item);
        reactive_items.push((lv, item));
    }

    let item_high_fps = CheckMenuItem::with_id(
        "high_fps",
        "Alto FPS (VSync)",
        true,
        ui.cfg.high_fps,
        None,
    );
    let item_pill_controls = CheckMenuItem::with_id(
        "pill_controls",
        "Botones en Pill",
        true,
        ui.cfg.pill_controls,
        None,
    );
    let item_quit = MenuItem::with_id("quit", "Salir", true, None);

    let theme_menu = Submenu::new("Tema", true);
    let mut theme_items = Vec::with_capacity(ThemeId::ALL.len());
    for theme_id in ThemeId::ALL {
        let item = CheckMenuItem::with_id(
            format!("theme:{}", theme_id.config_key()),
            theme_id.label(),
            true,
            ui.cfg.active_custom_theme.is_none() && ui.cfg.theme == theme_id,
            None,
        );
        let _ = theme_menu.append(&item);
        theme_items.push((theme_id, item));
    }
    let item_theme_editor = MenuItem::with_id("open_theme_editor", "Editor de temas...", true, None);

    let size_menu = Submenu::new("Tamaño Pill", true);
    let mut size_items = Vec::with_capacity(PillSize::ALL.len());
    for sz in PillSize::ALL {
        let item = CheckMenuItem::with_id(
            format!("size:{}", sz.config_key()),
            sz.label(),
            true,
            ui.cfg.pill_size == sz,
            None,
        );
        let _ = size_menu.append(&item);
        size_items.push((sz, item));
    }

    let tray_menu = Menu::new();
    let _ = tray_menu.append(&item_toggle);
    let _ = tray_menu.append(&item_center);
    let _ = tray_menu.append(&theme_menu);
    let _ = tray_menu.append(&item_theme_editor);
    let _ = tray_menu.append(&size_menu);
    let _ = tray_menu.append(&item_pill_controls);
    let _ = tray_menu.append(&PredefinedMenuItem::separator());
    let _ = tray_menu.append(&item_clickthrough);
    let _ = tray_menu.append(&item_autohide);
    let _ = tray_menu.append(&PredefinedMenuItem::separator());
    let _ = tray_menu.append(&item_autostart);
    let _ = tray_menu.append(&item_topmost);
    let _ = tray_menu.append(&reactive_menu);
    let _ = tray_menu.append(&item_high_fps);
    let _ = tray_menu.append(&PredefinedMenuItem::separator());
    let _ = tray_menu.append(&item_quit);

    let tray_rgba = include_bytes!("../assets/tray_icon.rgba").to_vec();
    let tray_icon = Icon::from_rgba(tray_rgba, 32, 32).expect("Tray icon inválido");
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip(concat!(
            "GlassPlay v",
            env!("CARGO_PKG_VERSION"),
            " — Ctrl+Alt+S mostrar/ocultar · Ctrl+Alt+G Modo Juego"
        ))
        .with_icon(tray_icon)
        .build()
        .expect("No se pudo crear el ícono de bandeja");

    // Tray event hooks
    TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = ev
        {
            unsafe {
                let _ = PostMessageW(
                    HWND(hwnd_raw as *mut _),
                    WM_APP_TRAY_TOGGLE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }));

    let mb_menu = mailbox;
    MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
        if let Ok(mut m) = mb_menu.lock() {
            m.menu_ids.push(ev.id.0);
        }
        unsafe {
            let _ = PostMessageW(
                HWND(hwnd_raw as *mut _),
                WM_APP_TRAY_MENU,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }));

    let mut handles = TrayHandles {
        _tray: tray,
        item_clickthrough,
        item_autohide,
        item_autostart,
        item_topmost,
        reactive_items,
        item_high_fps,
        item_pill_controls,
        theme_menu,
        theme_items,
        custom_theme_sep: None,
        custom_theme_items: Vec::new(),
        size_items,
    };
    handles.sync_themes(
        ui.cfg.theme,
        &ui.cfg.custom_themes,
        ui.cfg.active_custom_theme,
    );
    handles
}
