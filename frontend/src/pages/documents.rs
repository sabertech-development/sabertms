use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const DOCUMENT_LIBRARY_SORTS: &[&str] = &[
    "type_asc",
    "type_desc",
    "status_asc",
    "status_desc",
    "owner_asc",
    "owner_desc",
    "uploaded_asc",
    "uploaded_desc",
    "source_asc",
    "source_desc",
];
const DOCUMENT_REVIEW_STATUSES: &[&str] = &[
    "needs_review",
    "correction_requested",
    "approval_required",
    "rejection_required",
    "owner_assignment",
    "scan_pending",
    "scan_failed",
];
const DOCUMENT_REVIEW_AGES: &[&str] = &[
    "today",
    "over_1_day",
    "over_3_days",
    "over_7_days",
    "over_30_days",
];
const MAX_DOCUMENT_UPLOAD_BYTES: i64 = 50 * 1024 * 1024;
const APPROVED_DOCUMENT_CONTENT_TYPES: &[(&str, &str)] = &[
    ("application/pdf", "PDF"),
    ("image/jpeg", "JPEG"),
    ("image/png", "PNG"),
    ("image/webp", "WebP"),
    ("text/plain", "Text"),
    ("text/csv", "CSV"),
    ("application/msword", "Word"),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "Word DOCX",
    ),
    ("application/vnd.ms-excel", "Excel"),
    (
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "Excel XLSX",
    ),
];
const DOCUMENT_CLASSIFICATIONS: &[(&str, &str)] = &[
    ("bol", "BOL"),
    ("pod", "POD"),
    ("rate_confirmation", "Rate confirmation"),
    ("invoice", "Invoice"),
    ("lumper_receipt", "Lumper receipt"),
    ("scale_ticket", "Scale ticket"),
    ("accessorial_proof", "Accessorial proof"),
    ("carrier_packet", "Carrier packet"),
    ("insurance", "Insurance"),
    ("w_9", "W-9"),
    ("claim_document", "Claim document"),
    ("photo", "Photo"),
    ("email_attachment", "Email attachment"),
    ("custom", "Custom"),
];
const INSPECTOR: &[&str] = &["Document", "Type", "Entity", "Status", "Audit"];

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct DocumentDetail {
    id: String,
    entity_type: String,
    entity_id: Option<String>,
    file_name: String,
    document_type: String,
    status: String,
    virus_scan_status: String,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentLibraryRecord {
    id: String,
    document_type: String,
    load_id: Option<String>,
    load_number: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    status: String,
    owner: Option<String>,
    uploaded_by: String,
    upload_time: String,
    source: String,
    virus_scan_status: String,
    review_state: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentLibraryRow {
    id: String,
    document_type: String,
    load: String,
    customer: String,
    carrier: String,
    status: String,
    owner: String,
    uploaded_by: String,
    upload_time: String,
    source: String,
    scan_status: String,
    external_action_state: String,
    review_state: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DocumentReviewQueueFilters {
    owner: String,
    status: String,
    source: String,
    document_type: String,
    customer: String,
    carrier: String,
    age: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct DocumentUploadDraft {
    document_type: String,
    linked_record_type: String,
    linked_record_id: String,
    file_name: String,
    content_type: String,
    file_size_bytes: String,
    source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DocumentUploadProgressState {
    Ready,
    Uploading,
    Received,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentUploadProgress {
    percent: u8,
    state: DocumentUploadProgressState,
    error: Option<String>,
}

impl Default for DocumentUploadProgress {
    fn default() -> Self {
        Self {
            percent: 0,
            state: DocumentUploadProgressState::Ready,
            error: None,
        }
    }
}

#[component]
pub fn DocumentsPage() -> impl IntoView {
    let navigate = use_navigate();
    let upload_draft = create_rw_signal(DocumentUploadDraft {
        linked_record_type: "load".to_string(),
        content_type: "application/pdf".to_string(),
        source: "upload".to_string(),
        ..DocumentUploadDraft::default()
    });
    let upload_progress = create_rw_signal(DocumentUploadProgress::default());
    let query = use_query_map();
    let sort: Memo<String> = create_memo(move |_| {
        let raw_sort = query
            .get()
            .get("sort")
            .cloned()
            .unwrap_or_else(|| "uploaded_desc".to_string());
        normalize_document_library_sort(&raw_sort)
    });
    let review_filters: Memo<DocumentReviewQueueFilters> =
        create_memo(move |_| document_review_queue_filters_from_query(&query.get()));
    let review_mode: Memo<bool> = create_memo(move |_| {
        query
            .get()
            .get("view")
            .map(|value| normalize_document_token(value) == "review")
            .unwrap_or(false)
    });
    let sort_navigate = navigate.clone();
    let documents = create_resource(
        move || (sort.get(), review_mode.get(), review_filters.get()),
        {
            let navigate = navigate.clone();
            move |(sort, review_mode, filters): (String, bool, DocumentReviewQueueFilters)| {
                let navigate = navigate.clone();
                async move {
                    let route = if review_mode {
                        document_review_queue_route(&sort, &filters)
                    } else {
                        document_library_route(&sort)
                    };
                    match Request::get(&route).send().await {
                        Ok(response) if response.ok() => {
                            match response.json::<Vec<DocumentLibraryRecord>>().await {
                                Ok(records) => Ok(records),
                                Err(_) => Err("Document library unavailable".to_string()),
                            }
                        }
                        Ok(response) => {
                            let status = response.status();
                            if status == 401 || status == 403 {
                                navigate("/login", Default::default());
                            }
                            Err(detail_error_message(status, "Document library"))
                        }
                        Err(_) => Err("Document library unavailable".to_string()),
                    }
                }
            }
        },
    );
    let submit_upload = {
        let upload_draft = upload_draft.clone();
        let upload_progress = upload_progress.clone();
        move |_| {
            let draft = upload_draft.get_untracked();
            let errors = document_upload_draft_errors(&draft);
            if !errors.is_empty() {
                upload_progress.set(DocumentUploadProgress {
                    percent: 0,
                    state: DocumentUploadProgressState::Failed,
                    error: Some(errors.join(", ")),
                });
                return;
            }

            upload_progress.set(DocumentUploadProgress {
                percent: 15,
                state: DocumentUploadProgressState::Uploading,
                error: None,
            });

            spawn_local(async move {
                let document_type = normalize_document_classification(&draft.document_type)
                    .unwrap_or_else(|| draft.document_type.trim());
                let body = serde_json::json!({
                    "document_type": document_type,
                    "linked_record_type": draft.linked_record_type.trim(),
                    "linked_record_id": draft.linked_record_id.trim(),
                    "file_name": draft.file_name.trim(),
                    "content_type": draft.content_type.trim(),
                    "file_size_bytes": draft.file_size_bytes.trim().parse::<i64>().unwrap_or_default(),
                    "source": draft.source.trim(),
                });

                let request = Request::post("/api/documents").json(&body);
                match request {
                    Ok(request) => match request.send().await {
                        Ok(response) if response.ok() => {
                            upload_progress.set(DocumentUploadProgress {
                                percent: 100,
                                state: DocumentUploadProgressState::Received,
                                error: None,
                            })
                        }
                        Ok(response) => upload_progress.set(DocumentUploadProgress {
                            percent: 15,
                            state: DocumentUploadProgressState::Failed,
                            error: Some(detail_error_message(response.status(), "Document upload")),
                        }),
                        Err(_) => upload_progress.set(DocumentUploadProgress {
                            percent: 15,
                            state: DocumentUploadProgressState::Failed,
                            error: Some("Document upload unavailable".to_string()),
                        }),
                    },
                    Err(_) => upload_progress.set(DocumentUploadProgress {
                        percent: 0,
                        state: DocumentUploadProgressState::Failed,
                        error: Some("Document upload unavailable".to_string()),
                    }),
                }
            });
        }
    };

    view! {
        <section class="feature-page documents-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Documents"</h1>
                </div>
                <button class="primary-action" type="button">"Upload"</button>
            </header>

            <section class="feature-layout documents-library-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Document queues">
                        <a class=move || if review_mode.get() { "" } else { "active" } href="/documents">"Library"</a>
                        <a class=move || if review_mode.get() { "active" } else { "" } href="/documents?view=review">"Review"</a>
                        <button type="button">"Checklist"</button>
                        <button type="button">"Sources"</button>
                    </nav>
                    <div class="grid-header">
                        <h2>{move || if review_mode.get() { "Document Review Queue" } else { "Document Library" }}</h2>
                        <div class="grid-tools">
                            <select
                                aria-label="Sort documents"
                                on:change=move |event| {
                                    let value = event_target_value(&event);
                                    let route = format!("/documents?sort={}", normalize_document_library_sort(&value));
                                    sort_navigate(&route, Default::default());
                                }
                            >
                                {move || document_library_sort_options(sort.get()).into_iter().map(|(value, label, selected)| view! {
                                    <option value=value selected=selected>{label}</option>
                                }).collect_view()}
                            </select>
                        </div>
                    </div>
                    {move || if review_mode.get() {
                        let current = review_filters.get();
                        let owner_navigate = navigate.clone();
                        let status_navigate = navigate.clone();
                        let source_navigate = navigate.clone();
                        let type_navigate = navigate.clone();
                        let customer_navigate = navigate.clone();
                        let carrier_navigate = navigate.clone();
                        let age_navigate = navigate.clone();
                        view! {
                            <section class="document-review-filters" aria-label="Document review filters">
                                <input
                                    aria-label="Owner filter"
                                    placeholder="Owner"
                                    value=current.owner.clone()
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.owner = event_target_value(&event);
                                        owner_navigate(&document_review_browser_route(&sort.get_untracked(), &filters), Default::default());
                                    }
                                />
                                <select
                                    aria-label="Review status filter"
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.status = event_target_value(&event);
                                        status_navigate(&document_review_browser_route(&sort.get_untracked(), &filters), Default::default());
                                    }
                                >
                                    {document_review_status_options(&current.status).into_iter().map(|(value, label, selected)| view! {
                                        <option value=value selected=selected>{label}</option>
                                    }).collect_view()}
                                </select>
                                <select
                                    aria-label="Source filter"
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.source = event_target_value(&event);
                                        source_navigate(&document_review_browser_route(&sort.get_untracked(), &filters), Default::default());
                                    }
                                >
                                    {document_review_source_options(&current.source).into_iter().map(|(value, label, selected)| view! {
                                        <option value=value selected=selected>{label}</option>
                                    }).collect_view()}
                                </select>
                                <input
                                    aria-label="Type filter"
                                    placeholder="Type"
                                    list="document-classifications"
                                    value=current.document_type.clone()
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.document_type = event_target_value(&event);
                                        type_navigate(&document_review_browser_route(&sort.get_untracked(), &filters), Default::default());
                                    }
                                />
                                <input
                                    aria-label="Customer filter"
                                    placeholder="Customer"
                                    value=current.customer.clone()
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.customer = event_target_value(&event);
                                        customer_navigate(&document_review_browser_route(&sort.get_untracked(), &filters), Default::default());
                                    }
                                />
                                <input
                                    aria-label="Carrier filter"
                                    placeholder="Carrier"
                                    value=current.carrier.clone()
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.carrier = event_target_value(&event);
                                        carrier_navigate(&document_review_browser_route(&sort.get_untracked(), &filters), Default::default());
                                    }
                                />
                                <select
                                    aria-label="Age filter"
                                    on:change=move |event| {
                                        let mut filters = review_filters.get_untracked();
                                        filters.age = event_target_value(&event);
                                        age_navigate(&document_review_browser_route(&sort.get_untracked(), &filters), Default::default());
                                    }
                                >
                                    {document_review_age_options(&current.age).into_iter().map(|(value, label, selected)| view! {
                                        <option value=value selected=selected>{label}</option>
                                    }).collect_view()}
                                </select>
                            </section>
                        }.into_view()
                    } else {
                        view! {}.into_view()
                    }}
                    <section class="document-upload-panel" aria-label="Document upload">
                        <select
                            aria-label="Linked record type"
                            prop:value=move || upload_draft.get().linked_record_type
                            on:change=move |event| {
                                update_document_upload_draft(upload_draft, "linked_record_type", event_target_value(&event));
                            }
                        >
                            <option value="load">"Load"</option>
                            <option value="carrier">"Carrier"</option>
                            <option value="customer">"Customer"</option>
                            <option value="task">"Task"</option>
                            <option value="claim">"Claim"</option>
                            <option value="invoice">"Invoice"</option>
                            <option value="tracking_event">"Tracking event"</option>
                        </select>
                        <input
                            aria-label="Linked record id"
                            placeholder="Record id"
                            prop:value=move || upload_draft.get().linked_record_id
                            on:input=move |event| update_document_upload_draft(upload_draft, "linked_record_id", event_target_value(&event))
                        />
                        <input
                            aria-label="Document type"
                            placeholder="Document type"
                            prop:value=move || upload_draft.get().document_type
                            on:input=move |event| update_document_upload_draft(upload_draft, "document_type", event_target_value(&event))
                            list="document-classifications"
                        />
                        <datalist id="document-classifications">
                            {DOCUMENT_CLASSIFICATIONS.iter().map(|(value, label)| view! {
                                <option value=*value label=*label></option>
                            }).collect_view()}
                        </datalist>
                        <input
                            aria-label="File"
                            placeholder="File name"
                            prop:value=move || upload_draft.get().file_name
                            on:input=move |event| update_document_upload_draft(upload_draft, "file_name", event_target_value(&event))
                        />
                        <select
                            aria-label="File type"
                            prop:value=move || upload_draft.get().content_type
                            on:change=move |event| update_document_upload_draft(upload_draft, "content_type", event_target_value(&event))
                        >
                            {APPROVED_DOCUMENT_CONTENT_TYPES.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <input
                            aria-label="File size"
                            placeholder="Size bytes"
                            inputmode="numeric"
                            prop:value=move || upload_draft.get().file_size_bytes
                            on:input=move |event| update_document_upload_draft(upload_draft, "file_size_bytes", event_target_value(&event))
                        />
                        <select
                            aria-label="Source"
                            prop:value=move || upload_draft.get().source
                            on:change=move |event| update_document_upload_draft(upload_draft, "source", event_target_value(&event))
                        >
                            <option value="upload">"Upload"</option>
                            <option value="email">"Email"</option>
                            <option value="edi">"EDI"</option>
                            <option value="stloads">"STLoads"</option>
                            <option value="carrier_portal">"Carrier portal"</option>
                            <option value="customer_portal">"Customer portal"</option>
                            <option value="api">"API"</option>
                        </select>
                        <button type="button" on:click=submit_upload>"Upload"</button>
                        <span class="document-upload-progress">{move || document_upload_progress_label(&upload_progress.get())}</span>
                    </section>
                    <div class="table-wrap documents-table-wrap">
                        <table class="documents-library-table">
                            <thead>
                                <tr>
                                    <th>{move || document_sort_link("Type", "type", &sort.get()).into_view()}</th>
                                    <th>"Load"</th>
                                    <th>"Customer"</th>
                                    <th>"Carrier"</th>
                                    <th>{move || document_sort_link("Status", "status", &sort.get()).into_view()}</th>
                                    <th>{move || document_sort_link("Owner", "owner", &sort.get()).into_view()}</th>
                                    <th>"Uploaded by"</th>
                                    <th>{move || document_sort_link("Upload time", "uploaded", &sort.get()).into_view()}</th>
                                    <th>{move || document_sort_link("Source", "source", &sort.get()).into_view()}</th>
                                    <th>"Scan"</th>
                                    <th>"External"</th>
                                    <th>"Review"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <Suspense fallback=move || view! {
                                    <tr><td colspan="12" class="empty-row">"Loading"</td></tr>
                                }>
                                    {move || match documents.get() {
                                        Some(Ok(records)) if records.is_empty() => view! {
                                            <tr><td colspan="12" class="empty-row">"No documents"</td></tr>
                                        }.into_view(),
                                        Some(Ok(records)) => records.into_iter().map(|record| {
                                            let row = document_library_table_row(&record);
                                            view! {
                                                <tr>
                                                    <td><a href=format!("/documents/{}", row.id)>{row.document_type}</a></td>
                                                    <td>{row.load}</td>
                                                    <td>{row.customer}</td>
                                                    <td>{row.carrier}</td>
                                                    <td><span class="status-pill">{row.status}</span></td>
                                                    <td>{row.owner}</td>
                                                    <td>{row.uploaded_by}</td>
                                                    <td>{row.upload_time}</td>
                                                    <td>{row.source}</td>
                                                    <td><span class=scan_state_class(&record.virus_scan_status)>{row.scan_status}</span></td>
                                                    <td>{row.external_action_state}</td>
                                                    <td>{row.review_state}</td>
                                                </tr>
                                            }
                                        }).collect_view().into_view(),
                                        Some(Err(message)) => view! {
                                            <tr><td colspan="12" class="empty-row">{message}</td></tr>
                                        }.into_view(),
                                        None => view! {
                                            <tr><td colspan="12" class="empty-row">"Loading"</td></tr>
                                        }.into_view(),
                                    }}
                                </Suspense>
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>"No selection"</h2>
                    </div>
                    <dl class="inspector-list">
                        {INSPECTOR.iter().map(|field| view! {
                            <div>
                                <dt>{*field}</dt>
                                <dd>"-"</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                </aside>
            </section>
        </section>
    }
}

#[component]
pub fn DocumentDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let document_id = create_memo(move |_| {
        params
            .get()
            .get("document_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<DocumentDetail>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = document_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/documents/{id}")).send().await {
                Ok(response) if response.ok() => match response.json::<DocumentDetail>().await {
                    Ok(record) => detail.set(Some(record)),
                    Err(_) => error.set(Some("Document unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Document")));
                    }
                }
                Err(_) => error.set(Some("Document unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>{move || detail.get().map(|record| record.file_name).unwrap_or_else(|| "Document".to_string())}</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=move || detail.get().map(|record| !document_scan_allows_external_action(&record.virus_scan_status)).unwrap_or(true)
                >
                    "Open"
                </button>
            </header>
            <nav class="detail-subnav" aria-label="Document sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Entity"</a>
                <a href="#">"Audit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Document Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("Type".to_string(), record.document_type),
                        ("Status".to_string(), record.status),
                        ("Scan".to_string(), document_scan_label(&record.virus_scan_status).to_string()),
                        ("External".to_string(), document_external_action_state(&record.virus_scan_status).to_string()),
                        ("Entity".to_string(), record.entity_type),
                        ("Entity ID".to_string(), optional_value(record.entity_id)),
                        ("Updated".to_string(), compact_date(&record.updated_at)),
                        ("ID".to_string(), record.id),
                    ]),
                )}
            </section>
        </section>
    }
}

