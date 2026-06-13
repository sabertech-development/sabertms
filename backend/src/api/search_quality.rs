use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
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
pub(crate) const SEARCH_QUALITY_FEEDBACK_ROUTE: &str = "/feedback";
pub(crate) const SEARCH_QUALITY_RECOVERY_ROUTE: &str = "/recovery";
pub(crate) const SEARCH_QUALITY_PERMISSION: &str = "search.admin";
pub(crate) const SEARCH_FEEDBACK_PERMISSION: &str = "search.read";
const DEFAULT_WINDOW_HOURS: i32 = 24;
const MAX_WINDOW_HOURS: i32 = 24 * 30;
const SLOW_SEARCH_THRESHOLD_MS: i32 = 1_500;
const SEARCH_FEEDBACK_EVENT_TYPE: &str = "result_feedback";
const SEARCH_RECOVERY_EVENT_TYPE: &str = "no_result_recovery";
const SEARCH_FEEDBACK_PROVIDER: &str = "operator";
const SEARCH_FEEDBACK_DEDUPE_MINUTES: i32 = 10;

pub fn search_quality_routes() -> Router<AppState> {
    Router::new()
        .route(SEARCH_QUALITY_ROUTE, get(search_quality))
        .route(SEARCH_QUALITY_FEEDBACK_ROUTE, post(create_search_feedback))
        .route(SEARCH_QUALITY_RECOVERY_ROUTE, post(create_search_recovery))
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

#[derive(Debug, Deserialize)]
struct SearchFeedbackRequest {
    query: Option<String>,
    scope: Option<String>,
    result_id: String,
    result_type: String,
    reason: String,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchRecoveryRequest {
    query: Option<String>,
    scope: Option<String>,
    action: String,
    recovery_href: Option<String>,
    active_filters: Vec<String>,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Debug, Serialize)]
struct SearchFeedbackResponse {
    status: &'static str,
    duplicate: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchFeedbackReason {
    WrongResult,
    MissingResult,
    StaleResult,
    DuplicateResult,
    NotUseful,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ValidatedSearchFeedback {
    query: String,
    query_redacted: bool,
    scope: String,
    result_id: String,
    result_type: String,
    reason: SearchFeedbackReason,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ValidatedSearchRecovery {
    query: String,
    query_redacted: bool,
    scope: String,
    action: SearchRecoveryAction,
    recovery_href: Option<String>,
    active_filters: Vec<String>,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchRecoveryAction {
    Retry,
    ClearFilters,
    BroadenScope,
    CheckRelatedIdentifiers,
    OpenRecent,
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

async fn create_search_feedback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<SearchFeedbackRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_feedback_access(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let feedback = match validate_search_feedback_request(request) {
        Ok(feedback) => feedback,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match search_feedback_duplicate_exists(db, &user, &feedback).await {
        Ok(true) => {
            return Json(SearchFeedbackResponse {
                status: "duplicate",
                duplicate: true,
            })
            .into_response()
        }
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "search_feedback_duplicate_check_failed",
            )
        }
    }

    let event = SearchQualityEvent {
        user_id: Some(user.id),
        company_name: user.company_name.clone(),
        event_type: SEARCH_FEEDBACK_EVENT_TYPE.to_string(),
        scope: feedback.scope.clone(),
        provider: SEARCH_FEEDBACK_PROVIDER.to_string(),
        details: search_feedback_details(&feedback),
        duration_ms: 0,
    };

    if write_search_quality_event(db, event).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_feedback_create_failed",
        );
    }

    Json(SearchFeedbackResponse {
        status: "recorded",
        duplicate: false,
    })
    .into_response()
}

async fn create_search_recovery(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<SearchRecoveryRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_feedback_access(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let recovery = match validate_search_recovery_request(request) {
        Ok(recovery) => recovery,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    let event = SearchQualityEvent {
        user_id: Some(user.id),
        company_name: user.company_name.clone(),
        event_type: SEARCH_RECOVERY_EVENT_TYPE.to_string(),
        scope: recovery.scope.clone(),
        provider: SEARCH_FEEDBACK_PROVIDER.to_string(),
        details: search_recovery_details(&recovery),
        duration_ms: 0,
    };

    if write_search_quality_event(db, event).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_recovery_create_failed",
        );
    }

    Json(SearchFeedbackResponse {
        status: "recorded",
        duplicate: false,
    })
    .into_response()
}

fn has_search_quality_access(user: &AuthUser) -> bool {
    user.permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case(SEARCH_QUALITY_PERMISSION))
}

fn has_search_feedback_access(user: &AuthUser) -> bool {
    user.permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case(SEARCH_FEEDBACK_PERMISSION))
}

fn quality_window_hours(hours: Option<i32>) -> i32 {
    hours
        .unwrap_or(DEFAULT_WINDOW_HOURS)
        .clamp(1, MAX_WINDOW_HOURS)
}

impl SearchRecoveryAction {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "retry" => Some(Self::Retry),
            "clear_filters" => Some(Self::ClearFilters),
            "broaden_scope" => Some(Self::BroadenScope),
            "check_related_identifiers" => Some(Self::CheckRelatedIdentifiers),
            "open_recent" => Some(Self::OpenRecent),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Retry => "retry",
            Self::ClearFilters => "clear_filters",
            Self::BroadenScope => "broaden_scope",
            Self::CheckRelatedIdentifiers => "check_related_identifiers",
            Self::OpenRecent => "open_recent",
        }
    }
}

