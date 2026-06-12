use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
use tokio::time::timeout;
use tracing::{error, info, info_span, Instrument};

use crate::{
    api::{
        auth::api_error_with_correlation,
        auth::{require_user, AuthUser},
        search_quality::{write_search_quality_event, SearchQualityEvent},
        search_types::{SearchResponse, SearchResult, SearchScope, SearchWarning},
    },
    middleware::rate_limit::RateLimitTier,
    search::{
        audit::{audit_filters, correlation_id_for_request, write_search_audit, SearchAuditEvent},
        providers::registered_providers,
        query::{SearchQueryInput, SearchQuerySpec, SearchSort},
    },
    state::AppState,
};

const SEARCH_PROVIDER_TIMEOUT: Duration = Duration::from_millis(2_500);
const SLOW_PROVIDER_THRESHOLD_MS: u128 = 1_500;
const EXPORT_MAX_ROWS: usize = 1_000;

pub fn search_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(search))
        .route("/export", get(export_search))
        .route("/open", post(record_open_result))
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub scope: Option<String>,
    pub format: Option<String>,
    pub status: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub limit: Option<String>,
    pub cursor: Option<String>,
    pub sort: Option<String>,
    pub selected_ids: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenResultAuditRequest {
    result_type: String,
    record_id: String,
    source: Option<String>,
    href: Option<String>,
}

#[derive(Debug, Serialize)]
struct OpenResultAuditResponse {
    status: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SearchExportFormat {
    Csv,
    Excel,
}

impl SearchExportFormat {
    fn from_query(query: &SearchQuery) -> Self {
        match query
            .format
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "xls" | "xlsx" | "excel" => Self::Excel,
            _ => Self::Csv,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Excel => "excel",
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Excel => "xls",
        }
    }

    fn content_type(self) -> &'static str {
        match self {
            Self::Csv => "text/csv; charset=utf-8",
            Self::Excel => "application/vnd.ms-excel; charset=utf-8",
        }
    }
}

async fn search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Response {
    let requested_scope = SearchScope::from_raw(query.scope.as_deref());
    let filter_names = observable_filter_names(&query);
    let correlation_id = correlation_id_for_request(&headers);
    let span = info_span!(
        "search.request",
        correlation_id = correlation_id.as_str(),
        scope = scope_label(requested_scope),
        filters = ?filter_names,
        has_query = query.q.as_deref().is_some_and(|value| !value.trim().is_empty())
    );

    search_inner(state, headers, query, requested_scope, correlation_id)
        .instrument(span)
        .await
}

async fn search_inner(
    state: AppState,
    headers: HeaderMap,
    query: SearchQuery,
    requested_scope: SearchScope,
    correlation_id: String,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => {
            if !state
                .search_rate_limiter
                .check_ip(&search_client_ip(&headers))
            {
                record_rate_limit_quality_event(
                    &state,
                    None,
                    None,
                    requested_scope,
                    "search",
                    "ip_search",
                    started,
                )
                .await;
                audit_rejected_search(
                    &state,
                    None,
                    &query,
                    requested_scope,
                    started,
                    &correlation_id,
                )
                .await;
                return rate_limited(Some(&correlation_id));
            }
            audit_rejected_search(
                &state,
                None,
                &query,
                requested_scope,
                started,
                &correlation_id,
            )
            .await;
            return response;
        }
    };

    if !check_user_and_company_rate_limit(&state, &user, RateLimitTier::Search) {
        record_rate_limit_quality_event(
            &state,
            Some(user.id),
            user.company_name.as_deref(),
            requested_scope,
            "search",
            "search",
            started,
        )
        .await;
        audit_rejected_search(
            &state,
            Some(&user),
            &query,
            requested_scope,
            started,
            &correlation_id,
        )
        .await;
        return rate_limited(Some(&correlation_id));
    }

    let scope = requested_scope;
    if let Err(response) = authorize_search_scope(&user, scope, Some(&correlation_id)) {
        audit_rejected_search(&state, Some(&user), &query, scope, started, &correlation_id).await;
        return response;
    }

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
        Err(error) => {
            audit_rejected_search(&state, Some(&user), &query, scope, started, &correlation_id)
                .await;
            return api_error_with_correlation(
                StatusCode::BAD_REQUEST,
                error.code,
                Some(&correlation_id),
            );
        }
    }) else {
        info!(
            scope = scope_label(scope),
            filters = ?observable_filter_names(&query),
            total_result_count = 0usize,
            duration_ms = started.elapsed().as_millis(),
            "search response assembled"
        );
        audit_successful_search(&state, &user, &query, scope, 0, started, &correlation_id).await;
        return Json(SearchResponse::empty()).into_response();
    };
    let mut query_spec = query_spec.for_company(user.company_name.as_deref());

    if let Err(error_code) = validate_search_performance_guards(scope, &query_spec) {
        audit_rejected_search(&state, Some(&user), &query, scope, started, &correlation_id).await;
        return api_error_with_correlation(
            StatusCode::BAD_REQUEST,
            error_code,
            Some(&correlation_id),
        );
    }

    let Some(db) = &state.db else {
        error!(
            correlation_id = correlation_id.as_str(),
            scope = scope_label(scope),
            filters = ?observable_filter_names(&query),
            "search database is not configured"
        );
        return api_error_with_correlation(
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
            Some(&correlation_id),
        );
    };

    query_spec.cursor = 0;
    query_spec.limit = EXPORT_MAX_ROWS;

    let collection = match collect_search_results(
        db,
        &state,
        &user,
        scope,
        &query,
        &query_spec,
        &correlation_id,
    )
    .await
    {
        Ok(collection) => collection,
        Err(response) => {
            audit_rejected_search(&state, Some(&user), &query, scope, started, &correlation_id)
                .await;
            return response;
        }
    };
    let mut results = collection.results;
    let warnings = collection.warnings;

    sort_results(&mut results, query_spec.sort);
    let response_started = Instant::now();
    let response = async {
        paginate_results(results, query_spec.cursor, query_spec.limit).with_warnings(warnings)
    }
    .instrument(info_span!(
        "search.response_assembly",
        correlation_id = correlation_id.as_str(),
        scope = scope_label(scope)
    ))
    .await;
    info!(
        correlation_id = correlation_id.as_str(),
        scope = scope_label(scope),
        filters = ?observable_filter_names(&query),
        total_result_count = response.results.len(),
        duration_ms = started.elapsed().as_millis(),
        response_assembly_ms = response_started.elapsed().as_millis(),
        "search response assembled"
    );
    audit_successful_search(
        &state,
        &user,
        &query,
        scope,
        response.results.len(),
        started,
        &correlation_id,
    )
    .await;

    Json(response).into_response()
}

