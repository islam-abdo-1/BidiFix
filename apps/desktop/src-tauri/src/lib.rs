//! BidiFix desktop shell.
//!
//! The tray app registers two global shortcuts, simulates Ctrl+C / Ctrl+V with
//! Win32, runs the shared `bidifix-core` engine on the selection and restores
//! the clipboard afterwards. Everything stays on the machine.

#[cfg(not(windows))]
compile_error!("BidiFix desktop currently targets Windows only.");

mod clipboard;
mod commands;
mod fixer;
mod hotkey;
mod input;
mod messages;
mod settings;
mod tray;

use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use serde::Serialize;
use tauri::Manager;

use settings::{Settings, Warning};

/// Text handed to the fixer window, with the fix mode it should run.
#[derive(Debug, Clone, Serialize)]
pub struct PendingFix {
    pub text: String,
    /// `"full"` or `"bidi"`.
    pub mode: String,
}

pub struct AppState {
    settings: Mutex<Settings>,
    warnings: Mutex<Vec<Warning>>,
    bound_main: Mutex<Option<String>>,
    bound_fallback: Mutex<Option<String>>,
    pending_fix: Mutex<Option<PendingFix>>,
    pub busy: AtomicBool,
    pub capturing: AtomicBool,
}

impl AppState {
    fn new(settings: Settings) -> Self {
        Self {
            settings: Mutex::new(settings),
            warnings: Mutex::new(Vec::new()),
            bound_main: Mutex::new(None),
            bound_fallback: Mutex::new(None),
            pending_fix: Mutex::new(None),
            busy: AtomicBool::new(false),
            capturing: AtomicBool::new(false),
        }
    }

    pub fn snapshot(&self) -> Settings {
        clone_guard(&self.settings)
    }

    pub fn replace_settings(&self, next: Settings) {
        match self.settings.lock() {
            Ok(mut guard) => *guard = next,
            Err(poison) => *poison.into_inner() = next,
        }
    }

    pub fn warnings(&self) -> Vec<Warning> {
        clone_guard(&self.warnings)
    }

    pub fn set_warnings(&self, next: Vec<Warning>) {
        match self.warnings.lock() {
            Ok(mut guard) => *guard = next,
            Err(poison) => *poison.into_inner() = next,
        }
    }

    pub fn clear_warnings(&self) {
        self.set_warnings(Vec::new());
    }

    pub fn bound(&self) -> (Option<String>, Option<String>) {
        (clone_guard(&self.bound_main), clone_guard(&self.bound_fallback))
    }

    pub fn set_bound(&self, main: Option<String>, fallback: Option<String>) {
        match self.bound_main.lock() {
            Ok(mut guard) => *guard = main,
            Err(poison) => *poison.into_inner() = main,
        }
        match self.bound_fallback.lock() {
            Ok(mut guard) => *guard = fallback,
            Err(poison) => *poison.into_inner() = fallback,
        }
    }

    pub fn set_pending_fix(&self, text: Option<String>, mode: &str) {
        let pending = PendingFix {
            text: text.unwrap_or_default(),
            mode: mode.to_string(),
        };
        match self.pending_fix.lock() {
            Ok(mut guard) => *guard = Some(pending),
            Err(poison) => *poison.into_inner() = Some(pending),
        }
    }

    pub fn take_pending_fix(&self) -> Option<PendingFix> {
        let mut guard = match self.pending_fix.lock() {
            Ok(guard) => guard,
            Err(poison) => poison.into_inner(),
        };
        guard.take()
    }
}

/// Snapshot of the current preferences for code that only has an app handle.
pub fn read_settings(app: &tauri::AppHandle) -> Settings {
    app.state::<AppState>().snapshot()
}

fn clone_guard<T: Clone>(mutex: &Mutex<T>) -> T {
    match mutex.lock() {
        Ok(guard) => guard.clone(),
        Err(poison) => poison.into_inner().clone(),
    }
}

/// Append one line to `bidifix.log` beside `settings.json` (best effort).
///
/// The app uses the `windows` subsystem, so panics and startup errors are
/// otherwise completely silent. This log is the only trace they leave.
pub(crate) fn log_line(message: &str) {
    use std::io::Write;

    let Some(appdata) = std::env::var_os("APPDATA") else {
        return;
    };
    let dir = std::path::PathBuf::from(appdata).join("com.islamabdo.bidifix");
    let _ = std::fs::create_dir_all(&dir);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("bidifix.log"))
    {
        let _ = writeln!(file, "[{stamp}] {message}");
    }
}

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_default();
        let payload: &str = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.as_str()
        } else {
            "unknown panic"
        };
        log_line(&format!("PANIC: {payload} at {location}"));
    }));
}

pub fn run() {
    install_panic_hook();
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_settings(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::save_settings,
            commands::reset_settings,
            commands::set_capture,
            commands::fix_now,
            commands::open_fallback,
            commands::open_settings,
            commands::take_fallback_text,
            commands::fix_text_input,
            commands::read_clipboard_text,
            commands::copy_text,
            commands::hide_window,
            commands::quit_app,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            let loaded = settings::load(&handle);
            let config = loaded.settings;
            let mut warnings = loaded.warnings;
            let first_run = loaded.first_run;

            app.manage(AppState::new(config.clone()));
            // A tray failure (e.g. Explorer not ready at logon) must not
            // abort startup: log it, warn, and keep the shortcuts alive.
            if let Err(err) = tray::build(&handle) {
                log_line(&format!("tray build failed: {err}"));
                warnings.push(Warning::new("tray-failed", &err.to_string()));
            }

            warnings.extend(settings::apply_autostart(&handle, &config));

            if first_run {
                let _ = settings::save(&handle, &config);
            }

            let bind_warnings =
                hotkey::bind_all(&handle, &config.shortcut, &config.fallback_shortcut);
            for detail in &bind_warnings {
                log_line(&format!("shortcut bind failed: {detail}"));
            }
            let shortcut_failed = !bind_warnings.is_empty();
            warnings.extend(
                bind_warnings
                    .into_iter()
                    .map(|detail| Warning::new("shortcut-failed", &detail)),
            );

            let needs_attention = warnings.iter().any(|warning| {
                matches!(
                    warning.code.as_str(),
                    "shortcut-failed"
                        | "settings-corrupt"
                        | "config-path"
                        | "autostart-failed"
                        | "tray-failed"
                )
            });

            app.state::<AppState>().set_warnings(warnings);

            for label in ["settings", "fixer"] {
                if let Some(window) = app.get_webview_window(label) {
                    let hidden = window.clone();
                    window.on_window_event(move |event| {
                        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                            api.prevent_close();
                            let _ = hidden.hide();
                        }
                    });
                }
            }

            if first_run || needs_attention || shortcut_failed {
                tray::show_settings(&handle);
            }

            Ok(())
        });
    if let Err(err) = builder.run(tauri::generate_context!()) {
        log_line(&format!("failed to start BidiFix: {err}"));
    }
}
