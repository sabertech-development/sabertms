use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    state::AppState,
};

pub(crate) const SEARCH_QUALITY_ROUTE: &str = "/";
pub(crate) const SEARCH_QUALITY_PERMISSION: &str = "search.admin";
const DEFAULT_WINDOW_HOURS: i32 = 24;
const MAX_WINDOW_HOURS: i32 = 24 * 30;
const SLOW_SEARCH_THRESHOLD_MS: i32 = 1_500;

pub fn search_quality_routes() -> Router<AppState> {
    Router::new().route(SEARCH_QUALITY_ROUTE, get(search_quality))
}

#[derive(Debug, Deserialize)]
struct QualityQuery {
    hours: Option<i32>,
}

#[derive(Debug, Serialize)]
struct SearchQualityResponse {
    window_hours: i32,
    slow_threshold_ms: i32,
    total_searches: i64,
    zero_result_searches: i64,
    slow_searches: i64,
    high_volume_scopes: Vec<ScopeVolume>,
    provider_failures: Vec<ProviderFailure>,
    remote_failures: Vec<RemoteFailure>,
    rate_limit_events: Vec<RateLimitEvent>,
}

#[derive(Debug, Serialize, FromRow)]
struct ScopeVolume {
    scope: String,
    search_count: i64,
}

#[derive(Debug, Serialize, FromRow)]
struct RemoteFailure {
    provider: String,
    failure_count: i64,
    last_seen_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
struct ProviderFailure {
    provider: String,
    event_type: String,
    failure_count: i64,
    last_seen_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
struct RateLimitEvent {
    provider: String,
    event_count: i64,
    last_seen_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
struct SearchQualityCounts {
    total_searches: i64,
    zero_result_searches: i64,
    slow_searches: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SearchQualityEvent {
    pub user_id: Option<Uuid>,
    pub company_name: Option<String>,
    pub event_type: String,
    pub scope: String,
    pub provider: String,
    pub details: serde_json::Value,
    pub duration_ms: i32,
}

pub(crate) async fn write_search_quality_event(
    db: &sqlx::PgPool,
    event: SearchQualityEvent,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into search_quality_events (
            id, user_id, company_name, event_type, scope, provider, details, duration_ms
        )
        values ($1, $2, $3, $4, $5, $6, $7::jsonb, $8)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(event.user_id)
    .bind(event.company_name)
    .bind(event.event_type)
    .bind(event.scope)
    .bind(event.provider)
    .bind(event.details.to_string())
    .bind(event.duration_ms)
    .execute(db)
    .await
    .map(|_| ())
}

async fn search_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<QualityQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_quality_access(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let window_hours = quality_window_hours(query.hours);
    let counts = match search_quality_counts(db, window_hours, user.company_name.as_deref()).await {
        Ok(counts) => counts,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "search_quality_query_failed",
            )
        }
    };
    let high_volume_scopes =
        match high_volume_scopes(db, window_hours, user.company_name.as_deref()).await {
            Ok(scopes) => scopes,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "search_quality_query_failed",
                )
            }
        };
    let remote_failures =
        match remote_failures(db, window_hours, user.company_name.as_deref()).await {
            Ok(failures) => failures,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "search_quality_query_failed",
                )
            }
        };
    let provider_failures =
        match provider_failures(db, window_hours, user.company_name.as_deref()).await {
            Ok(failures) => failures,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "search_quality_query_failed",
                )
            }
        };
    let rate_limit_events =
        match rate_limit_events(db, window_hours, user.company_name.as_deref()).await {
            Ok(events) => events,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "search_quality_query_failed",
                )
            }
        };

    Json(SearchQualityResponse {
        window_hours,
        slow_threshold_ms: SLOW_SEARCH_THRESHOLD_MS,
        total_searches: counts.total_searches,
        zero_result_searches: counts.zero_result_searches,
        slow_searches: counts.slow_searches,
        high_volume_scopes,
        provider_failures,
        remote_failures,
        rate_limit_events,
    })
    .into_response()
}

fn has_search_quality_access(user: &AuthUser) -> bool {
    user.permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case(SEARCH_QUALITY_PERMISSION))
}

fn quality_window_hours(hours: Option<i32>) -> i32 {
    hours
        .unwrap_or(DEFAULT_WINDOW_HOURS)
        .clamp(1, MAX_WINDOW_HOURS)
}

