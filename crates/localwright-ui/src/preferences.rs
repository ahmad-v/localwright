use super::{project_tabs::PersistedProjectTabs, ShortcutRegistry, SCALES, THEMES};
use localwright_core::{read_bounded, Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 16 * 1024;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Preferences {
    schema_version: u32,
    pub theme: String,
    /// Whether to select the system light/dark baseline detected at startup.
    #[serde(default = "default_follow_system_appearance")]
    pub follow_system_appearance: bool,
    /// Interface language identifier (`en` or `es`).
    #[serde(default = "default_language")]
    pub language: String,
    pub scale: u16,
    /// Sidebar width as a percentage of the available workspace width.
    #[serde(default = "default_panel_ratio")]
    pub panel_ratio: u8,
    #[serde(default)]
    pub shortcuts: ShortcutRegistry,
    /// Whether the common action toolbar is shown.
    #[serde(default = "default_toolbar_visible")]
    pub toolbar_visible: bool,
    /// Whether focused inputs use a 4-pixel black/white contrast outline.
    #[serde(default)]
    pub enhanced_focus_outlines: bool,
    /// Whether the workbench uses the scoped high-contrast palette override.
    #[serde(default)]
    pub high_contrast_mode: bool,
    /// Ordered project-tab metadata and active selection; tab content stays in memory.
    #[serde(default)]
    pub project_tabs: PersistedProjectTabs,
}

fn default_panel_ratio() -> u8 {
    34
}

fn default_toolbar_visible() -> bool {
    true
}

fn default_language() -> String {
    "en".into()
}

fn default_follow_system_appearance() -> bool {
    // Older persisted settings are explicit theme choices unless the field is
    // present. Fresh installations use the requested system default instead.
    false
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            schema_version: 1,
            theme: "Modern Light".into(),
            follow_system_appearance: true,
            language: default_language(),
            scale: 100,
            panel_ratio: default_panel_ratio(),
            shortcuts: ShortcutRegistry::default(),
            toolbar_visible: default_toolbar_visible(),
            enhanced_focus_outlines: false,
            high_contrast_mode: false,
            project_tabs: PersistedProjectTabs::default(),
        }
    }
}