async fn export_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Response {
    let started = Instant::now();
    let requested_scope = SearchScope::from_raw(query.scope.as_deref());
    let correlation_id = correlation_id_for_request(&headers);
    let export_format = SearchExportFormat::from_query(&query);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => {
            audit_rejected_export(
                &state,
                None,
                &query,
                requested_scope,
                started,
                &correlation_id,
            )
            .await;
            return response;
        }
    };

    if !check_user_and_company_rate_limit(&state, &user, RateLimitTier::Export) {
        record_rate_limit_quality_event(
            &state,
            Some(user.id),
            user.company_name.as_deref(),
            requested_scope,
            "search_export",
            "export",
            started,
        )
        .await;
        audit_rejected_export(
            &state,
            Some(&user),
            &query,
            requested_scope,
            started,
            &correlation_id,
        )
        .await;
        return rate_limited(Some(&correlation_id));
    }

    let scope = requested_scope;
    if let Err(response) = authorize_search_scope(&user, scope, Some(&correlation_id)) {
        audit_rejected_export(&state, Some(&user), &query, scope, started, &correlation_id).await;
        return response;
    }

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
        Err(error) => {
            audit_rejected_export(&state, Some(&user), &query, scope, started, &correlation_id)
                .await;
            return api_error_with_correlation(
                StatusCode::BAD_REQUEST,
                error.code,
                Some(&correlation_id),
            );
        }
    }) else {
        audit_successful_export(
            &state,
            &user,
            &query,
            scope,
            export_format,
            0,
            &[],
            started,
            &correlation_id,
        )
        .await;
        let generated_at = chrono::Utc::now().to_rfc3339();
        return export_response(Vec::new(), scope, &query, export_format, &generated_at);
    };
    let query_spec = query_spec.for_company(user.company_name.as_deref());

    if let Err(error_code) = validate_search_performance_guards(scope, &query_spec) {
        audit_rejected_export(&state, Some(&user), &query, scope, started, &correlation_id).await;
        return api_error_with_correlation(
            StatusCode::BAD_REQUEST,
            error_code,
            Some(&correlation_id),
        );
    }

    let Some(db) = &state.db else {
        return api_error_with_correlation(
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
            Some(&correlation_id),
        );
    };

    let collection = match collect_search_results(
        db,
        &state,
        &user,
        scope,
        &query,
        &query_spec,
        &correlation_id,
    )
    .await
    {
        Ok(collection) => collection,
        Err(response) => {
            audit_rejected_export(&state, Some(&user), &query, scope, started, &correlation_id)
                .await;
            return response;
        }
    };
    let mut results = collection.results;
    let selected_ids = selected_record_ids(&query);
    if !selected_ids.is_empty() {
        let selected = selected_ids
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        results.retain(|result| selected.contains(result.id.as_str()));
    }

    sort_results(&mut results, query_spec.sort);
    let response = paginate_results(results, 0, EXPORT_MAX_ROWS);
    let result_count = response.results.len();
    let result_types = export_result_types(&response.results);
    audit_successful_export(
        &state,
        &user,
        &query,
        scope,
        export_format,
        result_count,
        &result_types,
        started,
        &correlation_id,
    )
    .await;

    let generated_at = chrono::Utc::now().to_rfc3339();
    export_response(
        response.results,
        scope,
        &query,
        export_format,
        &generated_at,
    )
}

