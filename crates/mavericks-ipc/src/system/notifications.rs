use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationUrgency {
    Low,
    Normal,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationRecord {
    pub id: u32,
    pub app_name: String,
    pub app_icon: String,
    pub summary: String,
    pub body: String,
    pub urgency: NotificationUrgency,
    pub timestamp_unix_secs: u64,
}

/// Actions issued from the Notification Centre UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationAction {
    Dismiss(u32),
    ClearAll,
}

#[cfg(test)]
mod tests {
    use super::{NotificationAction, NotificationRecord, NotificationUrgency};

    #[test]
    fn notification_record_and_action_json_roundtrip() {
        let record = NotificationRecord {
            id: 42,
            app_name: "Files".to_string(),
            app_icon: "org.gnome.Nautilus".to_string(),
            summary: "Copy complete".to_string(),
            body: "3 files copied to Projects".to_string(),
            urgency: NotificationUrgency::Normal,
            timestamp_unix_secs: 1_764_650_000,
        };
        let encoded = serde_json::to_string(&record).expect("serialize");
        let decoded: NotificationRecord = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, record);

        let action = NotificationAction::Dismiss(42);
        let act_json = serde_json::to_string(&action).expect("serialize action");
        let act_dec: NotificationAction = serde_json::from_str(&act_json).expect("deser action");
        assert_eq!(act_dec, action);
    }
}
