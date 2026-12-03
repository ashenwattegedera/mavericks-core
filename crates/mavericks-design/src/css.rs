use crate::tokens::DesignTokens;

/// Generates GTK4-compatible base CSS for Mavericks shell surfaces from [`DesignTokens`].
///
/// Note: Wayland backdrop blur is applied by `mavericks-compositor` in Phase 4 (ADR-004);
/// this stylesheet provides translucent RGBA surfaces and subtle hairline borders.
pub fn base_css(tokens: &DesignTokens) -> String {
    format!(
        r#"
window.mavericks-layer-window {{
    background-color: transparent;
}}

.mavericks-desktop-bg {{
    background-image: linear-gradient(135deg, {desktop_bg_start} 0%, {desktop_bg_mid} 52%, {desktop_bg_end} 100%);
}}

.shell-surface {{
    color: {text_primary};
    border: 1px solid {surface_border};
}}

.mavericks-panel {{
    background-color: {panel_bg};
    border-top: none;
    border-left: none;
    border-right: none;
    border-bottom: 1px solid {surface_border};
    padding: 0 {panel_pad}px;
    min-height: {panel_height}px;
}}

.panel-button {{
    background-color: transparent;
    border: none;
    border-radius: {r_small}px;
    padding: 4px 10px;
    color: {text_primary};
    font-weight: 600;
}}

.panel-button:hover {{
    background-color: rgba(255, 255, 255, 0.10);
}}

.panel-app-title {{
    font-weight: 700;
    color: {text_primary};
    padding: 0 8px;
}}

.panel-status {{
    color: {text_secondary};
    padding: 0 6px;
}}

.panel-clock {{
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: {text_primary};
    padding: 0 6px;
}}

.mavericks-dock {{
    background-color: {dock_bg};
    border-radius: {r_large}px;
    padding: {sp_medium}px {sp_large}px;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.36);
}}

.dock-item {{
    background-color: transparent;
    border: none;
    border-radius: {r_medium}px;
    padding: 4px;
}}

.dock-item:hover {{
    background-color: rgba(255, 255, 255, 0.08);
}}

.dock-indicator {{
    min-width: 5px;
    min-height: 5px;
    border-radius: 999px;
    background-color: {accent};
}}

.dock-indicator-hidden {{
    min-width: 5px;
    min-height: 5px;
    opacity: 0;
}}

.mavericks-launcher {{
    background-color: {popover_bg};
    border-radius: {r_xlarge}px;
    border: 1px solid {surface_border};
    padding: {sp_large}px;
    box-shadow: 0 18px 48px rgba(0, 0, 0, 0.48);
}}

.launcher-entry {{
    background-color: rgba(255, 255, 255, 0.08);
    color: {text_primary};
    border: 1px solid {surface_border};
    border-radius: {r_medium}px;
    padding: 10px 14px;
    font-size: 1.1em;
}}

.launcher-list {{
    background-color: transparent;
}}

.launcher-row {{
    border-radius: {r_medium}px;
    padding: 8px 10px;
}}

.launcher-row:selected {{
    background-color: rgba(53, 132, 228, 0.28);
}}

.mavericks-widget-card {{
    background-color: {dock_bg};
    border-radius: {r_large}px;
    border: 1px solid {surface_border};
    padding: {sp_large}px;
    box-shadow: 0 10px 26px rgba(0, 0, 0, 0.30);
}}

.widget-title {{
    font-size: 0.85em;
    font-weight: 700;
    letter-spacing: 0.04em;
    color: {text_secondary};
}}

.widget-clock-time {{
    font-size: 2.4em;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: {text_primary};
}}

.widget-clock-date {{
    font-size: 0.95em;
    color: {text_secondary};
}}

.widget-metric-label {{
    font-size: 0.9em;
    color: {text_secondary};
}}

.widget-metric-value {{
    font-size: 0.9em;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: {text_primary};
}}

.widget-edit-active {{
    border: 2px dashed {accent};
}}

.widget-edit-banner {{
    background-color: {popover_bg};
    border-radius: 999px;
    border: 1px solid {surface_border};
    padding: 8px 16px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.36);
}}

.mavericks-control-centre {{
    background-color: {popover_bg};
    border-radius: {r_xlarge}px;
    border: 1px solid {surface_border};
    padding: {sp_large}px;
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.48);
}}

