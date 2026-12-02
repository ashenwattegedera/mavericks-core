use serde::{Deserialize, Serialize};

/// Standardized corner radii across shell surfaces and application chrome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CornerRadii {
    pub small: u32,
    pub medium: u32,
    pub large: u32,
    pub xlarge: u32,
}

/// Standardized spacing scale in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spacing {
    pub small: u32,
    pub medium: u32,
    pub large: u32,
    pub xlarge: u32,
}

/// Geometry metrics for the persistent top panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelMetrics {
    pub height: i32,
    pub horizontal_padding: i32,
}

/// Geometry metrics for the floating bottom dock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockMetrics {
    pub height: i32,
    pub icon_size: i32,
    pub bottom_margin: i32,
    pub item_spacing: i32,
    pub max_hover_scale_percent: u32,
    pub influence_radius_px: u32,
}

/// RGBA color strings for translucent shell surfaces and desktop backdrop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceColors {
    pub panel_bg: String,
    pub dock_bg: String,
    pub popover_bg: String,
    pub surface_border: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub accent: String,
    pub desktop_bg_start: String,
    pub desktop_bg_mid: String,
    pub desktop_bg_end: String,
}

/// Complete design-token bundle shared across Mavericks components.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignTokens {
    pub radii: CornerRadii,
    pub spacing: Spacing,
    pub panel: PanelMetrics,
    pub dock: DockMetrics,
    pub colors: SurfaceColors,
}

impl DesignTokens {
    /// Returns the default dark translucent macOS-inspired Mavericks token set.
    pub fn dark() -> Self {
        Self {
            radii: CornerRadii {
                small: 8,
                medium: 12,
                large: 18,
                xlarge: 24,
            },
            spacing: Spacing {
                small: 4,
                medium: 8,
                large: 16,
                xlarge: 24,
            },
            panel: PanelMetrics {
                height: 38,
                horizontal_padding: 12,
            },
            dock: DockMetrics {
                height: 68,
                icon_size: 48,
                bottom_margin: 10,
                item_spacing: 10,
                max_hover_scale_percent: 135,
                influence_radius_px: 130,
            },
            colors: SurfaceColors {
                panel_bg: "rgba(24, 26, 32, 0.80)".to_string(),
                dock_bg: "rgba(28, 30, 36, 0.82)".to_string(),
                popover_bg: "rgba(32, 34, 42, 0.92)".to_string(),
                surface_border: "rgba(255, 255, 255, 0.12)".to_string(),
                text_primary: "rgba(244, 246, 250, 0.96)".to_string(),
                text_secondary: "rgba(200, 206, 218, 0.78)".to_string(),
                accent: "#3584e4".to_string(),
                desktop_bg_start: "#0f172a".to_string(),
                desktop_bg_mid: "#172554".to_string(),
                desktop_bg_end: "#1e1b4b".to_string(),
            },
        }
    }
}

impl Default for DesignTokens {
    fn default() -> Self {
        Self::dark()
    }
}

#[cfg(test)]
mod tests {
    use super::DesignTokens;

    #[test]
    fn dark_tokens_match_spec_ranges() {
        let tokens = DesignTokens::dark();
        assert_eq!(tokens.radii.small, 8);
        assert_eq!(tokens.radii.medium, 12);
        assert_eq!(tokens.radii.large, 18);
        assert_eq!(tokens.radii.xlarge, 24);
        assert!((36..=40).contains(&tokens.panel.height));
        assert!((64..=76).contains(&tokens.dock.height));
        assert!((44..=52).contains(&tokens.dock.icon_size));
        assert!(tokens.dock.max_hover_scale_percent >= 120);
        assert!(tokens.dock.influence_radius_px >= 100);
        assert!(!tokens.colors.desktop_bg_start.is_empty());
        assert!(!tokens.colors.desktop_bg_mid.is_empty());
        assert!(!tokens.colors.desktop_bg_end.is_empty());
    }
}
