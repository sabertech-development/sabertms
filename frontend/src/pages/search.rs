use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchResult {
    id: String,
    title: String,
    result_type: SearchResultType,
    status: String,
    reference: String,
    updated: String,
    summary: String,
    match_reason: String,
    href: String,
    source: SearchResultSource,
    activity: SearchActivity,
    score: Option<f32>,
    matched_fields: Option<Vec<MatchedField>>,
    actions: Option<Vec<SearchAction>>,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchActivity {
    last_touched_at: String,
    last_update_source: SearchResultSource,
    counts: Vec<SearchActivityCount>,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchActivityCount {
    label: String,
    value: usize,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchResponse {
    #[serde(default = "default_search_contract_version")]
    contract_version: String,
    #[serde(default)]
    meta: Option<SearchResponseMeta>,
    results: Vec<SearchResult>,
    next_cursor: Option<String>,
    #[serde(default)]
    warnings: Vec<SearchWarning>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchResponseMeta {
    result_types: Vec<String>,
    sources: Vec<String>,
    action_methods: Vec<String>,
    action_kinds: Vec<String>,
    error_codes: Vec<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchWarning {
    code: String,
    source: String,
    message: String,
}

#[derive(Clone, Debug, Deserialize)]
struct ApiErrorResponse {
    error: Option<String>,
    correlation_id: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct SearchFeedbackRequest {
    query: String,
    scope: String,
    result_id: String,
    result_type: String,
    reason: String,
    correlation_id: String,
    idempotency_key: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchFeedbackReason {
    WrongResult,
    MissingResult,
    StaleResult,
    DuplicateResult,
    NotUseful,
}

const SEARCH_FEEDBACK_REASONS: [SearchFeedbackReason; 5] = [
    SearchFeedbackReason::WrongResult,
    SearchFeedbackReason::MissingResult,
    SearchFeedbackReason::StaleResult,
    SearchFeedbackReason::DuplicateResult,
    SearchFeedbackReason::NotUseful,
];

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperationalError {
    code: String,
    correlation_id: Option<String>,
}

impl OperationalError {
    fn new(code: impl Into<String>, correlation_id: Option<String>) -> Self {
        Self {
            code: code.into(),
            correlation_id,
        }
    }
}

#[derive(Clone, Debug)]
struct SearchParams {
    query: String,
    scope: String,
    status: String,
    date_from: String,
    date_to: String,
    limit: String,
    cursor: String,
    sort: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SearchEmptyState {
    title: String,
    detail: String,
    actions: Vec<SearchEmptyAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SearchEmptyAction {
    label: String,
    href: Option<String>,
    kind: EmptyActionKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ActiveFilterChip {
    label: String,
    value: String,
    href: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PanelRecoveryAction {
    label: &'static str,
    kind: PanelRecoveryKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PanelRecoveryKind {
    Retry,
    Close,
    Clear,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchPanelKind {
    Results,
    Inspector,
    SavedViews,
    Recent,
    Alerts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SearchShortcut {
    keys: &'static str,
    action: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchShortcutAction {
    ToggleKeys,
    FocusSearch,
    ClosePanel,
    MoveNext,
    MovePrevious,
    OpenSelected,
    ToggleInspector,
    Export,
    ClearFilters,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchPanelTrigger {
    SavedViews,
    Recent,
    Alerts,
    KeyboardHelp,
}

impl SearchPanelTrigger {
    fn control_id(self) -> &'static str {
        match self {
            Self::SavedViews => "saved-views-toggle",
            Self::Recent => "recent-searches-toggle",
            Self::Alerts => "search-alerts-toggle",
            Self::KeyboardHelp => "search-keyboard-help-toggle",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::SavedViews => "Saved Views",
            Self::Recent => "Recent",
            Self::Alerts => "Alerts",
            Self::KeyboardHelp => "Keys",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EmptyActionKind {
    FocusSearch,
    Retry,
    Navigate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchLoadingKind {
    Initial,
    QueryRefresh,
    Pagination,
    RemoteStloads,
}

impl SearchLoadingKind {
    fn title(self) -> &'static str {
        match self {
            Self::Initial | Self::QueryRefresh => "Searching",
            Self::Pagination => "Loading page",
            Self::RemoteStloads => "Checking STLoads",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Self::Initial => "Checking Saber TMS records.",
            Self::QueryRefresh => "Refreshing results.",
            Self::Pagination => "Loading the next page.",
            Self::RemoteStloads => "Checking STLoads.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchPanelLoadingKind {
    SavedViews,
    Recent,
    Alerts,
    AlertTest,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum SearchResultType {
    Load,
    Event,
    Customer,
    Carrier,
    Location,
    Contact,
    Document,
    Message,
    Invoice,
    Task,
    LoadboardPost,
    Tracking,
    Tender,
    DocumentTemplate,
    Shipper,
    Asset,
    LtlOrder,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum SearchResultSource {
    SaberTms,
    Stloads,
    Merged,
    #[serde(other)]
    Unknown,
}

impl SearchResultSource {
    fn label(self) -> &'static str {
        match self {
            Self::SaberTms => "Saber TMS",
            Self::Stloads => "STLoads",
            Self::Merged => "Merged",
            Self::Unknown => "External",
        }
    }
}

impl SearchResultType {
    fn label(self) -> &'static str {
        match self {
            Self::Load => "Load",
            Self::Event => "Event",
            Self::Customer => "Customer",
            Self::Carrier => "Carrier",
            Self::Location => "Location",
            Self::Contact => "Contact",
            Self::Document => "Document",
            Self::Message => "Message",
            Self::Invoice => "Invoice",
            Self::Task => "Task",
            Self::LoadboardPost => "Load Board",
            Self::Tracking => "Tracking",
            Self::Tender => "Tender",
            Self::DocumentTemplate => "Template",
            Self::Shipper => "Shipper",
            Self::Asset => "Asset",
            Self::LtlOrder => "LTL Order",
            Self::Unknown => "Record",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SearchGroupMeta {
    key: &'static str,
    label: &'static str,
    result_types: &'static [SearchResultType],
}

#[derive(Clone, Debug)]
struct GroupedSearchResult {
    flat_index: usize,
    result: SearchResult,
}

#[derive(Clone, Debug)]
struct SearchResultGroup {
    key: &'static str,
    label: &'static str,
    count: usize,
    items: Vec<GroupedSearchResult>,
}

const SEARCH_GROUP_ORDER: &[SearchGroupMeta] = &[
    SearchGroupMeta {
        key: "loads",
        label: "Loads",
        result_types: &[SearchResultType::Load],
    },
    SearchGroupMeta {
        key: "customers",
        label: "Customers",
        result_types: &[SearchResultType::Customer],
    },
    SearchGroupMeta {
        key: "carriers",
        label: "Carriers",
        result_types: &[SearchResultType::Carrier],
    },
    SearchGroupMeta {
        key: "documents",
        label: "Documents",
        result_types: &[
            SearchResultType::Document,
            SearchResultType::Message,
            SearchResultType::DocumentTemplate,
        ],
    },
    SearchGroupMeta {
        key: "tasks",
        label: "Tasks",
        result_types: &[SearchResultType::Task],
    },
    SearchGroupMeta {
        key: "tracking",
        label: "Tracking",
        result_types: &[SearchResultType::Tracking],
    },
    SearchGroupMeta {
        key: "ltl_orders",
        label: "LTL Orders",
        result_types: &[SearchResultType::LtlOrder],
    },
    SearchGroupMeta {
        key: "tenders",
        label: "EDI/Tenders",
        result_types: &[SearchResultType::Tender],
    },
    SearchGroupMeta {
        key: "assets",
        label: "Assets",
        result_types: &[SearchResultType::Asset],
    },
    SearchGroupMeta {
        key: "shippers",
        label: "Shippers",
        result_types: &[SearchResultType::Shipper],
    },
    SearchGroupMeta {
        key: "locations",
        label: "Locations",
        result_types: &[SearchResultType::Location],
    },
    SearchGroupMeta {
        key: "contacts",
        label: "Contacts",
        result_types: &[SearchResultType::Contact],
    },
    SearchGroupMeta {
        key: "invoices",
        label: "Invoices",
        result_types: &[SearchResultType::Invoice],
    },
    SearchGroupMeta {
        key: "loadboard",
        label: "Load Boards",
        result_types: &[SearchResultType::LoadboardPost],
    },
    SearchGroupMeta {
        key: "other",
        label: "Other",
        result_types: &[SearchResultType::Event, SearchResultType::Unknown],
    },
];

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct MatchedField {
    label: String,
    value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HighlightSegment {
    text: String,
    matched: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchAction {
    label: String,
    href: String,
    method: String,
    permission: Option<String>,
    kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SelectedActionItem {
    label: String,
    href: Option<String>,
    method: String,
    kind: SelectedActionKind,
    style: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct InspectorField {
    label: String,
    value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct InspectorLink {
    label: String,
    href: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct InspectorViewModel {
    record_type: String,
    status: String,
    reference: String,
    updated: String,
    latest_activity: String,
    source_link: InspectorLink,
    related_links: Vec<InspectorLink>,
    match_reason: String,
    summary: String,
    fields: Vec<InspectorField>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectedActionKind {
    Link,
    CopyId,
    Post,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedSearchViewsResponse {
    views: Vec<SavedSearchView>,
}

#[derive(Clone, Debug, Deserialize)]
struct SavedSearchView {
    id: String,
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    pinned: bool,
    is_default: bool,
    last_used_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Serialize)]
struct SavedSearchViewRequest {
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    pinned: bool,
    is_default: bool,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchAlertsResponse {
    alerts: Vec<SearchAlert>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchAlert {
    id: String,
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
    last_checked_at: Option<String>,
    last_run_at: Option<String>,
    next_run_at: Option<String>,
    last_matched_count: Option<i32>,
    last_failure: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Serialize)]
struct SearchAlertRequest {
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchAlertTestResponse {
    alert_id: String,
    matched_count: usize,
    checked_at: String,
    alert: SearchAlert,
}

#[derive(Clone, Debug, Deserialize)]
struct RecentSearchesResponse {
    searches: Vec<RecentSearch>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct RecentSearch {
    id: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    last_used_at: String,
    created_at: String,
}

#[derive(Clone, Debug, Serialize)]
struct RecentSearchRequest {
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchSessionResponse {
    authenticated: bool,
    user: Option<SearchSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchSessionUser {
    email: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SearchDensity {
    Dense,
    Comfortable,
}

impl SearchDensity {
    fn from_storage(value: Option<&str>) -> Self {
        match value.map(str::trim) {
            Some("dense") | Some("") => Self::Dense,
            Some("comfortable") | None => Self::Comfortable,
            _ => Self::Comfortable,
        }
    }

    fn storage_value(self) -> &'static str {
        match self {
            Self::Dense => "dense",
            Self::Comfortable => "comfortable",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Dense => "Dense",
            Self::Comfortable => "Comfortable",
        }
    }

    fn layout_class(self) -> &'static str {
        match self {
            Self::Dense => "density-dense",
            Self::Comfortable => "density-comfortable",
        }
    }
}

#[component]
pub fn SearchPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let query = create_rw_signal(String::new());
    let scope = create_rw_signal("all".to_string());
    let status_filter = create_rw_signal(String::new());
    let date_from = create_rw_signal(String::new());
    let date_to = create_rw_signal(String::new());
    let limit = create_rw_signal("50".to_string());
    let cursor = create_rw_signal(String::new());
    let sort = create_rw_signal("updated_desc".to_string());
    let next_cursor = create_rw_signal(None::<String>);
    let results = create_rw_signal(Vec::<SearchResult>::new());
    let selected = create_rw_signal(None::<SearchResult>);
    let selected_index = create_rw_signal(None::<usize>);
    let inspector_open = create_rw_signal(true);
    let saved_views_open = create_rw_signal(false);
    let saved_views = create_rw_signal(Vec::<SavedSearchView>::new());
    let active_saved_view = create_rw_signal(None::<SavedSearchView>);
    let saved_views_loading = create_rw_signal(false);
    let saved_views_error = create_rw_signal(None::<String>);
    let saved_view_name = create_rw_signal(String::new());
    let alerts_open = create_rw_signal(false);
    let keyboard_help_open = create_rw_signal(false);
    let search_alerts = create_rw_signal(Vec::<SearchAlert>::new());
    let alerts_loading = create_rw_signal(false);
    let alert_test_loading = create_rw_signal(false);
    let alerts_error = create_rw_signal(None::<String>);
    let alert_name = create_rw_signal(String::new());
    let recent_open = create_rw_signal(false);
    let recent_searches = create_rw_signal(Vec::<RecentSearch>::new());
    let recent_loading = create_rw_signal(false);
    let recent_error = create_rw_signal(None::<String>);
    let search_input = create_node_ref::<html::Input>();
    let is_loading = create_rw_signal(false);
    let search_request_token = create_rw_signal(0_u64);
    let error = create_rw_signal(None::<String>);
    let export_loading = create_rw_signal(false);
    let export_error = create_rw_signal(None::<String>);
    let export_format = create_rw_signal("csv".to_string());
    let copy_feedback = create_rw_signal(None::<String>);
    let permissions_loaded = create_rw_signal(false);
    let user_permissions = create_rw_signal(Vec::<String>::new());
    let density_key = create_rw_signal(search_density_storage_key(None));
    let density = create_rw_signal(SearchDensity::from_storage(
        read_search_density(&density_key.get_untracked()).as_deref(),
    ));
    let auth_navigate = navigate.clone();
    let saved_views_auth_navigate = navigate.clone();
    let alerts_auth_navigate = navigate.clone();
    let recent_auth_navigate = navigate.clone();
    let keyboard_navigate = navigate.clone();

    create_effect(move |_| {
        spawn_local(async move {
            let Ok(response) = Request::get("/api/auth/session").send().await else {
                return;
            };
            if !response.ok() {
                return;
            }
            let Ok(session) = response.json::<SearchSessionResponse>().await else {
                return;
            };
            if !session.authenticated {
                return;
            }
            let Some(user) = session.user else {
                return;
            };

            user_permissions.set(user.permissions);
            permissions_loaded.set(true);
            let user_key = search_density_storage_key(Some(&user.email));
            density_key.set(user_key.clone());
            density.set(SearchDensity::from_storage(
                read_search_density(&user_key).as_deref(),
            ));
        });
    });

    let load_saved_views = Rc::new(move || {
        saved_views_loading.set(true);
        saved_views_error.set(None);
        let auth_navigate = saved_views_auth_navigate.clone();

        spawn_local(async move {
            match Request::get("/api/search/views").send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SavedSearchViewsResponse>().await {
                        Ok(response) => saved_views.set(response.views),
                        Err(error) => {
                            let _ = error;
                            saved_views_error.set(Some("Saved views unavailable".to_string()));
                        }
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let operational_error = response
                            .json::<ApiErrorResponse>()
                            .await
                            .ok()
                            .map(OperationalError::from)
                            .unwrap_or_else(|| OperationalError::from_status(status));
                        saved_views_error.set(Some(panel_error_message(
                            status,
                            "Saved views unavailable",
                            Some(&operational_error),
                        )));
                    }
                }
                Err(error) => {
                    let _ = error;
                    saved_views_error.set(Some("Saved views unavailable".to_string()));
                }
            }

            saved_views_loading.set(false);
        });
    });

    let load_search_alerts = Rc::new(move || {
        alerts_loading.set(true);
        alerts_error.set(None);
        let auth_navigate = alerts_auth_navigate.clone();

        spawn_local(async move {
            match Request::get("/api/search/alerts").send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SearchAlertsResponse>().await {
                        Ok(response) => search_alerts.set(response.alerts),
                        Err(error) => {
                            let _ = error;
                            alerts_error.set(Some("Alerts unavailable".to_string()));
                        }
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let operational_error = response
                            .json::<ApiErrorResponse>()
                            .await
                            .ok()
                            .map(OperationalError::from)
                            .unwrap_or_else(|| OperationalError::from_status(status));
                        alerts_error.set(Some(panel_error_message(
                            status,
                            "Alerts unavailable",
                            Some(&operational_error),
                        )));
                    }
                }
                Err(error) => {
                    let _ = error;
                    alerts_error.set(Some("Alerts unavailable".to_string()));
                }
            }

            alerts_loading.set(false);
        });
    });

    let load_recent_searches = Rc::new(move || {
        recent_loading.set(true);
        recent_error.set(None);
        let auth_navigate = recent_auth_navigate.clone();

        spawn_local(async move {
            match Request::get("/api/search/recent").send().await {
                Ok(response) if response.ok() => {
                    match response.json::<RecentSearchesResponse>().await {
                        Ok(response) => recent_searches.set(response.searches),
                        Err(_) => recent_error.set(Some("Recent searches unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let operational_error = response
                            .json::<ApiErrorResponse>()
                            .await
                            .ok()
                            .map(OperationalError::from)
                            .unwrap_or_else(|| OperationalError::from_status(status));
                        recent_error.set(Some(panel_error_message(
                            status,
                            "Recent searches unavailable",
                            Some(&operational_error),
                        )));
                    }
                }
                Err(_) => recent_error.set(Some("Recent searches unavailable".to_string())),
            }

            recent_loading.set(false);
        });
    });

    load_recent_searches();

    let load_recent_after_search = load_recent_searches.clone();
    let default_apply_navigate = navigate.clone();
    let default_apply_reload = load_saved_views.clone();
    let default_applied = create_rw_signal(false);
    create_effect(move |_| {
        if default_applied.get_untracked() {
            return;
        }

        let query_values = query_map.get();
        if !should_apply_default_view_query(&query_values.to_query_string()) {
            default_applied.set(true);
            return;
        }

        if saved_views_loading.get() {
            return;
        }

        let Some(default_view) = saved_views.get().into_iter().find(|view| view.is_default) else {
            return;
        };

        default_applied.set(true);
        active_saved_view.set(Some(default_view.clone()));
        let default_view_for_apply = default_view.clone();
        let reload = default_apply_reload.clone();
        spawn_local(async move {
            if let Ok(response) = Request::post(&format!(
                "/api/search/views/{}/apply",
                default_view_for_apply.id
            ))
            .send()
            .await
            {
                if response.ok() {
                    if let Ok(updated_view) = response.json::<SavedSearchView>().await {
                        active_saved_view.set(Some(updated_view));
                    }
                    reload();
                }
            }
        });
        default_apply_navigate(
            &search_url(&params_from_saved_view(&default_view)),
            Default::default(),
        );
    });

    load_saved_views();

    let execute_search = Rc::new(move |params: SearchParams| {
        let has_filter = !params.status.trim().is_empty()
            || !params.date_from.trim().is_empty()
            || !params.date_to.trim().is_empty();
        if params.query.trim().chars().count() < 2 && !has_filter {
            search_request_token.set(search_request_token.get_untracked().saturating_add(1));
            is_loading.set(false);
            results.set(Vec::new());
            selected.set(None);
            selected_index.set(None);
            next_cursor.set(None);
            error.set(None);
            return;
        }

        let request_token = search_request_token.get_untracked().saturating_add(1);
        search_request_token.set(request_token);
        is_loading.set(true);
        error.set(None);
        let auth_navigate = auth_navigate.clone();
        let recent_reload = load_recent_after_search.clone();

        spawn_local(async move {
            let url = search_api_url(&params);
            let should_record_recent = params.cursor.trim().is_empty();
            let correlation_id = search_correlation_id("query", request_token);

            match Request::get(&url)
                .header("x-correlation-id", &correlation_id)
                .send()
                .await
            {
                Ok(response) if response.ok() => match response.json::<SearchResponse>().await {
                    Ok(search_response) => {
                        if search_request_token.get_untracked() != request_token {
                            return;
                        }
                        selected_index.set((!search_response.results.is_empty()).then_some(0));
                        selected.set(search_response.results.first().cloned());
                        next_cursor.set(search_response.next_cursor);
                        error.set(search_response.warnings.first().map(search_warning_message));
                        results.set(search_response.results);
                        if should_record_recent {
                            record_recent_search(params.clone(), recent_reload.clone());
                        }
                    }
                    Err(parse_error) => {
                        let _ = parse_error;
                        if search_request_token.get_untracked() != request_token {
                            return;
                        }
                        error.set(Some("Search unavailable".to_string()));
                    }
                },
                Ok(response) => {
                    if search_request_token.get_untracked() != request_token {
                        return;
                    }
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let operational_error = response
                            .json::<ApiErrorResponse>()
                            .await
                            .ok()
                            .map(OperationalError::from)
                            .unwrap_or_else(|| OperationalError::from_status(status));
                        error.set(Some(search_error_message(status, Some(&operational_error))));
                    }
                    results.set(Vec::new());
                    selected.set(None);
                    selected_index.set(None);
                    next_cursor.set(None);
                }
                Err(request_error) => {
                    let _ = request_error;
                    if search_request_token.get_untracked() != request_token {
                        return;
                    }
                    error.set(Some("Search unavailable".to_string()));
                    results.set(Vec::new());
                    selected.set(None);
                    selected_index.set(None);
                    next_cursor.set(None);
                }
            }

            is_loading.set(false);
        });
    });

    let execute_search_for_effect = execute_search.clone();
    create_effect(move |_| {
        let params = query_map.get();
        let next_query = params.get("q").cloned().unwrap_or_default();
        let next_scope = normalize_scope(params.get("scope").map(String::as_str));
        let next_status = params.get("status").cloned().unwrap_or_default();
        let next_date_from = params.get("date_from").cloned().unwrap_or_default();
        let next_date_to = params.get("date_to").cloned().unwrap_or_default();
        let next_limit = params
            .get("limit")
            .cloned()
            .unwrap_or_else(|| "50".to_string());
        let next_cursor = params.get("cursor").cloned().unwrap_or_default();
        let next_sort = normalize_sort(params.get("sort").map(String::as_str));

        if query.get_untracked() != next_query {
            query.set(next_query.clone());
        }

        if scope.get_untracked() != next_scope {
            scope.set(next_scope.clone());
        }

        status_filter.set(next_status.clone());
        date_from.set(next_date_from.clone());
        date_to.set(next_date_to.clone());
        limit.set(next_limit.clone());
        cursor.set(next_cursor.clone());
        sort.set(next_sort.clone());

        execute_search_for_effect(SearchParams {
            query: next_query,
            scope: next_scope,
            status: next_status,
            date_from: next_date_from,
            date_to: next_date_to,
            limit: next_limit,
            cursor: next_cursor,
            sort: next_sort,
        });
    });

    let submit_navigate = navigate.clone();
    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        cursor.set(String::new());
        submit_navigate(
            &search_url(&current_params(
                query,
                scope,
                status_filter,
                date_from,
                date_to,
                limit,
                cursor,
                sort,
            )),
            Default::default(),
        );
    };

    let button_navigate = navigate.clone();
    let select_navigate = navigate.clone();
    let all_navigate = navigate.clone();
    let loads_navigate = navigate.clone();
    let events_navigate = navigate.clone();
    let network_navigate = navigate.clone();
    let customers_navigate = navigate.clone();
    let carriers_navigate = navigate.clone();
    let locations_navigate = navigate.clone();
    let contacts_navigate = navigate.clone();
    let documents_navigate = navigate.clone();
    let tasks_navigate = navigate.clone();
    let tracking_navigate = navigate.clone();
    let ltl_orders_navigate = navigate.clone();
    let tenders_navigate = navigate.clone();
    let assets_navigate = navigate.clone();
    let shippers_navigate = navigate.clone();
    let invoices_navigate = navigate.clone();
    let loadboard_navigate = navigate.clone();
    let clear_navigate = navigate.clone();
    let load_more_base_navigate = navigate.clone();
    let saved_views_base_navigate = navigate.clone();
    let load_saved_views_for_toggle = load_saved_views.clone();
    let alerts_base_navigate = navigate.clone();
    let load_alerts_for_toggle = load_search_alerts.clone();
    let recent_base_navigate = navigate.clone();
    let load_recent_for_toggle = load_recent_searches.clone();
    let set_density = move |next: SearchDensity| {
        density.set(next);
        write_search_density(&density_key.get_untracked(), next);
    };
    let save_view_reload = load_saved_views.clone();
    let save_view = move |_| {
        if permissions_loaded.get_untracked()
            && !can_use_saved_views(&user_permissions.get_untracked())
        {
            saved_views_error.set(Some("Saved views unavailable".to_string()));
            return;
        }

        let params = current_params(
            query,
            scope,
            status_filter,
            date_from,
            date_to,
            limit,
            cursor,
            sort,
        );
        let request = saved_view_request(saved_view_name.get_untracked(), &params);
        let save_view_reload = save_view_reload.clone();

        saved_views_loading.set(true);
        saved_views_error.set(None);
        spawn_local(async move {
            let body = serde_json::to_string(&request).unwrap_or_default();
            match Request::post("/api/search/views")
                .header("Content-Type", "application/json")
                .body(body)
                .expect("valid saved view request")
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    match response.json::<SavedSearchView>().await {
                        Ok(view) => active_saved_view.set(Some(view)),
                        Err(_) => active_saved_view.set(None),
                    }
                    saved_view_name.set(String::new());
                    save_view_reload();
                }
                Ok(response) => {
                    saved_views_loading.set(false);
                    saved_views_error.set(Some(saved_view_error_message(
                        response.status(),
                        "Save failed",
                    )));
                }
                Err(_) => {
                    saved_views_loading.set(false);
                    saved_views_error.set(Some("Save failed".to_string()));
                }
            }
        });
    };
    let save_alert_reload = load_search_alerts.clone();
    let save_alert = move |_| {
        if permissions_loaded.get_untracked()
            && !can_use_search_alerts(&user_permissions.get_untracked())
        {
            alerts_error.set(Some("Alerts unavailable".to_string()));
            return;
        }

        let params = current_params(
            query,
            scope,
            status_filter,
            date_from,
            date_to,
            limit,
            cursor,
            sort,
        );
        let request = search_alert_request(alert_name.get_untracked(), true, &params);
        let save_alert_reload = save_alert_reload.clone();

        alerts_loading.set(true);
        alerts_error.set(None);
        spawn_local(async move {
            let body = serde_json::to_string(&request).unwrap_or_default();
            match Request::post("/api/search/alerts")
                .header("Content-Type", "application/json")
                .body(body)
                .expect("valid search alert request")
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    alert_name.set(String::new());
                    save_alert_reload();
                }
                Ok(_) | Err(_) => {
                    alerts_loading.set(false);
                    alerts_error.set(Some("Save failed".to_string()));
                }
            }
        });
    };
    let saved_views_error_retry = load_saved_views.clone();
    let recent_error_retry = load_recent_searches.clone();
    let alerts_error_retry = load_search_alerts.clone();
    let dirty_save_reload = load_saved_views.clone();
    let dirty_save_as_reload = load_saved_views.clone();
    let dirty_discard_navigate = navigate.clone();
    let run_export = Rc::new(move || {
        if permissions_loaded.get_untracked()
            && !can_export_search(&user_permissions.get_untracked())
        {
            export_error.set(Some("Export unavailable".to_string()));
            return;
        }
        if export_loading.get_untracked() {
            return;
        }

        let selected_ids = selected
            .get_untracked()
            .map(|result| vec![result.id])
            .unwrap_or_default();
        let url = search_export_url_with_selected_ids_and_format(
            &current_params(
                query,
                scope,
                status_filter,
                date_from,
                date_to,
                limit,
                cursor,
                sort,
            ),
            &selected_ids,
            &export_format.get_untracked(),
        );
        export_loading.set(true);
        export_error.set(None);

        spawn_local(async move {
            match Request::get(&url).send().await {
                Ok(response) if response.ok() => {
                    let filename = response
                        .headers()
                        .get("content-disposition")
                        .and_then(|value| export_filename_from_disposition(&value))
                        .unwrap_or_else(|| "saber-search-export.csv".to_string());
                    match response.text().await {
                        Ok(csv) => {
                            if !download_text_file(&filename, &csv) {
                                export_error.set(Some("Export download unavailable".to_string()));
                            }
                        }
                        Err(_) => export_error.set(Some("Export unavailable".to_string())),
                    }
                }
                Ok(response) if response.status() == 429 => {
                    let operational_error = response
                        .json::<ApiErrorResponse>()
                        .await
                        .ok()
                        .map(OperationalError::from)
                        .unwrap_or_else(|| OperationalError::from_status(429));
                    export_error.set(Some(export_error_message(429, Some(&operational_error))));
                }
                Ok(response) if response.status() == 503 => {
                    let operational_error = response
                        .json::<ApiErrorResponse>()
                        .await
                        .ok()
                        .map(OperationalError::from)
                        .unwrap_or_else(|| OperationalError::from_status(503));
                    export_error.set(Some(export_error_message(503, Some(&operational_error))));
                }
                Ok(response) => {
                    let status = response.status();
                    let operational_error = response
                        .json::<ApiErrorResponse>()
                        .await
                        .ok()
                        .map(OperationalError::from)
                        .unwrap_or_else(|| OperationalError::from_status(status));
                    export_error.set(Some(export_error_message(status, Some(&operational_error))));
                }
                Err(_) => export_error.set(Some("Export unavailable".to_string())),
            }

            export_loading.set(false);
        });
    });
    let clear_search = Rc::new(move || {
        query.set(String::new());
        status_filter.set(String::new());
        date_from.set(String::new());
        date_to.set(String::new());
        cursor.set(String::new());
        next_cursor.set(None);
        results.set(Vec::new());
        selected.set(None);
        selected_index.set(None);
        error.set(None);
        clear_navigate("/search", Default::default());
    });
    let keyboard_run_export = run_export.clone();
    let button_run_export = run_export.clone();
    let keyboard_clear_search = clear_search.clone();
    let button_clear_search = clear_search.clone();

    view! {
        <section
            id="search-page-root"
            class="feature-page search-page"
            tabindex="0"
            on:keydown=move |event| {
                let editing = event_target_is_editable(&event);
                let key = event.key();
                let Some(action) = search_shortcut_action(&key, editing) else { return; };

                match action {
                    SearchShortcutAction::ToggleKeys => {
                        event.prevent_default();
                        keyboard_help_open.update(|open| *open = !*open);
                        if !keyboard_help_open.get_untracked() {
                            focus_element_by_id(SearchPanelTrigger::KeyboardHelp.control_id());
                        }
                    }
                    SearchShortcutAction::FocusSearch => {
                        event.prevent_default();
                        if let Some(input) = search_input.get() {
                            let _ = input.focus();
                        }
                    }
                    SearchShortcutAction::ClosePanel => {
                        event.prevent_default();
                        if let Some(trigger) = search_panel_to_close(
                            keyboard_help_open.get_untracked(),
                            saved_views_open.get_untracked(),
                            recent_open.get_untracked(),
                            alerts_open.get_untracked(),
                        ) {
                            match trigger {
                                SearchPanelTrigger::KeyboardHelp => keyboard_help_open.set(false),
                                SearchPanelTrigger::SavedViews => saved_views_open.set(false),
                                SearchPanelTrigger::Recent => recent_open.set(false),
                                SearchPanelTrigger::Alerts => alerts_open.set(false),
                            }
                            focus_element_by_id(trigger.control_id());
                        } else {
                            selected.set(None);
                            selected_index.set(None);
                        }
                    }
                    SearchShortcutAction::MoveNext => {
                        event.prevent_default();
                        let next = next_selection(selected_index.get_untracked(), results.get_untracked().len(), 1);
                        selected_index.set(next);
                        selected.set(next.and_then(|index| results.get_untracked().get(index).cloned()));
                    }
                    SearchShortcutAction::MovePrevious => {
                        event.prevent_default();
                        let next = next_selection(selected_index.get_untracked(), results.get_untracked().len(), -1);
                        selected_index.set(next);
                        selected.set(next.and_then(|index| results.get_untracked().get(index).cloned()));
                    }
                    SearchShortcutAction::OpenSelected => {
                        if let Some(item) = selected.get_untracked() {
                            keyboard_navigate(&item.href, Default::default());
                        }
                    }
                    SearchShortcutAction::ToggleInspector => {
                        event.prevent_default();
                        let next_open = !inspector_open.get_untracked();
                        inspector_open.set(next_open);
                        if next_open {
                            focus_element_by_id("search-inspector");
                        } else {
                            focus_element_by_id("search-page-root");
                        }
                    }
                    SearchShortcutAction::Export => {
                        event.prevent_default();
                        keyboard_run_export();
                    }
                    SearchShortcutAction::ClearFilters => {
                        event.prevent_default();
                        keyboard_clear_search();
                        if let Some(input) = search_input.get() {
                            let _ = input.focus();
                        }
                    }
                }
            }
        >
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Search"</h1>
                </div>
                <button class="primary-action" type="button" disabled=move || is_loading.get() on:click=move |_| {
                    cursor.set(String::new());
                    button_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                }>
                    {move || if is_loading.get() { "Searching" } else { "Search" }}
                </button>
            </header>

            <form class="search-console search-console-narrow" aria-label="Search records" on:submit=on_submit>
                <label>
                    <span>"Query"</span>
                    <input
                        node_ref=search_input
                        type="search"
                        placeholder="Load, customer, carrier, location, contact"
                        prop:value=move || query.get()
                        on:input=move |event| query.set(event_target_value(&event))
                    />
                </label>
                <label>
                    <span>"Scope"</span>
                    <select
                        prop:value=move || scope.get()
                        on:change=move |event| {
                            scope.set(normalize_scope(Some(&event_target_value(&event))));
                            cursor.set(String::new());
                            select_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }
                    >
                        <option value="all">"All indexed records"</option>
                        <option value="loads">"Loads"</option>
                        <option value="events">"Events / audit"</option>
                        <option value="network">"Network"</option>
                        <option value="customers">"Customers"</option>
                        <option value="carriers">"Carriers"</option>
                        <option value="locations">"Locations"</option>
                        <option value="contacts">"Contacts"</option>
                        <option value="documents">"Documents"</option>
                        <option value="messages">"Messages"</option>
                        <option value="invoices">"Invoices"</option>
                        <option value="tasks">"Tasks"</option>
                        <option value="loadboard">"Loadboard"</option>
                        <option value="tracking">"Tracking"</option>
                        <option value="tenders">"EDI/Tenders"</option>
                        <option value="document_templates">"Document Templates"</option>
                        <option value="shippers">"Shippers"</option>
                        <option value="assets">"Assets"</option>
                        <option value="ltl_orders">"LTL Orders"</option>
                    </select>
                </label>
                <label>
                    <span>"Status"</span>
                    <input
                        type="search"
                        placeholder="Status"
                        prop:value=move || status_filter.get()
                        on:input=move |event| status_filter.set(event_target_value(&event))
                    />
                </label>
                <label>
                    <span>"From"</span>
                    <input type="date" prop:value=move || date_from.get() on:input=move |event| date_from.set(event_target_value(&event))/>
                </label>
                <label>
                    <span>"To"</span>
                    <input type="date" prop:value=move || date_to.get() on:input=move |event| date_to.set(event_target_value(&event))/>
                </label>
                <label>
                    <span>"Limit"</span>
                    <input type="number" min="1" max="100" prop:value=move || limit.get() on:input=move |event| limit.set(event_target_value(&event))/>
                </label>
                <label>
                    <span>"Sort"</span>
                    <select prop:value=move || sort.get() on:change=move |event| sort.set(normalize_sort(Some(&event_target_value(&event))))>
                        <option value="updated_desc">"Newest"</option>
                        <option value="updated_asc">"Oldest"</option>
                        <option value="relevance">"Relevance"</option>
                        <option value="status">"Status"</option>
                    </select>
                </label>
            </form>

            <section class="feature-layout search-stack" class:inspector-closed=move || !inspector_open.get()>
                <section class=move || format!("work-area {}", density.get().layout_class())>
                    <nav class="queue-tabs" aria-label="Search scopes">
                        <button class:active=move || scope.get() == "all" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "all") { return; }
                            scope.set("all".into());
                            cursor.set(String::new());
                            all_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "all")>"All"</button>
                        <button class:active=move || scope.get() == "loads" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "loads") { return; }
                            scope.set("loads".into());
                            cursor.set(String::new());
                            loads_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "loads")>"Loads"</button>
                        <button class:active=move || scope.get() == "events" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "events") { return; }
                            scope.set("events".into());
                            cursor.set(String::new());
                            events_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "events")>"Events"</button>
                        <button class:active=move || scope.get() == "network" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "network") { return; }
                            scope.set("network".into());
                            cursor.set(String::new());
                            network_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "network")>"Network"</button>
                        <button class:active=move || scope.get() == "customers" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "customers") { return; }
                            scope.set("customers".into());
                            cursor.set(String::new());
                            customers_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "customers")>"Customers"</button>
                        <button class:active=move || scope.get() == "carriers" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "carriers") { return; }
                            scope.set("carriers".into());
                            cursor.set(String::new());
                            carriers_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "carriers")>"Carriers"</button>
                        <button class:active=move || scope.get() == "locations" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "locations") { return; }
                            scope.set("locations".into());
                            cursor.set(String::new());
                            locations_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "locations")>"Locations"</button>
                        <button class:active=move || scope.get() == "contacts" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "contacts") { return; }
                            scope.set("contacts".into());
                            cursor.set(String::new());
                            documents_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "contacts")>"Contacts"</button>
                        <button class:active=move || scope.get() == "documents" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "documents") { return; }
                            scope.set("documents".into());
                            cursor.set(String::new());
                            tasks_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "documents")>"Documents"</button>
                        <button class:active=move || scope.get() == "tasks" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "tasks") { return; }
                            scope.set("tasks".into());
                            cursor.set(String::new());
                            tracking_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "tasks")>"Tasks"</button>
                        <button class:active=move || scope.get() == "tracking" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "tracking") { return; }
                            scope.set("tracking".into());
                            cursor.set(String::new());
                            ltl_orders_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "tracking")>"Tracking"</button>
                        <button class:active=move || scope.get() == "ltl_orders" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "ltl_orders") { return; }
                            scope.set("ltl_orders".into());
                            cursor.set(String::new());
                            tenders_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "ltl_orders")>"LTL"</button>
                        <button class:active=move || scope.get() == "tenders" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "tenders") { return; }
                            scope.set("tenders".into());
                            cursor.set(String::new());
                            assets_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "tenders")>"EDI"</button>
                        <button class:active=move || scope.get() == "assets" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "assets") { return; }
                            scope.set("assets".into());
                            cursor.set(String::new());
                            shippers_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "assets")>"Assets"</button>
                        <button class:active=move || scope.get() == "shippers" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "shippers") { return; }
                            scope.set("shippers".into());
                            cursor.set(String::new());
                            invoices_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "shippers")>"Shippers"</button>
                        <button class:active=move || scope.get() == "invoices" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "invoices") { return; }
                            scope.set("invoices".into());
                            cursor.set(String::new());
                            loadboard_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "invoices")>"Invoices"</button>
                        <button class:active=move || scope.get() == "loadboard" on:click=move |_| {
                            if permissions_loaded.get_untracked() && !can_use_scope(&user_permissions.get_untracked(), "loadboard") { return; }
                            scope.set("loadboard".into());
                            cursor.set(String::new());
                            contacts_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        } disabled=move || permissions_loaded.get() && !can_use_scope(&user_permissions.get(), "loadboard")>"Load Boards"</button>
                    </nav>
                    <div class="grid-header">
                        <h2 aria-live="polite" aria-atomic="true">{move || format!("{} results", results.get().len())}</h2>
                        <div class="grid-tools">
                            <span class="filter-count">
                                {move || format!("{} filters", active_filter_count(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)))}
                            </span>
                            <div class="density-toggle" role="group" aria-label="Result density">
                                <button
                                    type="button"
                                    class:active=move || density.get() == SearchDensity::Dense
                                    aria-pressed=move || aria_expanded(density.get() == SearchDensity::Dense)
                                    on:click=move |_| set_density(SearchDensity::Dense)
                                >
                                    {SearchDensity::Dense.label()}
                                </button>
                                <button
                                    type="button"
                                    class:active=move || density.get() == SearchDensity::Comfortable
                                    aria-pressed=move || aria_expanded(density.get() == SearchDensity::Comfortable)
                                    on:click=move |_| set_density(SearchDensity::Comfortable)
                                >
                                    {SearchDensity::Comfortable.label()}
                                </button>
                            </div>
                            <button
                                type="button"
                                aria-expanded=move || aria_expanded(inspector_open.get())
                                aria-controls="search-inspector"
                                on:click=move |_| inspector_open.update(|open| *open = !*open)
                            >
                                {move || if inspector_open.get() { "Hide Inspector" } else { "Show Inspector" }}
                            </button>
                            <button
                                id=SearchPanelTrigger::SavedViews.control_id()
                                type="button"
                                aria-expanded=move || aria_expanded(saved_views_open.get())
                                aria-controls="saved-search-views"
                                aria-label=move || panel_toggle_label(SearchPanelTrigger::SavedViews, saved_views_open.get())
                                disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get())
                                class:permission-disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get())
                                on:click=move |_| {
                                    if permissions_loaded.get_untracked() && !can_use_saved_views(&user_permissions.get_untracked()) { return; }
                                    saved_views_open.update(|open| *open = !*open);
                                    if saved_views_open.get_untracked() {
                                        alerts_open.set(false);
                                        recent_open.set(false);
                                        load_saved_views_for_toggle();
                                    }
                                }
                            >
                                "Saved Views"
                            </button>
                            <button
                                id=SearchPanelTrigger::Recent.control_id()
                                type="button"
                                aria-expanded=move || aria_expanded(recent_open.get())
                                aria-controls="recent-searches-panel"
                                aria-label=move || panel_toggle_label(SearchPanelTrigger::Recent, recent_open.get())
                                disabled=move || permissions_loaded.get() && !can_export_search(&user_permissions.get())
                                class:permission-disabled=move || permissions_loaded.get() && !can_export_search(&user_permissions.get())
                                on:click=move |_| {
                                    if permissions_loaded.get_untracked() && !can_export_search(&user_permissions.get_untracked()) { return; }
                                    recent_open.update(|open| *open = !*open);
                                    if recent_open.get_untracked() {
                                        saved_views_open.set(false);
                                        alerts_open.set(false);
                                        load_recent_for_toggle();
                                    }
                                }
                            >
                                "Recent"
                            </button>
                            <button
                                id=SearchPanelTrigger::Alerts.control_id()
                                type="button"
                                aria-expanded=move || aria_expanded(alerts_open.get())
                                aria-controls="search-alerts-panel"
                                aria-label=move || panel_toggle_label(SearchPanelTrigger::Alerts, alerts_open.get())
                                disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get())
                                class:permission-disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get())
                                on:click=move |_| {
                                    if permissions_loaded.get_untracked() && !can_use_search_alerts(&user_permissions.get_untracked()) { return; }
                                    alerts_open.update(|open| *open = !*open);
                                    if alerts_open.get_untracked() {
                                        saved_views_open.set(false);
                                        recent_open.set(false);
                                        load_alerts_for_toggle();
                                    }
                                }
                            >
                                "Alerts"
                            </button>
                            <button
                                id=SearchPanelTrigger::KeyboardHelp.control_id()
                                type="button"
                                aria-expanded=move || aria_expanded(keyboard_help_open.get())
                                aria-controls="search-keyboard-help"
                                aria-label=move || panel_toggle_label(SearchPanelTrigger::KeyboardHelp, keyboard_help_open.get())
                                on:click=move |_| {
                                    keyboard_help_open.update(|open| *open = !*open);
                                    if !keyboard_help_open.get_untracked() {
                                        focus_element_by_id(SearchPanelTrigger::KeyboardHelp.control_id());
                                    }
                                }
                            >
                                "Keys"
                            </button>
                            <label class="export-format-select">
                                <span>"Format"</span>
                                <select
                                    prop:value=move || export_format.get()
                                    disabled=move || export_loading.get()
                                    on:change=move |event| export_format.set(normalize_export_format(&event_target_value(&event)))
                                >
                                    <option value="csv">"CSV"</option>
                                    <option value="xlsx">"Excel"</option>
                                </select>
                            </label>
                            {move || {
                                if permissions_loaded.get() && !can_export_search(&user_permissions.get()) {
                                    view! {
                                        <button type="button" class="table-link permission-disabled" disabled=true aria-disabled="true">
                                            "Export"
                                        </button>
                                    }.into_view()
                                } else {
                                    let run_export = button_run_export.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="table-link"
                                            disabled=move || export_loading.get()
                                            aria-label="Export selected or filtered search results"
                                            on:click=move |_| run_export()
                                        >
                                            {move || if export_loading.get() { "Exporting" } else { "Export" }}
                                        </button>
                                    }.into_view()
                                }
                            }}
                            <button type="button" aria-label="Clear search filters" on:click=move |_| button_clear_search()>"Clear"</button>
                        </div>
                    </div>
                    {move || error.get().filter(|_| !results.get().is_empty()).map(|message| view! {
                        <div class="search-alert">{message}</div>
                    })}
                    {move || export_error.get().map(|message| view! {
                        <div class="search-alert" role="alert">{message}</div>
                    })}
                    {move || keyboard_help_open.get().then(|| view! {
                        <section
                            id="search-keyboard-help"
                            class="keyboard-help"
                            aria-label="Search keyboard shortcuts"
                            tabindex="-1"
                        >
                            {search_shortcuts().into_iter().map(|shortcut| view! {
                                <div>
                                    <kbd>{shortcut.keys}</kbd>
                                    <span>{shortcut.action}</span>
                                </div>
                            }).collect_view()}
                        </section>
                    })}
                    {move || {
                        let chips = active_filter_chips(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort));
                        (!chips.is_empty()).then(|| view! {
                            <div class="active-filter-row" aria-label="Active search filters">
                                {chips.into_iter().map(|chip| view! {
                                    <a class="filter-chip" href=chip.href aria-label=format!("Remove {} filter", chip.label)>
                                        <span>{chip.label}</span>
                                        <b>{chip.value}</b>
                                        <i aria-hidden="true">"x"</i>
                                    </a>
                                }).collect_view()}
                            </div>
                        })
                    }}
                    {move || is_loading.get().then(|| {
                        let current = current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort);
                        let loading = search_loading_kind(&current, results.get().len());
                        view! {
                            <div class="search-progress" role="status" aria-live="polite">
                                <span></span>
                                <b>{loading.detail()}</b>
                            </div>
                        }
                    })}
                    <div class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    <th>"Result"</th>
                                    <th>"Type"</th>
                                    <th>"Source"</th>
                                    <th>"Status"</th>
                                    <th>"Reference"</th>
                                    <th>"Updated"</th>
                                    <th>"Open"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let current = current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort);
                                    let empty_state = search_empty_state(
                                        &current,
                                        is_loading.get(),
                                        error.get().as_deref(),
                                        results.get().len(),
                                    );

                                    if is_loading.get() && results.get().is_empty() {
                                        view! {
                                            <>
                                                {(0..5).map(|_| view! {
                                                    <tr class="skeleton-row">
                                                        <td data-label="Result"><span class="skeleton-block wide"></span><span class="skeleton-block medium"></span></td>
                                                        <td data-label="Type"><span class="skeleton-block short"></span></td>
                                                        <td data-label="Source"><span class="skeleton-block short"></span></td>
                                                        <td data-label="Status"><span class="skeleton-block short"></span></td>
                                                        <td data-label="Reference"><span class="skeleton-block medium"></span></td>
                                                        <td data-label="Updated"><span class="skeleton-block medium"></span></td>
                                                        <td data-label="Open"><span class="skeleton-block short"></span></td>
                                                    </tr>
                                                }).collect_view()}
                                            </>
                                        }.into_view()
                                    } else if let Some(state) = empty_state {
                                        let focus_search = search_input;
                                        let retry_search = execute_search.clone();
                                        let retry_params = current.clone();
                                        view! {
                                            <tr>
                                                <td colspan="7" class="empty-row">
                                                    <div class="search-empty-state">
                                                        <strong>{state.title}</strong>
                                                        <span>{state.detail}</span>
                                                        <div class="search-empty-actions">
                                                            {state.actions.into_iter().map(|action| {
                                                                match action.kind {
                                                                    EmptyActionKind::FocusSearch => view! {
                                                                        <button
                                                                            type="button"
                                                                            class="empty-action primary"
                                                                            on:click=move |_| {
                                                                                if let Some(input) = focus_search.get() {
                                                                                    let _ = input.focus();
                                                                                }
                                                                            }
                                                                        >
                                                                            {action.label}
                                                                        </button>
                                                                    }.into_view(),
                                                                    EmptyActionKind::Retry => {
                                                                        let retry = retry_search.clone();
                                                                        let params = retry_params.clone();
                                                                        view! {
                                                                            <button
                                                                                type="button"
                                                                                class="empty-action primary"
                                                                                on:click=move |_| retry(params.clone())
                                                                            >
                                                                                {action.label}
                                                                            </button>
                                                                        }.into_view()
                                                                    }
                                                                    EmptyActionKind::Navigate => view! {
                                                                        <a class="empty-action" href=action.href.unwrap_or_else(|| "/search".to_string())>
                                                                            {action.label}
                                                                        </a>
                                                                    }.into_view(),
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                </td>
                                            </tr>
                                        }.into_view()
                                    } else {
                                        grouped_search_results(&results.get()).into_iter().map(|group| {
                                            let group_key = group.key;
                                            let group_label = group.label;
                                            let group_count = group.count;
                                            view! {
                                                <>
                                                    <tr
                                                        class="search-group-row"
                                                        tabindex="0"
                                                        aria-label=format!("{group_label} group with {group_count} results")
                                                    >
                                                        <th colspan="7" scope="rowgroup">
                                                            <span>{group_label}</span>
                                                            <b>{format!("{group_count} results")}</b>
                                                        </th>
                                                    </tr>
                                                    {group.items.into_iter().map(|item| {
                                                        let index = item.flat_index;
                                                        let result = item.result;
                                                        let row_result = result.clone();
                                                        let active_row_id = row_result.id.clone();
                                                        let selected_row_id = row_result.id.clone();
                                                        let focus_row_id = row_result.id.clone();
                                                        let focus_result = result.clone();
                                                        let click_result = result.clone();
                                                        let row_match_reason = match_reason_text(&row_result.match_reason, row_result.matched_fields.clone());
                                                        let row_match_reason_parts = row_match_reason
                                                            .split_once(": ")
                                                            .map(|(label, value)| (label.to_string(), value.to_string()));
                                                        let feedback_result = row_result.clone();
                                                        view! {
                                                            <tr
                                                                data-group=group_key
                                                                class:active-row=move || selected.get().as_ref().map(|item| item.id.as_str()) == Some(active_row_id.as_str())
                                                                tabindex=move || result_row_tabindex(selected.get().as_ref().map(|item| item.id.as_str()) == Some(focus_row_id.as_str()))
                                                                aria-selected=move || aria_expanded(selected.get().as_ref().map(|item| item.id.as_str()) == Some(selected_row_id.as_str()))
                                                                aria-label=format!("Select {} result {} in {}", row_result.result_type.label(), row_result.title, group_label)
                                                                on:focus=move |_| {
                                                                    selected_index.set(Some(index));
                                                                    selected.set(Some(focus_result.clone()));
                                                                }
                                                                on:keydown=move |event| {
                                                                    if should_activate_result_row(&event.key()) {
                                                                        event.prevent_default();
                                                                        selected_index.set(Some(index));
                                                                        selected.set(Some(result.clone()));
                                                                    }
                                                                }
                                                            >
                                                                <td data-label="Result">
                                                                    <button class="link-button" type="button" on:click=move |_| {
                                                                        selected_index.set(Some(index));
                                                                        selected.set(Some(click_result.clone()));
                                                                    }>
                                                                        <HighlightedText text=row_result.title.clone() term=query.get()/>
                                                                    </button>
                                                                    <div class="matched-preview">
                                                                        {row_match_reason_parts.map(|(label, value)| view! {
                                                                            <span class="match-reason"><b>{label}</b>{": "}<HighlightedText text=value term=query.get()/></span>
                                                                        })}
                                                                        {matched_field_preview(row_result.matched_fields.clone()).into_iter().take(2).map(|(label, value)| view! {
                                                                            <span><b>{label}</b>{": "}<HighlightedText text=value term=query.get()/></span>
                                                                        }).collect_view()}
                                                                    </div>
                                                                    <div class="result-feedback-controls" aria-label="Search result feedback">
                                                                        {SEARCH_FEEDBACK_REASONS.into_iter().map(|reason| {
                                                                            let result = feedback_result.clone();
                                                                            view! {
                                                                                <button
                                                                                    type="button"
                                                                                    title=reason.title()
                                                                                    on:click=move |event| {
                                                                                        event.stop_propagation();
                                                                                        let params = current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort);
                                                                                        send_search_feedback(result.clone(), params, reason, copy_feedback);
                                                                                    }
                                                                                >
                                                                                    {reason.label()}
                                                                                </button>
                                                                            }
                                                                        }).collect_view()}
                                                                    </div>
                                                                </td>
                                                                <td data-label="Type">{row_result.result_type.label()}</td>
                                                                <td data-label="Source">{row_result.source.label()}</td>
                                                                <td data-label="Status"><span class="status-chip">{row_result.status.clone()}</span></td>
                                                                <td data-label="Reference">{row_result.reference.clone()}</td>
                                                                <td data-label="Updated">{compact_date(&row_result.updated)}</td>
                                                                <td data-label="Open"><a class="table-link" href=row_result.href.clone()>"Open"</a></td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </>
                                            }
                                        }).collect_view().into_view()
                                    }
                                }}
                            </tbody>
                        </table>
                    </div>
                    {move || next_cursor.get().map(|next| {
                        let load_more_navigate = load_more_base_navigate.clone();
                        view! {
                            <div class="grid-tools search-pagination">
                                <button type="button" on:click=move |_| {
                                    cursor.set(next.clone());
                                    load_more_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                                }>"Next Page"</button>
                            </div>
                        }
                    })}
                </section>

                <aside
                    id="search-inspector"
                    class=move || format!("inspector {}", density.get().layout_class())
                    aria-label="Search result inspector"
                    aria-hidden=move || aria_hidden(inspector_open.get())
                    tabindex="-1"
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{move || selected.get().map(|item| item.title).unwrap_or_else(|| "No selection".into())}</h2>
                    </div>
                    {move || selected.get().map(|item| {
                        let selected_id = item.id.clone();
                        let model = inspector_view_model(&item);
                        let actions = selected_result_actions(
                            &item,
                            &search_export_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)),
                            &user_permissions.get(),
                        );
                        view! {
                            <div class="selected-action-bar" aria-label="Selected result actions">
                                {actions.into_iter().map(|action| {
                                    match action.kind {
                                        SelectedActionKind::CopyId => {
                                            let copy_id = selected_id.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    class=format!("selected-action {}", action.style)
                                                    on:click=move |_| {
                                                        copy_feedback.set(Some("ID copied".to_string()));
                                                        copy_to_clipboard(copy_id.clone());
                                                    }
                                                >
                                                    {action.label}
                                                </button>
                                            }.into_view()
                                        }
                                        SelectedActionKind::Post => {
                                            let href = action.href.unwrap_or_default();
                                            view! {
                                                <button
                                                    type="button"
                                                    class=format!("selected-action {}", action.style)
                                                    data-method=action.method
                                                    on:click=move |_| {
                                                        copy_feedback.set(Some("Action sent".to_string()));
                                                        post_selected_action(href.clone(), copy_feedback);
                                                    }
                                                >
                                                    {action.label}
                                                </button>
                                            }.into_view()
                                        }
                                        SelectedActionKind::Link => {
                                            view! {
                                                <a
                                                    class=format!("selected-action {}", action.style)
                                                    href=action.href.unwrap_or_else(|| "#".to_string())
                                                    data-method=action.method
                                                >
                                                    {action.label}
                                                </a>
                                            }.into_view()
                                        }
                                    }
                                }).collect_view()}
                                {move || copy_feedback.get().map(|message| view! {
                                    <span class="action-feedback" role="status">{message}</span>
                                })}
                            </div>
                            <dl class="inspector-list search-inspector-summary">
                                <div><dt>"Type"</dt><dd>{model.record_type.clone()}</dd></div>
                                <div><dt>"Status"</dt><dd>{model.status.clone()}</dd></div>
                                <div><dt>"Reference"</dt><dd>{model.reference.clone()}</dd></div>
                                <div><dt>"Updated"</dt><dd>{model.updated.clone()}</dd></div>
                            </dl>
                            <section class="search-inspector-section">
                                <h3>"Source Record"</h3>
                                <a class="inspector-source-link" href=model.source_link.href.clone()>{model.source_link.label.clone()}</a>
                            </section>
                            <section class="search-inspector-section">
                                <h3>"Latest Activity"</h3>
                                <p>{model.latest_activity.clone()}</p>
                            </section>
                            <section class="search-inspector-section">
                                <h3>"Why It Matched"</h3>
                                <p><HighlightedText text=model.match_reason.clone() term=query.get()/></p>
                            </section>
                            <section class="search-inspector-section">
                                <h3>"Summary"</h3>
                                <p><HighlightedText text=model.summary.clone() term=query.get()/></p>
                            </section>
                            {(!model.fields.is_empty()).then(|| view! {
                                <section class="matched-fields search-inspector-section">
                                    <h3>"Safe Fields"</h3>
                                    {model.fields.into_iter().map(|field| view! {
                                        <div>
                                            <strong>{field.label}</strong>
                                            <span><HighlightedText text=field.value term=query.get()/></span>
                                        </div>
                                    }).collect_view()}
                                </section>
                            })}
                            <section class="search-inspector-section">
                                <h3>"Related Records"</h3>
                                {if model.related_links.is_empty() {
                                    view! { <p>"No related records in this result."</p> }.into_view()
                                } else {
                                    view! {
                                        <div class="inspector-related-links">
                                            {model.related_links.into_iter().map(|link| view! {
                                                <a href=link.href>{link.label}</a>
                                            }).collect_view()}
                                        </div>
                                    }.into_view()
                                }}
                            </section>
                        }
                    }).unwrap_or_else(|| {
                        let (title, detail) = inspector_empty_state_copy();
                        view! {
                            <>
                                <section class="search-inspector-empty">
                                    <strong>{title}</strong>
                                    <span>{detail}</span>
                                </section>
                            </>
                        }
                    })}
                </aside>

                <aside
                    id="saved-search-views"
                    class="saved-views-panel search-panel-tablet"
                    class:open=move || saved_views_open.get()
                    aria-label="Saved search views"
                    aria-hidden=move || aria_hidden(saved_views_open.get())
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Saved Views"</p>
                        <button
                            type="button"
                            aria-label="Hide saved views and return to Saved Views"
                            on:click=move |_| {
                                saved_views_open.set(false);
                                focus_element_by_id(SearchPanelTrigger::SavedViews.control_id());
                            }
                        >"Hide"</button>
                    </div>
                    <div class="saved-view-form">
                        <input
                            type="text"
                            placeholder="View name"
                            prop:value=move || saved_view_name.get()
                            on:input=move |event| saved_view_name.set(event_target_value(&event))
                        />
                        <button
                            type="button"
                            class="primary-action"
                            class:permission-disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get())
                            disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get())
                            on:click=save_view
                        >"Save View"</button>
                    </div>
                    {move || active_saved_view.get().and_then(|view| {
                        let params = current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort);
                        saved_view_is_dirty(&view, &params).then(|| {
                            let save_view_record = view.clone();
                            let discard_view = view.clone();
                            let save_params = params.clone();
                            let save_as_params = params.clone();
                            let save_reload = dirty_save_reload.clone();
                            let save_as_reload = dirty_save_as_reload.clone();
                            let discard_navigate = dirty_discard_navigate.clone();
                            view! {
                                <div class="saved-view-dirty" role="status">
                                    <strong>{format!("{} changed", view.name)}</strong>
                                    <span>"Unsaved view changes"</span>
                                    <div>
                                        <button type="button" disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get()) on:click=move |_| {
                                            if permissions_loaded.get_untracked() && !can_use_saved_views(&user_permissions.get_untracked()) { return; }
                                            let request = saved_view_request_from_current(&save_view_record, &save_params);
                                            let view_id = save_view_record.id.clone();
                                            let reload = save_reload.clone();
                                            saved_views_loading.set(true);
                                            saved_views_error.set(None);
                                            spawn_local(async move {
                                                let body = serde_json::to_string(&request).unwrap_or_default();
                                                match Request::put(&format!("/api/search/views/{}", view_id))
                                                    .header("Content-Type", "application/json")
                                                    .body(body)
                                                    .expect("valid saved view request")
                                                    .send()
                                                    .await
                                                {
                                                    Ok(response) if response.ok() => {
                                                        match response.json::<SavedSearchView>().await {
                                                            Ok(updated_view) => active_saved_view.set(Some(updated_view)),
                                                            Err(_) => active_saved_view.set(None),
                                                        }
                                                        reload();
                                                    }
                                                    Ok(response) => {
                                                        saved_views_loading.set(false);
                                                        saved_views_error.set(Some(saved_view_error_message(response.status(), "Save failed")));
                                                    }
                                                    Err(_) => {
                                                        saved_views_loading.set(false);
                                                        saved_views_error.set(Some("Save failed".to_string()));
                                                    }
                                                }
                                            });
                                        }>"Save Changes"</button>
                                        <button type="button" disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get()) on:click=move |_| {
                                            if permissions_loaded.get_untracked() && !can_use_saved_views(&user_permissions.get_untracked()) { return; }
                                            let request = saved_view_request(saved_view_name.get_untracked(), &save_as_params);
                                            let reload = save_as_reload.clone();
                                            saved_views_loading.set(true);
                                            saved_views_error.set(None);
                                            spawn_local(async move {
                                                let body = serde_json::to_string(&request).unwrap_or_default();
                                                match Request::post("/api/search/views")
                                                    .header("Content-Type", "application/json")
                                                    .body(body)
                                                    .expect("valid saved view request")
                                                    .send()
                                                    .await
                                                {
                                                    Ok(response) if response.ok() => {
                                                        match response.json::<SavedSearchView>().await {
                                                            Ok(created_view) => active_saved_view.set(Some(created_view)),
                                                            Err(_) => active_saved_view.set(None),
                                                        }
                                                        saved_view_name.set(String::new());
                                                        reload();
                                                    }
                                                    Ok(response) => {
                                                        saved_views_loading.set(false);
                                                        saved_views_error.set(Some(saved_view_error_message(response.status(), "Save failed")));
                                                    }
                                                    Err(_) => {
                                                        saved_views_loading.set(false);
                                                        saved_views_error.set(Some("Save failed".to_string()));
                                                    }
                                                }
                                            });
                                        }>"Save As New"</button>
                                        <button type="button" on:click=move |_| {
                                            active_saved_view.set(Some(discard_view.clone()));
                                            discard_navigate(&search_url(&params_from_saved_view(&discard_view)), Default::default());
                                        }>"Discard"</button>
                                    </div>
                                </div>
                            }
                        })
                    })}
                    {move || saved_views_error.get().map(|message| view! {
                        <div class="panel-error" role="alert">
                            <strong>{panel_error_title(SearchPanelKind::SavedViews)}</strong>
                            <span>{message}</span>
                            <div>
                                {panel_recovery_actions(SearchPanelKind::SavedViews).into_iter().map(|action| {
                                    match action.kind {
                                        PanelRecoveryKind::Retry => {
                                            let retry = saved_views_error_retry.clone();
                                            view! { <button type="button" on:click=move |_| retry()>{action.label}</button> }.into_view()
                                        }
                                        PanelRecoveryKind::Close => view! {
                                            <button type="button" on:click=move |_| {
                                                saved_views_open.set(false);
                                                focus_element_by_id(SearchPanelTrigger::SavedViews.control_id());
                                            }>{action.label}</button>
                                        }.into_view(),
                                        PanelRecoveryKind::Clear => view! {
                                            <button type="button" on:click=move |_| saved_views_error.set(None)>{action.label}</button>
                                        }.into_view(),
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    })}
                    <div class="saved-view-list">
                        {move || {
                            if saved_views_loading.get() && saved_views.get().is_empty() {
                                view! { <div class="preview-message loading-message">{panel_loading_label(SearchPanelLoadingKind::SavedViews)}</div> }.into_view()
                            } else if saved_views.get().is_empty() {
                                view! { <div class="preview-message">"No saved views"</div> }.into_view()
                            } else {
                                saved_views.get().into_iter().map(|view_record| {
                                    let apply_navigate = saved_views_base_navigate.clone();
                                    let rename_reload = load_saved_views.clone();
                                    let pin_reload = load_saved_views.clone();
                                    let default_reload = load_saved_views.clone();
                                    let delete_reload = load_saved_views.clone();
                                    let apply_view = view_record.clone();
                                    let rename_view = view_record.clone();
                                    let pin_view = view_record.clone();
                                    let default_view = view_record.clone();
                                    let delete_view = view_record.clone();
                                    let apply_reload = load_saved_views.clone();
                                    view! {
                                        <article class="saved-view-item">
                                            <div>
                                                <strong>{view_record.name.clone()}</strong>
                                                <span>{saved_view_summary(&view_record)}</span>
                                                <div class="saved-view-badges">
                                                    {view_record.is_default.then(|| view! { <em>"Default"</em> })}
                                                    {view_record.pinned.then(|| view! { <em>"Pinned"</em> })}
                                                    {active_saved_view.get().as_ref().is_some_and(|active| active.id == view_record.id).then(|| view! { <em>"Active"</em> })}
                                                    {saved_view_last_used_label(&view_record).map(|label| view! { <em>{label}</em> })}
                                                </div>
                                            </div>
                                            <div class="saved-view-actions">
                                                <button type="button" on:click=move |_| {
                                                    active_saved_view.set(Some(apply_view.clone()));
                                                    apply_navigate(&search_url(&params_from_saved_view(&apply_view)), Default::default());
                                                    saved_views_open.set(false);
                                                    focus_element_by_id(SearchPanelTrigger::SavedViews.control_id());
                                                    let applied_view = apply_view.clone();
                                                    let reload = apply_reload.clone();
                                                    spawn_local(async move {
                                                        if let Ok(response) = Request::post(&format!("/api/search/views/{}/apply", applied_view.id)).send().await {
                                                            if response.ok() {
                                                                if let Ok(updated_view) = response.json::<SavedSearchView>().await {
                                                                    active_saved_view.set(Some(updated_view));
                                                                }
                                                                reload();
                                                            }
                                                        }
                                                    });
                                                }>"Apply View"</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_saved_views(&user_permissions.get_untracked()) { return; }
                                                    let request = saved_view_request_for_state(&pin_view, !pin_view.pinned, pin_view.is_default);
                                                    let view_id = pin_view.id.clone();
                                                    let update_reload = pin_reload.clone();
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/views/{}", view_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid saved view request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => update_reload(),
                                                            Ok(response) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some(saved_view_error_message(response.status(), "Update failed")));
                                                            }
                                                            Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Update failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>{if view_record.pinned { "Unpin" } else { "Pin" }}</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_saved_views(&user_permissions.get_untracked()) { return; }
                                                    let request = saved_view_request_for_state(&default_view, default_view.pinned, !default_view.is_default);
                                                    let view_id = default_view.id.clone();
                                                    let update_reload = default_reload.clone();
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/views/{}", view_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid saved view request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => update_reload(),
                                                            Ok(response) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some(saved_view_error_message(response.status(), "Update failed")));
                                                            }
                                                            Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Update failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>{if view_record.is_default { "Clear Default" } else { "Default" }}</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_saved_views(&user_permissions.get_untracked()) { return; }
                                                    let name = saved_view_name.get_untracked();
                                                    let request = saved_view_request_for_view(&rename_view, name);
                                                    let view_id = rename_view.id.clone();
                                                    let update_reload = rename_reload.clone();
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/views/{}", view_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid saved view request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => {
                                                                saved_view_name.set(String::new());
                                                                update_reload();
                                                            }
                                                            Ok(response) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some(saved_view_error_message(response.status(), "Rename failed")));
                                                            }
                                                            Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Rename failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Rename View"</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_saved_views(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_saved_views(&user_permissions.get_untracked()) { return; }
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    let view_id = delete_view.id.clone();
                                                    let delete_reload = delete_reload.clone();
                                                    spawn_local(async move {
                                                        match Request::delete(&format!("/api/search/views/{}", view_id)).send().await {
                                                            Ok(response) if response.ok() || response.status() == 204 => delete_reload(),
                                                            Ok(_) | Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Delete failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Delete View"</button>
                                            </div>
                                        </article>
                                    }
                                }).collect_view().into_view()
                            }
                        }}
                    </div>
                </aside>

                <aside
                    id="recent-searches-panel"
                    class="saved-views-panel search-panel-tablet"
                    class:open=move || recent_open.get()
                    aria-label="Recent searches"
                    aria-hidden=move || aria_hidden(recent_open.get())
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Recent"</p>
                        <button
                            type="button"
                            aria-label="Hide recent searches and return to Recent"
                            on:click=move |_| {
                                recent_open.set(false);
                                focus_element_by_id(SearchPanelTrigger::Recent.control_id());
                            }
                        >"Hide"</button>
                    </div>
                    {move || recent_error.get().map(|message| view! {
                        <div class="panel-error" role="alert">
                            <strong>{panel_error_title(SearchPanelKind::Recent)}</strong>
                            <span>{message}</span>
                            <div>
                                {panel_recovery_actions(SearchPanelKind::Recent).into_iter().map(|action| {
                                    match action.kind {
                                        PanelRecoveryKind::Retry => {
                                            let retry = recent_error_retry.clone();
                                            view! { <button type="button" on:click=move |_| retry()>{action.label}</button> }.into_view()
                                        }
                                        PanelRecoveryKind::Close => view! {
                                            <button type="button" on:click=move |_| {
                                                recent_open.set(false);
                                                focus_element_by_id(SearchPanelTrigger::Recent.control_id());
                                            }>{action.label}</button>
                                        }.into_view(),
                                        PanelRecoveryKind::Clear => view! {
                                            <button type="button" on:click=move |_| recent_error.set(None)>{action.label}</button>
                                        }.into_view(),
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    })}
                    <div class="saved-view-list">
                        {move || {
                            if recent_loading.get() && recent_searches.get().is_empty() {
                                view! { <div class="preview-message loading-message">{panel_loading_label(SearchPanelLoadingKind::Recent)}</div> }.into_view()
                            } else if recent_searches.get().is_empty() {
                                view! { <div class="preview-message">"No recent searches"</div> }.into_view()
                            } else {
                                recent_searches.get().into_iter().map(|recent| {
                                    let apply_navigate = recent_base_navigate.clone();
                                    let delete_reload = load_recent_searches.clone();
                                    let apply_recent = recent.clone();
                                    let delete_recent = recent.clone();
                                    view! {
                                        <article class="saved-view-item">
                                            <div>
                                                <strong>{recent_search_title(&recent)}</strong>
                                                <span>{recent_search_summary(&recent)}</span>
                                            </div>
                                            <div class="saved-view-actions">
                                                <button type="button" on:click=move |_| {
                                                    apply_navigate(&search_url(&params_from_recent_search(&apply_recent)), Default::default());
                                                    recent_open.set(false);
                                                    focus_element_by_id(SearchPanelTrigger::Recent.control_id());
                                                }>"Run"</button>
                                                <button type="button" on:click=move |_| {
                                                    let recent_id = delete_recent.id.clone();
                                                    let delete_reload = delete_reload.clone();
                                                    recent_loading.set(true);
                                                    recent_error.set(None);
                                                    spawn_local(async move {
                                                        match Request::delete(&format!("/api/search/recent/{}", recent_id)).send().await {
                                                            Ok(response) if response.ok() || response.status() == 204 => delete_reload(),
                                                            Ok(_) | Err(_) => {
                                                                recent_loading.set(false);
                                                                recent_error.set(Some("Delete failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Delete"</button>
                                            </div>
                                        </article>
                                    }
                                }).collect_view().into_view()
                            }
                        }}
                    </div>
                </aside>

                <aside
                    id="search-alerts-panel"
                    class="saved-views-panel search-panel-tablet"
                    class:open=move || alerts_open.get()
                    aria-label="Search alerts"
                    aria-hidden=move || aria_hidden(alerts_open.get())
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Alerts"</p>
                        <button
                            type="button"
                            aria-label="Hide search alerts and return to Alerts"
                            on:click=move |_| {
                                alerts_open.set(false);
                                focus_element_by_id(SearchPanelTrigger::Alerts.control_id());
                            }
                        >"Hide"</button>
                    </div>
                    <div class="saved-view-form">
                        <input
                            type="text"
                            placeholder="Alert name"
                            prop:value=move || alert_name.get()
                            on:input=move |event| alert_name.set(event_target_value(&event))
                        />
                        <button
                            type="button"
                            class="primary-action"
                            class:permission-disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get())
                            disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get())
                            on:click=save_alert
                        >"Create Alert"</button>
                    </div>
                    {move || alerts_error.get().map(|message| view! {
                        <div class="panel-error" role="alert">
                            <strong>{panel_error_title(SearchPanelKind::Alerts)}</strong>
                            <span>{message}</span>
                            <div>
                                {panel_recovery_actions(SearchPanelKind::Alerts).into_iter().map(|action| {
                                    match action.kind {
                                        PanelRecoveryKind::Retry => {
                                            let retry = alerts_error_retry.clone();
                                            view! { <button type="button" on:click=move |_| retry()>{action.label}</button> }.into_view()
                                        }
                                        PanelRecoveryKind::Close => view! {
                                            <button type="button" on:click=move |_| {
                                                alerts_open.set(false);
                                                focus_element_by_id(SearchPanelTrigger::Alerts.control_id());
                                            }>{action.label}</button>
                                        }.into_view(),
                                        PanelRecoveryKind::Clear => view! {
                                            <button type="button" on:click=move |_| alerts_error.set(None)>{action.label}</button>
                                        }.into_view(),
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    })}
                    <div class="saved-view-list">
                        {move || {
                            if alert_test_loading.get() {
                                view! { <div class="preview-message loading-message">{panel_loading_label(SearchPanelLoadingKind::AlertTest)}</div> }.into_view()
                            } else if alerts_loading.get() && search_alerts.get().is_empty() {
                                view! { <div class="preview-message loading-message">{panel_loading_label(SearchPanelLoadingKind::Alerts)}</div> }.into_view()
                            } else if search_alerts.get().is_empty() {
                                view! { <div class="preview-message">"No alerts"</div> }.into_view()
                            } else {
                                search_alerts.get().into_iter().map(|alert_record| {
                                    let apply_navigate = alerts_base_navigate.clone();
                                    let update_reload = load_search_alerts.clone();
                                    let toggle_reload = load_search_alerts.clone();
                                    let delete_reload = load_search_alerts.clone();
                                    let test_reload = load_search_alerts.clone();
                                    let apply_alert = alert_record.clone();
                                    let rename_alert = alert_record.clone();
                                    let toggle_alert = alert_record.clone();
                                    let delete_alert = alert_record.clone();
                                    let test_alert_record = alert_record.clone();
                                    view! {
                                        <article class="saved-view-item">
                                            <div>
                                                <strong>{alert_record.name.clone()}</strong>
                                                <span>{search_alert_summary(&alert_record)}</span>
                                                <div class="saved-view-badges">
                                                    {alert_record.enabled.then(|| view! { <em>"Enabled"</em> })}
                                                    {(!alert_record.enabled).then(|| view! { <em>"Disabled"</em> })}
                                                    {search_alert_match_label(&alert_record).map(|label| view! { <em>{label}</em> })}
                                                    {search_alert_last_run_label(&alert_record).map(|label| view! { <em>{label}</em> })}
                                                    {search_alert_next_run_label(&alert_record).map(|label| view! { <em>{label}</em> })}
                                                    {alert_record.last_failure.as_ref().filter(|value| !value.trim().is_empty()).map(|_| view! { <em>"Failure"</em> })}
                                                </div>
                                            </div>
                                            <div class="saved-view-actions">
                                                <button type="button" on:click=move |_| {
                                                    apply_navigate(&search_url(&params_from_search_alert(&apply_alert)), Default::default());
                                                    alerts_open.set(false);
                                                    focus_element_by_id(SearchPanelTrigger::Alerts.control_id());
                                                }>"Apply"</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_search_alerts(&user_permissions.get_untracked()) { return; }
                                                    let request = search_alert_request_for_alert(
                                                        &toggle_alert,
                                                        String::new(),
                                                        !toggle_alert.enabled,
                                                    );
                                                    let alert_id = toggle_alert.id.clone();
                                                    let toggle_reload = toggle_reload.clone();
                                                    alerts_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/alerts/{}", alert_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid search alert request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => toggle_reload(),
                                                            Ok(_) | Err(_) => {
                                                                alerts_loading.set(false);
                                                                alerts_error.set(Some("Update failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>{if alert_record.enabled { "Disable" } else { "Enable" }}</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_search_alerts(&user_permissions.get_untracked()) { return; }
                                                    let name = alert_name.get_untracked();
                                                    let request = search_alert_request_for_alert(&rename_alert, name, rename_alert.enabled);
                                                    let alert_id = rename_alert.id.clone();
                                                    let update_reload = update_reload.clone();
                                                    alerts_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/alerts/{}", alert_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid search alert request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => {
                                                                alert_name.set(String::new());
                                                                update_reload();
                                                            }
                                                            Ok(_) | Err(_) => {
                                                                alerts_loading.set(false);
                                                                alerts_error.set(Some("Rename failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Rename"</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_search_alerts(&user_permissions.get_untracked()) { return; }
                                                    let alert_id = test_alert_record.id.clone();
                                                    let test_reload = test_reload.clone();
                                                    alert_test_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        match Request::post(&format!("/api/search/alerts/{}/test", alert_id)).send().await {
                                                            Ok(response) if response.ok() => {
                                                                match response.json::<SearchAlertTestResponse>().await {
                                                                    Ok(test_response) => {
                                                                        alert_test_loading.set(false);
                                                                        alerts_error.set(Some(format!("Test matched {} records", test_response.matched_count)));
                                                                        test_reload();
                                                                    }
                                                                    Err(_) => {
                                                                        alert_test_loading.set(false);
                                                                        alerts_error.set(Some("Test failed".to_string()));
                                                                    }
                                                                }
                                                            }
                                                            Ok(_) | Err(_) => {
                                                                alert_test_loading.set(false);
                                                                alerts_error.set(Some("Test failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Test"</button>
                                                <button type="button" disabled=move || permissions_loaded.get() && !can_use_search_alerts(&user_permissions.get()) on:click=move |_| {
                                                    if permissions_loaded.get_untracked() && !can_use_search_alerts(&user_permissions.get_untracked()) { return; }
                                                    let alert_id = delete_alert.id.clone();
                                                    let delete_reload = delete_reload.clone();
                                                    alerts_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        match Request::delete(&format!("/api/search/alerts/{}", alert_id)).send().await {
                                                            Ok(response) if response.ok() || response.status() == 204 => delete_reload(),
                                                            Ok(_) | Err(_) => {
                                                                alerts_loading.set(false);
                                                                alerts_error.set(Some("Delete failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Delete"</button>
                                            </div>
                                        </article>
                                    }
                                }).collect_view().into_view()
                            }
                        }}
                    </div>
                </aside>
            </section>
        </section>
    }
}

#[component]
fn HighlightedText(text: String, term: String) -> impl IntoView {
    view! {
        <span class="highlighted-text">
            {highlight_segments(&text, &term).into_iter().map(|segment| view! {
                <span class:match-hit=segment.matched>{segment.text}</span>
            }).collect_view()}
        </span>
    }
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn matched_field_preview(fields: Option<Vec<MatchedField>>) -> Vec<(String, String)> {
    fields
        .unwrap_or_default()
        .into_iter()
        .filter(|field| !field.label.trim().is_empty() && !field.value.trim().is_empty())
        .map(|field| (field.label, field.value))
        .collect()
}

fn match_reason_text(reason: &str, fields: Option<Vec<MatchedField>>) -> String {
    let reason = reason.trim();
    if !reason.is_empty() {
        return reason.to_string();
    }

    matched_field_preview(fields)
        .into_iter()
        .next()
        .map(|(label, value)| format!("Matched {label}: {value}"))
        .unwrap_or_default()
}

fn activity_counts_label(activity: &SearchActivity) -> String {
    let values = activity
        .counts
        .iter()
        .filter(|count| count.value > 0 && !count.label.trim().is_empty())
        .map(|count| format!("{} {}", count.value, count.label.trim()))
        .collect::<Vec<_>>();

    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(" | ")
    }
}

fn inspector_view_model(result: &SearchResult) -> InspectorViewModel {
    let fields = matched_field_preview(result.matched_fields.clone())
        .into_iter()
        .filter(|(label, value)| inspector_field_is_safe(label, value))
        .map(|(label, value)| InspectorField {
            label,
            value: safe_inspector_text(&value),
        })
        .filter(|field| field.value != "Restricted")
        .collect::<Vec<_>>();

    InspectorViewModel {
        record_type: result.result_type.label().to_string(),
        status: safe_inspector_text(&result.status),
        reference: safe_inspector_text(&result.reference),
        updated: compact_date(&result.updated),
        latest_activity: latest_activity_label(result),
        source_link: InspectorLink {
            label: source_record_label(result.result_type).to_string(),
            href: result.href.clone(),
        },
        related_links: related_record_links(result),
        match_reason: safe_match_reason(&match_reason_text(
            &result.match_reason,
            result.matched_fields.clone(),
        )),
        summary: safe_inspector_text(&result.summary),
        fields,
    }
}

fn inspector_empty_state_copy() -> (&'static str, &'static str) {
    (
        "Select a result",
        "Choose a row to review match details, source links, activity, and available actions.",
    )
}

fn source_record_label(result_type: SearchResultType) -> &'static str {
    match result_type {
        SearchResultType::Load => "Open Load",
        SearchResultType::Event => "Open Audit Event",
        SearchResultType::Customer => "Open Customer",
        SearchResultType::Carrier => "Open Carrier",
        SearchResultType::Location => "Open Location",
        SearchResultType::Contact => "Open Contact",
        SearchResultType::Document => "Open Document",
        SearchResultType::Message => "Open Message",
        SearchResultType::Invoice => "Open Invoice",
        SearchResultType::Task => "Open Task",
        SearchResultType::LoadboardPost => "Open Load Board",
        SearchResultType::Tracking => "Open Tracking",
        SearchResultType::Tender => "Open Tender",
        SearchResultType::DocumentTemplate => "Open Template",
        SearchResultType::Shipper => "Open Shipper",
        SearchResultType::Asset => "Open Asset",
        SearchResultType::LtlOrder => "Open LTL Order",
        SearchResultType::Unknown => "Open Record",
    }
}

fn latest_activity_label(result: &SearchResult) -> String {
    let counts = activity_counts_label(&result.activity);
    let touched = compact_date(&result.activity.last_touched_at);
    if counts == "-" {
        format!(
            "{} via {}",
            touched,
            result.activity.last_update_source.label()
        )
    } else {
        format!(
            "{} via {} | {}",
            touched,
            result.activity.last_update_source.label(),
            counts
        )
    }
}

fn related_record_links(result: &SearchResult) -> Vec<InspectorLink> {
    let mut links = default_related_relationships(result.result_type)
        .into_iter()
        .map(|label| InspectorLink {
            label: label.to_string(),
            href: related_href(result, label),
        })
        .collect::<Vec<_>>();

    for link in result
        .activity
        .counts
        .iter()
        .filter(|count| count.value > 0)
        .filter_map(|count| {
            let label = related_count_label(&count.label)?;
            Some(InspectorLink {
                label: label.to_string(),
                href: related_href(result, label),
            })
        })
    {
        if !links.iter().any(|existing| existing.label == link.label) {
            links.push(link);
        }
    }

    links
}

fn default_related_relationships(result_type: SearchResultType) -> &'static [&'static str] {
    match result_type {
        SearchResultType::Load => &[
            "Customer",
            "Carrier",
            "Driver",
            "Shipper",
            "Consignee",
            "Documents",
            "Tasks",
            "EDI/Tenders",
            "Tracking",
            "Invoices",
            "LTL Orders",
            "Load Boards",
        ],
        SearchResultType::Tracking => &["Load", "Documents", "Tasks", "EDI/Tenders"],
        SearchResultType::Tender => &["Load", "Customer", "Documents", "Tasks", "Tracking"],
        SearchResultType::Document => &["Load", "Customer", "Carrier", "Tasks", "Invoices"],
        SearchResultType::Task => &["Load", "Customer", "Carrier", "Documents", "Tracking"],
        SearchResultType::Invoice => &["Load", "Customer", "Documents", "Tasks"],
        SearchResultType::LtlOrder => &[
            "Customer",
            "Carrier",
            "Shipper",
            "Consignee",
            "Documents",
            "Tasks",
            "Tracking",
            "Invoices",
        ],
        SearchResultType::LoadboardPost => &["Load", "Carrier", "Tracking", "Tasks"],
        SearchResultType::Customer => &[
            "Contacts",
            "Locations",
            "Loads",
            "Documents",
            "Invoices",
            "EDI/Tenders",
        ],
        SearchResultType::Carrier => &[
            "Contacts",
            "Locations",
            "Loads",
            "Documents",
            "Tracking",
            "Load Boards",
        ],
        SearchResultType::Shipper => &["Customer", "Contacts", "Locations", "Loads", "Documents"],
        SearchResultType::Asset => &["Load", "Driver", "Carrier", "Tracking", "Documents"],
        SearchResultType::Location => &["Customer", "Carrier", "Shipper", "Loads", "Contacts"],
        SearchResultType::Contact => &["Customer", "Carrier", "Shipper", "Loads", "Tasks"],
        SearchResultType::DocumentTemplate => &["Documents", "Loads", "Customers"],
        SearchResultType::Message => &["Load", "Customer", "Carrier", "Documents", "Tasks"],
        SearchResultType::Event | SearchResultType::Unknown => &[],
    }
}

fn related_count_label(label: &str) -> Option<&'static str> {
    let normalized = label.trim().to_ascii_lowercase();
    if normalized.contains("document") || normalized.contains("template") {
        Some("Documents")
    } else if normalized.contains("tracking") {
        Some("Tracking")
    } else if normalized.contains("tender") {
        Some("EDI/Tenders")
    } else if normalized.contains("ltl") {
        Some("LTL Orders")
    } else if normalized.contains("loadboard") || normalized.contains("load board") {
        Some("Load Boards")
    } else if normalized.contains("load") {
        Some("Load")
    } else if normalized.contains("customer") {
        Some("Customer")
    } else if normalized.contains("carrier") {
        Some("Carrier")
    } else if normalized.contains("driver") {
        Some("Driver")
    } else if normalized.contains("shipper") {
        Some("Shipper")
    } else if normalized.contains("consignee") {
        Some("Consignee")
    } else if normalized.contains("task") {
        Some("Tasks")
    } else if normalized.contains("invoice") {
        Some("Invoices")
    } else if normalized.contains("contact") {
        Some("Contacts")
    } else if normalized.contains("location") || normalized.contains("pickup") {
        Some("Locations")
    } else {
        None
    }
}

fn related_href(result: &SearchResult, label: &str) -> String {
    let id = urlencoding::encode(&result.id);
    match label {
        "Load" => format!("/loads?related_id={id}"),
        "Loads" => format!("/loads?related_id={id}"),
        "Customer" => format!("/customers?related_id={id}"),
        "Carrier" => format!("/carriers?related_id={id}"),
        "Driver" => format!("/contact-log?role=driver&entity_id={id}"),
        "Shipper" => format!("/shippers?related_id={id}"),
        "Consignee" => format!("/locations?role=consignee&related_id={id}"),
        "Documents" => format!("/documents?related_id={id}"),
        "Tracking" => format!("/tracking?related_id={id}"),
        "EDI/Tenders" => format!("/edi?related_id={id}"),
        "Tasks" => format!("/tasks?entity_id={id}"),
        "Invoices" => format!("/accounting/invoices?related_id={id}"),
        "LTL Orders" => format!("/ltl-orders?related_id={id}"),
        "Load Boards" => format!("/load-boards?related_id={id}"),
        "Contacts" => format!("/contact-log?entity_id={id}"),
        "Locations" => format!("/locations?related_id={id}"),
        _ => result.href.clone(),
    }
}

fn inspector_field_is_safe(label: &str, value: &str) -> bool {
    !sensitive_text(label) && !sensitive_text(value)
}

fn safe_match_reason(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        return "-".to_string();
    }
    if value.contains("/api/") || sensitive_text(value) {
        "Matched linked system record".to_string()
    } else {
        safe_inspector_text(value)
    }
}

fn safe_inspector_text(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        "-".to_string()
    } else if sensitive_text(value) {
        "Restricted".to_string()
    } else {
        snippet(value, 140)
    }
}

fn sensitive_text(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "private note",
        "private notes",
        "internal note",
        "internal_notes",
        "margin",
        "cost",
        "password",
        "credential",
        "token",
        "secret",
        "payload",
        "provider payload",
        "latitude",
        "longitude",
        "precise coordinate",
        "restricted audit",
        "raw edi",
        "raw provider",
    ]
    .iter()
    .any(|needle| value.contains(needle))
}

fn snippet(value: &str, max_chars: usize) -> String {
    let trimmed = value.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_string()
    } else {
        let mut text = trimmed.chars().take(max_chars).collect::<String>();
        text.push_str("...");
        text
    }
}

fn result_row_tabindex(active: bool) -> &'static str {
    if active {
        "0"
    } else {
        "-1"
    }
}

fn should_activate_result_row(key: &str) -> bool {
    matches!(key, "Enter" | " ")
}

fn aria_expanded(open: bool) -> &'static str {
    if open {
        "true"
    } else {
        "false"
    }
}

fn aria_hidden(open: bool) -> &'static str {
    if open {
        "false"
    } else {
        "true"
    }
}

fn panel_toggle_label(trigger: SearchPanelTrigger, open: bool) -> String {
    if open {
        format!("Hide {}", trigger.label())
    } else {
        format!("Show {}", trigger.label())
    }
}

fn search_shortcuts() -> Vec<SearchShortcut> {
    vec![
        SearchShortcut {
            keys: "/",
            action: "Focus search",
        },
        SearchShortcut {
            keys: "Up / Down",
            action: "Move selection",
        },
        SearchShortcut {
            keys: "I",
            action: "Open or close inspector",
        },
        SearchShortcut {
            keys: "Enter",
            action: "Open selected",
        },
        SearchShortcut {
            keys: "X",
            action: "Export selected or filtered results",
        },
        SearchShortcut {
            keys: "C",
            action: "Clear filters",
        },
        SearchShortcut {
            keys: "Esc",
            action: "Close panel or clear selection",
        },
        SearchShortcut {
            keys: "?",
            action: "Show or hide keys",
        },
    ]
}

fn should_handle_search_shortcut(key: &str, editing: bool) -> bool {
    search_shortcut_action(key, editing).is_some()
}

fn search_shortcut_action(key: &str, editing: bool) -> Option<SearchShortcutAction> {
    match key {
        "Escape" => Some(SearchShortcutAction::ClosePanel),
        _ if editing => None,
        "?" => Some(SearchShortcutAction::ToggleKeys),
        "/" => Some(SearchShortcutAction::FocusSearch),
        "ArrowDown" => Some(SearchShortcutAction::MoveNext),
        "ArrowUp" => Some(SearchShortcutAction::MovePrevious),
        "Enter" => Some(SearchShortcutAction::OpenSelected),
        "i" | "I" => Some(SearchShortcutAction::ToggleInspector),
        "x" | "X" => Some(SearchShortcutAction::Export),
        "c" | "C" => Some(SearchShortcutAction::ClearFilters),
        _ => None,
    }
}

fn search_panel_to_close(
    keyboard_help_open: bool,
    saved_views_open: bool,
    recent_open: bool,
    alerts_open: bool,
) -> Option<SearchPanelTrigger> {
    if keyboard_help_open {
        Some(SearchPanelTrigger::KeyboardHelp)
    } else if saved_views_open {
        Some(SearchPanelTrigger::SavedViews)
    } else if recent_open {
        Some(SearchPanelTrigger::Recent)
    } else if alerts_open {
        Some(SearchPanelTrigger::Alerts)
    } else {
        None
    }
}

fn event_target_is_editable(event: &ev::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .map(|element| {
            let tag = element.tag_name().to_ascii_lowercase();
            matches!(tag.as_str(), "input" | "textarea" | "select")
                || element.has_attribute("contenteditable")
        })
        .unwrap_or(false)
}

fn highlight_segments(text: &str, term: &str) -> Vec<HighlightSegment> {
    let term = term.trim();
    if term.is_empty() {
        return vec![HighlightSegment {
            text: escape_text(text),
            matched: false,
        }];
    }

    let lower_text = text.to_ascii_lowercase();
    let lower_term = term.to_ascii_lowercase();
    let mut segments = Vec::new();
    let mut cursor = 0;

    while let Some(relative_match) = lower_text[cursor..].find(&lower_term) {
        let start = cursor + relative_match;
        let end = start + lower_term.len();

        if start > cursor {
            segments.push(HighlightSegment {
                text: escape_text(&text[cursor..start]),
                matched: false,
            });
        }

        segments.push(HighlightSegment {
            text: escape_text(&text[start..end]),
            matched: true,
        });
        cursor = end;
    }

    if cursor < text.len() {
        segments.push(HighlightSegment {
            text: escape_text(&text[cursor..]),
            matched: false,
        });
    }

    if segments.is_empty() {
        segments.push(HighlightSegment {
            text: escape_text(text),
            matched: false,
        });
    }

    segments
}

fn escape_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn normalize_scope(raw: Option<&str>) -> String {
    match raw.unwrap_or_default().trim() {
        "loads" => "loads".to_string(),
        "events" => "events".to_string(),
        "network" => "network".to_string(),
        "customers" => "customers".to_string(),
        "carriers" => "carriers".to_string(),
        "locations" => "locations".to_string(),
        "contacts" | "contact-log" => "contacts".to_string(),
        "documents" => "documents".to_string(),
        "messages" => "messages".to_string(),
        "invoices" => "invoices".to_string(),
        "tasks" => "tasks".to_string(),
        "loadboard" | "load-boards" => "loadboard".to_string(),
        "tracking" => "tracking".to_string(),
        "tenders" | "edi" | "edi-tenders" | "edi_tenders" => "tenders".to_string(),
        "document_templates" | "document-templates" | "templates" => {
            "document_templates".to_string()
        }
        "shippers" => "shippers".to_string(),
        "assets" => "assets".to_string(),
        "ltl_orders" | "ltl-orders" | "ltl" => "ltl_orders".to_string(),
        _ => "all".to_string(),
    }
}

fn normalize_sort(raw: Option<&str>) -> String {
    match raw.unwrap_or_default().trim() {
        "updated_asc" => "updated_asc".to_string(),
        "relevance" => "relevance".to_string(),
        "status" => "status".to_string(),
        _ => "updated_desc".to_string(),
    }
}

fn current_params(
    query: RwSignal<String>,
    scope: RwSignal<String>,
    status: RwSignal<String>,
    date_from: RwSignal<String>,
    date_to: RwSignal<String>,
    limit: RwSignal<String>,
    cursor: RwSignal<String>,
    sort: RwSignal<String>,
) -> SearchParams {
    SearchParams {
        query: query.get_untracked(),
        scope: scope.get_untracked(),
        status: status.get_untracked(),
        date_from: date_from.get_untracked(),
        date_to: date_to.get_untracked(),
        limit: limit.get_untracked(),
        cursor: cursor.get_untracked(),
        sort: sort.get_untracked(),
    }
}

fn search_api_url(params: &SearchParams) -> String {
    let path = search_url(params);
    path.replacen("/search", "/api/search", 1)
}

fn search_export_url(params: &SearchParams) -> String {
    search_export_url_with_selected_ids(params, &[])
}

fn search_export_url_with_selected_ids(params: &SearchParams, selected_ids: &[String]) -> String {
    search_export_url_with_selected_ids_and_format(params, selected_ids, "csv")
}

fn search_export_url_with_selected_ids_and_format(
    params: &SearchParams,
    selected_ids: &[String],
    format: &str,
) -> String {
    let mut params = params.clone();
    params.cursor.clear();
    let mut url = search_url(&params).replacen("/search", "/api/search/export", 1);
    let selected_ids = selected_ids
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if !selected_ids.is_empty() {
        let separator = if url.contains('?') { '&' } else { '?' };
        let selected = selected_ids.join(",");
        url.push(separator);
        url.push_str("selected_ids=");
        url.push_str(&urlencoding::encode(&selected));
    }
    let format = normalize_export_format(format);
    if format != "csv" {
        let separator = if url.contains('?') { '&' } else { '?' };
        url.push(separator);
        url.push_str("format=");
        url.push_str(&urlencoding::encode(&format));
    }
    url
}

fn normalize_export_format(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "xls" | "xlsx" | "excel" => "xlsx".to_string(),
        _ => "csv".to_string(),
    }
}

fn export_filename_from_disposition(disposition: &str) -> Option<String> {
    disposition
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("filename="))
        .map(|value| value.trim_matches('"').trim())
        .filter(|value| !value.is_empty())
        .map(safe_download_filename)
}

fn safe_download_filename(filename: &str) -> String {
    let safe = filename
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
        .collect::<String>();

    if (safe.ends_with(".csv") && safe.len() > ".csv".len())
        || (safe.ends_with(".xls") && safe.len() > ".xls".len())
    {
        safe
    } else {
        "saber-search-export.csv".to_string()
    }
}

fn download_text_file(filename: &str, text: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let Ok(anchor) = document.create_element("a") else {
        return false;
    };

    let href = format!(
        "data:{};charset=utf-8,{}",
        download_mime_type(filename),
        percent_encode_download_text(text)
    );
    if anchor.set_attribute("href", &href).is_err()
        || anchor
            .set_attribute("download", &safe_download_filename(filename))
            .is_err()
    {
        return false;
    }

    let Some(body) = document.body() else {
        return false;
    };
    if body.append_child(&anchor).is_err() {
        return false;
    }

    if let Ok(element) = anchor.clone().dyn_into::<web_sys::HtmlElement>() {
        element.click();
    }
    let _ = body.remove_child(&anchor);
    true
}

fn download_mime_type(filename: &str) -> &'static str {
    if filename.trim().to_ascii_lowercase().ends_with(".xls") {
        "application/vnd.ms-excel"
    } else {
        "text/csv"
    }
}

fn percent_encode_download_text(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(*byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

impl From<ApiErrorResponse> for OperationalError {
    fn from(response: ApiErrorResponse) -> Self {
        Self::new(
            response
                .error
                .unwrap_or_else(|| "unknown_error".to_string()),
            response.correlation_id,
        )
    }
}

impl OperationalError {
    fn from_status(status: u16) -> Self {
        let code = match status {
            400 => "bad_request",
            401 => "authentication_required",
            403 => "forbidden",
            429 => "rate_limited",
            503 => "database_unconfigured",
            504 => "search_provider_timeout",
            _ => "search_unavailable",
        };

        Self::new(code, None)
    }
}

fn search_error_message(status: u16, error: Option<&OperationalError>) -> String {
    let base = match error.map(|error| error.code.as_str()) {
        Some("database_unconfigured") => "Database unavailable",
        Some("migration_failed") => "Database migration unavailable",
        Some("loadboard_search_unavailable") => "STLoads unavailable",
        Some("search_provider_timeout") => "Search provider timed out",
        Some("search_provider_failed") => "Search provider unavailable",
        Some("rate_limited") => "Search temporarily limited",
        Some("invalid_query") => "Search query unavailable",
        Some("invalid_limit")
        | Some("invalid_cursor")
        | Some("invalid_date_from")
        | Some("invalid_date_to")
        | Some("invalid_sort") => "Search filters unavailable",
        Some("broad_query_requires_scope") => "Choose a narrower scope",
        _ if status == 429 => "Search temporarily limited",
        _ if status == 503 => "Search unavailable",
        _ if status == 504 => "Search provider timed out",
        _ => "Search unavailable",
    };

    with_correlation_id(
        base,
        error.and_then(|error| error.correlation_id.as_deref()),
    )
}

fn export_error_message(status: u16, error: Option<&OperationalError>) -> String {
    let base = match error.map(|error| error.code.as_str()) {
        Some("database_unconfigured") => "Database unavailable",
        Some("migration_failed") => "Database migration unavailable",
        Some("search_provider_timeout") => "Export provider timed out",
        Some("search_provider_failed") => "Export provider unavailable",
        Some("rate_limited") => "Export temporarily limited",
        _ if status == 429 => "Export temporarily limited",
        _ if status == 503 => "Database unavailable",
        _ if status == 504 => "Export provider timed out",
        _ => "Export unavailable",
    };

    with_correlation_id(
        base,
        error.and_then(|error| error.correlation_id.as_deref()),
    )
}

fn panel_error_message(status: u16, fallback: &str, error: Option<&OperationalError>) -> String {
    let base = match error.map(|error| error.code.as_str()) {
        Some("database_unconfigured") => "Database unavailable",
        Some("migration_failed") => "Database migration unavailable",
        Some("rate_limited") => "Panel temporarily limited",
        _ if status == 429 => "Panel temporarily limited",
        _ if status == 503 => "Database unavailable",
        _ => fallback,
    };

    with_correlation_id(
        base,
        error.and_then(|error| error.correlation_id.as_deref()),
    )
}

fn with_correlation_id(message: &str, correlation_id: Option<&str>) -> String {
    correlation_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("{message} | Ref {value}"))
        .unwrap_or_else(|| message.to_string())
}

fn search_error_recovery_detail(error: &str, is_remote: bool) -> String {
    if error.starts_with("Database migration unavailable") {
        "Database migration state needs operator review.".to_string()
    } else if error.starts_with("Database unavailable") {
        "Database connection needs operator review.".to_string()
    } else if error.starts_with("Search provider timed out") {
        "Retry the search or narrow the scope.".to_string()
    } else if error.starts_with("Search provider unavailable") {
        "Retry the search or narrow the scope.".to_string()
    } else if error.starts_with("Search temporarily limited") {
        "Wait briefly before retrying.".to_string()
    } else if error.starts_with("Choose a narrower scope") {
        "Select a specific scope before running a filter-only search.".to_string()
    } else if is_remote {
        "Retry STLoads or broaden the scope.".to_string()
    } else {
        "Retry the search or clear filters.".to_string()
    }
}

fn search_warning_message(warning: &SearchWarning) -> String {
    match warning.code.as_str() {
        "stloads_partial_results" => "STLoads returned partial results".to_string(),
        "stloads_unavailable" => "STLoads unavailable".to_string(),
        "stloads_rate_limited" => "STLoads temporarily limited".to_string(),
        _ => warning.message.clone(),
    }
}

fn search_empty_state(
    params: &SearchParams,
    is_loading: bool,
    error: Option<&str>,
    result_count: usize,
) -> Option<SearchEmptyState> {
    if result_count > 0 {
        return None;
    }

    if is_loading {
        let loading = search_loading_kind(params, result_count);
        return Some(SearchEmptyState {
            title: loading.title().to_string(),
            detail: loading.detail().to_string(),
            actions: Vec::new(),
        });
    }

    if let Some(error) = error {
        let is_remote = error.eq_ignore_ascii_case("STLoads unavailable")
            || normalize_scope(Some(&params.scope)) == "loadboard";
        return Some(SearchEmptyState {
            title: error.to_string(),
            detail: search_error_recovery_detail(error, is_remote),
            actions: vec![
                SearchEmptyAction {
                    label: "Retry".to_string(),
                    href: Some(search_url(params)),
                    kind: EmptyActionKind::Retry,
                },
                SearchEmptyAction {
                    label: if is_remote {
                        "Search All".to_string()
                    } else {
                        "Clear Filters".to_string()
                    },
                    href: Some(empty_state_clear_url(params, is_remote)),
                    kind: EmptyActionKind::Navigate,
                },
            ],
        });
    }

    if params.query.trim().chars().count() < 2 && active_filter_count(params) == 0 {
        return Some(SearchEmptyState {
            title: "Ready to search".to_string(),
            detail: "Enter a load, carrier, customer, or location.".to_string(),
            actions: vec![SearchEmptyAction {
                label: "Focus Search".to_string(),
                href: None,
                kind: EmptyActionKind::FocusSearch,
            }],
        });
    }

    if !params.query.trim().is_empty() && normalize_scope(Some(&params.scope)) == "loadboard" {
        return Some(SearchEmptyState {
            title: "No loadboard matches".to_string(),
            detail: "Broaden to All or clear filters.".to_string(),
            actions: vec![
                SearchEmptyAction {
                    label: "Search All".to_string(),
                    href: Some(empty_state_all_scope_url(params)),
                    kind: EmptyActionKind::Navigate,
                },
                SearchEmptyAction {
                    label: "Clear Filters".to_string(),
                    href: Some("/search".to_string()),
                    kind: EmptyActionKind::Navigate,
                },
            ],
        });
    }

    Some(SearchEmptyState {
        title: "No matching records".to_string(),
        detail: "Clear filters or broaden the scope.".to_string(),
        actions: vec![
            SearchEmptyAction {
                label: "Clear Filters".to_string(),
                href: Some("/search".to_string()),
                kind: EmptyActionKind::Navigate,
            },
            SearchEmptyAction {
                label: "Search All".to_string(),
                href: Some(empty_state_all_scope_url(params)),
                kind: EmptyActionKind::Navigate,
            },
        ],
    })
}

fn search_loading_kind(params: &SearchParams, result_count: usize) -> SearchLoadingKind {
    if normalize_scope(Some(&params.scope)) == "loadboard" {
        return SearchLoadingKind::RemoteStloads;
    }

    if !params.cursor.trim().is_empty() {
        SearchLoadingKind::Pagination
    } else if result_count > 0 {
        SearchLoadingKind::QueryRefresh
    } else {
        SearchLoadingKind::Initial
    }
}

fn panel_loading_label(kind: SearchPanelLoadingKind) -> &'static str {
    match kind {
        SearchPanelLoadingKind::SavedViews => "Loading saved views",
        SearchPanelLoadingKind::Recent => "Loading recent searches",
        SearchPanelLoadingKind::Alerts => "Loading alerts",
        SearchPanelLoadingKind::AlertTest => "Testing alert",
    }
}

fn panel_recovery_actions(kind: SearchPanelKind) -> Vec<PanelRecoveryAction> {
    match kind {
        SearchPanelKind::Results => vec![
            PanelRecoveryAction {
                label: "Retry",
                kind: PanelRecoveryKind::Retry,
            },
            PanelRecoveryAction {
                label: "Clear",
                kind: PanelRecoveryKind::Clear,
            },
        ],
        SearchPanelKind::Inspector => vec![PanelRecoveryAction {
            label: "Clear Selection",
            kind: PanelRecoveryKind::Clear,
        }],
        SearchPanelKind::SavedViews | SearchPanelKind::Recent | SearchPanelKind::Alerts => vec![
            PanelRecoveryAction {
                label: "Retry",
                kind: PanelRecoveryKind::Retry,
            },
            PanelRecoveryAction {
                label: "Close",
                kind: PanelRecoveryKind::Close,
            },
        ],
    }
}

fn panel_error_title(kind: SearchPanelKind) -> &'static str {
    match kind {
        SearchPanelKind::Results => "Search unavailable",
        SearchPanelKind::Inspector => "Inspector unavailable",
        SearchPanelKind::SavedViews => "Saved views unavailable",
        SearchPanelKind::Recent => "Recent searches unavailable",
        SearchPanelKind::Alerts => "Alerts unavailable",
    }
}

fn empty_state_clear_url(params: &SearchParams, force_all_scope: bool) -> String {
    if force_all_scope {
        empty_state_all_scope_url(params)
    } else {
        "/search".to_string()
    }
}

fn empty_state_all_scope_url(params: &SearchParams) -> String {
    let mut next = params.clone();
    next.scope = "all".to_string();
    next.cursor.clear();
    search_url(&next)
}

fn search_url(params: &SearchParams) -> String {
    let mut pairs = Vec::new();
    push_param(&mut pairs, "q", params.query.trim());
    let normalized_scope = normalize_scope(Some(&params.scope));
    if normalized_scope != "all" {
        push_param(&mut pairs, "scope", &normalized_scope);
    }
    push_param(&mut pairs, "status", params.status.trim());
    push_param(&mut pairs, "date_from", params.date_from.trim());
    push_param(&mut pairs, "date_to", params.date_to.trim());
    if params.limit.trim() != "50" {
        push_param(&mut pairs, "limit", params.limit.trim());
    }
    push_param(&mut pairs, "cursor", params.cursor.trim());
    let normalized_sort = normalize_sort(Some(&params.sort));
    if normalized_sort != "updated_desc" {
        push_param(&mut pairs, "sort", &normalized_sort);
    }

    if pairs.is_empty() {
        "/search".to_string()
    } else {
        format!("/search?{}", pairs.join("&"))
    }
}

fn should_apply_default_view_query(query_string: &str) -> bool {
    let query_string = query_string.trim().trim_start_matches('?');
    if query_string.is_empty() {
        return true;
    }

    !query_string.split('&').any(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        matches!(
            key,
            "q" | "scope" | "status" | "date_from" | "date_to" | "limit" | "cursor" | "sort"
        ) && !value.trim().is_empty()
    })
}

fn push_param(pairs: &mut Vec<String>, key: &str, value: &str) {
    if !value.is_empty() {
        pairs.push(format!("{}={}", key, urlencoding::encode(value)));
    }
}

fn saved_view_request(name: String, params: &SearchParams) -> SavedSearchViewRequest {
    saved_view_request_with_state(name, params, false, false)
}

fn saved_view_request_with_state(
    name: String,
    params: &SearchParams,
    pinned: bool,
    is_default: bool,
) -> SavedSearchViewRequest {
    SavedSearchViewRequest {
        name: if name.trim().is_empty() {
            default_saved_view_name(params)
        } else {
            name.trim().to_string()
        },
        query: params.query.trim().to_string(),
        scope: normalize_scope(Some(&params.scope)),
        filters: filters_from_params(params),
        sort: normalize_sort(Some(&params.sort)),
        pinned,
        is_default,
    }
}

fn saved_view_request_for_view(
    view: &SavedSearchView,
    replacement_name: String,
) -> SavedSearchViewRequest {
    SavedSearchViewRequest {
        name: if replacement_name.trim().is_empty() {
            view.name.clone()
        } else {
            replacement_name.trim().to_string()
        },
        query: view.query.clone(),
        scope: normalize_scope(Some(&view.scope)),
        filters: view.filters.clone(),
        sort: normalize_sort(Some(&view.sort)),
        pinned: view.pinned,
        is_default: view.is_default,
    }
}

fn saved_view_request_for_state(
    view: &SavedSearchView,
    pinned: bool,
    is_default: bool,
) -> SavedSearchViewRequest {
    SavedSearchViewRequest {
        name: view.name.clone(),
        query: view.query.clone(),
        scope: normalize_scope(Some(&view.scope)),
        filters: view.filters.clone(),
        sort: normalize_sort(Some(&view.sort)),
        pinned,
        is_default,
    }
}

fn saved_view_request_from_current(
    view: &SavedSearchView,
    params: &SearchParams,
) -> SavedSearchViewRequest {
    SavedSearchViewRequest {
        name: view.name.clone(),
        query: params.query.trim().to_string(),
        scope: normalize_scope(Some(&params.scope)),
        filters: filters_from_params(params),
        sort: normalize_sort(Some(&params.sort)),
        pinned: view.pinned,
        is_default: view.is_default,
    }
}

fn saved_view_is_dirty(view: &SavedSearchView, params: &SearchParams) -> bool {
    let mut current = params.clone();
    current.cursor.clear();
    search_url(&current) != search_url(&params_from_saved_view(view))
}

fn search_alert_request(name: String, enabled: bool, params: &SearchParams) -> SearchAlertRequest {
    SearchAlertRequest {
        name: if name.trim().is_empty() {
            default_alert_name(params)
        } else {
            name.trim().to_string()
        },
        query: params.query.trim().to_string(),
        scope: normalize_scope(Some(&params.scope)),
        filters: filters_from_params(params),
        enabled,
    }
}

fn search_alert_request_for_alert(
    alert: &SearchAlert,
    replacement_name: String,
    enabled: bool,
) -> SearchAlertRequest {
    SearchAlertRequest {
        name: if replacement_name.trim().is_empty() {
            alert.name.clone()
        } else {
            replacement_name.trim().to_string()
        },
        query: alert.query.clone(),
        scope: normalize_scope(Some(&alert.scope)),
        filters: alert.filters.clone(),
        enabled,
    }
}

fn recent_search_request(params: &SearchParams) -> RecentSearchRequest {
    RecentSearchRequest {
        query: params.query.trim().to_string(),
        scope: normalize_scope(Some(&params.scope)),
        filters: filters_from_params(params),
        sort: normalize_sort(Some(&params.sort)),
    }
}

fn record_recent_search<F>(params: SearchParams, reload: Rc<F>)
where
    F: Fn() + 'static,
{
    let request = recent_search_request(&params);

    spawn_local(async move {
        let body = serde_json::to_string(&request).unwrap_or_default();
        if let Ok(response) = Request::post("/api/search/recent")
            .header("Content-Type", "application/json")
            .body(body)
            .expect("valid recent search request")
            .send()
            .await
        {
            if response.ok() {
                reload();
            }
        }
    });
}

fn filters_from_params(params: &SearchParams) -> serde_json::Value {
    serde_json::json!({
        "status": params.status.trim(),
        "date_from": params.date_from.trim(),
        "date_to": params.date_to.trim(),
        "limit": params.limit.trim(),
    })
}

fn params_from_saved_view(view: &SavedSearchView) -> SearchParams {
    SearchParams {
        query: view.query.clone(),
        scope: normalize_scope(Some(&view.scope)),
        status: view
            .filters
            .get("status")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_from: view
            .filters
            .get("date_from")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_to: view
            .filters
            .get("date_to")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        limit: view
            .filters
            .get("limit")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("50")
            .to_string(),
        cursor: String::new(),
        sort: normalize_sort(Some(&view.sort)),
    }
}

fn params_from_search_alert(alert: &SearchAlert) -> SearchParams {
    SearchParams {
        query: alert.query.clone(),
        scope: normalize_scope(Some(&alert.scope)),
        status: alert
            .filters
            .get("status")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_from: alert
            .filters
            .get("date_from")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_to: alert
            .filters
            .get("date_to")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        limit: alert
            .filters
            .get("limit")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("50")
            .to_string(),
        cursor: String::new(),
        sort: "updated_desc".to_string(),
    }
}

fn params_from_recent_search(recent: &RecentSearch) -> SearchParams {
    SearchParams {
        query: recent.query.clone(),
        scope: normalize_scope(Some(&recent.scope)),
        status: recent
            .filters
            .get("status")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_from: recent
            .filters
            .get("date_from")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_to: recent
            .filters
            .get("date_to")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        limit: recent
            .filters
            .get("limit")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("50")
            .to_string(),
        cursor: String::new(),
        sort: normalize_sort(Some(&recent.sort)),
    }
}

fn saved_view_summary(view: &SavedSearchView) -> String {
    let scope = normalize_scope(Some(&view.scope));
    let query = if view.query.trim().is_empty() {
        "filters".to_string()
    } else {
        view.query.clone()
    };

    let fallback_timestamp = compact_date(if view.updated_at.is_empty() {
        &view.created_at
    } else {
        &view.updated_at
    });
    let timestamp =
        saved_view_last_used_label(view).unwrap_or_else(|| format!("Updated {fallback_timestamp}"));

    let prefix = saved_view_flags(view);
    if timestamp.is_empty() {
        format!("{prefix}{scope} | {query}")
    } else {
        format!("{prefix}{scope} | {query} | {timestamp}")
    }
}

fn saved_view_last_used_label(view: &SavedSearchView) -> Option<String> {
    view.last_used_at
        .as_deref()
        .map(compact_date)
        .filter(|value| !value.is_empty())
        .map(|value| format!("Used {value}"))
}

fn saved_view_flags(view: &SavedSearchView) -> String {
    match (view.is_default, view.pinned) {
        (true, true) => "default | pinned | ".to_string(),
        (true, false) => "default | ".to_string(),
        (false, true) => "pinned | ".to_string(),
        (false, false) => String::new(),
    }
}

fn saved_view_error_message(status: u16, fallback: &str) -> String {
    if status == 409 {
        "Saved view name already exists".to_string()
    } else if status == 429 {
        "Saved views temporarily limited".to_string()
    } else {
        fallback.to_string()
    }
}

fn recent_search_title(recent: &RecentSearch) -> String {
    if recent.query.trim().is_empty() {
        format!("{} search", normalize_scope(Some(&recent.scope)))
    } else {
        recent.query.clone()
    }
}

fn recent_search_summary(recent: &RecentSearch) -> String {
    let scope = normalize_scope(Some(&recent.scope));
    let timestamp = compact_date(&recent.last_used_at);

    if timestamp.is_empty() {
        scope
    } else {
        format!("{scope} | {timestamp}")
    }
}

fn default_saved_view_name(params: &SearchParams) -> String {
    let scope = normalize_scope(Some(&params.scope));
    if params.query.trim().is_empty() {
        format!("{scope} search")
    } else {
        format!("{} | {}", scope, params.query.trim())
    }
}

fn search_alert_summary(alert: &SearchAlert) -> String {
    let scope = normalize_scope(Some(&alert.scope));
    let query = if alert.query.trim().is_empty() {
        "filters".to_string()
    } else {
        alert.query.clone()
    };
    let state = if alert.enabled { "enabled" } else { "disabled" };
    let checked = alert
        .last_run_at
        .as_deref()
        .or(alert.last_checked_at.as_deref())
        .map(compact_date)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "not run".to_string());

    format!("{scope} | {query} | {state} | {checked}")
}

fn search_alert_match_label(alert: &SearchAlert) -> Option<String> {
    alert
        .last_matched_count
        .map(|count| format!("{} matched", count.max(0)))
}

fn search_alert_last_run_label(alert: &SearchAlert) -> Option<String> {
    alert
        .last_run_at
        .as_deref()
        .map(compact_date)
        .filter(|value| !value.is_empty())
        .map(|value| format!("Run {value}"))
}

fn search_alert_next_run_label(alert: &SearchAlert) -> Option<String> {
    alert
        .next_run_at
        .as_deref()
        .map(compact_date)
        .filter(|value| !value.is_empty())
        .map(|value| format!("Next {value}"))
}

fn default_alert_name(params: &SearchParams) -> String {
    let scope = normalize_scope(Some(&params.scope));
    if params.query.trim().is_empty() {
        format!("{scope} alert")
    } else {
        format!("{} | {}", scope, params.query.trim())
    }
}

fn active_filter_count(params: &SearchParams) -> usize {
    active_filter_chips(params).len()
}

fn active_filter_chips(params: &SearchParams) -> Vec<ActiveFilterChip> {
    let mut chips = Vec::new();
    let query = params.query.trim();
    let scope = normalize_scope(Some(&params.scope));
    let sort = normalize_sort(Some(&params.sort));

    if !query.is_empty() {
        chips.push(filter_chip(params, "Query", query, |next| {
            next.query.clear();
        }));
    }

    if scope != "all" {
        chips.push(filter_chip(params, "Scope", scope_label(&scope), |next| {
            next.scope = "all".to_string();
        }));
    }

    if scope == "loadboard" {
        chips.push(filter_chip(params, "STLoads", "Included", |next| {
            next.scope = "all".to_string();
        }));
    }

    if !params.status.trim().is_empty() {
        chips.push(filter_chip(
            params,
            "Status",
            params.status.trim(),
            |next| {
                next.status.clear();
            },
        ));
    }

    if !params.date_from.trim().is_empty() {
        chips.push(filter_chip(
            params,
            "From",
            params.date_from.trim(),
            |next| {
                next.date_from.clear();
            },
        ));
    }

    if !params.date_to.trim().is_empty() {
        chips.push(filter_chip(params, "To", params.date_to.trim(), |next| {
            next.date_to.clear();
        }));
    }

    if sort != "updated_desc" {
        chips.push(filter_chip(params, "Sort", sort_label(&sort), |next| {
            next.sort = "updated_desc".to_string();
        }));
    }

    if params.limit.trim() != "50" {
        chips.push(filter_chip(params, "Limit", params.limit.trim(), |next| {
            next.limit = "50".to_string();
        }));
    }

    chips
}

fn filter_chip(
    params: &SearchParams,
    label: &str,
    value: &str,
    remove: impl FnOnce(&mut SearchParams),
) -> ActiveFilterChip {
    let mut next = params.clone();
    next.cursor.clear();
    remove(&mut next);

    ActiveFilterChip {
        label: label.to_string(),
        value: value.to_string(),
        href: search_url(&next),
    }
}

fn scope_label(scope: &str) -> &'static str {
    match scope {
        "loads" => "Loads",
        "events" => "Events",
        "network" => "Network",
        "customers" => "Customers",
        "carriers" => "Carriers",
        "locations" => "Locations",
        "contacts" => "Contacts",
        "documents" => "Documents",
        "messages" => "Messages",
        "invoices" => "Invoices",
        "tasks" => "Tasks",
        "loadboard" => "Loadboard",
        "tracking" => "Tracking",
        "tenders" => "EDI/Tenders",
        "document_templates" => "Document Templates",
        "shippers" => "Shippers",
        "assets" => "Assets",
        "ltl_orders" => "LTL Orders",
        _ => "All",
    }
}

fn sort_label(sort: &str) -> &'static str {
    match sort {
        "updated_asc" => "Oldest",
        "relevance" => "Relevance",
        "status" => "Status",
        _ => "Newest",
    }
}

fn next_selection(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }

    let current = current.unwrap_or(0) as isize;
    let max = (len - 1) as isize;
    Some((current + delta).clamp(0, max) as usize)
}

fn grouped_search_results(results: &[SearchResult]) -> Vec<SearchResultGroup> {
    SEARCH_GROUP_ORDER
        .iter()
        .filter_map(|meta| {
            let items = results
                .iter()
                .cloned()
                .enumerate()
                .filter(|(_, result)| meta.result_types.contains(&result.result_type))
                .map(|(flat_index, result)| GroupedSearchResult { flat_index, result })
                .collect::<Vec<_>>();

            (!items.is_empty()).then_some(SearchResultGroup {
                key: meta.key,
                label: meta.label,
                count: items.len(),
                items,
            })
        })
        .collect()
}

fn selected_result_actions(
    result: &SearchResult,
    export_href: &str,
    permissions: &[String],
) -> Vec<SelectedActionItem> {
    let mut actions = Vec::new();

    let open_action = result
        .actions
        .as_ref()
        .and_then(|items| {
            items
                .iter()
                .find(|action| action.label.eq_ignore_ascii_case("open"))
        })
        .map(|action| action_item_from_search_action(action, "primary"))
        .unwrap_or_else(|| SelectedActionItem {
            label: "Open".to_string(),
            href: Some(result.href.clone()),
            method: "GET".to_string(),
            kind: SelectedActionKind::Link,
            style: "primary".to_string(),
        });
    actions.push(open_action);

    actions.push(SelectedActionItem {
        label: "Copy ID".to_string(),
        href: None,
        method: "LOCAL".to_string(),
        kind: SelectedActionKind::CopyId,
        style: "secondary".to_string(),
    });

    if can_create_task_for(result.result_type) && can_create_task(permissions) {
        actions.push(SelectedActionItem {
            label: "Create Task".to_string(),
            href: Some(create_task_href(result)),
            method: "GET".to_string(),
            kind: SelectedActionKind::Link,
            style: "secondary".to_string(),
        });
    }

    if can_export_search(permissions) {
        actions.push(SelectedActionItem {
            label: "Export".to_string(),
            href: Some(export_href.to_string()),
            method: "GET".to_string(),
            kind: SelectedActionKind::Link,
            style: "secondary".to_string(),
        });
    }

    if let Some(extra_actions) = &result.actions {
        actions.extend(
            extra_actions
                .iter()
                .filter(|action| !action.label.eq_ignore_ascii_case("open"))
                .filter(|action| action_allowed(action, permissions))
                .map(|action| action_item_from_search_action(action, &action.kind)),
        );
    }

    actions
}

fn has_permission(permissions: &[String], permission: &str) -> bool {
    let permission = permission.trim();
    !permission.is_empty()
        && permissions
            .iter()
            .any(|value| value.trim().eq_ignore_ascii_case(permission))
}

fn can_export_search(permissions: &[String]) -> bool {
    has_permission(permissions, "search.read")
}

fn can_create_task(permissions: &[String]) -> bool {
    has_permission(permissions, "search.read")
}

fn can_use_saved_views(permissions: &[String]) -> bool {
    has_permission(permissions, "search.read")
}

fn can_use_search_alerts(permissions: &[String]) -> bool {
    has_permission(permissions, "search.read")
}

fn can_use_loadboard_actions(permissions: &[String]) -> bool {
    has_permission(permissions, "search.loads")
}

fn action_allowed(action: &SearchAction, permissions: &[String]) -> bool {
    action
        .permission
        .as_deref()
        .map(|permission| has_permission(permissions, permission))
        .unwrap_or(true)
}

fn can_use_scope(permissions: &[String], scope: &str) -> bool {
    if !has_permission(permissions, "search.read") {
        return false;
    }

    match normalize_scope(Some(scope)).as_str() {
        "all" => true,
        "loads" | "loadboard" | "tracking" | "tenders" | "ltl_orders" => {
            can_use_loadboard_actions(permissions)
        }
        "events" => has_permission(permissions, "search.admin"),
        "network" | "customers" | "carriers" | "locations" | "contacts" | "shippers" | "assets" => {
            has_permission(permissions, "search.network")
        }
        "documents" | "messages" | "document_templates" => {
            has_permission(permissions, "search.documents")
        }
        "invoices" => has_permission(permissions, "search.accounting"),
        "tasks" => true,
        _ => false,
    }
}

fn action_item_from_search_action(
    action: &SearchAction,
    fallback_style: &str,
) -> SelectedActionItem {
    SelectedActionItem {
        label: action.label.clone(),
        href: Some(action.href.clone()),
        method: action.method.clone(),
        kind: if action.method.eq_ignore_ascii_case("POST") {
            SelectedActionKind::Post
        } else {
            SelectedActionKind::Link
        },
        style: if action.kind.trim().is_empty() {
            fallback_style.to_string()
        } else {
            action.kind.clone()
        },
    }
}

fn can_create_task_for(result_type: SearchResultType) -> bool {
    !matches!(
        result_type,
        SearchResultType::Event | SearchResultType::Task
    )
}

fn create_task_href(result: &SearchResult) -> String {
    format!(
        "/tasks?entity_type={}&entity_id={}&title={}",
        result_type_entity(result.result_type),
        urlencoding::encode(&result.id),
        urlencoding::encode(&format!("Follow up {}", result.title))
    )
}

fn result_type_entity(result_type: SearchResultType) -> &'static str {
    match result_type {
        SearchResultType::Load => "load",
        SearchResultType::Event => "event",
        SearchResultType::Customer => "customer",
        SearchResultType::Carrier => "carrier",
        SearchResultType::Location => "location",
        SearchResultType::Contact => "contact",
        SearchResultType::Document => "document",
        SearchResultType::Message => "message",
        SearchResultType::Invoice => "invoice",
        SearchResultType::Task => "task",
        SearchResultType::LoadboardPost => "loadboard_post",
        SearchResultType::Tracking => "tracking",
        SearchResultType::Tender => "tender",
        SearchResultType::DocumentTemplate => "document_template",
        SearchResultType::Shipper => "shipper",
        SearchResultType::Asset => "asset",
        SearchResultType::LtlOrder => "ltl_order",
        SearchResultType::Unknown => "record",
    }
}

fn default_search_contract_version() -> String {
    "search.v1".to_string()
}

fn search_correlation_id(operation: &str, request_token: u64) -> String {
    let operation = operation
        .trim()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let operation = if operation.is_empty() {
        "search"
    } else {
        operation.as_str()
    };

    format!("sabertms-{operation}-{request_token}")
}

#[cfg(target_arch = "wasm32")]
fn copy_to_clipboard(value: String) {
    spawn_local(async move {
        let Some(clipboard) = web_sys::window().map(|window| window.navigator().clipboard()) else {
            return;
        };
        let _ = wasm_bindgen_futures::JsFuture::from(clipboard.write_text(&value)).await;
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_to_clipboard(_value: String) {}

impl SearchFeedbackReason {
    fn code(self) -> &'static str {
        match self {
            Self::WrongResult => "wrong_result",
            Self::MissingResult => "missing_result",
            Self::StaleResult => "stale_result",
            Self::DuplicateResult => "duplicate_result",
            Self::NotUseful => "not_useful",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::WrongResult => "Wrong",
            Self::MissingResult => "Missing",
            Self::StaleResult => "Stale",
            Self::DuplicateResult => "Duplicate",
            Self::NotUseful => "Not useful",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::WrongResult => "Mark this as the wrong result",
            Self::MissingResult => "Mark the expected result as missing",
            Self::StaleResult => "Mark this result as stale",
            Self::DuplicateResult => "Mark this as a duplicate result",
            Self::NotUseful => "Mark this result as not useful",
        }
    }
}

fn search_feedback_request(
    result: &SearchResult,
    params: &SearchParams,
    reason: SearchFeedbackReason,
    correlation_id: String,
) -> SearchFeedbackRequest {
    SearchFeedbackRequest {
        query: safe_feedback_query(&params.query),
        scope: normalize_scope(Some(&params.scope)),
        result_id: safe_feedback_identity(&result.id),
        result_type: result_type_entity(result.result_type).to_string(),
        reason: reason.code().to_string(),
        idempotency_key: format!("{}:{}:{}", result.id, reason.code(), correlation_id),
        correlation_id,
    }
}

fn safe_feedback_query(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if feedback_text_is_restricted(trimmed) {
        return "[redacted]".to_string();
    }
    trimmed.chars().take(160).collect()
}

fn safe_feedback_identity(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() || feedback_text_is_restricted(trimmed) || trimmed.contains("/api/") {
        return "unknown".to_string();
    }
    trimmed.chars().take(160).collect()
}

fn feedback_text_is_restricted(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    [
        "password",
        "credential",
        "secret",
        "token",
        "cookie",
        "authorization",
        "private note",
        "internal note",
        "margin",
        "profit",
        "cost",
        "latitude",
        "longitude",
        "tenant_id",
        "company_id",
        "raw payload",
    ]
    .iter()
    .any(|term| lower.contains(term))
}

fn send_search_feedback(
    result: SearchResult,
    params: SearchParams,
    reason: SearchFeedbackReason,
    feedback: RwSignal<Option<String>>,
) {
    spawn_local(async move {
        let correlation_id = search_correlation_id("feedback", result.id.len() as u64);
        let request = search_feedback_request(&result, &params, reason, correlation_id.clone());
        let builder = match Request::post("/api/search/quality/feedback")
            .header("x-correlation-id", &correlation_id)
            .json(&request)
        {
            Ok(builder) => builder,
            Err(_) => {
                feedback.set(Some("Feedback unavailable".to_string()));
                return;
            }
        };

        match builder.send().await {
            Ok(response) if response.ok() => {
                feedback.set(Some("Feedback recorded".to_string()));
            }
            Ok(_) | Err(_) => feedback.set(Some("Feedback failed".to_string())),
        }
    });
}

fn post_selected_action(href: String, feedback: RwSignal<Option<String>>) {
    spawn_local(async move {
        let correlation_id = search_correlation_id("action", href.len() as u64);
        match Request::post(&href)
            .header("x-correlation-id", &correlation_id)
            .send()
            .await
        {
            Ok(response) if response.ok() => feedback.set(Some("Action complete".to_string())),
            Ok(_) | Err(_) => feedback.set(Some("Action failed".to_string())),
        }
    });
}

fn search_density_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.search.density.{user}")
}

#[cfg(target_arch = "wasm32")]
fn read_search_density(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_search_density(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_search_density(key: &str, density: SearchDensity) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, density.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_search_density(_key: &str, density: SearchDensity) {
    let _ = density.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn focus_element_by_id(id: &str) {
    if let Some(element) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = element.focus();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_element_by_id(_id: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> SearchParams {
        SearchParams {
            query: "SBR".to_string(),
            scope: "all".to_string(),
            status: String::new(),
            date_from: String::new(),
            date_to: String::new(),
            limit: "50".to_string(),
            cursor: String::new(),
            sort: "updated_desc".to_string(),
        }
    }

    fn search_result(
        result_type: SearchResultType,
        actions: Option<Vec<SearchAction>>,
    ) -> SearchResult {
        SearchResult {
            id: "result-1".to_string(),
            title: "SBR-100".to_string(),
            result_type,
            status: "entered".to_string(),
            reference: "SBR-100".to_string(),
            updated: "2026-05-23T01:00:00Z".to_string(),
            summary: "Summary".to_string(),
            match_reason: "Matched Load Number: SBR-100".to_string(),
            href: "/loads/result-1".to_string(),
            source: SearchResultSource::SaberTms,
            activity: SearchActivity {
                last_touched_at: "2026-05-23T01:00:00Z".to_string(),
                last_update_source: SearchResultSource::SaberTms,
                counts: Vec::new(),
            },
            score: None,
            matched_fields: None,
            actions,
        }
    }

    fn search_action(label: &str, href: &str, method: &str, kind: &str) -> SearchAction {
        SearchAction {
            label: label.to_string(),
            href: href.to_string(),
            method: method.to_string(),
            permission: None,
            kind: kind.to_string(),
        }
    }

    fn permissioned_search_action(
        label: &str,
        href: &str,
        method: &str,
        kind: &str,
        permission: &str,
    ) -> SearchAction {
        SearchAction {
            label: label.to_string(),
            href: href.to_string(),
            method: method.to_string(),
            permission: Some(permission.to_string()),
            kind: kind.to_string(),
        }
    }

    #[test]
    fn search_feedback_reasons_cover_required_operator_choices() {
        let reasons: Vec<_> = SEARCH_FEEDBACK_REASONS
            .into_iter()
            .map(|reason| (reason.code(), reason.label()))
            .collect();

        assert_eq!(
            reasons,
            vec![
                ("wrong_result", "Wrong"),
                ("missing_result", "Missing"),
                ("stale_result", "Stale"),
                ("duplicate_result", "Duplicate"),
                ("not_useful", "Not useful"),
            ]
        );
    }

    #[test]
    fn search_feedback_request_uses_safe_query_scope_and_result_identity() {
        let mut params = params();
        params.query = "SBR private note password margin latitude 40.0".to_string();
        params.scope = "loads".to_string();
        let result = search_result(SearchResultType::Load, None);

        let request = search_feedback_request(
            &result,
            &params,
            SearchFeedbackReason::WrongResult,
            "corr-123".to_string(),
        );
        let json = serde_json::to_string(&request).expect("serialize feedback request");

        assert_eq!(request.query, "[redacted]");
        assert_eq!(request.scope, "loads");
        assert_eq!(request.result_id, "result-1");
        assert_eq!(request.result_type, "load");
        assert_eq!(request.reason, "wrong_result");
        assert!(json.contains("corr-123"));
        assert!(!json.contains("private note"));
        assert!(!json.contains("password"));
        assert!(!json.contains("margin"));
        assert!(!json.contains("latitude"));
    }

    #[test]
    fn search_feedback_payload_omits_result_snippets_and_private_fields() {
        let params = params();
        let mut result = search_result(SearchResultType::Document, None);
        result.summary = "Private note: margin and credentials are here".to_string();
        result.match_reason = "Matched raw payload: token secret".to_string();
        result.matched_fields = Some(vec![MatchedField {
            label: "Internal Note".to_string(),
            value: "password=secret".to_string(),
        }]);

        let request = search_feedback_request(
            &result,
            &params,
            SearchFeedbackReason::NotUseful,
            "corr-456".to_string(),
        );
        let json = serde_json::to_string(&request).expect("serialize feedback request");

        assert!(!json.contains("Private note"));
        assert!(!json.contains("credentials"));
        assert!(!json.contains("raw payload"));
        assert!(!json.contains("password=secret"));
        assert!(json.contains("not_useful"));
    }

    #[test]
    fn search_feedback_controls_and_route_are_rendered_from_result_rows() {
        let source = include_str!("search.rs");

        assert!(source.contains("result-feedback-controls"));
        assert!(source.contains("Search result feedback"));
        assert!(source.contains("/api/search/quality/feedback"));
        for reason in SEARCH_FEEDBACK_REASONS {
            assert!(source.contains(reason.code()));
        }
    }

    #[test]
    fn active_filter_count_ignores_defaults() {
        let mut params = params();
        params.query.clear();

        assert_eq!(active_filter_count(&params), 0);
    }

    #[test]
    fn active_filter_count_tracks_non_default_filters() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.sort = "status".to_string();

        assert_eq!(active_filter_count(&params), 4);
    }

    #[test]
    fn active_filter_chips_include_query_scope_dates_sort_limit_and_stloads_scope() {
        let mut params = params();
        params.query = " Dallas ".to_string();
        params.scope = "loadboard".to_string();
        params.status = "posted".to_string();
        params.date_from = "2026-05-01".to_string();
        params.date_to = "2026-05-23".to_string();
        params.limit = "25".to_string();
        params.sort = "relevance".to_string();
        params.cursor = "50".to_string();

        let chips = active_filter_chips(&params);

        assert_eq!(
            chips
                .iter()
                .map(|chip| format!("{}={}", chip.label, chip.value))
                .collect::<Vec<_>>(),
            vec![
                "Query=Dallas",
                "Scope=Loadboard",
                "STLoads=Included",
                "Status=posted",
                "From=2026-05-01",
                "To=2026-05-23",
                "Sort=Relevance",
                "Limit=25"
            ]
        );
        assert_eq!(chips[0].href, "/search?scope=loadboard&status=posted&date_from=2026-05-01&date_to=2026-05-23&limit=25&sort=relevance");
        assert_eq!(
            chips[1].href,
            "/search?q=Dallas&status=posted&date_from=2026-05-01&date_to=2026-05-23&limit=25&sort=relevance"
        );
        assert!(chips.iter().all(|chip| !chip.href.contains("cursor=")));
    }

    #[test]
    fn active_filter_count_matches_chip_count() {
        let mut params = params();
        params.query = "SBR".to_string();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();

        assert_eq!(
            active_filter_count(&params),
            active_filter_chips(&params).len()
        );
    }

    #[test]
    fn search_density_normalizes_storage_values() {
        assert_eq!(
            SearchDensity::from_storage(Some("dense")),
            SearchDensity::Dense
        );
        assert_eq!(
            SearchDensity::from_storage(Some("comfortable")),
            SearchDensity::Comfortable
        );
        assert_eq!(SearchDensity::from_storage(Some("")), SearchDensity::Dense);
        assert_eq!(
            SearchDensity::from_storage(None),
            SearchDensity::Comfortable
        );
    }

    #[test]
    fn search_density_uses_stable_classes_and_labels() {
        assert_eq!(SearchDensity::Dense.storage_value(), "dense");
        assert_eq!(SearchDensity::Dense.layout_class(), "density-dense");
        assert_eq!(SearchDensity::Dense.label(), "Dense");
        assert_eq!(SearchDensity::Comfortable.storage_value(), "comfortable");
        assert_eq!(
            SearchDensity::Comfortable.layout_class(),
            "density-comfortable"
        );
        assert_eq!(SearchDensity::Comfortable.label(), "Comfortable");
    }

    #[test]
    fn search_correlation_ids_are_stable_and_sanitized() {
        assert_eq!(search_correlation_id("Query", 42), "sabertms-query-42");
        assert_eq!(
            search_correlation_id("Loadboard Push", 7),
            "sabertms-loadboard-push-7"
        );
        assert_eq!(search_correlation_id("   ", 1), "sabertms-search-1");
    }

    #[test]
    fn search_density_storage_key_is_scoped_per_user() {
        assert_eq!(
            search_density_storage_key(Some("  Operator@SaberTechLogistics.com  ")),
            "sabertms.search.density.operator@sabertechlogistics.com"
        );
        assert_eq!(
            search_density_storage_key(Some("")),
            "sabertms.search.density.workspace"
        );
        assert_eq!(
            search_density_storage_key(None),
            "sabertms.search.density.workspace"
        );
    }

    #[test]
    fn selection_movement_stays_inside_results() {
        assert_eq!(next_selection(None, 0, 1), None);
        assert_eq!(next_selection(None, 3, 1), Some(1));
        assert_eq!(next_selection(Some(2), 3, 1), Some(2));
        assert_eq!(next_selection(Some(0), 3, -1), Some(0));
    }

    #[test]
    fn search_groups_results_by_operations_entity_in_stable_order() {
        let results = vec![
            search_result(SearchResultType::Asset, None),
            search_result(SearchResultType::Load, None),
            search_result(SearchResultType::Tender, None),
            search_result(SearchResultType::LoadboardPost, None),
            search_result(SearchResultType::Load, None),
            search_result(SearchResultType::DocumentTemplate, None),
        ];

        let groups = grouped_search_results(&results);

        assert_eq!(
            groups
                .iter()
                .map(|group| (group.key, group.label, group.count))
                .collect::<Vec<_>>(),
            vec![
                ("loads", "Loads", 2),
                ("documents", "Documents", 1),
                ("tenders", "EDI/Tenders", 1),
                ("assets", "Assets", 1),
                ("loadboard", "Load Boards", 1),
            ]
        );
        assert_eq!(
            groups[0]
                .items
                .iter()
                .map(|item| item.flat_index)
                .collect::<Vec<_>>(),
            vec![1, 4]
        );
    }

    #[test]
    fn search_groups_hide_empty_groups_and_keep_unknown_last() {
        let results = vec![
            search_result(SearchResultType::Unknown, None),
            search_result(SearchResultType::Tracking, None),
            search_result(SearchResultType::LtlOrder, None),
        ];

        let groups = grouped_search_results(&results);

        assert_eq!(
            groups.iter().map(|group| group.label).collect::<Vec<_>>(),
            vec!["Tracking", "LTL Orders", "Other"]
        );
        assert_eq!(groups.iter().map(|group| group.count).sum::<usize>(), 3);
    }

    #[test]
    fn search_group_metadata_covers_task_scope_entities() {
        let labels = SEARCH_GROUP_ORDER
            .iter()
            .map(|group| group.label)
            .collect::<Vec<_>>();

        assert_eq!(
            labels,
            vec![
                "Loads",
                "Customers",
                "Carriers",
                "Documents",
                "Tasks",
                "Tracking",
                "LTL Orders",
                "EDI/Tenders",
                "Assets",
                "Shippers",
                "Locations",
                "Contacts",
                "Invoices",
                "Load Boards",
                "Other",
            ]
        );
    }

    #[test]
    fn saved_view_request_captures_current_filters() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.date_from = "2026-05-01".to_string();
        params.limit = "25".to_string();

        let request = saved_view_request("  Hot Loads  ".to_string(), &params);

        assert_eq!(request.name, "Hot Loads");
        assert_eq!(request.scope, "loads");
        assert_eq!(request.filters["status"], "entered");
        assert_eq!(request.filters["date_from"], "2026-05-01");
        assert_eq!(request.filters["limit"], "25");
    }

    #[test]
    fn saved_view_apply_rebuilds_search_url_without_cursor() {
        let view = SavedSearchView {
            id: "view-1".to_string(),
            name: "Entered Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({
                "status": "entered",
                "date_from": "2026-05-01",
                "date_to": "",
                "limit": "25"
            }),
            sort: "status".to_string(),
            pinned: false,
            is_default: false,
            last_used_at: None,
            created_at: String::new(),
            updated_at: String::new(),
        };

        assert_eq!(
            search_url(&params_from_saved_view(&view)),
            "/search?q=SBR&scope=loads&status=entered&date_from=2026-05-01&limit=25&sort=status"
        );
    }

    #[test]
    fn saved_view_request_captures_pin_and_default_state() {
        let params = params();
        let request = saved_view_request_with_state("Pinned".to_string(), &params, true, true);

        assert!(request.pinned);
        assert!(request.is_default);
    }

    #[test]
    fn saved_view_dirty_state_ignores_cursor_but_tracks_query_filters_scope_and_sort() {
        let view = SavedSearchView {
            id: "view-1".to_string(),
            name: "Entered Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({
                "status": "entered",
                "date_from": "2026-05-01",
                "date_to": "",
                "limit": "25"
            }),
            sort: "status".to_string(),
            pinned: false,
            is_default: false,
            last_used_at: None,
            created_at: String::new(),
            updated_at: String::new(),
        };
        let mut params = params_from_saved_view(&view);

        params.cursor = "50".to_string();
        assert!(!saved_view_is_dirty(&view, &params));

        params.query = "SBR changed".to_string();
        assert!(saved_view_is_dirty(&view, &params));
    }

    #[test]
    fn saved_view_request_from_current_preserves_view_state_with_current_params() {
        let view = SavedSearchView {
            id: "view-1".to_string(),
            name: "Entered Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({ "limit": "25" }),
            sort: "status".to_string(),
            pinned: true,
            is_default: true,
            last_used_at: None,
            created_at: String::new(),
            updated_at: String::new(),
        };
        let mut params = params();
        params.query = "Dallas".to_string();
        params.scope = "customers".to_string();
        params.status = "active".to_string();

        let request = saved_view_request_from_current(&view, &params);

        assert_eq!(request.name, "Entered Loads");
        assert_eq!(request.query, "Dallas");
        assert_eq!(request.scope, "customers");
        assert_eq!(request.filters["status"], "active");
        assert_eq!(request.sort, "updated_desc");
        assert!(request.pinned);
        assert!(request.is_default);
    }

    #[test]
    fn saved_view_summary_surfaces_last_used_state() {
        let view = SavedSearchView {
            id: "view-1".to_string(),
            name: "Entered Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({}),
            sort: "updated_desc".to_string(),
            pinned: true,
            is_default: true,
            last_used_at: Some("2026-05-23T15:00:00Z".to_string()),
            created_at: String::new(),
            updated_at: String::new(),
        };

        assert_eq!(
            saved_view_last_used_label(&view).as_deref(),
            Some("Used 2026-05-23 15:00:00")
        );
        assert!(saved_view_summary(&view).contains("default | pinned"));
        assert!(saved_view_summary(&view).contains("Used 2026-05-23"));
    }

    #[test]
    fn saved_view_conflict_errors_are_operator_facing() {
        assert_eq!(
            saved_view_error_message(409, "Save failed"),
            "Saved view name already exists"
        );
        assert_eq!(
            saved_view_error_message(429, "Save failed"),
            "Saved views temporarily limited"
        );
    }

    #[test]
    fn should_apply_default_view_only_without_explicit_search_params() {
        assert!(should_apply_default_view_query(""));
        assert!(should_apply_default_view_query("?panel=saved"));
        assert!(!should_apply_default_view_query("?q=SBR"));
    }

    #[test]
    fn search_alert_request_captures_enabled_state_and_filters() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.limit = "25".to_string();

        let request = search_alert_request("  Entered Loads  ".to_string(), false, &params);

        assert_eq!(request.name, "Entered Loads");
        assert_eq!(request.scope, "loads");
        assert_eq!(request.filters["status"], "entered");
        assert_eq!(request.filters["limit"], "25");
        assert!(!request.enabled);
    }

    #[test]
    fn search_alert_apply_rebuilds_search_url_without_cursor() {
        let alert = SearchAlert {
            id: "alert-1".to_string(),
            name: "Entered Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({
                "status": "entered",
                "date_from": "2026-05-01",
                "date_to": "",
                "limit": "25"
            }),
            enabled: true,
            last_checked_at: None,
            last_run_at: None,
            next_run_at: None,
            last_matched_count: None,
            last_failure: None,
            created_at: String::new(),
            updated_at: String::new(),
        };

        assert_eq!(
            search_url(&params_from_search_alert(&alert)),
            "/search?q=SBR&scope=loads&status=entered&date_from=2026-05-01&limit=25"
        );
    }

    #[test]
    fn recent_search_apply_rebuilds_search_url_without_cursor() {
        let recent = RecentSearch {
            id: "recent-1".to_string(),
            query: "Dallas".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({
                "status": "open",
                "date_from": "",
                "date_to": "",
                "limit": "25"
            }),
            sort: "relevance".to_string(),
            last_used_at: "2026-05-23T01:00:00Z".to_string(),
            created_at: "2026-05-23T01:00:00Z".to_string(),
        };

        let params = params_from_recent_search(&recent);

        assert_eq!(params.cursor, "");
        assert_eq!(
            search_url(&params),
            "/search?q=Dallas&scope=loads&status=open&limit=25&sort=relevance"
        );
    }

    #[test]
    fn search_export_url_uses_current_filters_without_cursor() {
        let mut params = params();
        params.query = "SBR".to_string();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.cursor = "100".to_string();

        assert_eq!(
            search_export_url(&params),
            "/api/search/export?q=SBR&scope=loads&status=entered"
        );
    }

    #[test]
    fn search_export_url_includes_selected_records_when_present() {
        let mut params = params();
        params.query = "SBR".to_string();
        params.scope = "loads".to_string();
        params.cursor = "100".to_string();

        assert_eq!(
            search_export_url_with_selected_ids(&params, &[String::from("load-1")]),
            "/api/search/export?q=SBR&scope=loads&selected_ids=load-1"
        );
    }

    #[test]
    fn search_export_url_supports_excel_format_and_selected_records() {
        let mut params = params();
        params.query = "SBR".to_string();
        params.scope = "loads".to_string();
        params.cursor = "100".to_string();

        assert_eq!(
            search_export_url_with_selected_ids_and_format(
                &params,
                &[String::from("load-1")],
                "xlsx"
            ),
            "/api/search/export?q=SBR&scope=loads&selected_ids=load-1&format=xlsx"
        );
    }

    #[test]
    fn export_filename_from_disposition_uses_safe_csv_name() {
        assert_eq!(
            export_filename_from_disposition(
                "attachment; filename=\"saber-search-loads-2026-05-01.csv\""
            )
            .as_deref(),
            Some("saber-search-loads-2026-05-01.csv")
        );
        assert_eq!(
            export_filename_from_disposition("attachment; filename=\"../../bad.csv\"").as_deref(),
            Some("....bad.csv")
        );
        assert_eq!(
            export_filename_from_disposition(
                "attachment; filename=\"saber-search-loads-2026-06-12.xls\""
            )
            .as_deref(),
            Some("saber-search-loads-2026-06-12.xls")
        );
        assert_eq!(export_filename_from_disposition("attachment"), None);
    }

    #[test]
    fn download_text_encoding_is_data_url_safe() {
        assert_eq!(percent_encode_download_text("a,b\nc"), "a%2Cb%0Ac");
    }

    #[test]
    fn selected_result_actions_include_sticky_operator_actions() {
        let result = search_result(
            SearchResultType::Load,
            Some(vec![
                search_action("Open", "/loads/result-1", "GET", "primary"),
                permissioned_search_action(
                    "Push to STLoads",
                    "/api/loadboard/stloads/push?load_id=result-1",
                    "POST",
                    "secondary",
                    "search.loads",
                ),
            ]),
        );

        let permissions = vec!["search.read".to_string(), "search.loads".to_string()];
        let actions = selected_result_actions(&result, "/api/search/export?q=SBR", &permissions);

        assert_eq!(
            actions
                .iter()
                .map(|action| action.label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Open",
                "Copy ID",
                "Create Task",
                "Export",
                "Push to STLoads"
            ]
        );
        assert_eq!(actions[0].href.as_deref(), Some("/loads/result-1"));
        assert_eq!(actions[1].kind, SelectedActionKind::CopyId);
        assert_eq!(actions[3].href.as_deref(), Some("/api/search/export?q=SBR"));
        assert_eq!(actions[4].method, "POST");
        assert_eq!(actions[4].kind, SelectedActionKind::Post);
    }

    #[test]
    fn selected_result_actions_hide_unavailable_type_specific_actions() {
        let task = search_result(SearchResultType::Task, None);
        let permissions = vec!["search.read".to_string(), "search.loads".to_string()];
        let task_actions = selected_result_actions(&task, "/api/search/export?q=SBR", &permissions);

        assert!(task_actions.iter().any(|action| action.label == "Open"));
        assert!(task_actions.iter().any(|action| action.label == "Copy ID"));
        assert!(task_actions.iter().any(|action| action.label == "Export"));
        assert!(!task_actions
            .iter()
            .any(|action| action.label == "Create Task"));
        assert!(!task_actions
            .iter()
            .any(|action| action.label == "Push to STLoads"));
    }

    #[test]
    fn permission_matching_is_case_insensitive() {
        let permissions = vec!["Search.Read".to_string(), "SEARCH.LOADS".to_string()];

        assert!(has_permission(&permissions, "search.read"));
        assert!(has_permission(&permissions, "search.loads"));
        assert!(!has_permission(&permissions, "search.admin"));
    }

    #[test]
    fn selected_result_actions_hide_permission_gated_actions() {
        let result = search_result(
            SearchResultType::Load,
            Some(vec![
                search_action("Open", "/loads/result-1", "GET", "primary"),
                permissioned_search_action(
                    "Push to STLoads",
                    "/api/loadboard/stloads/push?load_id=result-1",
                    "POST",
                    "secondary",
                    "search.loads",
                ),
            ]),
        );

        let permissions = vec!["search.read".to_string()];
        let actions = selected_result_actions(&result, "/api/search/export?q=SBR", &permissions);

        assert!(actions.iter().any(|action| action.label == "Open"));
        assert!(actions.iter().any(|action| action.label == "Copy ID"));
        assert!(actions.iter().any(|action| action.label == "Create Task"));
        assert!(actions.iter().any(|action| action.label == "Export"));
        assert!(!actions
            .iter()
            .any(|action| action.label == "Push to STLoads"));
    }

    #[test]
    fn search_permission_controls_gate_scopes_and_mutations() {
        let read_only = vec!["search.read".to_string()];
        let load_user = vec!["search.read".to_string(), "search.loads".to_string()];
        let network_user = vec!["search.read".to_string(), "search.network".to_string()];

        assert!(can_use_saved_views(&read_only));
        assert!(can_use_search_alerts(&read_only));
        assert!(can_export_search(&read_only));
        assert!(!can_use_loadboard_actions(&read_only));
        assert!(!can_use_scope(&read_only, "loadboard"));

        assert!(can_use_loadboard_actions(&load_user));
        assert!(can_use_scope(&load_user, "loads"));
        assert!(can_use_scope(&load_user, "loadboard"));
        assert!(can_use_scope(&load_user, "tracking"));
        assert!(can_use_scope(&load_user, "tenders"));
        assert!(can_use_scope(&load_user, "ltl_orders"));
        assert!(!can_use_scope(&load_user, "customers"));

        assert!(can_use_scope(&network_user, "customers"));
        assert!(can_use_scope(&network_user, "network"));
        assert!(can_use_scope(&network_user, "assets"));
        assert!(can_use_scope(&network_user, "shippers"));
        assert!(!can_use_scope(&network_user, "invoices"));

        let document_user = vec!["search.read".to_string(), "search.documents".to_string()];
        assert!(can_use_scope(&document_user, "document_templates"));
        assert!(!can_use_scope(&document_user, "assets"));
    }

    #[test]
    fn panel_triggers_have_stable_focus_targets_and_labels() {
        assert_eq!(
            SearchPanelTrigger::SavedViews.control_id(),
            "saved-views-toggle"
        );
        assert_eq!(
            SearchPanelTrigger::Recent.control_id(),
            "recent-searches-toggle"
        );
        assert_eq!(
            SearchPanelTrigger::Alerts.control_id(),
            "search-alerts-toggle"
        );
        assert_eq!(
            SearchPanelTrigger::KeyboardHelp.control_id(),
            "search-keyboard-help-toggle"
        );
        assert_eq!(SearchPanelTrigger::SavedViews.label(), "Saved Views");
        assert_eq!(SearchPanelTrigger::KeyboardHelp.label(), "Keys");
    }

    #[test]
    fn result_row_keyboard_activation_uses_enter_and_space_only() {
        assert!(should_activate_result_row("Enter"));
        assert!(should_activate_result_row(" "));
        assert!(!should_activate_result_row("ArrowDown"));
        assert!(!should_activate_result_row("Escape"));
    }

    #[test]
    fn search_accessibility_css_covers_focus_contrast_and_text_fit() {
        let css = include_str!("../../styles.css");

        assert!(css.contains("button:focus-visible"));
        assert!(css.contains(".filter-chip:focus-visible"));
        assert!(css.contains(".selected-action"));
        assert!(css.contains("text-overflow: ellipsis"));
        assert!(css.contains(".saved-views-panel"));
        assert!(css.contains(".search-group-row th"));
        assert!(css.contains(".search-group-row:focus-visible th"));
    }

    #[test]
    fn search_console_css_protects_field_visibility_and_focus() {
        let css = include_str!("../../styles.css");

        assert!(css.contains(".search-console label"));
        assert!(css.contains(".search-console input,"));
        assert!(css.contains(".search-console select"));
        assert!(css.contains("border-color: #506475"));
        assert!(css.contains(".search-console input:focus-visible"));
        assert!(css.contains("outline: 2px solid #6cbbe2"));
        assert!(css.contains("rgba(108, 187, 226, 0.18)"));
    }

    #[test]
    fn create_task_href_preserves_selected_entity_context() {
        let customer = search_result(SearchResultType::Customer, None);

        assert_eq!(
            create_task_href(&customer),
            "/tasks?entity_type=customer&entity_id=result-1&title=Follow%20up%20SBR-100"
        );
    }

    #[test]
    fn customer_search_results_open_customer_detail_route() {
        let mut customer = search_result(SearchResultType::Customer, None);
        customer.href = "/customers/result-1".to_string();

        let permissions = vec!["search.read".to_string(), "search.network".to_string()];
        let actions = selected_result_actions(&customer, "/api/search/export?q=Acme", &permissions);

        assert_eq!(actions[0].label, "Open");
        assert_eq!(actions[0].href.as_deref(), Some("/customers/result-1"));
    }

    #[test]
    fn search_error_message_names_rate_limiting() {
        assert_eq!(
            search_error_message(429, Some(&OperationalError::new("rate_limited", None))),
            "Search temporarily limited"
        );
        assert_eq!(
            search_error_message(
                503,
                Some(&OperationalError::new("database_unconfigured", None))
            ),
            "Database unavailable"
        );
        assert_eq!(
            search_error_message(
                504,
                Some(&OperationalError::new(
                    "search_provider_timeout",
                    Some("sabertms-query-9".to_string())
                ))
            ),
            "Search provider timed out | Ref sabertms-query-9"
        );
        assert_eq!(
            search_error_message(
                500,
                Some(&OperationalError::new("search_provider_failed", None))
            ),
            "Search provider unavailable"
        );
    }

    #[test]
    fn operational_error_helpers_keep_messages_safe_and_actionable() {
        assert_eq!(
            export_error_message(
                503,
                Some(&OperationalError::new(
                    "database_unconfigured",
                    Some("export-1".to_string())
                ))
            ),
            "Database unavailable | Ref export-1"
        );
        assert_eq!(
            panel_error_message(
                429,
                "Saved views unavailable",
                Some(&OperationalError::new("rate_limited", None))
            ),
            "Panel temporarily limited"
        );
        assert_eq!(
            search_error_recovery_detail("Search temporarily limited", false),
            "Wait briefly before retrying."
        );
    }

    #[test]
    fn search_warning_message_surfaces_remote_status_without_blocking_results() {
        let unavailable = SearchWarning {
            code: "stloads_unavailable".to_string(),
            source: "stloads".to_string(),
            message: "STLoads is unavailable; showing Saber TMS results only.".to_string(),
        };
        let partial = SearchWarning {
            code: "stloads_partial_results".to_string(),
            source: "stloads".to_string(),
            message: "STLoads returned partial results; 2 remote records were skipped.".to_string(),
        };

        assert_eq!(search_warning_message(&unavailable), "STLoads unavailable");
        assert_eq!(
            search_warning_message(&partial),
            "STLoads returned partial results"
        );
        let limited = SearchWarning {
            code: "stloads_rate_limited".to_string(),
            source: "stloads".to_string(),
            message: "STLoads lookup is temporarily limited; showing Saber TMS results only."
                .to_string(),
        };
        assert_eq!(
            search_warning_message(&limited),
            "STLoads temporarily limited"
        );
    }

    #[test]
    fn search_loading_kind_distinguishes_initial_refresh_pagination_and_stloads() {
        let mut params = params();
        params.query = "SBR".to_string();

        assert_eq!(search_loading_kind(&params, 0), SearchLoadingKind::Initial);

        assert_eq!(
            search_loading_kind(&params, 4),
            SearchLoadingKind::QueryRefresh
        );

        params.cursor = "50".to_string();
        assert_eq!(
            search_loading_kind(&params, 4),
            SearchLoadingKind::Pagination
        );

        params.cursor.clear();
        params.scope = "loadboard".to_string();
        assert_eq!(
            search_loading_kind(&params, 0),
            SearchLoadingKind::RemoteStloads
        );
    }

    #[test]
    fn search_loading_copy_is_specific_without_being_verbose() {
        assert_eq!(SearchLoadingKind::Initial.title(), "Searching");
        assert_eq!(
            SearchLoadingKind::QueryRefresh.detail(),
            "Refreshing results."
        );
        assert_eq!(
            SearchLoadingKind::Pagination.detail(),
            "Loading the next page."
        );
        assert_eq!(
            SearchLoadingKind::RemoteStloads.detail(),
            "Checking STLoads."
        );
    }

    #[test]
    fn panel_loading_labels_distinguish_saved_recent_alert_and_alert_test() {
        assert_eq!(
            panel_loading_label(SearchPanelLoadingKind::SavedViews),
            "Loading saved views"
        );
        assert_eq!(
            panel_loading_label(SearchPanelLoadingKind::Recent),
            "Loading recent searches"
        );
        assert_eq!(
            panel_loading_label(SearchPanelLoadingKind::Alerts),
            "Loading alerts"
        );
        assert_eq!(
            panel_loading_label(SearchPanelLoadingKind::AlertTest),
            "Testing alert"
        );
    }

    #[test]
    fn panel_recovery_actions_are_scoped_to_failed_panel() {
        assert_eq!(
            panel_recovery_actions(SearchPanelKind::SavedViews),
            vec![
                PanelRecoveryAction {
                    label: "Retry",
                    kind: PanelRecoveryKind::Retry
                },
                PanelRecoveryAction {
                    label: "Close",
                    kind: PanelRecoveryKind::Close
                }
            ]
        );
        assert_eq!(
            panel_recovery_actions(SearchPanelKind::Results),
            vec![
                PanelRecoveryAction {
                    label: "Retry",
                    kind: PanelRecoveryKind::Retry
                },
                PanelRecoveryAction {
                    label: "Clear",
                    kind: PanelRecoveryKind::Clear
                }
            ]
        );
        assert_eq!(
            panel_recovery_actions(SearchPanelKind::Inspector),
            vec![PanelRecoveryAction {
                label: "Clear Selection",
                kind: PanelRecoveryKind::Clear
            }]
        );
    }

    #[test]
    fn panel_error_titles_are_specific() {
        assert_eq!(
            panel_error_title(SearchPanelKind::SavedViews),
            "Saved views unavailable"
        );
        assert_eq!(
            panel_error_title(SearchPanelKind::Recent),
            "Recent searches unavailable"
        );
        assert_eq!(
            panel_error_title(SearchPanelKind::Alerts),
            "Alerts unavailable"
        );
    }

    #[test]
    fn responsive_search_css_covers_tablet_and_narrow_layouts() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains("@media (max-width: 980px)"));
        assert!(styles.contains(".feature-layout.search-stack"));
        assert!(styles.contains(".saved-views-panel.search-panel-tablet"));
        assert!(styles.contains("@media (max-width: 760px)"));
        assert!(styles.contains(".search-console.search-console-narrow"));
    }

    #[test]
    fn empty_state_guides_initial_search_without_demo_data() {
        let mut params = params();
        params.query.clear();

        let state = search_empty_state(&params, false, None, 0).unwrap();

        assert_eq!(state.title, "Ready to search");
        assert_eq!(
            state.detail,
            "Enter a load, carrier, customer, or location."
        );
        assert_eq!(state.actions[0].kind, EmptyActionKind::FocusSearch);
    }

    #[test]
    fn empty_state_offers_filter_clear_and_scope_broaden_for_no_results() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();

        let state = search_empty_state(&params, false, None, 0).unwrap();

        assert_eq!(state.title, "No matching records");
        assert!(state
            .actions
            .iter()
            .any(|action| action.label == "Clear Filters"
                && action.href.as_deref() == Some("/search")));
        assert!(state
            .actions
            .iter()
            .any(|action| action.label == "Search All"
                && action.href.as_deref() == Some("/search?q=SBR&status=entered")));
    }

    #[test]
    fn empty_state_names_loadboard_remote_failure() {
        let mut params = params();
        params.scope = "loadboard".to_string();

        let state = search_empty_state(&params, false, Some("STLoads unavailable"), 0).unwrap();

        assert_eq!(state.title, "STLoads unavailable");
        assert_eq!(state.detail, "Retry STLoads or broaden the scope.");
        assert!(state
            .actions
            .iter()
            .any(|action| action.kind == EmptyActionKind::Retry));
        assert!(state
            .actions
            .iter()
            .any(|action| action.label == "Search All"
                && action.href.as_deref() == Some("/search?q=SBR")));
    }

    #[test]
    fn highlight_segments_escape_markup_and_mark_matches() {
        let segments = highlight_segments("<SBR>", "sbr");

        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0].text, "&lt;");
        assert!(!segments[0].matched);
        assert_eq!(segments[1].text, "SBR");
        assert!(segments[1].matched);
        assert_eq!(segments[2].text, "&gt;");
    }

    #[test]
    fn matched_field_preview_uses_labeled_snippets() {
        let fields = vec![MatchedField {
            label: "Email".to_string(),
            value: "ops@example.test".to_string(),
        }];

        assert_eq!(
            matched_field_preview(Some(fields)),
            vec![("Email".to_string(), "ops@example.test".to_string())]
        );
        assert!(matched_field_preview(None).is_empty());
    }

    #[test]
    fn match_reason_text_prefers_contract_field_and_falls_back_to_snippet() {
        let fields = Some(vec![MatchedField {
            label: "MC".to_string(),
            value: "123456".to_string(),
        }]);

        assert_eq!(
            match_reason_text("Matched Carrier: ACME", fields.clone()),
            "Matched Carrier: ACME"
        );
        assert_eq!(match_reason_text("", fields), "Matched MC: 123456");
        assert_eq!(match_reason_text("", None), String::new());
    }

    #[test]
    fn inspector_view_model_redacts_restricted_fields_and_raw_route_copy() {
        let mut result = search_result(SearchResultType::Tender, None);
        result.summary =
            "Private notes include margin, token abc123, and provider payload details".to_string();
        result.match_reason = "Matched /api/loadboard/loads/tenders/raw".to_string();
        result.matched_fields = Some(vec![
            MatchedField {
                label: "Private Notes".to_string(),
                value: "driver password and margin".to_string(),
            },
            MatchedField {
                label: "Customer".to_string(),
                value: "Acme Logistics".to_string(),
            },
        ]);

        let model = inspector_view_model(&result);

        assert_eq!(model.summary, "Restricted");
        assert_eq!(model.match_reason, "Matched linked system record");
        assert_eq!(model.fields.len(), 1);
        assert_eq!(model.fields[0].label, "Customer");
        assert!(!format!("{model:?}").contains("/api/"));
        assert!(!format!("{model:?}").to_lowercase().contains("password"));
    }

    #[test]
    fn inspector_view_model_provides_source_and_related_links() {
        let mut result = search_result(SearchResultType::LtlOrder, None);
        result.href = "/ltl-orders/order-1".to_string();
        result.activity.counts = vec![
            SearchActivityCount {
                label: "documents".to_string(),
                value: 2,
            },
            SearchActivityCount {
                label: "tracking events".to_string(),
                value: 1,
            },
        ];

        let model = inspector_view_model(&result);

        assert_eq!(model.source_link.label, "Open LTL Order");
        assert_eq!(model.source_link.href, "/ltl-orders/order-1");
        let labels = model
            .related_links
            .iter()
            .map(|link| link.label.as_str())
            .collect::<Vec<_>>();
        assert!(labels.contains(&"Customer"));
        assert!(labels.contains(&"Carrier"));
        assert!(labels.contains(&"Shipper"));
        assert!(labels.contains(&"Consignee"));
        assert!(labels.contains(&"Documents"));
        assert!(labels.contains(&"Tracking"));
    }

    #[test]
    fn relationship_expansion_surfaces_load_operational_neighbors() {
        let result = search_result(SearchResultType::Load, None);
        let links = related_record_links(&result);

        assert_eq!(
            links
                .iter()
                .map(|link| link.label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Customer",
                "Carrier",
                "Driver",
                "Shipper",
                "Consignee",
                "Documents",
                "Tasks",
                "EDI/Tenders",
                "Tracking",
                "Invoices",
                "LTL Orders",
                "Load Boards",
            ]
        );
        assert!(links.iter().all(|link| !link.href.starts_with("/api/")));
        assert!(links.iter().all(|link| !link.href.contains("method=POST")));
    }

    #[test]
    fn relationship_expansion_dedupes_activity_links_and_handles_selected_changes() {
        let mut load = search_result(SearchResultType::Load, None);
        load.activity.counts = vec![
            SearchActivityCount {
                label: "documents".to_string(),
                value: 4,
            },
            SearchActivityCount {
                label: "tracking events".to_string(),
                value: 2,
            },
        ];
        let asset = search_result(SearchResultType::Asset, None);

        let load_links = related_record_links(&load);
        let asset_links = related_record_links(&asset);

        assert_eq!(
            load_links
                .iter()
                .filter(|link| link.label == "Documents")
                .count(),
            1
        );
        assert!(load_links.iter().any(|link| link.label == "Tracking"));
        assert!(asset_links.iter().any(|link| link.label == "Tracking"));
        assert!(!asset_links.iter().any(|link| link.label == "Consignee"));
    }

    #[test]
    fn relationship_links_are_read_safe_and_encoded() {
        let mut result = search_result(SearchResultType::Tender, None);
        result.id = "tender / 42?".to_string();

        let links = related_record_links(&result);

        assert!(links.iter().any(|link| link.label == "Load"));
        assert!(links
            .iter()
            .any(|link| link.href.contains("tender%20%2F%2042")));
        assert!(links.iter().all(|link| !link.href.contains("private")));
        assert!(links.iter().all(|link| !link.href.contains("token")));
        assert!(links.iter().all(|link| !link.href.starts_with("/api/")));
    }

    #[test]
    fn inspector_empty_state_is_operator_facing() {
        assert_eq!(
            inspector_empty_state_copy(),
            (
                "Select a result",
                "Choose a row to review match details, source links, activity, and available actions."
            )
        );
    }

    #[test]
    fn active_result_row_is_keyboard_focusable() {
        assert_eq!(result_row_tabindex(true), "0");
        assert_eq!(result_row_tabindex(false), "-1");
    }

    #[test]
    fn result_source_labels_are_operator_facing() {
        assert_eq!(SearchResultSource::SaberTms.label(), "Saber TMS");
        assert_eq!(SearchResultSource::Stloads.label(), "STLoads");
        assert_eq!(SearchResultSource::Merged.label(), "Merged");
    }

    #[test]
    fn search_response_deserializes_older_contract_without_meta() {
        let body = r#"{"results":[],"next_cursor":null}"#;
        let response = serde_json::from_str::<SearchResponse>(body).unwrap();

        assert_eq!(response.contract_version, "search.v1");
        assert!(response.meta.is_none());
        assert!(response.results.is_empty());
    }

    #[test]
    fn future_result_types_and_sources_deserialize_as_unknown() {
        let body = r#"{
            "results":[{
                "id":"future-1",
                "title":"Future Record",
                "result_type":"warehouse",
                "status":"active",
                "reference":"WH-1",
                "updated":"2026-05-23T01:00:00Z",
                "summary":"Future provider",
                "match_reason":"Matched Future Provider: WH-1",
                "href":"/future/1",
                "source":"future_provider",
                "activity":{
                    "last_touched_at":"2026-05-23T01:00:00Z",
                    "last_update_source":"future_provider",
                    "counts":[]
                }
            }],
            "next_cursor":null
        }"#;

        let response = serde_json::from_str::<SearchResponse>(body).unwrap();

        assert_eq!(response.results[0].result_type, SearchResultType::Unknown);
        assert_eq!(response.results[0].source, SearchResultSource::Unknown);
        assert_eq!(
            response.results[0].activity.last_update_source,
            SearchResultSource::Unknown
        );
        assert_eq!(response.results[0].result_type.label(), "Record");
        assert_eq!(response.results[0].source.label(), "External");
    }

    #[test]
    fn activity_counts_label_stays_compact() {
        let activity = SearchActivity {
            last_touched_at: "2026-05-23T01:00:00Z".to_string(),
            last_update_source: SearchResultSource::SaberTms,
            counts: vec![
                SearchActivityCount {
                    label: "documents".to_string(),
                    value: 2,
                },
                SearchActivityCount {
                    label: "messages".to_string(),
                    value: 0,
                },
            ],
        };

        assert_eq!(activity_counts_label(&activity), "2 documents");
    }

    #[test]
    fn panel_state_attributes_track_expansion() {
        assert_eq!(aria_expanded(true), "true");
        assert_eq!(aria_expanded(false), "false");
        assert_eq!(aria_hidden(true), "false");
        assert_eq!(aria_hidden(false), "true");
    }

    #[test]
    fn search_shortcuts_document_existing_keyboard_controls() {
        let shortcuts = search_shortcuts();

        assert_eq!(
            shortcuts
                .iter()
                .map(|shortcut| (shortcut.keys, shortcut.action))
                .collect::<Vec<_>>(),
            vec![
                ("/", "Focus search"),
                ("Up / Down", "Move selection"),
                ("I", "Open or close inspector"),
                ("Enter", "Open selected"),
                ("X", "Export selected or filtered results"),
                ("C", "Clear filters"),
                ("Esc", "Close panel or clear selection"),
                ("?", "Show or hide keys"),
            ]
        );
    }

    #[test]
    fn search_shortcuts_do_not_steal_text_input_keys() {
        assert_eq!(
            search_shortcut_action("/", false),
            Some(SearchShortcutAction::FocusSearch)
        );
        assert_eq!(
            search_shortcut_action("ArrowDown", false),
            Some(SearchShortcutAction::MoveNext)
        );
        assert_eq!(
            search_shortcut_action("ArrowUp", false),
            Some(SearchShortcutAction::MovePrevious)
        );
        assert_eq!(
            search_shortcut_action("Enter", false),
            Some(SearchShortcutAction::OpenSelected)
        );
        assert_eq!(
            search_shortcut_action("?", false),
            Some(SearchShortcutAction::ToggleKeys)
        );
        assert_eq!(
            search_shortcut_action("i", false),
            Some(SearchShortcutAction::ToggleInspector)
        );
        assert_eq!(
            search_shortcut_action("I", false),
            Some(SearchShortcutAction::ToggleInspector)
        );
        assert_eq!(
            search_shortcut_action("x", false),
            Some(SearchShortcutAction::Export)
        );
        assert_eq!(
            search_shortcut_action("c", false),
            Some(SearchShortcutAction::ClearFilters)
        );
        assert_eq!(
            search_shortcut_action("Escape", true),
            Some(SearchShortcutAction::ClosePanel)
        );

        assert!(!should_handle_search_shortcut("/", true));
        assert!(!should_handle_search_shortcut("ArrowDown", true));
        assert!(!should_handle_search_shortcut("ArrowUp", true));
        assert!(!should_handle_search_shortcut("Enter", true));
        assert!(!should_handle_search_shortcut("?", true));
        assert!(!should_handle_search_shortcut("i", true));
        assert!(!should_handle_search_shortcut("x", true));
        assert!(!should_handle_search_shortcut("c", true));
        assert!(!should_handle_search_shortcut("a", false));
    }

    #[test]
    fn search_panel_close_priority_restores_trigger_focus() {
        assert_eq!(
            search_panel_to_close(true, true, true, true),
            Some(SearchPanelTrigger::KeyboardHelp)
        );
        assert_eq!(
            search_panel_to_close(false, true, true, true),
            Some(SearchPanelTrigger::SavedViews)
        );
        assert_eq!(
            search_panel_to_close(false, false, true, true),
            Some(SearchPanelTrigger::Recent)
        );
        assert_eq!(
            search_panel_to_close(false, false, false, true),
            Some(SearchPanelTrigger::Alerts)
        );
        assert_eq!(search_panel_to_close(false, false, false, false), None);
    }

    #[test]
    fn search_keyboard_workflow_has_focus_targets_and_accessible_labels() {
        let source = include_str!("search.rs");

        assert!(source.contains("id=\"search-page-root\""));
        assert!(source.contains("id=\"search-inspector\""));
        assert!(source.contains("tabindex=\"-1\""));
        assert!(source.contains("aria-label=\"Export selected or filtered search results\""));
        assert!(source.contains("aria-label=\"Clear search filters\""));
        assert!(source.contains("aria-label=\"Search keyboard shortcuts\""));
    }
}
