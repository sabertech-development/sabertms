use axum::{http::StatusCode, response::Response};

use crate::api::auth::{api_error, AuthUser};

pub const SEARCH_READ: &str = "search.read";
pub const SEARCH_LOADS: &str = "search.loads";
pub const SEARCH_NETWORK: &str = "search.network";
pub const SEARCH_DOCUMENTS: &str = "search.documents";
pub const SEARCH_ACCOUNTING: &str = "search.accounting";

pub fn has_permission(user: &AuthUser, permission: &str) -> bool {
    let permission = permission.trim();
    !permission.is_empty()
        && user
            .permissions
            .iter()
            .any(|value| value.trim().eq_ignore_ascii_case(permission))
}

pub fn require_permission(user: &AuthUser, permission: &str) -> Result<(), Response> {
    has_permission(user, permission)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "forbidden"))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn permission_matching_is_case_insensitive_and_trimmed() {
        let user = AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![" Search.Read ".to_string(), "SEARCH.LOADS".to_string()],
        };

        assert!(has_permission(&user, SEARCH_READ));
        assert!(has_permission(&user, SEARCH_LOADS));
        assert!(!has_permission(&user, SEARCH_NETWORK));
        assert!(!has_permission(&user, ""));
    }
}