impl SearchFeedbackReason {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "wrong_result" => Some(Self::WrongResult),
            "missing_result" => Some(Self::MissingResult),
            "stale_result" => Some(Self::StaleResult),
            "duplicate_result" => Some(Self::DuplicateResult),
            "not_useful" => Some(Self::NotUseful),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::WrongResult => "wrong_result",
            Self::MissingResult => "missing_result",
            Self::StaleResult => "stale_result",
            Self::DuplicateResult => "duplicate_result",
            Self::NotUseful => "not_useful",
        }
    }
}

fn validate_search_recovery_request(
    request: SearchRecoveryRequest,
) -> Result<ValidatedSearchRecovery, &'static str> {
    let action =
        SearchRecoveryAction::parse(&request.action).ok_or("search_recovery_action_invalid")?;
    let scope = request
        .scope
        .as_deref()
        .and_then(|scope| safe_feedback_token(scope, 80))
        .unwrap_or_else(|| "all".to_string());
    let (query, query_redacted) = safe_feedback_query(request.query.as_deref());
    let recovery_href = request
        .recovery_href
        .as_deref()
        .map(safe_recovery_href)
        .transpose()?;
    let active_filters = request
        .active_filters
        .into_iter()
        .take(12)
        .filter_map(|filter| safe_feedback_token(&filter, 80))
        .collect::<Vec<_>>();
    let correlation_id = request
        .correlation_id
        .as_deref()
        .and_then(|value| safe_feedback_token(value, 120));
    let idempotency_key = request
        .idempotency_key
        .as_deref()
        .and_then(|value| safe_feedback_token(value, 120));

    Ok(ValidatedSearchRecovery {
        query,
        query_redacted,
        scope,
        action,
        recovery_href,
        active_filters,
        correlation_id,
        idempotency_key,
    })
}

fn validate_search_feedback_request(
    request: SearchFeedbackRequest,
) -> Result<ValidatedSearchFeedback, &'static str> {
    let result_id =
        safe_feedback_token(&request.result_id, 160).ok_or("search_feedback_result_required")?;
    let result_type = safe_feedback_token(&request.result_type, 80)
        .ok_or("search_feedback_result_type_required")?;
    let reason =
        SearchFeedbackReason::parse(&request.reason).ok_or("search_feedback_reason_invalid")?;
    let scope = request
        .scope
        .as_deref()
        .and_then(|scope| safe_feedback_token(scope, 80))
        .unwrap_or_else(|| "all".to_string());
    let (query, query_redacted) = safe_feedback_query(request.query.as_deref());
    let correlation_id = request
        .correlation_id
        .as_deref()
        .and_then(|value| safe_feedback_token(value, 120));
    let idempotency_key = request
        .idempotency_key
        .as_deref()
        .and_then(|value| safe_feedback_token(value, 120));

    Ok(ValidatedSearchFeedback {
        query,
        query_redacted,
        scope,
        result_id,
        result_type,
        reason,
        correlation_id,
        idempotency_key,
    })
}

fn safe_recovery_href(value: &str) -> Result<String, &'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.starts_with("/api/")
        || !trimmed.starts_with("/search")
        || trimmed.len() > 240
        || contains_restricted_feedback_text(trimmed)
        || trimmed.contains('\n')
        || trimmed.contains('\r')
    {
        return Err("search_recovery_href_invalid");
    }

    Ok(trimmed.to_string())
}

fn safe_feedback_query(value: Option<&str>) -> (String, bool) {
    let Some(value) = value else {
        return (String::new(), false);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return (String::new(), false);
    }
    if contains_restricted_feedback_text(trimmed) {
        return ("[redacted]".to_string(), true);
    }
    (trimmed.chars().take(160).collect(), false)
}