fn detail_error_message(status: u16, label: &str) -> String {
    if status == 404 {
        format!("{label} not found")
    } else {
        format!("{label} unavailable")
    }
}

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn document_library_route(sort: &str) -> String {
    format!(
        "/api/documents?sort={}",
        normalize_document_library_sort(sort)
    )
}

fn document_review_browser_route(sort: &str, filters: &DocumentReviewQueueFilters) -> String {
    document_review_queue_route(sort, filters).replace("/api/documents", "/documents")
}

fn document_review_queue_route(sort: &str, filters: &DocumentReviewQueueFilters) -> String {
    let mut params = vec![
        format!("sort={}", normalize_document_library_sort(sort)),
        "view=review".to_string(),
    ];

    append_review_filter(
        &mut params,
        "owner",
        normalize_document_review_owner(&filters.owner).as_deref(),
    );
    append_review_filter(
        &mut params,
        "status",
        normalize_document_review_status(&filters.status).as_deref(),
    );
    append_review_filter(
        &mut params,
        "source",
        normalize_document_review_source(&filters.source).as_deref(),
    );
    append_review_filter(
        &mut params,
        "type",
        normalize_document_classification(&filters.document_type),
    );
    append_review_filter(
        &mut params,
        "customer",
        normalize_document_review_text_filter(&filters.customer).as_deref(),
    );
    append_review_filter(
        &mut params,
        "carrier",
        normalize_document_review_text_filter(&filters.carrier).as_deref(),
    );
    append_review_filter(
        &mut params,
        "age",
        normalize_document_review_age(&filters.age).as_deref(),
    );

    format!("/api/documents?{}", params.join("&"))
}

