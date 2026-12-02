use serde::{Deserialize, Serialize};

use crate::compositor::workspaces::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WindowId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowState {
    Normal,
    Maximized,
    Minimized,
    Fullscreen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowInfo {
    pub id: WindowId,
    pub app_id: String,
    pub title: String,
    pub workspace: WorkspaceId,
    pub state: WindowState,
    pub focused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompositorCommand {
    ListWindows,
    GetFocusedWindow,
    FocusWindow(WindowId),
    MinimizeWindow(WindowId),
    MaximizeWindow(WindowId),
    MoveWindowToWorkspace {
        window: WindowId,
        workspace: WorkspaceId,
    },
    CreateWorkspace {
        name: Option<String>,
    },
    RemoveWorkspace(WorkspaceId),
    SwitchWorkspace(WorkspaceId),
}
