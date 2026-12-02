//! Typed configuration schema and TOML serialization for Mavericks.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to parse configuration TOML: {0}")]
    Parse(#[from] toml::de::Error),

    #[error("failed to serialize configuration TOML: {0}")]
    Serialize(#[from] toml::ser::Error),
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
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            position: "bottom".to_string(),
            floating: true,
            auto_hide: false,
            magnification: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopConfig {
    pub widgets_enabled: bool,
    pub show_icons: bool,
}

impl Default for DesktopConfig {
    fn default() -> Self {
        Self {
            widgets_enabled: true,
            show_icons: true,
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
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let parsed = MavericksConfig::from_toml_str(
            r#"
            [animation]
            reduced_motion = true
            "#,
        )
        .expect("parse partial");
        assert!(parsed.animation.reduced_motion);
        assert_eq!(parsed.panel.height, 38);
        assert!(parsed.dock.floating);
    }
}