fn append_review_filter(params: &mut Vec<String>, key: &str, value: Option<&str>) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        params.push(format!("{key}={}", encode_document_query_value(value)));
    }
}

fn document_review_queue_filters_from_query(
    query: &leptos_router::ParamsMap,
) -> DocumentReviewQueueFilters {
    DocumentReviewQueueFilters {
        owner: query.get("owner").cloned().unwrap_or_default(),
        status: query.get("status").cloned().unwrap_or_default(),
        source: query.get("source").cloned().unwrap_or_default(),
        document_type: query.get("type").cloned().unwrap_or_default(),
        customer: query.get("customer").cloned().unwrap_or_default(),
        carrier: query.get("carrier").cloned().unwrap_or_default(),
        age: query.get("age").cloned().unwrap_or_default(),
    }
}

fn normalize_document_review_owner(value: &str) -> Option<String> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("unassigned") {
        Some("unassigned".to_string())
    } else {
        normalize_document_review_text_filter(value)
    }
}

fn normalize_document_review_text_filter(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 80
        || !value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '.' | '&'))
    {
        None
    } else {
        Some(value.to_string())
    }
}

fn normalize_document_review_status(value: &str) -> Option<String> {
    let token = normalize_document_token(value);
    if DOCUMENT_REVIEW_STATUSES.contains(&token.as_str()) {
        Some(token)
    } else {
        None
    }
}