async fn record_open_result(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<OpenResultAuditRequest>,
) -> Response {
    let started = Instant::now();
    let correlation_id = correlation_id_for_request(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error_with_correlation(
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
            Some(&correlation_id),
        );
    };

    let event = SearchAuditEvent::new(
        Some(user.id),
        None,
        "open_result",
        audit_filters(&[("href", request.href.as_deref())]),
        1,
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route("POST /api/search/open")
    .with_operation("open_result")
    .with_record(Some(&request.result_type), Some(&request.record_id))
    .with_source(request.source.as_deref().unwrap_or("saber_tms"))
    .with_correlation_id(Some(&correlation_id));

    let _ = write_search_audit(db, event).await;

    Json(OpenResultAuditResponse { status: "recorded" }).into_response()
}

async fn collect_search_results(
    db: &sqlx::PgPool,
    state: &AppState,
    user: &AuthUser,
    scope: SearchScope,
    query: &SearchQuery,
    query_spec: &SearchQuerySpec,
    correlation_id: &str,
) -> Result<SearchCollection, Response> {
    let mut results = Vec::new();
    let mut warnings = Vec::new();

    for provider in registered_providers() {
        let _provider_scope = provider.scope();
        if !provider.includes_scope(scope) || !has_permission(user, provider.permission()) {
            continue;
        }

        let provider_started = Instant::now();
        let provider_span = info_span!(
            "search.provider",
            correlation_id,
            provider = provider.name(),
            scope = scope_label(scope),
            provider_scope = scope_label(provider.scope())
        );
        let provider_results = timeout(
            SEARCH_PROVIDER_TIMEOUT,
            provider.search(db, query_spec).instrument(provider_span),
        )
        .await;
        let provider_results = match provider_results {
            Ok(Ok(provider_results)) => provider_results,
            Ok(Err(_)) => {
                let event = provider_failure_event(
                    Some(user.id),
                    user.company_name.as_deref(),
                    scope,
                    provider.name(),
                    "search_provider_failed",
                    provider_started.elapsed().as_millis(),
                    "provider_failed",
                );
                let _ = write_search_quality_event(db, event).await;
                error!(
                    correlation_id,
                    provider = provider.name(),
                    scope = scope_label(scope),
                    filters = ?observable_filter_names(query),
                    duration_ms = provider_started.elapsed().as_millis(),
                    "search provider database query failed"
                );
                return Err(api_error_with_correlation(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "search_provider_failed",
                    Some(correlation_id),
                ));
            }
            Err(_) => {
                let duration_ms = provider_started.elapsed().as_millis();
                let event = slow_provider_event(
                    Some(user.id),
                    user.company_name.as_deref(),
                    scope,
                    provider.name(),
                    duration_ms,
                    "provider_timeout",
                );
                let _ = write_search_quality_event(db, event).await;
                error!(
                    correlation_id,
                    provider = provider.name(),
                    scope = scope_label(scope),
                    filters = ?observable_filter_names(query),
                    duration_ms,
                    "search provider timed out"
                );
                return Err(api_error_with_correlation(
                    StatusCode::GATEWAY_TIMEOUT,
                    "search_provider_timeout",
                    Some(correlation_id),
                ));
            }
        };
        let duration_ms = provider_started.elapsed().as_millis();
        if duration_ms >= SLOW_PROVIDER_THRESHOLD_MS {
            let event = slow_provider_event(
                Some(user.id),
                user.company_name.as_deref(),
                scope,
                provider.name(),
                duration_ms,
                "slow_provider",
            );
            let _ = write_search_quality_event(db, event).await;
        }
        info!(
            correlation_id,
            provider = provider.name(),
            scope = scope_label(scope),
            duration_ms,
            result_count = provider_results.len(),
            "search provider completed"
        );

        results.extend(provider_results.into_iter().map(|mut result| {
            filter_result_actions(user, &mut result);
            result
        }));
    }

    if should_search_remote_loadboard(scope, user, query_spec) {
        if !check_user_and_company_rate_limit(state, user, RateLimitTier::RemoteStloads) {
            record_rate_limit_quality_event(
                state,
                Some(user.id),
                user.company_name.as_deref(),
                scope,
                "stloads",
                "remote_stloads",
                Instant::now(),
            )
            .await;
            warnings.push(remote_loadboard_warning("rate_limited", 0));
            return Ok(SearchCollection { results, warnings });
        }

        let provider_started = Instant::now();
        let remote_results = state
            .loadboard_client
            .search_with_correlation(&query_spec.term, query_spec.limit, Some(correlation_id))
            .instrument(info_span!(
                "search.provider",
                correlation_id,
                provider = "remote_loadboard",
                scope = scope_label(scope),
                provider_scope = "loadboard"
            ))
            .await;
        match remote_results {
            Ok(outcome) => {
                info!(
                    correlation_id,
                    provider = "remote_loadboard",
                    scope = scope_label(scope),
                    duration_ms = provider_started.elapsed().as_millis(),
                    result_count = outcome.results.len(),
                    skipped_result_count = outcome.skipped_results,
                    retries = outcome.retries,
                    "search provider completed"
                );
                if outcome.skipped_results > 0 {
                    warnings.push(remote_loadboard_warning("partial", outcome.skipped_results));
                }
                results.extend(outcome.results.into_iter().map(|mut result| {
                    filter_result_actions(user, &mut result);
                    result
                }));
            }
            Err(error) => {
                let event = remote_loadboard_failure_event(
                    Some(user.id),
                    user.company_name.as_deref(),
                    scope,
                    &format!("{error:?}"),
                    provider_started.elapsed().as_millis(),
                );
                let _ = write_search_quality_event(db, event).await;
                error!(
                    correlation_id,
                    provider = "remote_loadboard",
                    scope = scope_label(scope),
                    filters = ?observable_filter_names(query),
                    duration_ms = provider_started.elapsed().as_millis(),
                    error = ?error,
                    "remote loadboard search failed"
                );
                warnings.push(remote_loadboard_warning("unavailable", 0));
            }
        }
    }

    Ok(SearchCollection { results, warnings })
}

struct SearchCollection {
    results: Vec<SearchResult>,
    warnings: Vec<SearchWarning>,
}

async fn audit_successful_search(
    state: &AppState,
    user: &AuthUser,
    query: &SearchQuery,
    scope: SearchScope,
    result_count: usize,
    started: Instant,
    correlation_id: &str,
) {
    let Some(db) = &state.db else {
        return;
    };

    let event = SearchAuditEvent::new(
        Some(user.id),
        query.q.as_deref(),
        scope_label(scope),
        audit_filters_for_query(query),
        result_count,
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route("GET /api/search")
    .with_operation("search")
    .with_source("saber_tms")
    .with_correlation_id(Some(correlation_id));

    let _ = write_search_audit(db, event).await;
}

async fn audit_rejected_search(
    state: &AppState,
    user: Option<&AuthUser>,
    query: &SearchQuery,
    scope: SearchScope,
    started: Instant,
    correlation_id: &str,
) {
    let Some(db) = &state.db else {
        return;
    };

    let event = SearchAuditEvent::rejected(
        user.map(|user| user.id),
        query.q.as_deref(),
        scope_label(scope),
        audit_filters_for_query(query),
        started.elapsed().as_millis(),
    )
    .for_company(user.and_then(|user| user.company_name.as_deref()))
    .with_route("GET /api/search")
    .with_operation("search")
    .with_source("saber_tms")
    .with_correlation_id(Some(correlation_id));

    let _ = write_search_audit(db, event).await;
}

async fn audit_successful_export(
    state: &AppState,
    user: &AuthUser,
    query: &SearchQuery,
    scope: SearchScope,
    format: SearchExportFormat,
    result_count: usize,
    result_types: &[String],
    started: Instant,
    correlation_id: &str,
) {
    let Some(db) = &state.db else {
        return;
    };

    let event = SearchAuditEvent::new(
        Some(user.id),
        query.q.as_deref(),
        &format!("export:{}", scope_label(scope)),
        audit_filters_for_export(query, scope, format, result_types),
        result_count,
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route("GET /api/search/export")
    .with_operation("export")
    .with_source("saber_tms")
    .with_correlation_id(Some(correlation_id));

    let _ = write_search_audit(db, event).await;
}

async fn audit_rejected_export(
    state: &AppState,
    user: Option<&AuthUser>,
    query: &SearchQuery,
    scope: SearchScope,
    started: Instant,
    correlation_id: &str,
) {
    let Some(db) = &state.db else {
        return;
    };

    let event = SearchAuditEvent::rejected(
        user.map(|user| user.id),
        query.q.as_deref(),
        &format!("export:{}", scope_label(scope)),
        audit_filters_for_export(query, scope, SearchExportFormat::from_query(query), &[]),
        started.elapsed().as_millis(),
    )
    .for_company(user.and_then(|user| user.company_name.as_deref()))
    .with_route("GET /api/search/export")
    .with_operation("export")
    .with_source("saber_tms")
    .with_correlation_id(Some(correlation_id));

    let _ = write_search_audit(db, event).await;
}

fn audit_filters_for_export(
    query: &SearchQuery,
    scope: SearchScope,
    format: SearchExportFormat,
    result_types: &[String],
) -> serde_json::Value {
    let mut filters = audit_filters_for_query(query);
    if let Some(filters) = filters.as_object_mut() {
        filters.insert(
            "operation".to_string(),
            serde_json::Value::String("export".to_string()),
        );
        filters.insert(
            "scope".to_string(),
            serde_json::Value::String(scope_label(scope).to_string()),
        );
        filters.insert(
            "format".to_string(),
            serde_json::Value::String(format.label().to_string()),
        );
        filters.insert(
            "max_rows".to_string(),
            serde_json::Value::Number(serde_json::Number::from(EXPORT_MAX_ROWS)),
        );
        let selected_ids = selected_record_ids(query);
        if !selected_ids.is_empty() {
            filters.insert(
                "selected_count".to_string(),
                serde_json::Value::Number(serde_json::Number::from(selected_ids.len())),
            );
            filters.insert("selected_ids".to_string(), serde_json::json!(selected_ids));
        }
        if !result_types.is_empty() {
            filters.insert("result_types".to_string(), serde_json::json!(result_types));
        }
    }
    filters
}

fn selected_record_ids(query: &SearchQuery) -> Vec<String> {
    query
        .selected_ids
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .take(EXPORT_MAX_ROWS)
        .map(str::to_string)
        .collect()
}

fn audit_filters_for_query(query: &SearchQuery) -> serde_json::Value {
    audit_filters(&[
        ("status", query.status.as_deref()),
        ("date_from", query.date_from.as_deref()),
        ("date_to", query.date_to.as_deref()),
        ("limit", query.limit.as_deref()),
        ("cursor", query.cursor.as_deref()),
        ("sort", query.sort.as_deref()),
    ])
}

fn observable_filter_names(query: &SearchQuery) -> Vec<&'static str> {
    [
        ("status", query.status.as_deref()),
        ("date_from", query.date_from.as_deref()),
        ("date_to", query.date_to.as_deref()),
        ("limit", query.limit.as_deref()),
        ("cursor", query.cursor.as_deref()),
        ("sort", query.sort.as_deref()),
    ]
    .into_iter()
    .filter_map(|(name, value)| {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|_| name)
    })
    .collect()
}

fn scope_label(scope: SearchScope) -> &'static str {
    match scope {
        SearchScope::All => "all",
        SearchScope::Loads => "loads",
        SearchScope::Events => "events",
        SearchScope::Customers => "customers",
        SearchScope::Carriers => "carriers",
        SearchScope::Locations => "locations",
        SearchScope::Contacts => "contacts",
        SearchScope::Documents => "documents",
        SearchScope::Messages => "messages",
        SearchScope::Invoices => "invoices",
        SearchScope::Tasks => "tasks",
        SearchScope::Loadboard => "loadboard",
        SearchScope::Network => "network",
        SearchScope::Tracking => "tracking",
        SearchScope::Tenders => "tenders",
        SearchScope::DocumentTemplates => "document_templates",
        SearchScope::Shippers => "shippers",
        SearchScope::Assets => "assets",
        SearchScope::LtlOrders => "ltl_orders",
    }
}

