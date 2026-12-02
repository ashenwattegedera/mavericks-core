//! Frame-rate-independent analytical spring physics and motion presets for Mavericks.

pub mod magnification;
pub mod spring;

pub use magnification::{DockMagnificationConfig, target_scale_for_distance};
pub use spring::{MotionPreset, Spring, SpringState};
