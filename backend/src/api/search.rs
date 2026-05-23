use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;

use crate::{
    api::{
        auth::api_error,
        auth::{require_user, AuthUser},
        search_types::{SearchResponse, SearchResult, SearchScope},
    },
    search::{
        providers::registered_providers,
        query::{SearchQueryInput, SearchQuerySpec, SearchSort},
    },
    state::AppState,
};

pub fn search_routes() -> Router<AppState> {
    Router::new().route("/", get(search))
}

#[derive(Debug, Default, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub scope: Option<String>,
    pub status: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub limit: Option<String>,
    pub cursor: Option<String>,
    pub sort: Option<String>,
}

async fn search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let scope = SearchScope::from_raw(query.scope.as_deref());
    if let Err(response) = authorize_search_scope(&user, scope) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query_spec = SearchQuerySpec::from_input(SearchQueryInput {
        q: query.q.as_deref(),
        status: query.status.as_deref(),
        date_from: query.date_from.as_deref(),
        date_to: query.date_to.as_deref(),
        limit: query.limit.as_deref(),
        cursor: query.cursor.as_deref(),
        sort: query.sort.as_deref(),
    });

    let Some(query_spec) = (match query_spec {
        Ok(query_spec) => query_spec,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error.code),
    }) else {
        return Json(SearchResponse {
            results: Vec::new(),
            next_cursor: None,
        })
        .into_response();
    };

    let mut results = Vec::new();

    for provider in registered_providers() {
        let _provider_scope = provider.scope();
        if !provider.includes_scope(scope) || !has_permission(&user, provider.permission()) {
            continue;
        }

        let provider_results = provider.search(db, &query_spec).await;
        let Ok(provider_results) = provider_results else {
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "search_provider_failed");
        };

        results.extend(provider_results.into_iter().map(|mut result| {
            filter_result_actions(&user, &mut result);
            result
        }));
    }

    sort_results(&mut results, query_spec.sort);
    Json(paginate_results(
        results,
        query_spec.cursor,
        query_spec.limit,
    ))
    .into_response()
}

fn has_search_access(user: &AuthUser) -> bool {
    has_permission(user, "search.read")
}

fn authorize_search_scope(user: &AuthUser, scope: SearchScope) -> Result<(), Response> {
    if !has_search_access(user) {
        return Err(api_error(StatusCode::FORBIDDEN, "forbidden"));
    }

    let allowed = match scope {
        SearchScope::All => true,
        SearchScope::Loads => has_permission(user, "search.loads"),
        SearchScope::Events => has_permission(user, "search.admin"),
        SearchScope::Customers
        | SearchScope::Carriers
        | SearchScope::Locations
        | SearchScope::Contacts
        | SearchScope::Network => has_permission(user, "search.network"),
        SearchScope::Documents | SearchScope::Messages => has_permission(user, "search.documents"),
        SearchScope::Invoices => has_permission(user, "search.accounting"),
        SearchScope::Tasks => true,
        SearchScope::Loadboard => has_permission(user, "search.loads"),
    };

    allowed
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "forbidden"))
}

fn has_permission(user: &AuthUser, permission: &str) -> bool {
    user.permissions
        .iter()
        .any(|value| value.eq_ignore_ascii_case(permission))
}

fn filter_result_actions(user: &AuthUser, result: &mut SearchResult) {
    if let Some(actions) = result.actions.take() {
        let filtered = actions
            .into_iter()
            .filter(|action| {
                action
                    .permission
                    .as_deref()
                    .map(|permission| has_permission(user, permission))
                    .unwrap_or(true)
            })
            .collect::<Vec<_>>();

        if !filtered.is_empty() {
            result.actions = Some(filtered);
        }
    }
}

fn sort_results(results: &mut [SearchResult], sort: SearchSort) {
    match sort {
        SearchSort::UpdatedDesc | SearchSort::Relevance => {
            results.sort_by(|left, right| right.updated.cmp(&left.updated));
        }
        SearchSort::UpdatedAsc => {
            results.sort_by(|left, right| left.updated.cmp(&right.updated));
        }
        SearchSort::Status => {
            results.sort_by(|left, right| {
                left.status
                    .cmp(&right.status)
                    .then_with(|| right.updated.cmp(&left.updated))
            });
        }
    }
}