fn has_search_access(user: &AuthUser) -> bool {
    has_permission(user, "search.read")
}

fn should_search_remote_loadboard(
    scope: SearchScope,
    user: &AuthUser,
    query_spec: &SearchQuerySpec,
) -> bool {
    matches!(scope, SearchScope::All | SearchScope::Loadboard)
        && !query_spec.term.trim().is_empty()
        && has_permission(user, "search.loads")
}

fn validate_search_performance_guards(
    scope: SearchScope,
    query_spec: &SearchQuerySpec,
) -> Result<(), &'static str> {
    if scope == SearchScope::All && query_spec.term.is_empty() {
        return Err("broad_query_requires_scope");
    }

    Ok(())
}

fn remote_loadboard_failure_event(
    user_id: Option<uuid::Uuid>,
    company_name: Option<&str>,
    scope: SearchScope,
    error: &str,
    duration_ms: u128,
) -> SearchQualityEvent {
    SearchQualityEvent {
        user_id,
        company_name: normalize_company_name(company_name),
        event_type: "remote_provider_failed".to_string(),
        scope: scope_label(scope).to_string(),
        provider: "stloads".to_string(),
        details: audit_filters(&[("error", Some(error))]),
        duration_ms: duration_ms.min(i32::MAX as u128) as i32,
    }
}

fn remote_loadboard_warning(kind: &str, skipped_results: usize) -> SearchWarning {
    let (code, message) = match kind {
        "partial" => (
            "stloads_partial_results",
            format!(
                "STLoads returned partial results; {skipped_results} remote records were skipped."
            ),
        ),
        "rate_limited" => (
            "stloads_rate_limited",
            "STLoads lookup is temporarily limited; showing Saber TMS results only.".to_string(),
        ),
        _ => (
            "stloads_unavailable",
            "STLoads is unavailable; showing Saber TMS results only.".to_string(),
        ),
    };

    SearchWarning {
        code: code.to_string(),
        source: "stloads".to_string(),
        message,
    }
}

fn slow_provider_event(
    user_id: Option<uuid::Uuid>,
    company_name: Option<&str>,
    scope: SearchScope,
    provider: &str,
    duration_ms: u128,
    event_type: &str,
) -> SearchQualityEvent {
    SearchQualityEvent {
        user_id,
        company_name: normalize_company_name(company_name),
        event_type: event_type.to_string(),
        scope: scope_label(scope).to_string(),
        provider: provider.to_string(),
        details: serde_json::json!({
            "guard": "query_performance"
        }),
        duration_ms: duration_ms.min(i32::MAX as u128) as i32,
    }
}

fn provider_failure_event(
    user_id: Option<uuid::Uuid>,
    company_name: Option<&str>,
    scope: SearchScope,
    provider: &str,
    error: &str,
    duration_ms: u128,
    event_type: &str,
) -> SearchQualityEvent {
    SearchQualityEvent {
        user_id,
        company_name: normalize_company_name(company_name),
        event_type: event_type.to_string(),
        scope: scope_label(scope).to_string(),
        provider: provider.to_string(),
        details: audit_filters(&[("error", Some(error))]),
        duration_ms: duration_ms.min(i32::MAX as u128) as i32,
    }
}

async fn record_rate_limit_quality_event(
    state: &AppState,
    user_id: Option<uuid::Uuid>,
    company_name: Option<&str>,
    scope: SearchScope,
    provider: &str,
    tier: &str,
    started: Instant,
) {
    let Some(db) = &state.db else {
        return;
    };

    let event = SearchQualityEvent {
        user_id,
        company_name: normalize_company_name(company_name),
        event_type: "rate_limited".to_string(),
        scope: scope_label(scope).to_string(),
        provider: provider.to_string(),
        details: audit_filters(&[("tier", Some(tier))]),
        duration_ms: started.elapsed().as_millis().min(i32::MAX as u128) as i32,
    };
    let _ = write_search_quality_event(db, event).await;
}

fn normalize_company_name(company_name: Option<&str>) -> Option<String> {
    company_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn rate_limited(correlation_id: Option<&str>) -> Response {
    api_error_with_correlation(
        StatusCode::TOO_MANY_REQUESTS,
        "rate_limited",
        correlation_id,
    )
}

fn check_user_and_company_rate_limit(
    state: &AppState,
    user: &AuthUser,
    tier: RateLimitTier,
) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref())
}

fn search_client_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|value| value.to_str().ok())
                .map(str::trim)
                .filter(|value| !value.is_empty())
        })
        .unwrap_or("unknown")
        .to_string()
}

fn authorize_search_scope(
    user: &AuthUser,
    scope: SearchScope,
    correlation_id: Option<&str>,
) -> Result<(), Response> {
    if !has_search_access(user) {
        return Err(api_error_with_correlation(
            StatusCode::FORBIDDEN,
            "forbidden",
            correlation_id,
        ));
    }

    let allowed = match scope {
        SearchScope::All => true,
        SearchScope::Loads
        | SearchScope::Tracking
        | SearchScope::Tenders
        | SearchScope::LtlOrders => has_permission(user, "search.loads"),
        SearchScope::Events => has_permission(user, "search.admin"),
        SearchScope::Customers
        | SearchScope::Carriers
        | SearchScope::Locations
        | SearchScope::Contacts
        | SearchScope::Shippers
        | SearchScope::Assets
        | SearchScope::Network => has_permission(user, "search.network"),
        SearchScope::Documents | SearchScope::Messages | SearchScope::DocumentTemplates => {
            has_permission(user, "search.documents")
        }
        SearchScope::Invoices => has_permission(user, "search.accounting"),
        SearchScope::Tasks => true,
        SearchScope::Loadboard => has_permission(user, "search.loads"),
    };

    allowed.then_some(()).ok_or_else(|| {
        api_error_with_correlation(StatusCode::FORBIDDEN, "forbidden", correlation_id)
    })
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

    SearchResponse::new(page, has_more.then(|| next_offset.to_string()))
}

