//! Best-effort native system light/dark appearance detection.
//!
//! [`detect_system_appearance`] is a snapshot read. The workbench may call it
//! periodically from a background thread while the user opts into following
//! system appearance. Platform settings use standard OS interfaces or
//! configuration files; no package or network access is required.

#[cfg(target_os = "macos")]
use std::path::PathBuf;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::process::Command;
#[cfg(target_os = "linux")]
use std::{env, fs, path::PathBuf};

/// The detected system color preference. This selects a Localwright base
/// palette; it does not imply that the host application's own widgets follow
/// every native desktop styling convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemAppearance {
    Light,
    Dark,
}

impl SystemAppearance {
    /// Map the detected mode to the matching built-in baseline preset.
    pub const fn theme_name(self) -> &'static str {
        match self {
            Self::Light => "Modern Light",
            Self::Dark => "Modern Dark",
        }
    }
}

/// Read the current user-session light/dark preference where supported.
/// Returns `None` if the environment does not expose a readable setting. This
/// function is a snapshot; callers decide whether and when to run it again.
pub fn detect_system_appearance() -> Option<SystemAppearance> {
    #[cfg(target_os = "windows")]
    {
        return detect_windows();
    }
    #[cfg(target_os = "macos")]
    {
        return detect_macos();
    }
    #[cfg(target_os = "linux")]
    {
        return detect_linux();
    }
    #[allow(unreachable_code)]
    None
}

#[cfg(target_os = "windows")]
fn detect_windows() -> Option<SystemAppearance> {
    let output = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_windows_registry_value(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(target_os = "windows")]
fn parse_windows_registry_value(output: &str) -> Option<SystemAppearance> {
    let value = output.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        (fields.next()? == "AppsUseLightTheme")
            .then(|| fields.last())
            .flatten()
    })?;
    match value.to_ascii_lowercase().as_str() {
        "0x0" | "0" => Some(SystemAppearance::Dark),
        "0x1" | "1" => Some(SystemAppearance::Light),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn detect_macos() -> Option<SystemAppearance> {
    let defaults = PathBuf::from("/usr/bin/defaults");
    if !defaults.is_file() {
        return None;
    }
    let output = Command::new(defaults)
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .ok()?;
    parse_macos_defaults(
        output.status.success(),
        &String::from_utf8_lossy(&output.stdout),
        &String::from_utf8_lossy(&output.stderr),
    )
}

#[cfg(target_os = "macos")]
fn parse_macos_defaults(success: bool, stdout: &str, stderr: &str) -> Option<SystemAppearance> {
    if success {
        if stdout.trim().eq_ignore_ascii_case("dark") {
            Some(SystemAppearance::Dark)
        } else {
            None
        }
    } else if stderr.contains("AppleInterfaceStyle") && stderr.contains("does not exist") {
        // The global key is normally absent in the standard Light mode.
        Some(SystemAppearance::Light)
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn detect_linux() -> Option<SystemAppearance> {
    if let Some(appearance) = env::var("GTK_THEME")
        .ok()
        .and_then(|value| parse_theme_name(&value))
    {
        return Some(appearance);
    }
    if let Some(appearance) = detect_gsettings() {
        return Some(appearance);
    }
    detect_linux_config()
}

#[cfg(target_os = "linux")]
fn detect_gsettings() -> Option<SystemAppearance> {
    let output = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout);
    match value.trim().trim_matches('\'') {
        "prefer-dark" => Some(SystemAppearance::Dark),
        "prefer-light" | "default" => Some(SystemAppearance::Light),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
fn detect_linux_config() -> Option<SystemAppearance> {
    let mut candidates = Vec::new();
    if let Some(config) = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
        candidates.push(config.join("gtk-4.0/settings.ini"));
        candidates.push(config.join("gtk-3.0/settings.ini"));
        candidates.push(config.join("kdeglobals"));
    }
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        candidates.push(home.join(".config/gtk-4.0/settings.ini"));
        candidates.push(home.join(".config/gtk-3.0/settings.ini"));
        candidates.push(home.join(".config/kdeglobals"));
    }
    candidates
        .into_iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .find_map(|contents| parse_linux_settings(&contents))
}

#[cfg(any(target_os = "linux", test))]
fn parse_theme_name(value: &str) -> Option<SystemAppearance> {
    let normalized = value.to_ascii_lowercase();
    if normalized.contains("dark") {
        Some(SystemAppearance::Dark)
    } else if normalized.contains("light") {
        Some(SystemAppearance::Light)
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn parse_linux_settings(contents: &str) -> Option<SystemAppearance> {
    let mut in_settings = false;
    for line in contents.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_settings = matches!(line, "[Settings]" | "[General]");
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if in_settings && key == "gtk-application-prefer-dark-theme" {
            return match value {
                "1" | "true" => Some(SystemAppearance::Dark),
                "0" | "false" => Some(SystemAppearance::Light),
                _ => None,
            };
        }
        if in_settings && key.eq_ignore_ascii_case("ColorScheme") {
            return parse_theme_name(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_detected_modes_to_consistent_baseline_themes() {
        assert_eq!(SystemAppearance::Light.theme_name(), "Modern Light");
        assert_eq!(SystemAppearance::Dark.theme_name(), "Modern Dark");
    }

    #[test]
    fn parses_theme_name_without_guessing_on_unknown_values() {
        assert_eq!(
            parse_theme_name("Adwaita-dark"),
            Some(SystemAppearance::Dark)
        );
        assert_eq!(parse_theme_name("Adwaita"), None);
        assert_eq!(
            parse_theme_name("Light Theme"),
            Some(SystemAppearance::Light)
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn parses_supported_linux_appearance_settings() {
        assert_eq!(
            parse_linux_settings("[Settings]\ngtk-application-prefer-dark-theme=1\n"),
            Some(SystemAppearance::Dark)
        );
        assert_eq!(
            parse_linux_settings("[Settings]\ngtk-application-prefer-dark-theme=false\n"),
            Some(SystemAppearance::Light)
        );
        assert_eq!(
            parse_linux_settings("[General]\nColorScheme=BreezeDark\n"),
            Some(SystemAppearance::Dark)
        );
        assert_eq!(
            parse_linux_settings("[Other]\nColorScheme=BreezeDark\n"),
            None
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn parses_windows_theme_registry_values() {
        assert_eq!(
            parse_windows_registry_value("AppsUseLightTheme REG_DWORD 0x0"),
            Some(SystemAppearance::Dark)
        );
        assert_eq!(
            parse_windows_registry_value("AppsUseLightTheme REG_DWORD 0x1"),
            Some(SystemAppearance::Light)
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn parses_macos_defaults_without_treating_failures_as_light() {
        assert_eq!(
            parse_macos_defaults(true, "Dark\n", ""),
            Some(SystemAppearance::Dark)
        );
        assert_eq!(
            parse_macos_defaults(false, "", "AppleInterfaceStyle does not exist"),
            Some(SystemAppearance::Light)
        );
        assert_eq!(parse_macos_defaults(false, "", "permission denied"), None);
        assert_eq!(parse_macos_defaults(true, "unknown", ""), None);
    }
}