.cc-section {{
    background-color: rgba(255, 255, 255, 0.06);
    border-radius: {r_medium}px;
    border: 1px solid {surface_border};
    padding: 12px;
}}

.cc-tile {{
    background-color: rgba(255, 255, 255, 0.08);
    color: {text_primary};
    border: 1px solid {surface_border};
    border-radius: {r_medium}px;
    padding: 10px 12px;
    font-weight: 600;
}}

.cc-tile:hover {{
    background-color: rgba(255, 255, 255, 0.14);
}}

.cc-tile-active {{
    background-color: rgba(53, 132, 228, 0.34);
    border-color: {accent};
}}

.cc-tile-active:hover {{
    background-color: rgba(53, 132, 228, 0.44);
}}

.mavericks-notification-centre {{
    background-color: {popover_bg};
    border-radius: {r_xlarge}px;
    border: 1px solid {surface_border};
    padding: {sp_large}px;
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.48);
}}

.mavericks-notification-toast {{
    background-color: {popover_bg};
    border-radius: {r_large}px;
    border: 1px solid {surface_border};
    padding: 12px 14px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.42);
}}

.notification-card {{
    background-color: rgba(255, 255, 255, 0.06);
    border-radius: {r_medium}px;
    border: 1px solid {surface_border};
    padding: 10px 12px;
}}

.notification-critical {{
    border: 1px solid #e01b24;
}}

.notification-badge {{
    background-color: {accent};
    color: #ffffff;
    border-radius: 999px;
    padding: 1px 6px;
    font-size: 0.78em;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
}}

.mavericks-lock-card,
.mavericks-greeter-card {{
    background-color: {popover_bg};
    border-radius: {r_xlarge}px;
    border: 1px solid {surface_border};
    padding: 28px 32px;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.52);
}}

.lock-clock-time {{
    font-size: 4.8em;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: {text_primary};
}}

.lock-clock-date {{
    font-size: 1.2em;
    font-weight: 500;
    color: {text_secondary};
}}

.lock-avatar {{
    background-color: rgba(255, 255, 255, 0.12);
    border: 1px solid {surface_border};
    border-radius: 999px;
    padding: 18px;
}}

.lock-password-entry {{
    background-color: rgba(255, 255, 255, 0.10);
    color: {text_primary};
    border: 1px solid {surface_border};
    border-radius: 999px;
    padding: 8px 16px;
}}

.lock-error-label {{
    color: #ff7b63;
    font-weight: 600;
}}
"#,
        text_primary = tokens.colors.text_primary,
        text_secondary = tokens.colors.text_secondary,
        surface_border = tokens.colors.surface_border,
        panel_bg = tokens.colors.panel_bg,
        panel_pad = tokens.panel.horizontal_padding,
        panel_height = tokens.panel.height,
        dock_bg = tokens.colors.dock_bg,
        popover_bg = tokens.colors.popover_bg,
        accent = tokens.colors.accent,
        r_small = tokens.radii.small,
        r_medium = tokens.radii.medium,
        r_large = tokens.radii.large,
        r_xlarge = tokens.radii.xlarge,
        sp_medium = tokens.spacing.medium,
        sp_large = tokens.spacing.large,
        desktop_bg_start = tokens.colors.desktop_bg_start,
        desktop_bg_mid = tokens.colors.desktop_bg_mid,
        desktop_bg_end = tokens.colors.desktop_bg_end,
    )
}

#[cfg(test)]
mod tests {
    use super::base_css;
    use crate::tokens::DesignTokens;

    #[test]
    fn base_css_contains_expected_selectors() {
        let css = base_css(&DesignTokens::dark());
        for selector in [
            ".mavericks-desktop-bg",
            ".shell-surface",
            ".mavericks-panel",
            ".mavericks-dock",
            ".dock-item",
            ".dock-indicator-hidden",
            ".panel-button",
            ".panel-clock",
            ".mavericks-launcher",
            ".mavericks-widget-card",
            ".widget-edit-active",
            ".mavericks-control-centre",
            ".cc-tile-active",
            ".mavericks-notification-toast",
            ".notification-badge",
            ".mavericks-lock-card",
            ".lock-clock-time",
            ".lock-password-entry",
        ] {
            assert!(css.contains(selector), "missing selector {selector}");
        }
    }
}
