use serde::{Deserialize, Serialize};

/// Explicit session lifecycle state machine shared across Mavericks greeter,
/// session broker, lock screen, and compositor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DesktopState {
    Booting,
    Login,
    Authenticating,
    SessionStarting,
    Desktop,
    Locking,
    Locked,
    Unlocking,
    SwitchingUser,
    ShuttingDown,
}

impl DesktopState {
    /// Enforces security and lifecycle transition invariants.
    ///
    /// In particular:
    /// - `Login` can never jump directly to `Desktop` without authentication.
    /// - `Locked` can never jump directly to `Desktop` without passing through `Unlocking`.
    pub fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return false;
        }
        matches!(
            (self, next),
            (Self::Booting, Self::Login | Self::ShuttingDown)
                | (Self::Login, Self::Authenticating | Self::ShuttingDown)
                | (
                    Self::Authenticating,
                    Self::SessionStarting | Self::Login | Self::ShuttingDown
                )
                | (
                    Self::SessionStarting,
                    Self::Desktop | Self::Login | Self::ShuttingDown
                )
                | (
                    Self::Desktop,
                    Self::Locking | Self::SwitchingUser | Self::Login | Self::ShuttingDown
                )
                | (
                    Self::Locking,
                    Self::Locked | Self::Desktop | Self::ShuttingDown
                )
                | (
                    Self::Locked,
                    Self::Unlocking | Self::SwitchingUser | Self::ShuttingDown
                )
                | (
                    Self::Unlocking,
                    Self::Desktop | Self::Locked | Self::ShuttingDown
                )
                | (Self::SwitchingUser, Self::Login | Self::ShuttingDown)
        )
    }
}

/// Measurements collected during the Phase 3 Option A greeter-to-desktop handoff spike (ADR-003).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffMetrics {
    pub auth_to_first_frame_ms: u64,
    pub blank_duration_ms: u64,
    pub modeset_flash_observed: bool,
    pub input_routed_ok: bool,
    pub gpu_driver: String,
    pub notes: String,
}

#[cfg(test)]
mod tests {
    use super::{DesktopState, HandoffMetrics};

    #[test]
    fn enforces_valid_and_forbidden_security_transitions() {
        // Valid login -> desktop -> lock -> unlock lifecycle
        assert!(DesktopState::Booting.can_transition_to(DesktopState::Login));
        assert!(DesktopState::Login.can_transition_to(DesktopState::Authenticating));
        assert!(DesktopState::Authenticating.can_transition_to(DesktopState::SessionStarting));
        assert!(DesktopState::SessionStarting.can_transition_to(DesktopState::Desktop));
        assert!(DesktopState::Desktop.can_transition_to(DesktopState::Locking));
        assert!(DesktopState::Locking.can_transition_to(DesktopState::Locked));
        assert!(DesktopState::Locked.can_transition_to(DesktopState::Unlocking));
        assert!(DesktopState::Unlocking.can_transition_to(DesktopState::Desktop));

        // Forbidden authentication bypasses
        assert!(!DesktopState::Login.can_transition_to(DesktopState::Desktop));
        assert!(!DesktopState::Locked.can_transition_to(DesktopState::Desktop));
        assert!(!DesktopState::Booting.can_transition_to(DesktopState::Desktop));
        assert!(!DesktopState::ShuttingDown.can_transition_to(DesktopState::Login));
    }

    #[test]
    fn handoff_metrics_json_roundtrip() {
        let m = HandoffMetrics {
            auth_to_first_frame_ms: 145,
            blank_duration_ms: 16,
            modeset_flash_observed: false,
            input_routed_ok: true,
            gpu_driver: "amdgpu".to_string(),
            notes: "QEMU virtio-gpu spike".to_string(),
        };
        let json = serde_json::to_string(&m).expect("serialize");
        let parsed: HandoffMetrics = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, m);
    }
}