fn paginate_results(results: Vec<SearchResult>, cursor: usize, limit: usize) -> SearchResponse {
    let next_offset = cursor.saturating_add(limit);
    let has_more = results.len() > next_offset;
    let page = results.into_iter().skip(cursor).take(limit).collect();

    SearchResponse {
        results: page,
        next_cursor: has_more.then(|| next_offset.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::search_types::SearchResultType, config::AppConfig,
        search::providers::registered_providers,
    };
    use axum::body::to_bytes;
    use std::net::SocketAddr;
    use uuid::Uuid;

    #[test]
    fn scopes_define_searched_domains() {
        assert!(SearchScope::from_raw(Some("all")).includes_loads());
        assert!(SearchScope::from_raw(Some("audit")).includes_events());
        assert!(!SearchScope::from_raw(Some("loads")).includes_events());
    }

    #[test]
    fn all_planned_scopes_parse_to_stable_contract_values() {
        let scopes = [
            ("all", SearchScope::All),
            ("loads", SearchScope::Loads),
            ("events", SearchScope::Events),
            ("customers", SearchScope::Customers),
            ("carriers", SearchScope::Carriers),
            ("locations", SearchScope::Locations),
            ("contacts", SearchScope::Contacts),
            ("documents", SearchScope::Documents),
            ("messages", SearchScope::Messages),
            ("invoices", SearchScope::Invoices),
            ("tasks", SearchScope::Tasks),
            ("loadboard", SearchScope::Loadboard),
            ("network", SearchScope::Network),
        ];

        for (raw, expected) in scopes {
            assert_eq!(SearchScope::from_raw(Some(raw)), expected);
        }
    }

    #[test]
    fn invalid_scope_falls_back_to_all() {
        assert_eq!(SearchScope::from_raw(Some("bananas")), SearchScope::All);
        assert_eq!(SearchScope::from_raw(None), SearchScope::All);
    }

    #[test]
    fn result_types_serialize_as_contract_values() {
        assert_eq!(
            serde_json::to_string(&SearchResultType::LoadboardPost).unwrap(),
            "\"loadboard_post\""
        );
    }

    #[test]
    fn network_scope_includes_core_network_records() {
        let scope = SearchScope::from_raw(Some("network"));

        assert!(scope.includes_customers());
        assert!(scope.includes_carriers());
        assert!(scope.includes_locations());
        assert!(scope.includes_contacts());
        assert!(!scope.includes_loads());
        assert!(!scope.includes_events());
    }

    #[tokio::test]
    async fn unauthenticated_search_is_rejected_before_database_access() {
        let response = search(
            State(test_state_without_database()),
            HeaderMap::new(),
            Query(SearchQuery {
                q: Some("SBR".to_string()),
                scope: Some("loads".to_string()),
                ..SearchQuery::default()
            }),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["error"], "authentication_required");
    }

    #[test]
    fn authenticated_user_has_base_search_access() {
        let user = test_user(vec!["search.read"]);

        assert!(has_search_access(&user));
    }

    #[test]
    fn authenticated_user_without_search_access_is_forbidden() {
        let user = test_user(Vec::new());

        assert!(!has_search_access(&user));
    }

    #[test]
    fn network_scopes_require_network_permission() {
        let user = test_user(vec!["search.read", "search.loads"]);

        assert!(authorize_search_scope(&user, SearchScope::Loads).is_ok());
        assert!(authorize_search_scope(&user, SearchScope::Customers).is_err());
        assert!(authorize_search_scope(&user, SearchScope::Network).is_err());
    }

    #[test]
    fn accounting_scopes_require_accounting_permission() {
        let user = test_user(vec!["search.read", "search.loads"]);

        assert!(authorize_search_scope(&user, SearchScope::Invoices).is_err());
    }

    #[test]
    fn admin_audit_scope_requires_admin_permission() {
        let user = test_user(vec!["search.read", "search.loads"]);

        assert!(authorize_search_scope(&user, SearchScope::Events).is_err());
    }

    #[test]
    fn all_search_providers_are_registered() {
        let providers = registered_providers();
        let scopes = providers
            .iter()
            .map(|provider| provider.scope())
            .collect::<Vec<_>>();

        assert_eq!(
            scopes,
            vec![
                SearchScope::Loads,
                SearchScope::Events,
                SearchScope::Customers,
                SearchScope::Carriers,
                SearchScope::Locations,
                SearchScope::Contacts,
                SearchScope::Documents,
                SearchScope::Messages,
                SearchScope::Invoices,
                SearchScope::Tasks,
                SearchScope::Loadboard,
            ]
        );
    }

    #[test]
    fn pagination_returns_next_cursor_when_more_rows_exist() {
        let response = paginate_results(
            vec![
                test_result("1"),
                test_result("2"),
                test_result("3"),
                test_result("4"),
            ],
            1,
            2,
        );

        assert_eq!(response.results.len(), 2);
        assert_eq!(response.results[0].id, "2");
        assert_eq!(response.next_cursor.as_deref(), Some("3"));
    }

    #[test]
    fn result_actions_are_filtered_by_user_permissions() {
        let user = test_user(vec!["search.read"]);
        let mut result = test_result("1");
        result.actions = Some(vec![
            crate::api::search_types::SearchAction {
                label: "Open".to_string(),
                href: "/loads/1".to_string(),
                method: "GET".to_string(),
                permission: None,
                kind: "primary".to_string(),
            },
            crate::api::search_types::SearchAction {
                label: "Audit".to_string(),
                href: "/audit".to_string(),
                method: "GET".to_string(),
                permission: Some("search.admin".to_string()),
                kind: "secondary".to_string(),
            },
        ]);

        filter_result_actions(&user, &mut result);

        let actions = result.actions.unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].label, "Open");
    }

    fn test_user(permissions: Vec<&str>) -> AuthUser {
        AuthUser {
            id: Uuid::new_v4(),
            email: "operator@sabertechlogistics.com".to_string(),
            display_name: "Operator".to_string(),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }

    fn test_result(id: &str) -> SearchResult {
        SearchResult {
            id: id.to_string(),
            title: format!("Result {id}"),
            result_type: SearchResultType::Load,
            status: "entered".to_string(),
            reference: id.to_string(),
            updated: chrono::Utc::now(),
            summary: String::new(),
            href: format!("/loads/{id}"),
            score: None,
            matched_fields: None,
            actions: None,
        }
    }

    fn test_state_without_database() -> AppState {
        AppState {
            config: AppConfig {
                bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
                database_url: None,
                database_schema: None,
                run_migrations: false,
                cookie_secure: false,
            },
            db: None,
        }
    }
}