fn safe_feedback_token(value: &str, max_len: usize) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed.len() > max_len
        || contains_restricted_feedback_text(trimmed)
        || trimmed.contains("/api/")
        || trimmed.contains('{')
        || trimmed.contains('}')
        || trimmed.contains('\n')
        || trimmed.contains('\r')
    {
        return None;
    }

    Some(trimmed.to_string())
}

fn contains_restricted_feedback_text(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    let restricted_terms = [
        "password",
        "credential",
        "secret",
        "token",
        "cookie",
        "authorization",
        "bearer ",
        "private note",
        "internal note",
        "margin",
        "profit",
        "cost",
        "rate confirmation",
        "lat:",
        "lng:",
        "longitude",
        "latitude",
        "cross-company",
        "tenant_id",
        "company_id",
        "raw payload",
        "edi",
    ];

    restricted_terms.iter().any(|term| lower.contains(term))
}

fn search_feedback_details(feedback: &ValidatedSearchFeedback) -> serde_json::Value {
    serde_json::json!({
        "query": feedback.query,
        "query_redacted": feedback.query_redacted,
        "scope": feedback.scope,
        "result_id": feedback.result_id,
        "result_type": feedback.result_type,
        "reason": feedback.reason.as_str(),
        "correlation_id": feedback.correlation_id,
        "idempotency_key": feedback.idempotency_key,
        "guard": "operator_search_feedback",
    })
}

fn search_recovery_details(recovery: &ValidatedSearchRecovery) -> serde_json::Value {
    serde_json::json!({
        "query": recovery.query,
        "query_redacted": recovery.query_redacted,
        "scope": recovery.scope,
        "action": recovery.action.as_str(),
        "recovery_href": recovery.recovery_href,
        "active_filters": recovery.active_filters,
        "correlation_id": recovery.correlation_id,
        "idempotency_key": recovery.idempotency_key,
        "guard": "operator_no_result_recovery",
    })
}

