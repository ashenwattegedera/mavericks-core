//! Toolkit-independent visual design tokens and base CSS generator for Mavericks.

pub mod css;
pub mod tokens;

pub use css::base_css;
pub use tokens::{CornerRadii, DesignTokens, DockMetrics, PanelMetrics, Spacing, SurfaceColors};