fn normalize_document_review_source(value: &str) -> Option<String> {
    match normalize_document_token(value).as_str() {
        "upload" | "email" | "edi" | "stloads" | "carrier_portal" | "customer_portal" | "api"
        | "generated_template" => Some(normalize_document_token(value)),
        _ => None,
    }
}

fn normalize_document_review_age(value: &str) -> Option<String> {
    let token = normalize_document_token(value);
    if DOCUMENT_REVIEW_AGES.contains(&token.as_str()) {
        Some(token)
    } else {
        None
    }
}

fn encode_document_query_value(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' => {
                (byte as char).to_string()
            }
            b' ' => "%20".to_string(),
            b'&' => "%26".to_string(),
            _ => String::new(),
        })
        .collect()
}

fn normalize_document_library_sort(sort: &str) -> String {
    if DOCUMENT_LIBRARY_SORTS.contains(&sort) {
        sort.to_string()
    } else {
        "uploaded_desc".to_string()
    }
}

fn document_library_table_row(record: &DocumentLibraryRecord) -> DocumentLibraryRow {
    DocumentLibraryRow {
        id: record.id.clone(),
        document_type: document_type_label(&record.document_type).to_string(),
        load: optional_value(
            record
                .load_number
                .clone()
                .or_else(|| record.load_id.clone()),
        ),
        customer: optional_value(record.customer.clone()),
        carrier: optional_value(record.carrier.clone()),
        status: labelize(&record.status),
        owner: record
            .owner
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Unassigned".to_string()),
        uploaded_by: record.uploaded_by.clone(),
        upload_time: compact_date(&record.upload_time),
        source: labelize(&record.source),
        scan_status: document_scan_label(&record.virus_scan_status).to_string(),
        external_action_state: document_external_action_state(&record.virus_scan_status)
            .to_string(),
        review_state: labelize(&record.review_state),
    }
}