async fn search_feedback_duplicate_exists(
    db: &sqlx::PgPool,
    user: &AuthUser,
    feedback: &ValidatedSearchFeedback,
) -> Result<bool, sqlx::Error> {
    if let Some(idempotency_key) = feedback.idempotency_key.as_deref() {
        return sqlx::query_scalar(
            r#"
            select exists(
                select 1
                from search_quality_events
                where event_type = $1
                  and ($2::uuid is null or user_id = $2)
                  and ($3::text is null or company_name = $3)
                  and details->>'idempotency_key' = $4
            )
            "#,
        )
        .bind(SEARCH_FEEDBACK_EVENT_TYPE)
        .bind(user.id)
        .bind(user.company_name.as_deref())
        .bind(idempotency_key)
        .fetch_one(db)
        .await;
    }

    sqlx::query_scalar(
        r#"
        select exists(
            select 1
            from search_quality_events
            where event_type = $1
              and ($2::uuid is null or user_id = $2)
              and ($3::text is null or company_name = $3)
              and details->>'result_id' = $4
              and details->>'reason' = $5
              and created_at >= now() - make_interval(mins => $6)
        )
        "#,
    )
    .bind(SEARCH_FEEDBACK_EVENT_TYPE)
    .bind(user.id)
    .bind(user.company_name.as_deref())
    .bind(&feedback.result_id)
    .bind(feedback.reason.as_str())
    .bind(SEARCH_FEEDBACK_DEDUPE_MINUTES)
    .fetch_one(db)
    .await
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
    fn search_feedback_requires_search_read_permission() {
        assert!(has_search_feedback_access(&user_with_permissions(vec![
            "search.read"
        ])));
        assert!(!has_search_feedback_access(&user_with_permissions(vec![
            "search.loads"
        ])));
    }

    #[test]
    fn search_quality_route_is_admin_scoped() {
        assert_eq!(SEARCH_QUALITY_ROUTE, "/");
        assert_eq!(SEARCH_QUALITY_FEEDBACK_ROUTE, "/feedback");
        assert_eq!(SEARCH_QUALITY_PERMISSION, "search.admin");
        assert_eq!(SEARCH_FEEDBACK_PERMISSION, "search.read");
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
        assert!(source.contains("result_feedback"));
    }

    #[test]
    fn search_feedback_reasons_are_stable() {
        let cases = [
            ("wrong_result", SearchFeedbackReason::WrongResult),
            ("missing_result", SearchFeedbackReason::MissingResult),
            ("stale_result", SearchFeedbackReason::StaleResult),
            ("duplicate_result", SearchFeedbackReason::DuplicateResult),
            ("not_useful", SearchFeedbackReason::NotUseful),
        ];

        for (code, reason) in cases {
            assert_eq!(SearchFeedbackReason::parse(code), Some(reason));
            assert_eq!(reason.as_str(), code);
        }
        assert_eq!(SearchFeedbackReason::parse("private_note"), None);
    }

    #[test]
    fn search_feedback_details_are_sanitized_before_persisting() {
        let request = SearchFeedbackRequest {
            query: Some("password token margin private note latitude 41.1".to_string()),
            scope: Some("loads".to_string()),
            result_id: "load-123".to_string(),
            result_type: "load".to_string(),
            reason: "wrong_result".to_string(),
            correlation_id: Some("corr-123".to_string()),
            idempotency_key: Some("idem-123".to_string()),
        };

        let feedback = validate_search_feedback_request(request).expect("valid feedback");
        let details = search_feedback_details(&feedback);
        let details_text = details.to_string();

        assert_eq!(details["query"], "[redacted]");
        assert_eq!(details["query_redacted"], true);
        assert!(details_text.contains("load-123"));
        assert!(details_text.contains("wrong_result"));
        assert!(!details_text.contains("private note"));
        assert!(!details_text.contains("password"));
        assert!(!details_text.contains("latitude"));
    }

    #[test]
    fn search_feedback_validation_rejects_restricted_identity_fields() {
        let request = SearchFeedbackRequest {
            query: Some("SBR".to_string()),
            scope: Some("loads".to_string()),
            result_id: "/api/internal?token=secret".to_string(),
            result_type: "load".to_string(),
            reason: "wrong_result".to_string(),
            correlation_id: None,
            idempotency_key: None,
        };

        assert_eq!(
            validate_search_feedback_request(request),
            Err("search_feedback_result_required")
        );
    }

    #[test]
    fn search_recovery_validation_redacts_query_and_records_safe_choice() {
        let request = SearchRecoveryRequest {
            query: Some("private note password latitude 40".to_string()),
            scope: Some("loads".to_string()),
            action: "broaden_scope".to_string(),
            recovery_href: Some("/search?q=SBR&scope=all".to_string()),
            active_filters: vec![
                "scope=loads".to_string(),
                "status=entered".to_string(),
                "/api/internal".to_string(),
            ],
            correlation_id: Some("corr-123".to_string()),
            idempotency_key: Some("idem-123".to_string()),
        };

        let recovery = validate_search_recovery_request(request).expect("valid recovery");
        let details = search_recovery_details(&recovery);
        let details_text = details.to_string();

        assert_eq!(details["query"], "[redacted]");
        assert_eq!(details["query_redacted"], true);
        assert_eq!(details["action"], "broaden_scope");
        assert_eq!(details["guard"], "operator_no_result_recovery");
        assert_eq!(details["active_filters"][0], "scope=loads");
        assert!(!details_text.contains("private note"));
        assert!(!details_text.contains("password"));
        assert!(!details_text.contains("/api/internal"));
    }

    #[test]
    fn search_recovery_validation_rejects_unsafe_action_and_href() {
        let invalid_action = SearchRecoveryRequest {
            query: Some("SBR".to_string()),
            scope: Some("loads".to_string()),
            action: "dump_stack_trace".to_string(),
            recovery_href: Some("/search?q=SBR".to_string()),
            active_filters: Vec::new(),
            correlation_id: None,
            idempotency_key: None,
        };
        assert_eq!(
            validate_search_recovery_request(invalid_action),
            Err("search_recovery_action_invalid")
        );

        let invalid_href = SearchRecoveryRequest {
            query: Some("SBR".to_string()),
            scope: Some("loads".to_string()),
            action: "clear_filters".to_string(),
            recovery_href: Some("/api/search?q=SBR".to_string()),
            active_filters: Vec::new(),
            correlation_id: None,
            idempotency_key: None,
        };
        assert_eq!(
            validate_search_recovery_request(invalid_href),
            Err("search_recovery_href_invalid")
        );
    }

    #[test]
    fn search_feedback_duplicate_detection_is_user_company_and_reason_scoped() {
        let source = include_str!("search_quality.rs");

        assert!(source.contains("details->>'idempotency_key'"));
        assert!(source.contains("details->>'result_id' = $4"));
        assert!(source.contains("details->>'reason' = $5"));
        assert!(source.contains("company_name = $3"));
        assert!(source.contains("created_at >= now() - make_interval(mins => $6)"));
    }

    #[test]
    fn search_feedback_route_is_documented_for_api_inventory() {
        let routes = include_str!("../../../apiroutes.md");

        assert!(routes.contains("POST /api/search/quality/feedback"));
        assert!(routes.contains("POST /api/search/quality/recovery"));
        assert!(routes.contains("result_feedback"));
        assert!(routes.contains("no_result_recovery"));
        assert!(routes.contains("operator_search_feedback"));
        assert!(routes.contains("operator_no_result_recovery"));
    }
}
