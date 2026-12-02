pub mod outputs;
pub mod windows;
pub mod workspaces;

pub use outputs::{BackdropEffect, OutputInfo, ShellSurfaceKind, ShellSurfacePolicy};
pub use windows::{CompositorCommand, WindowId, WindowInfo, WindowState};
pub use workspaces::{WorkspaceId, WorkspaceInfo};