fn export_response(
    results: Vec<SearchResult>,
    scope: SearchScope,
    query: &SearchQuery,
    format: SearchExportFormat,
    generated_at: &str,
) -> Response {
    let filename = export_filename(scope, query, format, generated_at);
    let body = export_body(&results, scope, query, format, generated_at);
    let disposition = format!(
        "attachment; filename=\"{}\"",
        safe_export_filename(filename)
    );

    (
        [
            (header::CONTENT_TYPE, format.content_type()),
            (header::CONTENT_DISPOSITION, disposition.as_str()),
        ],
        body,
    )
        .into_response()
}

fn export_body(
    results: &[SearchResult],
    scope: SearchScope,
    query: &SearchQuery,
    format: SearchExportFormat,
    generated_at: &str,
) -> String {
    let delimiter = match format {
        SearchExportFormat::Csv => ",",
        SearchExportFormat::Excel => "\t",
    };
    let cell = |value: &str| match format {
        SearchExportFormat::Csv => csv_cell(value),
        SearchExportFormat::Excel => excel_cell(value),
    };

    let mut body = String::new();
    let selected_ids = selected_record_ids(query).join(" ");
    let filters = export_filter_summary(query);
    let metadata_rows = [
        vec!["Saber TMS Search Export".to_string()],
        vec!["Generated At".to_string(), generated_at.to_string()],
        vec!["Scope".to_string(), scope_label(scope).to_string()],
        vec!["Filters".to_string(), filters],
        vec!["Selected IDs".to_string(), selected_ids],
        Vec::new(),
        export_headers()
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>(),
    ];

    for row in metadata_rows {
        body.push_str(
            &row.iter()
                .map(|value| cell(value))
                .collect::<Vec<_>>()
                .join(delimiter),
        );
        body.push('\n');
    }

    for result in results {
        let row = export_row(result);
        body.push_str(
            &row.iter()
                .map(|value| cell(value))
                .collect::<Vec<_>>()
                .join(delimiter),
        );
        body.push('\n');
    }

    body
}

fn export_headers() -> Vec<&'static str> {
    vec![
        "Record ID",
        "Result Type",
        "Source",
        "Title",
        "Status",
        "Reference",
        "Updated At",
        "Summary",
        "Link",
    ]
}

fn export_row(result: &SearchResult) -> Vec<String> {
    vec![
        safe_export_text(&result.id),
        result_type_label(result.result_type).to_string(),
        result_source_label(result.source).to_string(),
        safe_export_text(&result.title),
        safe_export_text(&result.status),
        safe_export_text(&result.reference),
        result.updated.to_rfc3339(),
        safe_export_text(&result.summary),
        safe_export_link(&result.href),
    ]
}

fn export_filename(
    scope: SearchScope,
    query: &SearchQuery,
    format: SearchExportFormat,
    generated_at: &str,
) -> String {
    let mut parts = vec!["saber-search".to_string(), scope_label(scope).to_string()];

    if let Some(status) = query
        .status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(status.to_string());
    }

    match (
        query
            .date_from
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty()),
        query
            .date_to
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty()),
    ) {
        (Some(from), Some(to)) => parts.push(format!("{from}-to-{to}")),
        (Some(from), None) => parts.push(format!("from-{from}")),
        (None, Some(to)) => parts.push(format!("to-{to}")),
        (None, None) => {}
    }

    parts.push(generated_at.to_string());

    format!("{}.{}", parts.join("-"), format.extension())
}

fn safe_export_filename(filename: impl AsRef<str>) -> String {
    let filename = filename.as_ref();
    let mut safe = filename
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();

    while safe.contains("--") {
        safe = safe.replace("--", "-");
    }

    let safe = safe.trim_matches('-').to_string();
    let valid_extension = (safe.ends_with(".csv") && safe.len() > ".csv".len())
        || (safe.ends_with(".xls") && safe.len() > ".xls".len());
    if valid_extension {
        safe
    } else {
        "saber-search-export.csv".to_string()
    }
}

fn export_filter_summary(query: &SearchQuery) -> String {
    let mut filters = Vec::new();
    if let Some(value) = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        filters.push(format!("Query {value}"));
    }
    for (label, value) in [
        ("Status", query.status.as_deref()),
        ("Date From", query.date_from.as_deref()),
        ("Date To", query.date_to.as_deref()),
        ("Sort", query.sort.as_deref()),
    ] {
        if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
            filters.push(format!("{label} {value}"));
        }
    }

    if filters.is_empty() {
        "None".to_string()
    } else {
        filters.join(" | ")
    }
}

fn export_result_types(results: &[SearchResult]) -> Vec<String> {
    let mut result_types = results
        .iter()
        .map(|result| result_type_label(result.result_type).to_string())
        .collect::<Vec<_>>();
    result_types.sort();
    result_types.dedup();
    result_types
}

fn result_type_label(result_type: crate::api::search_types::SearchResultType) -> &'static str {
    match result_type {
        crate::api::search_types::SearchResultType::Load => "load",
        crate::api::search_types::SearchResultType::Event => "event",
        crate::api::search_types::SearchResultType::Customer => "customer",
        crate::api::search_types::SearchResultType::Carrier => "carrier",
        crate::api::search_types::SearchResultType::Location => "location",
        crate::api::search_types::SearchResultType::Contact => "contact",
        crate::api::search_types::SearchResultType::Document => "document",
        crate::api::search_types::SearchResultType::Message => "message",
        crate::api::search_types::SearchResultType::Invoice => "invoice",
        crate::api::search_types::SearchResultType::Task => "task",
        crate::api::search_types::SearchResultType::LoadboardPost => "loadboard_post",
        crate::api::search_types::SearchResultType::Tracking => "tracking",
        crate::api::search_types::SearchResultType::Tender => "tender",
        crate::api::search_types::SearchResultType::DocumentTemplate => "document_template",
        crate::api::search_types::SearchResultType::Shipper => "shipper",
        crate::api::search_types::SearchResultType::Asset => "asset",
        crate::api::search_types::SearchResultType::LtlOrder => "ltl_order",
    }
}

fn result_source_label(source: crate::api::search_types::SearchResultSource) -> &'static str {
    match source {
        crate::api::search_types::SearchResultSource::SaberTms => "saber_tms",
        crate::api::search_types::SearchResultSource::Stloads => "stloads",
        crate::api::search_types::SearchResultSource::Merged => "merged",
    }
}

fn csv_cell(value: &str) -> String {
    let normalized = spreadsheet_safe_value(value)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    if normalized.contains(',') || normalized.contains('"') || normalized.contains('\n') {
        format!("\"{}\"", normalized.replace('"', "\"\""))
    } else {
        normalized
    }
}

fn excel_cell(value: &str) -> String {
    spreadsheet_safe_value(value)
        .replace("\r\n", " ")
        .replace(['\r', '\n', '\t'], " ")
}

