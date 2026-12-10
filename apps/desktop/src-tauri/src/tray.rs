//! Tray icon, menu and notifications.

use tauri::menu::{Menu, MenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_notification::NotificationExt;

use crate::settings::Language;
use crate::{fixer, messages, AppState};

struct Labels {
    fix: &'static str,
    fix_text: &'static str,
    settings: &'static str,
    quit: &'static str,
}

fn labels(language: Language) -> Labels {
    match language {
        Language::En => Labels {
            fix: "Fix selection",
            fix_text: "Fix text…",
            settings: "Settings…",
            quit: "Quit BidiFix",
        },
        Language::Ar => Labels {
            fix: "إصلاح التحديد",
            fix_text: "إصلاح نص…",
            settings: "الإعدادات…",
            quit: "خروج من BidiFix",
        },
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let language = crate::read_settings(app).language;
    let menu = menu_for(app, language)?;

    TrayIconBuilder::with_id("main")
        .icon(
            app.default_window_icon()
                .expect("bundled window icon")
                .clone(),
        )
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("BidiFix")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "fix" => {
                let handle = app.clone();
                std::thread::spawn(move || fixer::run_fix(&handle));
            }
            "fallback" => {
                let handle = app.clone();
                std::thread::spawn(move || open_fallback(&handle));
            }
            "settings" => show_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let handle = tray.app_handle().clone();
                std::thread::spawn(move || fixer::run_fix(&handle));
            }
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
    let text = crate::clipboard::read_text();
    {
        let state = app.state::<AppState>();
        state.set_fallback_text(text);
    }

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
    MenuBuilder::new(app)
        .text("fix", text.fix)
        .text("fallback", text.fix_text)
        .separator()
        .text("settings", text.settings)
        .text("quit", text.quit)
        .build()
}
