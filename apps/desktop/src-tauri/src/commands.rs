//! Tauri commands used by the settings and fixer windows.

use std::time::Duration;

use bidifix_core::{fix, FixError, FixResult};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::settings::{Settings, Warning};
use crate::{clipboard, fixer, hotkey, settings, tray, AppState};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub settings: Settings,
    pub warnings: Vec<Warning>,
    pub version: String,
    pub shortcut_bound: bool,
    pub fallback_bound: bool,
    pub autostart_enabled: bool,
    pub platform: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveOutcome {
    pub settings: Settings,
    pub warnings: Vec<Warning>,
}

#[derive(Debug, Serialize)]
pub struct CommandError {
    pub code: String,
    pub detail: String,
}

impl CommandError {
    fn new(code: &str, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            detail: detail.into(),
        }
    }
}

#[tauri::command]
pub fn get_state(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    let settings = state.snapshot();
    let (bound_main, bound_fallback) = state.bound();
    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);

    AppInfo {
        shortcut_bound: bound_main.as_deref() == Some(settings.shortcut.as_str()),
        fallback_bound: bound_fallback.as_deref() == Some(settings.fallback_shortcut.as_str()),
        settings,
        warnings: state.warnings(),
        version: app.package_info().version.to_string(),
        autostart_enabled,
        platform: "windows",
    }
}

#[tauri::command]
pub async fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    next: Settings,
) -> Result<SaveOutcome, CommandError> {
    let mut next = next;
    // A pair the user deliberately changes in Settings is explicit: the
    // legacy-pair migration in normalize must keep it from now on.
    let current = state.snapshot();
    if next.shortcut != current.shortcut
        || next.fallback_shortcut != current.fallback_shortcut
    {
        next.shortcuts_explicit = true;
    }
    let mut warnings = Vec::new();
    settings::normalize(&mut next, &mut warnings);
    persist(&app, state.inner(), next, warnings)
}

#[tauri::command]
pub async fn reset_settings(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SaveOutcome, CommandError> {
    let next = Settings {
        language: state.snapshot().language,
        ..Settings::default()
    };
    persist(&app, state.inner(), next, Vec::new())
}

fn persist(
    app: &AppHandle,
    state: &AppState,
    next: Settings,
    mut warnings: Vec<Warning>,
) -> Result<SaveOutcome, CommandError> {
    let current = state.snapshot();
    let shortcuts_changed = next.shortcut != current.shortcut
        || next.fallback_shortcut != current.fallback_shortcut;

    if shortcuts_changed {
        let failures = hotkey::bind_all(app, &next.shortcut, &next.fallback_shortcut);
        if !failures.is_empty() {
            hotkey::bind_all(app, &current.shortcut, &current.fallback_shortcut);
            return Err(CommandError::new("shortcut-taken", failures.join(" · ")));
        }
    }

    if let Err(err) = settings::save(app, &next) {
        if shortcuts_changed {
            hotkey::bind_all(app, &current.shortcut, &current.fallback_shortcut);
        }
        return Err(CommandError::new("settings-save", err));
    }

    let language_changed = next.language != current.language;
    let autostart_changed = next.autostart != current.autostart;

    state.replace_settings(next.clone());
    state.clear_warnings();

    if language_changed || shortcuts_changed {
        tray::refresh_menu(app);
    }
    if autostart_changed {
        warnings.extend(settings::apply_autostart(app, &next));
    }

    let _ = app.emit("settings-changed", next.clone());

    Ok(SaveOutcome {
        settings: next,
        warnings,
    })
}

#[tauri::command]
pub fn set_capture(app: AppHandle, active: bool) {
    app.state::<AppState>().capturing.store(active, std::sync::atomic::Ordering::SeqCst);
}

#[tauri::command]
pub fn fix_now(app: AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.hide();
    }

    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(220));
        fixer::run_layout_fix(&handle);
    });
}

#[tauri::command]
pub fn open_fallback(app: AppHandle) {
    std::thread::spawn(move || tray::open_fallback(&app));
}

#[tauri::command]
pub fn open_settings(app: AppHandle) {
    std::thread::spawn(move || tray::show_settings(&app));
}

#[tauri::command]
pub fn take_fallback_text(state: State<'_, AppState>) -> Option<crate::PendingFix> {
    state.take_pending_fix()
}

#[tauri::command]
pub fn fix_text_input(
    state: State<'_, AppState>,
    text: String,
    mode: Option<String>,
) -> Result<FixResult, FixError> {
    // "layout" is reserved for callers that want layout-only from the
    // window; the UI sends "full"/"bidi". Unknown modes fall back to full.
    let options = match mode.as_deref() {
        Some("bidi") => bidifix_core::FixOptions::mixed_direction_only(),
        Some("layout") => bidifix_core::FixOptions::layout_only(),
        _ => settings::fix_options(&state.snapshot()),
    };
    fix(&text, &options)
}

#[tauri::command]
pub fn read_clipboard_text() -> Option<String> {
    clipboard::read_text()
}

#[tauri::command]
pub fn copy_text(text: String) -> Result<(), CommandError> {
    if clipboard::write_text(&text) {
        Ok(())
    } else {
        Err(CommandError::new(
            "clipboard-busy",
            "Another app is holding the clipboard.",
        ))
    }
}

#[tauri::command]
pub fn hide_window(app: AppHandle, label: String) -> Result<(), CommandError> {
    match label.as_str() {
        "settings" | "fixer" => {}
        _ => return Err(CommandError::new("bad-window", "Unknown window.")),
    }

    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.hide();
    }
    Ok(())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