fn spreadsheet_safe_value(value: &str) -> String {
    let value = value.trim();
    if value.starts_with(['=', '+', '-', '@']) {
        format!("'{value}")
    } else {
        value.to_string()
    }
}

fn safe_export_text(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        return String::new();
    }
    if export_text_is_restricted(value) {
        "Restricted".to_string()
    } else {
        value.chars().take(240).collect()
    }
}

fn safe_export_link(value: &str) -> String {
    let value = value.trim();
    if value.starts_with("/api/") || export_text_is_restricted(value) {
        "Restricted".to_string()
    } else {
        value.to_string()
    }
}

fn export_text_is_restricted(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    [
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
        "precise coordinate",
        "latitude",
        "longitude",
        "raw payload",
        "provider payload",
        "tenant_id",
        "company_id",
        "claim_amount",
    ]
    .iter()
    .any(|term| lower.contains(term))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::search_types::{SearchResultSource, SearchResultType},
        config::AppConfig,
        middleware::rate_limit::RateLimiter,
        search::providers::registered_providers,
    };
    use axum::body::to_bytes;
    use std::net::SocketAddr;
    use std::time::Duration;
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
            ("tracking", SearchScope::Tracking),
            ("tenders", SearchScope::Tenders),
            ("edi-tenders", SearchScope::Tenders),
            ("document_templates", SearchScope::DocumentTemplates),
            ("document-templates", SearchScope::DocumentTemplates),
            ("shippers", SearchScope::Shippers),
            ("assets", SearchScope::Assets),
            ("ltl_orders", SearchScope::LtlOrders),
            ("ltl-orders", SearchScope::LtlOrders),
        ];

        for (raw, expected) in scopes {
            assert_eq!(SearchScope::from_raw(Some(raw)), expected);
        }
    }

    #[test]
    fn operations_search_planning_contract_is_documented() {
        let route_docs = include_str!("../../../apiroutes.md");
        let frontend = include_str!("../../../frontend/src/pages/search.rs");
        let quality_page = include_str!("../../../frontend/src/pages/search_quality.rs");

        for route in [
            "GET  /api/search?q={query}&scope={scope}",
            "GET  /api/search/export?q={query}&scope={scope}",
            "POST /api/search/open",
            "GET  /api/search/quality?hours={hours}",
            "GET  /api/search/recent",
            "GET  /api/search/recent/:id",
            "POST /api/search/recent",
            "DELETE /api/search/recent/:id",
            "GET  /api/search/views",
            "POST /api/search/views",
            "PUT  /api/search/views/:id",
            "POST /api/search/views/:id/apply",
            "DELETE /api/search/views/:id",
            "GET  /api/search/alerts",
            "POST /api/search/alerts",
            "PUT  /api/search/alerts/:id",
            "DELETE /api/search/alerts/:id",
            "POST /api/search/alerts/:id/test",
        ] {
            assert!(
                route_docs.contains(route),
                "missing Operations Search route documentation for {route}"
            );
        }

        for requirement in [
            "Operations Search completion contract",
            "loads, tasks, documents, messages, invoices, loadboard posts, audit events, customers, carriers, locations, contacts, document templates, tenders, tracking, shippers, assets, and LTL orders",
            "document templates, tenders, tracking, shippers, assets, and LTL orders",
            "company-scoped",
            "stable filters and sort",
            "export row limits",
            "search_audit_log",
            "search_quality_events",
            "no browser-side unredaction",
        ] {
            assert!(
                route_docs.contains(requirement),
                "missing Operations Search planning requirement: {requirement}"
            );
        }

        for ui_contract in [
            "/api/search/views",
            "/api/search/recent",
            "/api/search/alerts",
            "/api/search/alerts/{}/test",
            "/api/search/export",
            "permission-disabled",
            "No recent searches",
            "No saved views",
            "No alerts",
            "STLoads returned partial results",
        ] {
            assert!(
                frontend.contains(ui_contract),
                "missing Operations Search frontend contract: {ui_contract}"
            );
        }
        assert!(
            quality_page.contains("Search Quality"),
            "missing Operations Search quality dashboard route label"
        );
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
        assert_eq!(
            serde_json::to_string(&SearchResultType::LtlOrder).unwrap(),
            "\"ltl_order\""
        );
    }

    #[test]
    fn result_sources_serialize_as_contract_values() {
        assert_eq!(
            serde_json::to_string(&SearchResultSource::SaberTms).unwrap(),
            "\"saber_tms\""
        );
        assert_eq!(
            serde_json::to_string(&SearchResultSource::Stloads).unwrap(),
            "\"stloads\""
        );
        assert_eq!(
            serde_json::to_string(&SearchResultSource::Merged).unwrap(),
            "\"merged\""
        );
    }

    #[test]
    fn activity_context_serializes_last_touch_source_and_counts() {
        let result = test_result("activity");

        assert_eq!(
            result.activity.last_update_source,
            SearchResultSource::SaberTms
        );
        assert_eq!(result.activity.counts[0].label, "matches");
        assert_eq!(result.activity.counts[0].value, 1);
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

    #[tokio::test]
    async fn unauthenticated_search_rate_limits_by_ip() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "203.0.113.44".parse().unwrap());
        let state = test_state_with_limiter(RateLimiter::new(1, Duration::from_secs(60)));
        let query = SearchQuery {
            q: Some("SBR".to_string()),
            scope: Some("loads".to_string()),
            ..SearchQuery::default()
        };

        let first = search(State(state.clone()), headers.clone(), Query(query.clone())).await;
        let second = search(State(state), headers, Query(query)).await;

        assert_eq!(first.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(second.status(), StatusCode::TOO_MANY_REQUESTS);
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

        assert!(authorize_search_scope(&user, SearchScope::Loads, Some("test")).is_ok());
        assert!(authorize_search_scope(&user, SearchScope::Tracking, Some("test")).is_ok());
        assert!(authorize_search_scope(&user, SearchScope::Tenders, Some("test")).is_ok());
        assert!(authorize_search_scope(&user, SearchScope::LtlOrders, Some("test")).is_ok());
        assert!(authorize_search_scope(&user, SearchScope::Customers, Some("test")).is_err());
        assert!(authorize_search_scope(&user, SearchScope::Shippers, Some("test")).is_err());
        assert!(authorize_search_scope(&user, SearchScope::Assets, Some("test")).is_err());
        assert!(authorize_search_scope(&user, SearchScope::Network, Some("test")).is_err());
    }

    #[test]
    fn accounting_scopes_require_accounting_permission() {
        let user = test_user(vec!["search.read", "search.loads"]);

        assert!(authorize_search_scope(&user, SearchScope::Invoices, Some("test")).is_err());
    }

    #[test]
    fn document_template_scope_requires_document_permission() {
        let load_user = test_user(vec!["search.read", "search.loads"]);
        let document_user = test_user(vec!["search.read", "search.documents"]);

        assert!(
            authorize_search_scope(&load_user, SearchScope::DocumentTemplates, Some("test"))
                .is_err()
        );
        assert!(authorize_search_scope(
            &document_user,
            SearchScope::DocumentTemplates,
            Some("test")
        )
        .is_ok());
    }

    #[test]
    fn admin_audit_scope_requires_admin_permission() {
        let user = test_user(vec!["search.read", "search.loads"]);

        assert!(authorize_search_scope(&user, SearchScope::Events, Some("test")).is_err());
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
                SearchScope::Tracking,
                SearchScope::Tenders,
                SearchScope::DocumentTemplates,
                SearchScope::Shippers,
                SearchScope::Assets,
                SearchScope::LtlOrders,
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

    #[test]
    fn audit_filters_exclude_query_and_scope() {
        let filters = audit_filters_for_query(&SearchQuery {
            q: Some("SBR".to_string()),
            scope: Some("loads".to_string()),
            status: Some("entered".to_string()),
            limit: Some("25".to_string()),
            ..SearchQuery::default()
        });

        assert_eq!(filters["status"], "entered");
        assert_eq!(filters["limit"], "25");
        assert!(filters.get("q").is_none());
        assert!(filters.get("scope").is_none());
    }

    #[test]
    fn observable_filter_names_exclude_raw_query_and_sensitive_values() {
        let names = observable_filter_names(&SearchQuery {
            q: Some("secret freight".to_string()),
            scope: Some("loads".to_string()),
            status: Some("entered".to_string()),
            date_from: Some("2026-05-01".to_string()),
            limit: Some("25".to_string()),
            cursor: Some("50".to_string()),
            ..SearchQuery::default()
        });

        assert_eq!(names, vec!["status", "date_from", "limit", "cursor"]);
        assert!(!names.contains(&"q"));
        assert!(!names.contains(&"scope"));
    }

    #[test]
    fn scope_labels_match_route_contract() {
        assert_eq!(scope_label(SearchScope::All), "all");
        assert_eq!(scope_label(SearchScope::Loadboard), "loadboard");
        assert_eq!(scope_label(SearchScope::Network), "network");
        assert_eq!(scope_label(SearchScope::Tracking), "tracking");
        assert_eq!(scope_label(SearchScope::Tenders), "tenders");
        assert_eq!(
            scope_label(SearchScope::DocumentTemplates),
            "document_templates"
        );
        assert_eq!(scope_label(SearchScope::Shippers), "shippers");
        assert_eq!(scope_label(SearchScope::Assets), "assets");
        assert_eq!(scope_label(SearchScope::LtlOrders), "ltl_orders");
    }

    #[test]
    fn remote_loadboard_search_only_runs_for_allowed_scopes_and_users() {
        let allowed_user = test_user(vec!["search.read", "search.loads"]);
        let network_user = test_user(vec!["search.read", "search.network"]);
        let query_spec = SearchQuerySpec::from_raw(Some("SBR")).unwrap();
        let empty_query = SearchQuerySpec::from_input(crate::search::query::SearchQueryInput {
            status: Some("posted"),
            ..Default::default()
        })
        .unwrap()
        .unwrap();

        assert!(should_search_remote_loadboard(
            SearchScope::All,
            &allowed_user,
            &query_spec
        ));
        assert!(should_search_remote_loadboard(
            SearchScope::Loadboard,
            &allowed_user,
            &query_spec
        ));
        assert!(!should_search_remote_loadboard(
            SearchScope::Customers,
            &allowed_user,
            &query_spec
        ));
        assert!(!should_search_remote_loadboard(
            SearchScope::All,
            &network_user,
            &query_spec
        ));
        assert!(!should_search_remote_loadboard(
            SearchScope::Loadboard,
            &allowed_user,
            &empty_query
        ));
    }

    #[test]
    fn broad_empty_queries_require_narrow_scope() {
        let query_spec = SearchQuerySpec::from_input(crate::search::query::SearchQueryInput {
            status: Some("entered"),
            ..Default::default()
        })
        .unwrap()
        .unwrap();

        assert_eq!(
            validate_search_performance_guards(SearchScope::All, &query_spec).unwrap_err(),
            "broad_query_requires_scope"
        );
        assert!(validate_search_performance_guards(SearchScope::Loads, &query_spec).is_ok());
    }

    #[test]
    fn slow_provider_events_capture_sanitized_admin_telemetry() {
        let event = slow_provider_event(
            Some(Uuid::nil()),
            Some("Saber Logistics"),
            SearchScope::Loads,
            "loads",
            1_750,
            "slow_provider",
        );

        assert_eq!(event.user_id, Some(Uuid::nil()));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.event_type, "slow_provider");
        assert_eq!(event.scope, "loads");
        assert_eq!(event.provider, "loads");
        assert_eq!(event.duration_ms, 1_750);
        assert_eq!(event.details["guard"], "query_performance");
    }

    #[test]
    fn remote_loadboard_failures_create_sanitized_quality_events() {
        let event = remote_loadboard_failure_event(
            Some(Uuid::nil()),
            Some("Saber Logistics"),
            SearchScope::Loadboard,
            "password=super-secret",
            42,
        );

        assert_eq!(event.user_id, Some(Uuid::nil()));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.event_type, "remote_provider_failed");
        assert_eq!(event.scope, "loadboard");
        assert_eq!(event.provider, "stloads");
        assert_eq!(event.duration_ms, 42);
        assert_eq!(event.details["error"], "[redacted]");
    }

    #[test]
    fn provider_failures_create_admin_quality_events() {
        let event = provider_failure_event(
            Some(Uuid::nil()),
            Some("Saber Logistics"),
            SearchScope::Loads,
            "loads",
            "database password leaked",
            27,
            "provider_failed",
        );

        assert_eq!(event.event_type, "provider_failed");
        assert_eq!(event.provider, "loads");
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.details["error"], "[redacted]");
    }

    #[test]
    fn rate_limit_quality_event_writer_is_present_for_admin_telemetry() {
        let source = include_str!("search.rs");

        assert!(source.contains("event_type: \"rate_limited\""));
        assert!(source.contains("\"search_export\""));
        assert!(source.contains("\"remote_stloads\""));
    }

    #[test]
    fn remote_loadboard_warnings_are_operator_safe() {
        let warning = remote_loadboard_warning("partial", 2);

        assert_eq!(warning.code, "stloads_partial_results");
        assert_eq!(warning.source, "stloads");
        assert!(warning.message.contains("2"));
    }

    #[test]
    fn search_client_ip_prefers_forwarded_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("x-real-ip", "198.51.100.9".parse().unwrap());
        headers.insert(
            "x-forwarded-for",
            "203.0.113.10, 198.51.100.9".parse().unwrap(),
        );

        assert_eq!(search_client_ip(&headers), "203.0.113.10");
    }

    #[test]
    fn rate_limited_response_uses_machine_code() {
        let response = rate_limited(None);

        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn rate_limited_response_can_include_correlation_id() {
        let response = rate_limited(Some("search-123"));

        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["error"], "rate_limited");
        assert_eq!(json["correlation_id"], "search-123");
    }

    #[test]
    fn search_export_csv_escapes_operator_values() {
        assert_eq!(csv_cell("plain"), "plain");
        assert_eq!(csv_cell("ACME, Inc."), "\"ACME, Inc.\"");
        assert_eq!(csv_cell("Line\r\nBreak"), "\"Line\nBreak\"");
        assert_eq!(csv_cell("He said \"go\""), "\"He said \"\"go\"\"\"");
    }

    #[test]
    fn search_export_csv_has_metadata_operator_headers_and_redaction() {
        let mut result = test_result("load-1");
        result.summary = "Private note includes margin and password".to_string();
        result.href = "/api/internal/load-1".to_string();
        let query = SearchQuery {
            q: Some("SBR".to_string()),
            scope: Some("loads".to_string()),
            selected_ids: Some("load-1".to_string()),
            ..SearchQuery::default()
        };

        let csv = export_body(
            &[result],
            SearchScope::Loads,
            &query,
            SearchExportFormat::Csv,
            "2026-06-12T10:30:00Z",
        );

        assert!(csv.starts_with("Saber TMS Search Export\n"));
        assert!(csv.contains("Generated At,2026-06-12T10:30:00Z\n"));
        assert!(csv.contains("Scope,loads\n"));
        assert!(csv.contains("Selected IDs,load-1\n"));
        assert!(csv.contains(
            "Record ID,Result Type,Source,Title,Status,Reference,Updated At,Summary,Link\n"
        ));
        assert!(csv.contains("Restricted"));
        assert!(!csv.contains("Private note"));
        assert!(!csv.contains("password"));
        assert!(!csv.contains("/api/internal"));
    }

    #[test]
    fn search_export_excel_is_tab_delimited_with_excel_filename() {
        let query = SearchQuery {
            scope: Some("loads".to_string()),
            format: Some("xlsx".to_string()),
            ..SearchQuery::default()
        };
        let body = export_body(
            &[test_result("load-1")],
            SearchScope::Loads,
            &query,
            SearchExportFormat::Excel,
            "2026-06-12T10:30:00Z",
        );

        assert!(body.contains(
            "Record ID\tResult Type\tSource\tTitle\tStatus\tReference\tUpdated At\tSummary\tLink\n"
        ));
        assert!(!body.contains("Record ID,Result Type"));
        assert_eq!(
            safe_export_filename(&export_filename(
                SearchScope::Loads,
                &query,
                SearchExportFormat::Excel,
                "2026-06-12T10:30:00Z"
            )),
            "saber-search-loads-2026-06-12t10-30-00z.xls"
        );
    }

    #[test]
    fn empty_search_export_still_has_metadata_and_headers() {
        let query = SearchQuery {
            scope: Some("all".to_string()),
            ..SearchQuery::default()
        };

        let csv = export_body(
            &[],
            SearchScope::All,
            &query,
            SearchExportFormat::Csv,
            "2026-06-12T10:30:00Z",
        );

        assert!(csv.contains("Saber TMS Search Export\n"));
        assert!(csv.contains(
            "Record ID,Result Type,Source,Title,Status,Reference,Updated At,Summary,Link\n"
        ));
    }

    #[test]
    fn export_filename_includes_safe_scope_status_and_dates() {
        let filename = export_filename(
            SearchScope::Loads,
            &SearchQuery {
                status: Some("Entered / Covered".to_string()),
                date_from: Some("2026-05-01".to_string()),
                date_to: Some("2026-05-23".to_string()),
                ..SearchQuery::default()
            },
            SearchExportFormat::Csv,
            "2026-06-12T10:30:00Z",
        );

        assert_eq!(
            safe_export_filename(&filename),
            "saber-search-loads-entered-covered-2026-05-01-to-2026-05-23-2026-06-12t10-30-00z.csv"
        );
    }

    #[test]
    fn safe_export_filename_falls_back_for_empty_names() {
        assert_eq!(safe_export_filename("../../"), "saber-search-export.csv");
    }

    #[test]
    fn export_audit_filters_mark_export_action() {
        let filters = audit_filters_for_export(
            &SearchQuery {
                scope: Some("loads".to_string()),
                status: Some("entered".to_string()),
                limit: Some("25".to_string()),
                selected_ids: Some("load-1, load-2".to_string()),
                format: Some("xlsx".to_string()),
                ..SearchQuery::default()
            },
            SearchScope::Loads,
            SearchExportFormat::Excel,
            &["load".to_string(), "invoice".to_string()],
        );

        assert_eq!(filters["operation"], "export");
        assert_eq!(filters["scope"], "loads");
        assert_eq!(filters["format"], "excel");
        assert_eq!(filters["max_rows"], EXPORT_MAX_ROWS);
        assert_eq!(filters["status"], "entered");
        assert_eq!(filters["limit"], "25");
        assert_eq!(filters["selected_ids"][0], "load-1");
        assert_eq!(filters["selected_ids"][1], "load-2");
        assert_eq!(filters["selected_count"], 2);
        assert_eq!(filters["result_types"][0], "load");
        assert_eq!(filters["result_types"][1], "invoice");
    }

    #[test]
    fn selected_record_ids_ignore_blank_values() {
        let query = SearchQuery {
            selected_ids: Some(" load-1, ,load-2, ".to_string()),
            ..SearchQuery::default()
        };

        assert_eq!(
            selected_record_ids(&query),
            vec!["load-1".to_string(), "load-2".to_string()]
        );
    }

    fn test_user(permissions: Vec<&str>) -> AuthUser {
        AuthUser {
            id: Uuid::new_v4(),
            email: "operator@sabertechlogistics.com".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some("Saber Tech Logistics".to_string()),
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
            match_reason: "Matched Load Number: test".to_string(),
            href: format!("/loads/{id}"),
            source: SearchResultSource::SaberTms,
            activity: crate::api::search_types::SearchActivity {
                last_touched_at: chrono::Utc::now(),
                last_update_source: SearchResultSource::SaberTms,
                counts: vec![crate::api::search_types::SearchActivityCount {
                    label: "matches".to_string(),
                    value: 1,
                }],
            },
            score: None,
            matched_fields: None,
            actions: None,
        }
    }

    fn test_state_without_database() -> AppState {
        test_state_with_limiter(Default::default())
    }

    fn test_state_with_limiter(search_rate_limiter: RateLimiter) -> AppState {
        AppState {
            config: AppConfig {
                bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
                database_url: None,
                database_schema: None,
                run_migrations: false,
                cookie_secure: false,
                loadboard_base_url: crate::config::DEFAULT_LOADBOARD_BASE_URL.to_string(),
                public_base_url: None,
                database_secret_ref: None,
                session_secret_ref: None,
                stloads_secret_ref: None,
                stloads_provider_enabled: true,
                operations_freeze_mode: false,
                google_maps_api_key: None,
                code_engine_app_name: None,
                code_engine_project: None,
                code_engine_region: None,
                sabertech_admin_password: None,
                dev_admin_password: None,
            },
            db: None,
            search_rate_limiter,
            loadboard_client: crate::loadboard::client::LoadboardClient::new(
                crate::config::DEFAULT_LOADBOARD_BASE_URL,
                None,
            ),
        }
    }
}
