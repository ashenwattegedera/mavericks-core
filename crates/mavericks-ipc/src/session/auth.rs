use std::fmt;

use serde::{Deserialize, Serialize};

/// Authentication request piped over stdin to the restricted `mavericks-auth` helper.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
    pub service: String,
}

impl fmt::Debug for AuthRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthRequest")
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .field("service", &self.service)
            .finish()
    }
}

/// Authentication outcome returned by `mavericks-auth` over stdout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthResponse {
    pub authenticated: bool,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::{AuthRequest, AuthResponse};

    #[test]
    fn auth_request_redacts_password_in_debug_and_roundtrips() {
        let req = AuthRequest {
            username: "ashen".to_string(),
            password: "super-secret-password".to_string(),
            service: "system-auth".to_string(),
        };
        let debug_str = format!("{req:?}");
        assert!(!debug_str.contains("super-secret-password"));
        assert!(debug_str.contains("[REDACTED]"));

        let json = serde_json::to_string(&req).expect("serialize");
        let parsed: AuthRequest = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, req);

        let resp = AuthResponse {
            authenticated: true,
            message: "ok".to_string(),
        };
        let rjson = serde_json::to_string(&resp).expect("serialize resp");
        let rparsed: AuthResponse = serde_json::from_str(&rjson).expect("deserialize resp");
        assert_eq!(rparsed, resp);
    }
}