fn document_scan_allows_external_action(virus_scan_status: &str) -> bool {
    virus_scan_status.trim().eq_ignore_ascii_case("clean")
}

fn document_scan_label(virus_scan_status: &str) -> &'static str {
    match virus_scan_status.trim().to_ascii_lowercase().as_str() {
        "clean" => "Scan clean",
        "failed" | "infected" => "Scan failed",
        _ => "Scan pending",
    }
}

fn document_external_action_state(virus_scan_status: &str) -> &'static str {
    if document_scan_allows_external_action(virus_scan_status) {
        "Available"
    } else {
        "Blocked until scan clean"
    }
}

fn normalize_document_classification(value: &str) -> Option<&'static str> {
    match normalize_document_token(value).as_str() {
        "bol" | "bill_of_lading" => Some("bol"),
        "pod" | "proof_of_delivery" => Some("pod"),
        "rate_confirmation" | "rate_confirm" | "ratecon" => Some("rate_confirmation"),
        "invoice" => Some("invoice"),
        "lumper_receipt" | "lumper" => Some("lumper_receipt"),
        "scale_ticket" | "scale" => Some("scale_ticket"),
        "accessorial_proof" | "accessorial" => Some("accessorial_proof"),
        "carrier_packet" => Some("carrier_packet"),
        "insurance" | "insurance_certificate" => Some("insurance"),
        "w_9" | "w9" => Some("w_9"),
        "claim_document" | "claim" => Some("claim_document"),
        "photo" | "image" => Some("photo"),
        "email_attachment" | "email" => Some("email_attachment"),
        "custom" | "custom_document" | "custom_documents" => Some("custom"),
        _ => None,
    }
}

