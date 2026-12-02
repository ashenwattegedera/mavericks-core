//! Typed configuration schema and TOML serialization for Mavericks.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to parse configuration TOML: {0}")]
    Parse(#[from] toml::de::Error),

    #[error("failed to serialize configuration TOML: {0}")]
    Serialize(#[from] toml::ser::Error),

    #[error("failed to read configuration file: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    pub theme: String,
    pub accent_color: String,
    pub transparency: bool,
    pub blur: bool,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            accent_color: "blue".to_string(),
            transparency: true,
            blur: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelConfig {
    pub position: String,
    pub height: i32,
    pub global_menu: bool,
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self {
            position: "top".to_string(),
            height: 38,
            global_menu: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockConfig {
    pub position: String,
    pub floating: bool,
    pub auto_hide: bool,
    pub magnification: bool,
    pub pinned_apps: Vec<String>,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            position: "bottom".to_string(),
            floating: true,
            auto_hide: false,
            magnification: true,
            pinned_apps: vec![
                "org.gnome.Nautilus.desktop".to_string(),
                "org.gnome.Console.desktop".to_string(),
                "org.gnome.TextEditor.desktop".to_string(),
                "firefox.desktop".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetConfig {
    pub id: String,
    pub enabled: bool,
}

impl Default for WidgetConfig {
    fn default() -> Self {
        Self {
            id: "clock".to_string(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopConfig {
    pub widgets_enabled: bool,
    pub show_icons: bool,
    pub wallpaper_path: Option<String>,
    pub widgets: Vec<WidgetConfig>,
}

impl Default for DesktopConfig {
    fn default() -> Self {
        Self {
            widgets_enabled: true,
            show_icons: true,
            wallpaper_path: None,
            widgets: vec![
                WidgetConfig {
                    id: "clock".to_string(),
                    enabled: true,
                },
                WidgetConfig {
                    id: "calendar".to_string(),
                    enabled: true,
                },
                WidgetConfig {
                    id: "system-monitor".to_string(),
                    enabled: true,
                },
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowsConfig {
    pub management: String,
    pub dynamic_workspaces: bool,
}

impl Default for WindowsConfig {
    fn default() -> Self {
        Self {
            management: "floating".to_string(),
            dynamic_workspaces: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationConfig {
    pub style: String,
    pub reduced_motion: bool,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            style: "spring".to_string(),
            reduced_motion: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MavericksConfig {
    pub appearance: AppearanceConfig,
    pub panel: PanelConfig,
    pub dock: DockConfig,
    pub desktop: DesktopConfig,
    pub windows: WindowsConfig,
    pub animation: AnimationConfig,
}

impl MavericksConfig {
    pub fn from_toml_str(input: &str) -> Result<Self, ConfigError> {
        Ok(toml::from_str(input)?)
    }

    pub fn to_toml_string(&self) -> Result<String, ConfigError> {
        Ok(toml::to_string_pretty(self)?)
    }

    /// Returns `$XDG_CONFIG_HOME/mavericks/config.toml` or `~/.config/mavericks/config.toml`.
    pub fn default_config_path() -> Option<PathBuf> {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
            && !xdg.is_empty()
        {
            return Some(PathBuf::from(xdg).join("mavericks").join("config.toml"));
        }
        std::env::var_os("HOME").filter(|h| !h.is_empty()).map(|h| {
            PathBuf::from(h)
                .join(".config")
                .join("mavericks")
                .join("config.toml")
        })
    }

    /// Loads config from [`Self::default_config_path()`], returning `(config, loaded_from_file)`.
    pub fn load_from_default_path() -> Result<(Self, bool), ConfigError> {
        let Some(path) = Self::default_config_path() else {
            return Ok((Self::default(), false));
        };
        if !path.exists() {
            return Ok((Self::default(), false));
        }
        let raw = std::fs::read_to_string(path)?;
        Ok((Self::from_toml_str(&raw)?, true))
    }
}

#[cfg(test)]
mod tests {
    use super::MavericksConfig;

    #[test]
    fn default_config_roundtrips_through_toml() {
        let cfg = MavericksConfig::default();
        let raw = cfg.to_toml_string().expect("serialize");
        let parsed = MavericksConfig::from_toml_str(&raw).expect("deserialize");
        assert_eq!(parsed, cfg);
        assert_eq!(parsed.dock.pinned_apps.len(), 4);
        assert_eq!(parsed.desktop.widgets.len(), 3);
        assert!(parsed.desktop.wallpaper_path.is_none());
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let parsed = MavericksConfig::from_toml_str(
            r#"
            [animation]
            reduced_motion = true

            [desktop]
            wallpaper_path = "/usr/share/backgrounds/mavericks.jpg"
            "#,
        )
        .expect("parse partial");
        assert!(parsed.animation.reduced_motion);
        assert_eq!(
            parsed.desktop.wallpaper_path.as_deref(),
            Some("/usr/share/backgrounds/mavericks.jpg")
        );
        assert_eq!(parsed.panel.height, 38);
        assert!(parsed.dock.floating);
        assert_eq!(parsed.dock.pinned_apps.len(), 4);
        assert_eq!(parsed.desktop.widgets.len(), 3);
    }
}