impl Preferences {
    pub fn load(path: &Path) -> Result<Self> {
        match fs::symlink_metadata(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        let mut settings: Self = serde_json::from_slice(&read_bounded(path, MAX_BYTES)?)?;
        settings.shortcuts.add_missing_defaults();
        settings.validate()?;
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        self.validate()?;
        // Refuse to replace an existing unrecognized settings document.
        Self::load(path)?;
        let parent = path
            .parent()
            .ok_or_else(|| Error::input("Preferences path has no parent directory"))?;
        fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(&mut file, self)?;
        file.write_all(b"\n")?;
        file.as_file().sync_all()?;
        file.persist(path).map_err(|error| error.error)?;
        Ok(())
    }

    fn validate(&self) -> Result<()> {
        if self.schema_version != 1
            || !THEMES.iter().any(|preset| preset.0 == self.theme)
            || super::Language::parse(&self.language).is_none()
            || !SCALES.contains(&self.scale)
            || !(20..=70).contains(&self.panel_ratio)
        {
            return Err(Error::input("Unsupported workbench preferences"));
        }
        self.shortcuts.validate()?;
        self.project_tabs.validate().map_err(Error::input)?;
        Ok(())
    }
}

pub(super) fn app_preferences_path(app: &str) -> Option<PathBuf> {
    if app.is_empty()
        || !app
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return None;
    }
    let absolute_env = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    #[cfg(target_os = "windows")]
    let config = absolute_env("APPDATA");
    #[cfg(target_os = "macos")]
    let config = absolute_env("HOME").map(|home| home.join("Library/Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let config = absolute_env("XDG_CONFIG_HOME")
        .or_else(|| absolute_env("HOME").map(|home| home.join(".config")));
    Some(config?.join(app).join("workbench.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_appearance_and_preserves_unrecognized_files() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        assert_eq!(Preferences::load(&path).unwrap(), Preferences::default());
        let mut prefs = Preferences {
            theme: THEMES[1].0.into(),
            scale: 200,
            ..Preferences::default()
        };
        prefs.save(&path).unwrap();
        assert_eq!(Preferences::load(&path).unwrap(), prefs);
        prefs.scale = 125;
        prefs.save(&path).unwrap();
        assert_eq!(Preferences::load(&path).unwrap(), prefs);

        let newer = br#"{"schema_version":2,"theme":"Other","scale":300}"#;
        fs::write(&path, newer).unwrap();
        assert!(Preferences::load(&path).is_err());
        assert!(prefs.save(&path).is_err());
        assert_eq!(fs::read(path).unwrap(), newer);
    }

    #[test]
    fn rejects_invalid_application_keys() {
        assert!(app_preferences_path("../other").is_none());
        assert!(app_preferences_path("").is_none());
        assert!(app_preferences_path("directory/app").is_none());
    }

    #[test]
    fn loads_v1_appearance_preferences_without_shortcuts() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            br#"{"schema_version":1,"theme":"Modern Light","scale":100}"#,
        )
        .unwrap();
        let loaded = Preferences::load(&path).unwrap();
        assert_eq!(loaded.shortcuts, ShortcutRegistry::default());
        assert_eq!(loaded.panel_ratio, 34);
        assert!(loaded.toolbar_visible);
        assert!(loaded.project_tabs.tabs.is_empty());
    }

    #[test]
    fn adds_new_panel_shortcuts_to_existing_shortcut_preferences() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            br#"{"schema_version":1,"theme":"Modern Light","scale":100,"shortcuts":{"bindings":{"run":{"key":"enter","command":true},"cancel":{"key":"escape"}}}}"#,
        )
        .unwrap();
        let loaded = Preferences::load(&path).unwrap();
        assert!(loaded
            .shortcuts
            .binding(super::super::ShortcutCommand::NarrowControls)
            .is_some());
        assert!(loaded
            .shortcuts
            .binding(super::super::ShortcutCommand::WidenControls)
            .is_some());
        assert!(loaded
            .shortcuts
            .binding(super::super::ShortcutCommand::NewProject)
            .is_some());
        assert!(loaded
            .shortcuts
            .binding(super::super::ShortcutCommand::CloseProject)
            .is_some());
    }

    #[test]
    fn validates_persisted_workspace_panel_bounds() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        let mut prefs = Preferences {
            panel_ratio: 71,
            ..Preferences::default()
        };
        assert!(prefs.save(&path).is_err());
        prefs.panel_ratio = 20;
        prefs.save(&path).unwrap();
        assert_eq!(Preferences::load(&path).unwrap().panel_ratio, 20);
        prefs.panel_ratio = 70;
        prefs.save(&path).unwrap();
        assert_eq!(Preferences::load(&path).unwrap().panel_ratio, 70);
    }

    #[test]
    fn persists_toolbar_visibility_and_migrates_older_preferences() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        let prefs = Preferences {
            toolbar_visible: false,
            enhanced_focus_outlines: true,
            ..Preferences::default()
        };
        prefs.save(&path).unwrap();
        let loaded = Preferences::load(&path).unwrap();
        assert!(!loaded.toolbar_visible);
        assert!(loaded.enhanced_focus_outlines);

        fs::write(
            &path,
            br#"{"schema_version":1,"theme":"Modern Light","scale":100}"#,
        )
        .unwrap();
        let migrated = Preferences::load(&path).unwrap();
        assert!(migrated.toolbar_visible);
        assert!(!migrated.enhanced_focus_outlines);
        assert_eq!(migrated.language, "en");
    }

    #[test]
    fn persists_each_built_in_language_without_changing_settings_schema() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        for language in ["en", "es", "fr", "de"] {
            let prefs = Preferences {
                language: language.into(),
                ..Preferences::default()
            };
            prefs.save(&path).unwrap();
            assert_eq!(Preferences::load(&path).unwrap().language, language);
        }
    }

    #[test]
    fn persists_system_appearance_preference_and_migrates_older_settings() {
        assert!(Preferences::default().follow_system_appearance);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        let mut prefs = Preferences {
            follow_system_appearance: true,
            theme: "Modern Dark".into(),
            ..Preferences::default()
        };
        prefs.save(&path).unwrap();
        assert!(Preferences::load(&path).unwrap().follow_system_appearance);

        fs::write(
            &path,
            br#"{"schema_version":1,"theme":"Modern Dark","scale":100}"#,
        )
        .unwrap();
        prefs = Preferences::load(&path).unwrap();
        assert!(!prefs.follow_system_appearance);
        assert_eq!(prefs.theme, "Modern Dark");
    }

    #[test]
    fn persists_high_contrast_mode_and_defaults_older_files_to_off() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        let preferences = Preferences {
            high_contrast_mode: true,
            ..Preferences::default()
        };
        preferences.save(&path).unwrap();
        assert!(Preferences::load(&path).unwrap().high_contrast_mode);

        fs::write(
            &path,
            br#"{"schema_version":1,"theme":"Modern Dark","scale":100,"follow_system_appearance":true}"#,
        )
        .unwrap();
        let migrated = Preferences::load(&path).unwrap();
        assert!(!migrated.high_contrast_mode);
        assert!(migrated.follow_system_appearance);
        assert_eq!(migrated.theme, "Modern Dark");
    }

    #[test]
    fn persists_supported_language_and_rejects_malformed_language_tags() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        let mut preferences = Preferences {
            language: "es-MX".into(),
            ..Preferences::default()
        };
        preferences.save(&path).unwrap();
        assert_eq!(Preferences::load(&path).unwrap().language, "es-MX");

        preferences.language = "es--MX".into();
        assert!(preferences.save(&path).is_err());
    }

    #[test]
    fn persists_valid_project_tab_order_and_active_selection() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("app/workbench.json");
        let prefs = Preferences {
            project_tabs: PersistedProjectTabs {
                tabs: vec![
                    super::super::PersistedProjectTab {
                        id: 2,
                        title: "Draft".into(),
                    },
                    super::super::PersistedProjectTab {
                        id: 5,
                        title: "Review".into(),
                    },
                ],
                active_id: Some(5),
            },
            ..Preferences::default()
        };
        prefs.save(&path).unwrap();
        assert_eq!(Preferences::load(&path).unwrap(), prefs);
    }
}
