//! Persisted preferences for the desktop app.

use std::fs;
use std::path::PathBuf;

use bidifix_core::{BaseDirection, FixOptions, Strictness, MAX_INPUT_CHARS};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::hotkey;

pub const DEFAULT_SHORTCUT: &str = "Ctrl+Alt+F";
pub const DEFAULT_FALLBACK_SHORTCUT: &str = "Ctrl+Alt+Shift+F";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ar,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub shortcut: String,
    pub fallback_shortcut: String,
    pub strictness: Strictness,
    pub base_direction: BaseDirection,
    pub autostart: bool,
    /// Set once the autostart default has been applied to an existing install.
    /// Keeps older settings files (which defaulted to off) from staying off
    /// forever, while still remembering an explicit opt-out later.
    pub autostart_migrated: bool,
    /// Set once the legacy default shortcut pair (Ctrl+D / Ctrl+S) has been
    /// migrated to the safe defaults. Keeps a deliberate later choice.
    pub shortcuts_migrated: bool,
    /// Set when the user deliberately saves a shortcut pair in Settings.
    /// The legacy-pair migration must not override a deliberate choice, but
    /// it also must not be permanently disarmed merely because the older
    /// `shortcuts_migrated` flag was set while a different pair was active
    /// (real installs ended up migrated=true with the legacy pair intact).
    #[serde(default)]
    pub shortcuts_explicit: bool,
    pub notifications: bool,
    pub language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: DEFAULT_SHORTCUT.to_string(),
            fallback_shortcut: DEFAULT_FALLBACK_SHORTCUT.to_string(),
            strictness: Strictness::Normal,
            base_direction: BaseDirection::Auto,
            autostart: true,
            autostart_migrated: false,
            shortcuts_migrated: false,
            shortcuts_explicit: false,
            notifications: true,
            language: Language::En,
        }
    }
}

/// A non-fatal problem the UI should explain. `code` is stable and localized
/// in the frontend; `detail` is engine or Windows text.
#[derive(Debug, Clone, Serialize)]
pub struct Warning {
    pub code: String,
    pub detail: String,
}

impl Warning {
    pub fn new(code: &str, detail: &str) -> Self {
        Self {
            code: code.to_string(),
            detail: detail.to_string(),
        }
    }
}

pub struct Loaded {
    pub settings: Settings,
    pub warnings: Vec<Warning>,
    pub first_run: bool,
}

pub fn load(app: &AppHandle) -> Loaded {
    let mut warnings = Vec::new();
    let Some(file) = path(app) else {
        warnings.push(Warning::new("config-path", ""));
        return Loaded {
            settings: Settings::default(),
            warnings,
            first_run: true,
        };
    };

    let first_run = !file.exists();
    let mut settings = if first_run {
        Settings::default()
    } else {
        match fs::read_to_string(&file)
            .ok()
            .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
        {
            Some(saved) => saved,
            None => {
                warnings.push(Warning::new("settings-corrupt", ""));
                Settings::default()
            }
        }
    };

    normalize(&mut settings, &mut warnings);
    Loaded {
        settings,
        warnings,
        first_run,
    }
}

/// Repair hand-edited or outdated settings in place.
///
/// The apps intentionally do not expose strictness or paragraph direction:
/// the manual window uses the full fix (`Normal` + auto direction), the
/// main shortcut converts keyboard layout only, and the second shortcut
/// captures the selection for a mixed-direction fix in the window. Older
/// settings files may still carry those fields, so they are pinned here.
pub fn normalize(settings: &mut Settings, warnings: &mut Vec<Warning>) {
    settings.strictness = Strictness::Normal;
    settings.base_direction = BaseDirection::Auto;

    // BidiFix is meant to be running from the moment Windows starts. Older
    // installs saved `autostart: false` as the default, so turn it on once
    // and remember that, which still allows a deliberate opt-out afterwards.
    if !settings.autostart_migrated {
        settings.autostart = true;
        settings.autostart_migrated = true;
    }

    // Legacy installs defaulted to Ctrl+D / Ctrl+S, which collide with
    // browser bookmark/save everywhere and with this window's own Ctrl+S
    // save. Migrate exactly that legacy pair to the safe defaults once,
    // with a visible warning; combinations chosen afterwards are kept.
    settings.shortcuts_migrated = true;
    if settings.shortcut == "Ctrl+D"
        && settings.fallback_shortcut == "Ctrl+S"
        && !settings.shortcuts_explicit
    {
        settings.shortcut = DEFAULT_SHORTCUT.to_string();
        settings.fallback_shortcut = DEFAULT_FALLBACK_SHORTCUT.to_string();
        warnings.push(Warning::new("shortcuts-reset", ""));
    }
    match hotkey::parse(&settings.shortcut) {
        Ok(parsed) => settings.shortcut = parsed.text,
        Err(err) => {
            settings.shortcut = DEFAULT_SHORTCUT.to_string();
            warnings.push(Warning::new("shortcut-invalid", &err));
        }
    }

    match hotkey::parse(&settings.fallback_shortcut) {
        Ok(parsed) => settings.fallback_shortcut = parsed.text,
        Err(err) => {
            settings.fallback_shortcut = DEFAULT_FALLBACK_SHORTCUT.to_string();
            warnings.push(Warning::new("shortcut-invalid", &err));
        }
    }

    if settings.shortcut == settings.fallback_shortcut {
        settings.fallback_shortcut = DEFAULT_FALLBACK_SHORTCUT.to_string();
        if settings.shortcut == settings.fallback_shortcut {
            settings.shortcut = DEFAULT_SHORTCUT.to_string();
        }
    }
}

