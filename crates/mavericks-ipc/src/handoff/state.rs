use serde::{Deserialize, Serialize};

use crate::common::IpcError;
use crate::handoff::HANDOFF_SCHEMA_VERSION;

/// Non-sensitive output geometry hint shared across Option A compositor handoff.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayLayoutHint {
    pub output_name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

/// Presentation-only metadata exchanged from the greeter to the user session under Option A.
///
/// SECURITY INVARIANT: This struct must NEVER contain passwords, PAM credentials,
/// session cookies, or private authentication tokens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HandoffState {
    pub schema_version: u32,
    pub wallpaper_id: String,
    pub wallpaper_hash: String,
    pub accent_color: String,
    pub theme: String,
    pub display_layout: Vec<DisplayLayoutHint>,
    pub transition_style: String,
    pub transition_duration_ms: u32,
}

impl HandoffState {
    /// Creates a v1 [`HandoffState`] with safe defaults.
    pub fn new(wallpaper_id: impl Into<String>, wallpaper_hash: impl Into<String>) -> Self {
        Self {
            schema_version: HANDOFF_SCHEMA_VERSION,
            wallpaper_id: wallpaper_id.into(),
            wallpaper_hash: wallpaper_hash.into(),
            accent_color: "#3584e4".to_string(),
            theme: "dark".to_string(),
            display_layout: Vec::new(),
            transition_style: "spring".to_string(),
            transition_duration_ms: 280,
        }
    }

    /// Validates that `schema_version` matches [`HANDOFF_SCHEMA_VERSION`].
    pub fn validate_version(&self) -> Result<(), IpcError> {
        if self.schema_version != HANDOFF_SCHEMA_VERSION {
            return Err(IpcError::UnsupportedSchemaVersion {
                expected: HANDOFF_SCHEMA_VERSION,
                found: self.schema_version,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{DisplayLayoutHint, HandoffState};
    use crate::common::IpcError;
    use crate::handoff::HANDOFF_SCHEMA_VERSION;

    #[test]
    fn handoff_state_json_roundtrip_and_version_validation() {
        let mut state = HandoffState::new("mavericks-default", "sha256:abcd");
        state.display_layout.push(DisplayLayoutHint {
            output_name: "DP-1".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
        });
        state.validate_version().expect("v1 should validate");

        let json = serde_json::to_string(&state).expect("serialize");
        let parsed: HandoffState = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, state);

        let invalid = HandoffState {
            schema_version: HANDOFF_SCHEMA_VERSION + 99,
            ..state
        };
        assert_eq!(
            invalid.validate_version(),
            Err(IpcError::UnsupportedSchemaVersion {
                expected: HANDOFF_SCHEMA_VERSION,
                found: HANDOFF_SCHEMA_VERSION + 99,
            })
        );
    }
}
