use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputInfo {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub refresh_mhz: u32,
    pub scale: f64,
    pub primary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellSurfaceKind {
    Panel,
    Dock,
    Desktop,
    Launcher,
    ControlCentre,
    Overview,
    Notification,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackdropEffect {
    pub enabled: bool,
    pub radius: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShellSurfacePolicy {
    pub surface_kind: ShellSurfaceKind,
    pub opacity: f32,
    pub corner_radius: u32,
    pub blur: BackdropEffect,
}