fn document_type_label(value: &str) -> String {
    normalize_document_classification(value)
        .and_then(|classification| {
            DOCUMENT_CLASSIFICATIONS
                .iter()
                .find(|(value, _)| *value == classification)
                .map(|(_, label)| (*label).to_string())
        })
        .unwrap_or_else(|| labelize(value))
}

fn scan_state_class(virus_scan_status: &str) -> &'static str {
    match virus_scan_status.trim().to_ascii_lowercase().as_str() {
        "clean" => "scan-state scan-state-clean",
        "failed" | "infected" => "scan-state scan-state-failed",
        _ => "scan-state scan-state-pending",
    }
}

fn labelize(value: &str) -> String {
    let value = value.trim().replace(['_', '-'], " ");
    if value.is_empty() {
        return "-".to_string();
    }
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase()),
        None => "-".to_string(),
    }
}

fn normalize_document_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn document_sort_link(label: &'static str, key: &'static str, current_sort: &str) -> impl IntoView {
    let current_prefix = current_sort
        .strip_suffix("_asc")
        .or_else(|| current_sort.strip_suffix("_desc"))
        .unwrap_or_default();
    let direction = if current_prefix == key && current_sort.ends_with("_asc") {
        "desc"
    } else {
        "asc"
    };
    let next_sort = format!("{key}_{direction}");
    view! { <a class="table-sort-link" href=format!("/documents?sort={next_sort}")>{label}</a> }
}

fn document_library_sort_options(selected: String) -> Vec<(&'static str, &'static str, bool)> {
    [
        (
            "uploaded_desc",
            "Newest upload",
            selected == "uploaded_desc",
        ),
        ("uploaded_asc", "Oldest upload", selected == "uploaded_asc"),
        ("type_asc", "Type A-Z", selected == "type_asc"),
        ("type_desc", "Type Z-A", selected == "type_desc"),
        ("status_asc", "Status A-Z", selected == "status_asc"),
        ("status_desc", "Status Z-A", selected == "status_desc"),
        ("owner_asc", "Owner A-Z", selected == "owner_asc"),
        ("owner_desc", "Owner Z-A", selected == "owner_desc"),
        ("source_asc", "Source A-Z", selected == "source_asc"),
        ("source_desc", "Source Z-A", selected == "source_desc"),
    ]
    .to_vec()
}

fn document_review_status_options(selected: &str) -> Vec<(&'static str, &'static str, bool)> {
    [
        ("", "All review statuses"),
        ("needs_review", "Needs review"),
        ("correction_requested", "Correction requested"),
        ("approval_required", "Approval required"),
        ("rejection_required", "Rejection required"),
        ("owner_assignment", "Owner assignment"),
        ("scan_pending", "Scan pending"),
        ("scan_failed", "Scan failed"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label, selected == value))
    .collect()
}

fn document_review_source_options(selected: &str) -> Vec<(&'static str, &'static str, bool)> {
    [
        ("", "All sources"),
        ("upload", "Upload"),
        ("email", "Email"),
        ("edi", "EDI"),
        ("stloads", "STLoads"),
        ("carrier_portal", "Carrier portal"),
        ("customer_portal", "Customer portal"),
        ("api", "API"),
        ("generated_template", "Generated template"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label, selected == value))
    .collect()
}

fn document_review_age_options(selected: &str) -> Vec<(&'static str, &'static str, bool)> {
    [
        ("", "Any age"),
        ("today", "Today"),
        ("over_1_day", "Over 1 day"),
        ("over_3_days", "Over 3 days"),
        ("over_7_days", "Over 7 days"),
        ("over_30_days", "Over 30 days"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label, selected == value))
    .collect()
}