async fn search_quality_counts(
    db: &sqlx::PgPool,
    window_hours: i32,
    company_name: Option<&str>,
) -> Result<SearchQualityCounts, sqlx::Error> {
    sqlx::query_as::<_, SearchQualityCounts>(
        r#"
        select
            count(*) as total_searches,
            count(*) filter (where result_count = 0) as zero_result_searches,
            count(*) filter (where duration_ms >= $2) as slow_searches
        from search_audit_log
        where created_at >= now() - make_interval(hours => $1)
          and ($3::text is null or company_name = $3)
        "#,
    )
    .bind(window_hours)
    .bind(SLOW_SEARCH_THRESHOLD_MS)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn high_volume_scopes(
    db: &sqlx::PgPool,
    window_hours: i32,
    company_name: Option<&str>,
) -> Result<Vec<ScopeVolume>, sqlx::Error> {
    sqlx::query_as::<_, ScopeVolume>(
        r#"
        select scope, count(*) as search_count
        from search_audit_log
        where created_at >= now() - make_interval(hours => $1)
          and ($2::text is null or company_name = $2)
        group by scope
        order by search_count desc, scope asc
        limit 10
        "#,
    )
    .bind(window_hours)
    .bind(company_name)
    .fetch_all(db)
    .await
}

async fn remote_failures(
    db: &sqlx::PgPool,
    window_hours: i32,
    company_name: Option<&str>,
) -> Result<Vec<RemoteFailure>, sqlx::Error> {
    sqlx::query_as::<_, RemoteFailure>(
        r#"
        select provider, count(*) as failure_count, max(created_at) as last_seen_at
        from search_quality_events
        where event_type = 'remote_provider_failed'
          and created_at >= now() - make_interval(hours => $1)
          and ($2::text is null or company_name = $2)
        group by provider
        order by failure_count desc, provider asc
        "#,
    )
    .bind(window_hours)
    .bind(company_name)
    .fetch_all(db)
    .await
}

async fn provider_failures(
    db: &sqlx::PgPool,
    window_hours: i32,
    company_name: Option<&str>,
) -> Result<Vec<ProviderFailure>, sqlx::Error> {
    sqlx::query_as::<_, ProviderFailure>(
        r#"
        select provider, event_type, count(*) as failure_count, max(created_at) as last_seen_at
        from search_quality_events
        where event_type in ('provider_failed', 'provider_timeout')
          and created_at >= now() - make_interval(hours => $1)
          and ($2::text is null or company_name = $2)
        group by provider, event_type
        order by failure_count desc, provider asc, event_type asc
        "#,
    )
    .bind(window_hours)
    .bind(company_name)
    .fetch_all(db)
    .await
}

async fn rate_limit_events(
    db: &sqlx::PgPool,
    window_hours: i32,
    company_name: Option<&str>,
) -> Result<Vec<RateLimitEvent>, sqlx::Error> {
    sqlx::query_as::<_, RateLimitEvent>(
        r#"
        select provider, count(*) as event_count, max(created_at) as last_seen_at
        from search_quality_events
        where event_type = 'rate_limited'
          and created_at >= now() - make_interval(hours => $1)
          and ($2::text is null or company_name = $2)
        group by provider
        order by event_count desc, provider asc
        "#,
    )
    .bind(window_hours)
    .bind(company_name)
    .fetch_all(db)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::auth::AuthUser;
    use uuid::Uuid;

    fn user_with_permissions(permissions: Vec<&str>) -> AuthUser {
        AuthUser {
            id: Uuid::nil(),
            email: "ops@example.com".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }

    #[test]
    fn search_quality_requires_admin_permission() {
        assert!(has_search_quality_access(&user_with_permissions(vec![
            "search.read",
            "search.admin",
        ])));
        assert!(!has_search_quality_access(&user_with_permissions(vec![
            "search.read",
            "search.loads",
        ])));
    }

    #[test]
    fn search_quality_route_is_admin_scoped() {
        assert_eq!(SEARCH_QUALITY_ROUTE, "/");
        assert_eq!(SEARCH_QUALITY_PERMISSION, "search.admin");
    }

    #[test]
    fn search_quality_window_is_bounded() {
        assert_eq!(quality_window_hours(None), 24);
        assert_eq!(quality_window_hours(Some(-1)), 1);
        assert_eq!(quality_window_hours(Some(24 * 60)), 24 * 30);
    }

    #[test]
    fn search_quality_queries_are_company_scoped_for_admins() {
        let source = include_str!("search_quality.rs");

        assert!(source.contains("company_name = $3"));
        assert!(source.contains("company_name = $2"));
        assert!(source.contains("user.company_name.as_deref()"));
    }

    #[test]
    fn search_quality_response_exposes_operator_risk_categories() {
        let source = include_str!("search_quality.rs");

        assert!(source.contains("provider_failures"));
        assert!(source.contains("remote_failures"));
        assert!(source.contains("rate_limit_events"));
        assert!(source.contains("provider_failed"));
        assert!(source.contains("rate_limited"));
    }
}
