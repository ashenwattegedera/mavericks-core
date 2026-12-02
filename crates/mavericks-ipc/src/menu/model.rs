use serde::{Deserialize, Serialize};

/// Source adapter used to obtain a focused window's top-panel menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuIntegrationType {
    Native,
    GtkGMenu,
    KdeAppMenu,
    DBusMenu,
    Fallback,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub children: Vec<MenuItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuModel {
    pub sections: Vec<MenuItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusedAppMenu {
    pub application_id: String,
    pub application_name: String,
    pub integration_type: MenuIntegrationType,
    pub menu_model: MenuModel,
}

#[cfg(test)]
mod tests {
    use super::{FocusedAppMenu, MenuIntegrationType, MenuItem, MenuModel};

    #[test]
    fn menu_model_json_roundtrip() {
        let menu = FocusedAppMenu {
            application_id: "org.gnome.Nautilus".to_string(),
            application_name: "Files".to_string(),
            integration_type: MenuIntegrationType::Fallback,
            menu_model: MenuModel {
                sections: vec![MenuItem {
                    id: "app".to_string(),
                    label: "Files".to_string(),
                    enabled: true,
                    children: vec![MenuItem {
                        id: "quit".to_string(),
                        label: "Quit".to_string(),
                        enabled: true,
                        children: Vec::new(),
                    }],
                }],
            },
        };
        let encoded = serde_json::to_string(&menu).expect("serialize");
        let decoded: FocusedAppMenu = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, menu);
    }
}