fn document_upload_draft_errors(draft: &DocumentUploadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if draft.document_type.trim().is_empty() {
        errors.push("Document type required");
    } else if normalize_document_classification(&draft.document_type).is_none() {
        errors.push("Invalid document type");
    }
    if draft.linked_record_id.trim().is_empty() {
        errors.push("Linked record required");
    }
    if draft.file_name.trim().is_empty() {
        errors.push("File required");
    }
    let content_type = draft.content_type.trim().to_ascii_lowercase();
    if content_type.is_empty() {
        errors.push("File type required");
    } else if !APPROVED_DOCUMENT_CONTENT_TYPES
        .iter()
        .any(|(approved, _)| *approved == content_type)
    {
        errors.push("Unsupported file type");
    }

    let file_size = draft.file_size_bytes.trim();
    if file_size.is_empty() {
        errors.push("File size required");
    } else {
        match file_size.parse::<i64>() {
            Ok(value) if value <= 0 => errors.push("Invalid file size"),
            Ok(value) if value > MAX_DOCUMENT_UPLOAD_BYTES => errors.push("File too large"),
            Ok(_) => {}
            Err(_) => errors.push("Invalid file size"),
        }
    }
    errors
}

fn document_upload_progress_label(progress: &DocumentUploadProgress) -> String {
    match progress.state {
        DocumentUploadProgressState::Ready => "Ready".to_string(),
        DocumentUploadProgressState::Uploading => format!("Uploading {}%", progress.percent),
        DocumentUploadProgressState::Received => "Upload received".to_string(),
        DocumentUploadProgressState::Failed => progress
            .error
            .clone()
            .unwrap_or_else(|| "Upload failed".to_string()),
    }
}

fn update_document_upload_draft(
    draft: RwSignal<DocumentUploadDraft>,
    field: &'static str,
    value: String,
) {
    draft.update(|draft| match field {
        "document_type" => draft.document_type = value,
        "linked_record_type" => draft.linked_record_type = value,
        "linked_record_id" => draft.linked_record_id = value,
        "file_name" => draft.file_name = value,
        "content_type" => draft.content_type = value,
        "file_size_bytes" => draft.file_size_bytes = value,
        "source" => draft.source = value,
        _ => {}
    });
}

