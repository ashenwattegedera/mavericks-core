use serde::{Deserialize, Serialize};

/// Snapshot of system connectivity, audio, power, and focus status for Control Centre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemStatusSnapshot {
    pub wifi_enabled: bool,
    pub wifi_ssid: Option<String>,
    pub bluetooth_enabled: bool,
    pub volume_percent: u8,
    pub muted: bool,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub do_not_disturb: bool,
}

impl Default for SystemStatusSnapshot {
    fn default() -> Self {
        Self {
            wifi_enabled: false,
            wifi_ssid: None,
            bluetooth_enabled: false,
            volume_percent: 50,
            muted: false,
            battery_percent: None,
            battery_charging: false,
            do_not_disturb: false,
        }
    }
}

/// Commands issued from the Control Centre UI to the background system status service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlAction {
    SetWifi(bool),
    SetBluetooth(bool),
    SetVolume(u8),
    SetMuted(bool),
    SetDoNotDisturb(bool),
    SessionLock,
    SessionSuspend,
}

#[cfg(test)]
mod tests {
    use super::{ControlAction, SystemStatusSnapshot};

    #[test]
    fn system_status_json_roundtrip() {
        let status = SystemStatusSnapshot {
            wifi_enabled: true,
            wifi_ssid: Some("Mavericks-5G".to_string()),
            bluetooth_enabled: true,
            volume_percent: 72,
            muted: false,
            battery_percent: Some(88),
            battery_charging: true,
            do_not_disturb: false,
        };
        let encoded = serde_json::to_string(&status).expect("serialize");
        let decoded: SystemStatusSnapshot = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, status);
    }

    #[test]
    fn control_action_json_roundtrip() {
        let actions = [
            ControlAction::SetWifi(true),
            ControlAction::SetBluetooth(false),
            ControlAction::SetVolume(65),
            ControlAction::SetMuted(true),
            ControlAction::SetDoNotDisturb(true),
            ControlAction::SessionLock,
            ControlAction::SessionSuspend,
        ];
        for action in actions {
            let encoded = serde_json::to_string(&action).expect("serialize");
            let decoded: ControlAction = serde_json::from_str(&encoded).expect("deserialize");
            assert_eq!(decoded, action);
        }
    }
}
