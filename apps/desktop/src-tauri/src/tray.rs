//! Tray icon, menu and notifications.

use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_notification::NotificationExt;

use crate::settings::Language;
use crate::{fixer, messages, AppState};

struct Labels {
    fix_layout: &'static str,
    fix_mixed: &'static str,
    fix_text: &'static str,
    settings: &'static str,
    quit: &'static str,
}

fn labels(language: Language) -> Labels {
    match language {
        Language::En => Labels {
            fix_layout: "Fix keyboard layout",
            fix_mixed: "Capture selection and fix…",
            fix_text: "Fix text…",
            settings: "Settings…",
            quit: "Quit BidiFix",
        },
        Language::Ar => Labels {
            fix_layout: "إصلاح تخطيط لوحة المفاتيح",
            fix_mixed: "التقاط التحديد وإصلاحه…",
            fix_text: "إصلاح نص…",
            settings: "الإعدادات…",
            quit: "خروج من BidiFix",
        },
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let language = crate::read_settings(app).language;
    let menu = menu_for(app, language)?;

    // A missing tray icon must never kill the app at startup.
    let Some(icon) = app.default_window_icon().cloned() else {
        crate::log_line("tray icon is missing; continuing without a tray icon");
        return Ok(());
    };

    TrayIconBuilder::with_id("main")
        .icon(icon)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("BidiFix")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "fix" => {
                let handle = app.clone();
                std::thread::spawn(move || fixer::run_layout_fix(&handle));
            }
            "mixed" => {
                let handle = app.clone();
                std::thread::spawn(move || fixer::capture_and_open_mixed(&handle));
            }
            "fallback" => {
                let handle = app.clone();
                std::thread::spawn(move || open_fallback(&handle));
            }
            "settings" => show_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => {
                let handle = tray.app_handle().clone();
                std::thread::spawn(move || fixer::run_layout_fix(&handle));
            }
            // Double-click is the discoverable way back to a visible window;
            // single click keeps its one-gesture layout fix.
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => show_settings(tray.app_handle()),
            _ => {}
        })
        .build(app)?;

    Ok(())
}

pub fn refresh_menu(app: &AppHandle) {
    let language = crate::read_settings(app).language;
    let Ok(menu) = menu_for(app, language) else {
        return;
    };
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_menu(Some(menu));
    }
}

pub fn show_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Read the clipboard, then show the manual fixer window.
pub fn open_fallback(app: &AppHandle) {
    open_fallback_with(app, crate::clipboard::read_text(), "full");
}

/// Show the fixer window with pending text and the fix mode it should run.
pub fn open_fallback_with(app: &AppHandle, text: Option<String>, mode: &str) {
    {
        let state = app.state::<AppState>();
        state.set_pending_fix(text, mode);
    }
    show_fixer(app);
}

/// Show the fixer window without changing its pending text or contents.
pub fn show_fixer(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("fixer") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }

    let _ = app.emit_to("fixer", "fallback-open", ());
}

pub fn notify(app: &AppHandle, code: &str, detail: &str) {
    let settings = crate::read_settings(app);
    if !settings.notifications && !is_error(code) {
        return;
    }

    let (title, body) = messages::notification(settings.language, code, detail);
    let _ = app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}

pub fn notify_fixed(app: &AppHandle, changes: &[bidifix_core::Change]) {
    let settings = crate::read_settings(app);
    if !settings.notifications {
        return;
    }

    let (title, body) = messages::fixed(settings.language, changes);
    let _ = app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}

fn is_error(code: &str) -> bool {
    matches!(
        code,
        "no-selection"
            | "own-window"
            | "too-long"
            | "clipboard-busy"
            | "blocked"
            | "copy-failed"
            | "focus-changed"
            | "restore-failed"
    )
}

fn menu_for(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let text = labels(language);
    let settings = crate::read_settings(app);

    let mut builder = MenuBuilder::new(app);
    let fix_item = menu_item(
        app,
        "fix",
        text.fix_layout,
        accelerator_for(&settings.shortcut),
    )?;
    builder = builder.item(&fix_item);
    let mixed_item = menu_item(
        app,
        "mixed",
        text.fix_mixed,
        accelerator_for(&settings.fallback_shortcut),
    )?;
    builder = builder.item(&mixed_item);
    let fallback_item = menu_item(app, "fallback", text.fix_text, None)?;
    builder = builder.item(&fallback_item);

    builder
        .separator()
        .text("settings", text.settings)
        .text("quit", text.quit)
        .build()
}

fn menu_item(
    app: &AppHandle,
    id: &str,
    label: &str,
    accelerator: Option<String>,
) -> tauri::Result<tauri::menu::MenuItem<Wry>> {
    let item = MenuItemBuilder::with_id(id, label);
    let item = match accelerator {
        Some(accelerator) => item.accelerator(accelerator.as_str()),
        None => item,
    };
    item.build(app)
}

/// Only advertise accelerators Tauri can certainly parse (letters, digits and
/// F-keys). Other keys still work as global shortcuts, they just do not show
/// in the tray menu.
fn accelerator_for(shortcut: &str) -> Option<String> {
    let key = shortcut.rsplit('+').next()?.trim();
    let simple = key.len() == 1 && key.chars().next().is_some_and(|ch| ch.is_ascii_alphanumeric());
    let function_key = key.len() >= 2
        && key.starts_with('F')
        && key[1..].chars().all(|ch| ch.is_ascii_digit())
        && key[1..].parse::<u32>().is_ok_and(|n| (1..=24).contains(&n));
    if simple || function_key {
        Some(shortcut.to_string())
    } else {
        None
    }
}