pub fn fix_options(settings: &Settings) -> FixOptions {
    FixOptions {
        strictness: settings.strictness,
        base_direction: settings.base_direction,
        max_chars: MAX_INPUT_CHARS,
        isolate_bracketed_segments: true,
        ..FixOptions::default()
    }
}

pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let file = path(app).ok_or_else(|| "No settings folder is available.".to_string())?;
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|err| err.to_string())?;
    fs::write(&file, json).map_err(|err| err.to_string())
}

/// Make the Windows autostart entry match the saved preference.
pub fn apply_autostart(app: &AppHandle, settings: &Settings) -> Vec<Warning> {
    // A packaged (MSIX) process must not rewrite the shared per-user Run
    // entry with a WindowsApps path, and must not fight a desktop install
    // for it. Store-build autostart is the package's own concern.
    if std::env::current_exe()
        .is_ok_and(|exe| exe.to_string_lossy().contains("\\WindowsApps\\"))
    {
        return Vec::new();
    }

    let manager = app.autolaunch();
    let enabled = match manager.is_enabled() {
        Ok(enabled) => enabled,
        Err(err) => return vec![Warning::new("autostart-failed", &err.to_string())],
    };

    // Enabling is idempotent and rewrites the entry with the current exe
    // path, so a stale path left by an older install location is repaired
    // on every launch instead of being trusted as correct.
    if settings.autostart {
        return match manager.enable() {
            Ok(()) => Vec::new(),
            Err(err) => vec![Warning::new("autostart-failed", &err.to_string())],
        };
    }

    if !enabled {
        return Vec::new();
    }

    let result = manager.disable();

    match result {
        Ok(()) => Vec::new(),
        Err(err) => vec![Warning::new("autostart-failed", &err.to_string())],
    }
}

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_is_on_by_default() {
        assert!(Settings::default().autostart);
    }

    #[test]
    fn older_settings_are_migrated_to_autostart_on() {
        let mut settings = Settings {
            autostart: false,
            autostart_migrated: false,
            ..Default::default()
        };
        let mut warnings = Vec::new();
        normalize(&mut settings, &mut warnings);
        assert!(settings.autostart);
        assert!(settings.autostart_migrated);
    }

    #[test]
    fn legacy_shortcut_pair_migrates_until_a_deliberate_choice() {
        // Real installs reached migrated=true with the legacy pair still
        // intact (the flag was consumed while another pair was active), so
        // the flag alone must not disarm the migration.
        let mut settings = Settings {
            shortcut: "Ctrl+D".to_string(),
            fallback_shortcut: "Ctrl+S".to_string(),
            shortcuts_migrated: true,
            shortcuts_explicit: false,
            ..Default::default()
        };
        let mut warnings = Vec::new();
        normalize(&mut settings, &mut warnings);
        assert_eq!(settings.shortcut, DEFAULT_SHORTCUT);
        assert_eq!(settings.fallback_shortcut, DEFAULT_FALLBACK_SHORTCUT);
        assert!(settings.shortcuts_migrated);
        assert!(warnings.iter().any(|w| w.code == "shortcuts-reset"));

        // A deliberate choice saved afterwards (save_settings marks it
        // explicit) is kept as-is.
        settings.shortcut = "Ctrl+D".to_string();
        settings.fallback_shortcut = "Ctrl+S".to_string();
        settings.shortcuts_explicit = true;
        let mut warnings = Vec::new();
        normalize(&mut settings, &mut warnings);
        assert_eq!(settings.shortcut, "Ctrl+D");
        assert_eq!(settings.fallback_shortcut, "Ctrl+S");
        assert!(!warnings.iter().any(|w| w.code == "shortcuts-reset"));
    }

    #[test]
    fn an_explicit_autostart_opt_out_is_kept() {
        let mut settings = Settings {
            autostart: false,
            autostart_migrated: true,
            ..Default::default()
        };
        let mut warnings = Vec::new();
        normalize(&mut settings, &mut warnings);
        assert!(!settings.autostart);
    }
}