fn detail_panel(
    loading: bool,
    error: Option<String>,
    rows: Option<Vec<(String, String)>>,
) -> impl IntoView {
    if loading {
        view! { <div class="preview-message">"Loading"</div> }.into_view()
    } else if let Some(message) = error {
        view! { <div class="search-alert">{message}</div> }.into_view()
    } else if let Some(rows) = rows {
        view! { <dl class="inspector-list">{rows.into_iter().map(|(label, value)| view! { <div><dt>{label}</dt><dd>{value}</dd></div> }).collect_view()}</dl> }.into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Document"), "Document not found");
        assert_eq!(
            detail_error_message(500, "Document"),
            "Document unavailable"
        );
    }

    #[test]
    fn document_library_route_supports_required_sort_tokens() {
        assert_eq!(
            document_library_route("type_asc"),
            "/api/documents?sort=type_asc"
        );
        assert_eq!(
            document_library_route("uploaded_desc"),
            "/api/documents?sort=uploaded_desc"
        );
        assert_eq!(
            document_library_route("unsupported"),
            "/api/documents?sort=uploaded_desc"
        );
    }

    #[test]
    fn document_review_queue_route_preserves_safe_filters() {
        let filters = DocumentReviewQueueFilters {
            owner: "unassigned".to_string(),
            status: "needs_review".to_string(),
            source: "email".to_string(),
            document_type: "pod".to_string(),
            customer: "Acme Foods".to_string(),
            carrier: "Blue Line".to_string(),
            age: "over_7_days".to_string(),
        };

        assert_eq!(
            document_review_queue_route("owner_asc", &filters),
            "/api/documents?sort=owner_asc&view=review&owner=unassigned&status=needs_review&source=email&type=pod&customer=Acme%20Foods&carrier=Blue%20Line&age=over_7_days"
        );

        let unsafe_filters = DocumentReviewQueueFilters {
            owner: "ops@example.com';--".to_string(),
            status: "ready".to_string(),
            source: "wire".to_string(),
            document_type: "wire instructions".to_string(),
            customer: " ".to_string(),
            carrier: " ".to_string(),
            age: "forever".to_string(),
        };

        assert_eq!(
            document_review_queue_route("unknown", &unsafe_filters),
            "/api/documents?sort=uploaded_desc&view=review"
        );
    }

    #[test]
    fn document_library_rows_are_compact_and_readable() {
        let record = DocumentLibraryRecord {
            id: "doc-1".to_string(),
            document_type: "rate_confirmation".to_string(),
            load_id: Some("load-1".to_string()),
            load_number: Some("SBR-1001".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            status: "needs_review".to_string(),
            owner: None,
            uploaded_by: "ops@saber.example".to_string(),
            upload_time: "2026-05-23T01:00:00Z".to_string(),
            source: "email".to_string(),
            virus_scan_status: "pending".to_string(),
            review_state: "pending".to_string(),
        };

        let row = document_library_table_row(&record);

        assert_eq!(row.document_type, "Rate confirmation");
        assert_eq!(row.load, "SBR-1001");
        assert_eq!(row.customer, "Acme Foods");
        assert_eq!(row.carrier, "Blue Line");
        assert_eq!(row.status, "Needs review");
        assert_eq!(row.owner, "Unassigned");
        assert_eq!(row.uploaded_by, "ops@saber.example");
        assert_eq!(row.upload_time, "2026-05-23 01:00:00");
        assert_eq!(row.source, "Email");
        assert_eq!(row.scan_status, "Scan pending");
        assert_eq!(row.external_action_state, "Blocked until scan clean");
        assert_eq!(row.review_state, "Pending");
    }

    #[test]
    fn document_scan_state_labels_block_external_actions_until_clean() {
        assert_eq!(document_scan_label("clean"), "Scan clean");
        assert_eq!(document_scan_label("pending"), "Scan pending");
        assert_eq!(document_scan_label("failed"), "Scan failed");
        assert_eq!(document_scan_label("infected"), "Scan failed");
        assert_eq!(document_scan_label("unknown"), "Scan pending");

        assert_eq!(document_external_action_state("clean"), "Available");
        assert_eq!(
            document_external_action_state("pending"),
            "Blocked until scan clean"
        );
        assert_eq!(
            document_external_action_state("failed"),
            "Blocked until scan clean"
        );
    }

    #[test]
    fn document_upload_draft_requires_type_link_and_file() {
        let mut draft = DocumentUploadDraft {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: "load-1".to_string(),
            file_name: "pod.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: "1024".to_string(),
            source: "upload".to_string(),
        };
        assert!(document_upload_draft_errors(&draft).is_empty());

        draft.document_type.clear();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Document type required"]
        );

        draft.document_type = "pod".to_string();
        draft.linked_record_id.clear();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Linked record required"]
        );

        draft.linked_record_id = "load-1".to_string();
        draft.file_name.clear();
        assert_eq!(document_upload_draft_errors(&draft), vec!["File required"]);
    }

    #[test]
    fn document_upload_draft_blocks_unsupported_files_before_upload() {
        let mut draft = DocumentUploadDraft {
            document_type: "pod".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: "load-1".to_string(),
            file_name: "pod.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: "1024".to_string(),
            source: "upload".to_string(),
        };
        assert!(document_upload_draft_errors(&draft).is_empty());

        draft.content_type = "application/x-msdownload".to_string();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Unsupported file type"]
        );

        draft.content_type = "application/pdf".to_string();
        draft.file_size_bytes = "52428801".to_string();
        assert_eq!(document_upload_draft_errors(&draft), vec!["File too large"]);

        draft.file_size_bytes.clear();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["File size required"]
        );
    }

    #[test]
    fn document_classification_labels_and_blocks_unknown_upload_types() {
        assert_eq!(document_type_label("bol"), "BOL");
        assert_eq!(document_type_label("pod"), "POD");
        assert_eq!(document_type_label("w_9"), "W-9");
        assert_eq!(
            document_type_label("rate_confirmation"),
            "Rate confirmation"
        );
        assert_eq!(
            normalize_document_classification("custom document"),
            Some("custom")
        );
        assert_eq!(normalize_document_classification("wire instructions"), None);

        let mut draft = DocumentUploadDraft {
            document_type: "BOL".to_string(),
            linked_record_type: "load".to_string(),
            linked_record_id: "load-1".to_string(),
            file_name: "bol.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: "1024".to_string(),
            source: "upload".to_string(),
        };
        assert!(document_upload_draft_errors(&draft).is_empty());

        draft.document_type = "wire instructions".to_string();
        assert_eq!(
            document_upload_draft_errors(&draft),
            vec!["Invalid document type"]
        );
    }

    #[test]
    fn document_upload_progress_preserves_failure_state() {
        let idle = DocumentUploadProgress::default();
        assert_eq!(document_upload_progress_label(&idle), "Ready");

        let uploading = DocumentUploadProgress {
            percent: 42,
            state: DocumentUploadProgressState::Uploading,
            error: None,
        };
        assert_eq!(document_upload_progress_label(&uploading), "Uploading 42%");

        let failed = DocumentUploadProgress {
            percent: 42,
            state: DocumentUploadProgressState::Failed,
            error: Some("document_upload_failed".to_string()),
        };
        assert_eq!(
            document_upload_progress_label(&failed),
            "document_upload_failed"
        );
    }
}
