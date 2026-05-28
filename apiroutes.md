# Saber TMS / STLoads API Routes

Source of record for the load board: `StevenClarkDev/STLoads`, `rust-port` only.

Load board portal:
`https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`

## Integration Rule

Saber TMS should treat STLoads as the load board of record. Saber owns operator workflow, internal load records, and broker-side audit. STLoads owns published board state, carrier marketplace state, booking, chat, and STLoads reconciliation.

For portal-origin API calls, STLoads frontend nginx exposes:

```text
/api/stloads/*
```

and rewrites that prefix to the STLoads backend. Therefore the Saber -> STLoads publish route should be:

```text
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/push
```

Required auth for STLoads TMS lifecycle routes:

```text
Content-Type: application/json
x-tms-shared-secret: <shared secret>
```

or a bearer token with one of these STLoads permissions:

```text
manage_tms_operations
access_admin_portal
manage_dispatch_desk
manage_loads
```

## Current Saber TMS Scaffold

### Backend

Deployment environment:

```text
DATABASE_URL      -> PostgreSQL connection string for the shared loadboard database
DATABASE_SCHEMA   -> Saber-owned schema, normally saber_tms
RUN_MIGRATIONS    -> true when this instance should apply backend/migrations at startup
LOADBOARD_BASE_URL -> STLoads portal base URL for remote loadboard search and future handoff calls
COOKIE_SECURE     -> true for HTTPS deployments such as Code Engine
DEV_ADMIN_PASSWORD -> optional startup password that enables the seeded admin developer account
```

Code Engine secret checklist:

```text
DATABASE_URL
DATABASE_SCHEMA
RUN_MIGRATIONS
LOADBOARD_BASE_URL
COOKIE_SECURE
DEV_ADMIN_PASSWORD optional for development/admin bootstrap only
```

Migration order:

```text
0001_auth.sql
0002_loadboard_core.sql
0003_network_core.sql
0004_search_permissions.sql
0005_search_indexes.sql
0006_saved_search_views.sql
0007_search_alerts.sql
0008_search_audit.sql
0009_auth_registration.sql
0010_recent_searches.sql
0011_saved_search_view_state.sql
0012_search_quality_events.sql
0013_tenant_isolation.sql
0014_standardized_search_audit.sql
0015_normalized_search_indexes.sql
0016_saved_search_view_last_used.sql
0017_search_alert_execution.sql
0018_dashboard_preferences.sql
0019_dashboard_operational_tables.sql
0020_dashboard_indexes.sql
0021_task_source_record_refs.sql
0022_load_assignment.sql
0023_dashboard_idempotency_keys.sql
0024_loads_query_indexes.sql
0025_load_requirement_configs.sql
0026_load_feature_flags.sql
0027_task_table_columns.sql
```

Current local backend API prefix:

```text
/api
```

Implemented routes:

```text
GET  /api/health
GET  /api/auth/session
POST /api/auth/login
POST /api/auth/register
POST /api/auth/logout
GET  /api/loadboard/loads
GET  /api/loadboard/loads/:id
GET  /api/loadboard/loads/:id/events?category={all|status|assignment|document|tracking|accounting|stloads|user_action}
POST /api/loadboard/loads/:id/tracking/events
GET  /api/loadboard/loads/:id/documents
POST /api/loadboard/loads/:id/documents
PATCH /api/loadboard/loads/:id/documents/:document_id
DELETE /api/loadboard/loads/:id/documents/:document_id
GET  /api/loadboard/loads/tenders
GET  /api/loadboard/loads/requirements
PUT  /api/loadboard/loads/requirements
GET  /api/loadboard/search?q={query}&limit={limit}
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
POST /api/loadboard/stloads/push?load_id={load_id}
GET  /api/customers/:id
GET  /api/assets?limit={limit}&cursor={cursor}&sort={unit_number_asc|unit_number_desc|status_asc|status_desc|asset_type_asc|asset_type_desc|terminal_asc|terminal_desc|maintenance_due_asc|maintenance_due_desc|inspection_date_asc|inspection_date_desc|last_movement_asc|last_movement_desc|owner_asc|owner_desc|updated_asc|updated_desc}&asset_type={asset_type}&status={status}&equipment_type={equipment_type}&terminal={terminal}&assigned_state={assigned|unassigned}&maintenance_due={due|overdue|clear}&expired_compliance={true|false}&reefer_capable={true|false}&hazmat_capable={true|false}&available_now={true|false}&out_of_service={true|false}&retired={true|false}
GET  /api/carriers?q={query}&limit={limit}
POST /api/carriers
GET  /api/carriers/:id
PATCH /api/carriers/:id
GET  /api/carriers/:id/contacts
POST /api/carriers/:id/contacts
PATCH /api/carriers/:id/contacts/:contact_id
GET  /api/locations?q={query}&limit={limit}
POST /api/locations
GET  /api/locations/:id
GET  /api/contacts/:id
GET  /api/documents?q={query}&sort={type_asc|type_desc|status_asc|status_desc|owner_asc|owner_desc|uploaded_asc|uploaded_desc|source_asc|source_desc}&view={library|review}&owner={owner|unassigned}&status={status|needs_review|correction_requested|approval_required|rejection_required|owner_assignment|scan_pending|scan_failed}&source={upload|email|edi|stloads|carrier_portal|customer_portal|api|generated_template}&type={document_type}&customer={customer}&carrier={carrier}&date={YYYY-MM-DD}&age={today|over_1_day|over_3_days|over_7_days|over_30_days}&limit={limit}
POST /api/documents
POST /api/documents/duplicates/validate
GET  /api/documents/:id
POST /api/documents/:id/duplicates/mark
POST /api/documents/:id/download
POST /api/documents/:id/links
DELETE /api/documents/:id/links/:link_id
GET  /api/documents/:id/preview
POST /api/documents/:id/review
GET  /api/documents/:id/versions
POST /api/documents/:id/versions
GET  /api/documents/:id/versions/:version_id
GET  /api/documents/:id/text
POST /api/documents/:id/text/extract
GET  /api/document-templates?sort={document_type_asc|status_asc|owner_asc|updated_desc|usage_desc}
GET  /api/document-templates/categories
GET  /api/document-templates/merge-fields
GET  /api/document-templates/permissions
GET  /api/document-templates/assignments
PUT  /api/document-templates/assignments
POST /api/document-templates/assignments/resolve
GET  /api/document-templates/required-documents
PUT  /api/document-templates/required-documents
GET  /api/document-templates/:template_id/editor
POST /api/document-templates/:template_id/merge-fields/validate
POST /api/document-templates/:template_id/preview
POST /api/document-templates/:template_id/generate/pdf
POST /api/document-templates/:template_id/export/docx
GET  /api/document-templates/:template_id/versions
POST /api/document-templates/:template_id/versions/compare
POST /api/document-templates/:template_id/clone
GET  /api/document-templates/:template_id/required-documents
POST /api/document-templates/:template_id/archive-check
GET  /api/document-templates/:template_id/usage
POST /api/document-templates/:template_id/usage
GET  /api/document-templates/:template_id/branding
PUT  /api/document-templates/:template_id/branding
POST /api/document-templates/:template_id/state
POST /api/document-templates/:template_id/approval
PUT  /api/document-templates/:template_id/editor
GET  /api/messages/:id
GET  /api/tasks
POST /api/tasks
GET  /api/tasks/:id
PATCH /api/tasks/:id
GET  /api/tasks/:id/comments
POST /api/tasks/:id/comments
GET  /api/tasks/:id/activity
GET  /api/accounting/invoices/:id
GET  /api/search?q={query}&scope={scope}
GET  /api/search/export?q={query}&scope={scope}
POST /api/search/open
GET  /api/search/quality?hours={hours}
GET  /api/search/recent
GET  /api/search/recent/:id
POST /api/search/recent
DELETE /api/search/recent/:id
GET  /api/search/views
POST /api/search/views
PUT  /api/search/views/:id
POST /api/search/views/:id/apply
DELETE /api/search/views/:id
GET  /api/search/alerts
POST /api/search/alerts
PUT  /api/search/alerts/:id
DELETE /api/search/alerts/:id
POST /api/search/alerts/:id/test
GET  /api/dashboard
GET  /api/dashboard/summary
GET  /api/dashboard/loads
GET  /api/dashboard/exceptions
GET  /api/dashboard/tasks
GET  /api/dashboard/health
GET  /api/dashboard/activity
GET  /api/dashboard/preferences
PUT  /api/dashboard/preferences
GET  /api/dashboard/layouts
POST /api/dashboard/layouts
PUT  /api/dashboard/layouts/:layout_id
DELETE /api/dashboard/layouts/:layout_id
POST /api/dashboard/refresh
GET  /api/dashboard/records/:record_kind/:record_id
POST /api/dashboard/actions/create-task
POST /api/dashboard/actions/assign
POST /api/dashboard/actions/status
POST /api/dashboard/actions/push-loadboard
POST /api/dashboard/bulk
GET  /api/dashboard/export
GET  /api/dashboard/stream
```

## Loads UI Backend Route Inventory

Existing load-owned backend routes used or targeted by the Loads UI:

```text
GET   /api/auth/session
GET   /api/loadboard/loads
GET   /api/loadboard/loads/:id
GET   /api/loadboard/loads/:id/events?category={all|status|assignment|document|tracking|accounting|stloads|user_action}
POST  /api/loadboard/loads/:id/tracking/events
GET   /api/loadboard/loads/:id/documents
POST  /api/loadboard/loads/:id/documents
PATCH /api/loadboard/loads/:id/documents/:document_id
DELETE /api/loadboard/loads/:id/documents/:document_id
GET   /api/loadboard/loads/tenders
GET   /api/loadboard/loads/requirements
PUT   /api/loadboard/loads/requirements
POST  /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET   /api/loadboard/loads/export
GET   /api/loadboard/search?q={query}&limit={limit}
POST  /api/loadboard/stloads/push?load_id={load_id}
POST  /api/loadboard/stloads/queue?load_id={load_id}
GET   /api/documents?q={query}&sort={type_asc|type_desc|status_asc|status_desc|owner_asc|owner_desc|uploaded_asc|uploaded_desc|source_asc|source_desc}&view={library|review}&owner={owner|unassigned}&status={status|needs_review|correction_requested|approval_required|rejection_required|owner_assignment|scan_pending|scan_failed}&source={upload|email|edi|stloads|carrier_portal|customer_portal|api|generated_template}&type={document_type}&customer={customer}&carrier={carrier}&date={YYYY-MM-DD}&age={today|over_1_day|over_3_days|over_7_days|over_30_days}&limit={limit}
POST  /api/documents
POST  /api/documents/duplicates/validate
GET   /api/documents/:id
POST  /api/documents/:id/duplicates/mark
POST  /api/documents/:id/download
POST  /api/documents/:id/links
DELETE /api/documents/:id/links/:link_id
GET   /api/documents/:id/preview
POST  /api/documents/:id/review
GET   /api/documents/:id/versions
POST  /api/documents/:id/versions
GET   /api/documents/:id/versions/:version_id
GET   /api/documents/:id/text
POST  /api/documents/:id/text/extract
GET   /api/messages/:id
GET   /api/tasks/:id
GET   /api/accounting/invoices/:id
GET   /api/customers/:id
GET   /api/carriers?q={query}&limit={limit}
GET   /api/carriers/:id
GET   /api/locations?q={query}&limit={limit}
GET   /api/locations/:id
GET   /api/contacts/:id
```

Existing dashboard routes that overlap with Loads operator actions:

```text
GET  /api/dashboard/loads
GET  /api/dashboard/records/:record_kind/:record_id
POST /api/dashboard/actions/create-task
POST /api/dashboard/actions/assign
POST /api/dashboard/actions/status
POST /api/dashboard/actions/push-loadboard
POST /api/dashboard/bulk
GET  /api/dashboard/export
```

Browser workflow routes currently used by the Loads tab:

```text
/loads
/loads/new
/loads/:load_id
/loads/:load_id/stops/:stop_id
/loads/:load_id/carrier-assignment
/loads/:load_id/documents
/loads/:load_id/documents/attach
/loads/:load_id/messages
/loads/:load_id/tasks
/loads/:load_id/accounting
/loads/:load_id/audit
/loads/:load_id/audit/:event_id
/tracking?load_id={load_id}
/documents/:document_id
/tasks/:task_id
/accounting/invoices/:invoice_id
/load-boards/stloads
/load-boards/stloads/:load_id
```

Documents library route contract:

```text
Browser route: /documents
Session route: GET /api/auth/session
Data route:    GET /api/documents?q={query}&sort={type_asc|type_desc|status_asc|status_desc|owner_asc|owner_desc|uploaded_asc|uploaded_desc|source_asc|source_desc}&view={library|review}&owner={owner|unassigned}&status={status|needs_review|correction_requested|approval_required|rejection_required|owner_assignment|scan_pending|scan_failed}&source={upload|email|edi|stloads|carrier_portal|customer_portal|api|generated_template}&type={document_type}&customer={customer}&carrier={carrier}&date={YYYY-MM-DD}&age={today|over_1_day|over_3_days|over_7_days|over_30_days}&limit={limit}
Upload route:  POST /api/documents
Duplicate validation route: POST /api/documents/duplicates/validate
Detail route:  GET /api/documents/:id
Mark duplicate route: POST /api/documents/:id/duplicates/mark
Download route: POST /api/documents/:id/download
Link route:    POST /api/documents/:id/links
Unlink route:  DELETE /api/documents/:id/links/:link_id
Preview route: GET /api/documents/:id/preview
Review route:  POST /api/documents/:id/review
Versions route: GET /api/documents/:id/versions
Create version route: POST /api/documents/:id/versions
Version detail route: GET /api/documents/:id/versions/:version_id
Text route: GET /api/documents/:id/text
Extract text route: POST /api/documents/:id/text/extract
```

The `/documents` browser route renders the document library as a compact operations table backed by live `GET /api/documents` data. Rows expose `id`, `document_type`, `load_id`, `load_number`, `customer`, `carrier`, `status`, `owner`, `uploaded_by`, `upload_time`, `source`, `virus_scan_status`, and `review_state`; empty, loading, and error states remain separate table states and no demo rows are fabricated. Sorting is supported through the `sort` query token for type, status, owner, upload time, and source. Library and review searches preserve their state in the `/documents` URL and support whitelisted `q`, `owner`, `status`, `source`, `type`, `customer`, `carrier`, `date`, and `age` filters. `q` searches normalized document text metadata across file name, document type, document status, entity type, load number, customer, carrier, owner, and source. `date` filters exact upload date in `YYYY-MM-DD` format. Text filters are normalized and rejected when unsafe; invalid status, source, type, date, age, or view tokens are ignored rather than interpolated into SQL. Document type labels are shared with the upload validator and cover BOL, POD, rate confirmation, invoice, lumper receipt, scale ticket, accessorial proof, carrier packet, insurance, W-9, claim document, photo, email attachment, and custom documents. The read route requires authentication, a non-empty company scope, and `search.documents`; it scopes SQL by `documents.company_name`, returns at most 100 rows, defaults missing scan state to `pending`, surfaces `pending`, `unknown`, `failed`, and `infected` scan states as blocked, and uses stable errors `database_unconfigured`, `company_scope_required`, and `document_list_query_failed`.

`GET /api/documents?view=review` powers the `/documents?view=review` document review queue and returns only live company-scoped documents whose `review_state` needs operator work: `needs_review`, `correction_requested`, `approval_required`, `rejection_required`, `owner_assignment`, `scan_pending`, or `scan_failed`. The queue uses the same response fields as the library table and supports whitelisted `owner`, `status`, `source`, `type`, `customer`, `carrier`, and `age` filters. `owner=unassigned` finds documents without an assigned load owner; text filters are normalized and rejected when unsafe; invalid status, source, type, age, or view tokens are ignored rather than interpolated into SQL. `age` supports `today`, `over_1_day`, `over_3_days`, `over_7_days`, and `over_30_days`. The review queue does not fabricate placeholder records; review decisions use `POST /api/documents/:id/review`.

`GET /api/documents/:id/preview` returns the document detail preview contract for the in-app PDF and image preview panel. The route requires authentication, a non-empty company scope, and `search.documents`; the target document must belong to the current company. Successful responses return `{ document_id, file_name, content_type, preview_kind, available, unavailable_reason }`. Supported preview kinds are `pdf` for `.pdf` files and `image` for `.jpg`, `.jpeg`, `.png`, and `.webp` files. Unsupported file types return `available: false` with `unavailable_reason: "unsupported_preview_type"`, and documents without a clean scan return `available: false` with `unavailable_reason: "scan_not_clean"`. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, and `document_preview_failed`. The current preview response is metadata-backed and does not fabricate bytes or demo files; durable object retrieval remains a future storage/download task.

`POST /api/documents/:id/download` records an audited document download intent for the document detail workflow. The route requires authentication, a non-empty company scope, and `search.documents`; the target document must belong to the current company. It blocks downloads unless `virus_scan_status` is `clean`, rejects legal-hold statuses such as `legal_hold`, and rejects retention-blocked statuses such as `retention_expired`, `retention_blocked`, `expired`, `purged`, or `deleted`. Successful responses return `{ document_id, file_name, content_type, download_state: "ready" }` and write `search_audit_log` evidence with actor, company, route `/api/documents/:id/download`, operation `document_download`, document id, file name, downloaded_by, downloaded_at, and correlation id. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, `document_download_failed`, `document_download_scan_not_clean`, `document_download_retention_blocked`, `document_download_legal_hold`, and `document_download_audit_failed`. The current route does not stream bytes because durable object storage keys are not yet represented in the documents table; storage-backed byte delivery remains a later document storage/download task.

`POST /api/documents/:id/links` links an existing company-scoped document to another valid workflow record. The route requires authentication, a non-empty company scope, and `search.documents`; the target document must belong to the current company. Request fields are `linked_record_type`, `linked_record_id`, and optional `reason`. Supported link targets are `load`, `task`, `invoice`, `claim`, and `tracking_event`, with `tracking` and `load_event` normalized to `tracking_event`; carrier and customer are intentionally rejected for this many-to-many linking workflow. The route verifies the linked record exists inside the same company boundary before insert, stores active links in `document_links`, deduplicates an already-active link for the same document and record, and returns `{ link, action: "linked" }`. Successful responses write `search_audit_log` evidence with actor, company, route `/api/documents/:id/links`, operation `document_link_created`, document id, link id, linked record type, linked record id, reason, acted_at, and correlation id. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, `invalid_document_link_type`, `document_link_record_required`, `document_link_record_not_found`, `document_link_record_lookup_failed`, `document_link_failed`, and `document_link_audit_failed`.

`DELETE /api/documents/:id/links/:link_id` soft-removes an active document link within the current company scope. The route requires authentication, a non-empty company scope, and `search.documents`; the link id must belong to the supplied document id and company and must still be active. Successful responses return `{ link, action: "unlinked" }` with `removed_at` populated and write `search_audit_log` evidence with actor, company, route `/api/documents/:id/links/:link_id`, operation `document_link_removed`, document id, link id, linked record type, linked record id, reason, acted_at, and correlation id. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, `document_unlink_failed`, and `document_unlink_audit_failed`.

`POST /api/documents/:id/review` records document review decisions for the document detail and review queue workflow. The route requires authentication, a non-empty company scope, and `search.documents`; the target document must belong to the current company. Request fields are `action` and optional `reason`. Supported actions are `approve`, `reject`, `request_correction`, and `mark_duplicate`; aliases such as `approved`, `rejected`, `correction_requested`, and `duplicate` normalize to those actions. `reject` and `request_correction` require a non-empty `reason` and return `document_review_reason_required` when missing. Invalid actions return `invalid_document_review_action`; missing documents return `not_found`; failed persistence returns `document_review_failed`. Successful responses return `{ document, action, status, reason, reviewed_by, reviewed_at }`; statuses are `approved`, `rejected`, `correction_requested`, and `duplicate`. The route updates the document status, records the reviewer email and decision timestamp in the response, and writes sanitized `search_audit_log` evidence with actor, company, route `/api/documents/:id/review`, operation, document id, action, status, reason, reviewer, reviewed timestamp, and correlation id.

`GET /api/documents/:id/versions` returns persisted metadata history for a company-scoped document. The route requires authentication, a non-empty company scope, and `search.documents`; the document id must belong to the current company. Successful responses return `{ document_id, versions }` with version id, version number, file name, document type, status, content type, file size, source, reason, created_by_email, created_at, and `is_current`, ordered newest first. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, and `document_versions_query_failed`. The route does not fabricate history rows for documents that have not yet been replaced or corrected.

`POST /api/documents/:id/versions` creates a new corrected or replaced metadata version for an existing company-scoped document. The route requires authentication, a non-empty company scope, and `search.documents`; the target document must belong to the current company. Request fields are `file_name`, `content_type`, `file_size_bytes`, `reason`, optional `document_type`, and optional `source`. The route requires a non-empty reason, enforces the same approved document classifications, content types, and 50 MiB size ceiling as upload, captures the prior current document as version 1 when history does not yet exist, marks prior versions non-current, inserts the new current version, updates the live `documents` row to the new file name/type with status `uploaded` and scan state `pending`, and returns `{ document, version, action: "version_created" }`. Successful responses write `search_audit_log` evidence with actor, company, route `/api/documents/:id/versions`, operation `document_version_created`, document id, version id, version number, reason, source, created_at, and correlation id. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, `file_name_required`, `content_type_required`, `unsupported_document_file_type`, `file_size_required`, `invalid_file_size`, `document_file_too_large`, `invalid_document_type`, `document_version_reason_required`, `document_version_create_failed`, and `document_version_audit_failed`.

`GET /api/documents/:id/versions/:version_id` returns one persisted prior or current document version metadata row when it belongs to the supplied document and current company. The route requires authentication, a non-empty company scope, and `search.documents`. Successful responses return the same version fields as the list route. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, and `document_version_query_failed`. This route is metadata-backed and does not stream historical file bytes until durable object version storage is implemented.

`GET /api/documents/:id/text` returns permission-gated extracted text metadata for a company-scoped document. The route requires authentication, a non-empty company scope, and `search.documents`; the document id must belong to the current company. Successful responses return `{ extraction, redacted: true }` with document id, extraction status, redacted text, failure reason, extraction source, extracted_by_email, extracted_at, and updated_at. Raw OCR text is not returned; the route exposes redacted text only. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, `document_text_not_extracted`, and `document_text_query_failed`.

`POST /api/documents/:id/text/extract` records OCR or text extraction status for a company-scoped document. The route requires authentication, a non-empty company scope, and `search.documents`; the document id must belong to the current company. Request fields are optional `extraction_status`, optional `extracted_text`, optional `failure_reason`, and optional `extraction_source`. Status values normalize to `pending`, `completed`, or `failed`; completed extraction requires non-empty extracted text and failed extraction requires a failure reason. The route stores raw extracted text for internal search, stores a redacted text copy for permission-gated display, makes completed redacted text searchable through `GET /api/documents?q=...`, and writes `search_audit_log` evidence with route `/api/documents/:id/text/extract`, operation `document_text_extracted`, document id, extraction status, extraction source, failure reason, actor, timestamp, and correlation id. Stable errors are `database_unconfigured`, `company_scope_required`, `not_found`, `invalid_document_text_extraction_status`, `document_text_required`, `document_text_failure_reason_required`, `document_text_extract_failed`, and `document_text_extract_audit_failed`.

`POST /api/documents` accepts document upload metadata for a load, carrier, customer, task, claim, invoice, or tracking event. Required permission is `search.documents` until the dedicated document permission model is implemented. Request fields are `document_type`, `linked_record_type`, `linked_record_id`, `file_name`, `content_type`, `file_size_bytes`, optional `file_hash`, and optional `source`; allowed `linked_record_type` values are `load`, `carrier`, `customer`, `task`, `claim`, `invoice`, and `tracking_event`. Allowed `document_type` values normalize to `bol`, `pod`, `rate_confirmation`, `invoice`, `lumper_receipt`, `scale_ticket`, `accessorial_proof`, `carrier_packet`, `insurance`, `w_9`, `claim_document`, `photo`, `email_attachment`, and `custom`; unsupported classifications return `invalid_document_type` before save. Approved `content_type` values are `application/pdf`, `image/jpeg`, `image/png`, `image/webp`, `text/plain`, `text/csv`, `application/msword`, `application/vnd.openxmlformats-officedocument.wordprocessingml.document`, `application/vnd.ms-excel`, and `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`; `file_size_bytes` must be greater than zero and no more than 50 MiB. The browser upload panel enforces the same document type, file type, and size controls before submit so unsafe, unsupported, or oversized files are blocked before upload. Supported source values are `upload`, `email`, `edi`, `stloads`, `carrier_portal`, `customer_portal`, `api`, and `generated_template`, with unknown values normalized to `upload`. The route validates a non-empty company scope, normalizes document type/source labels, verifies the linked record exists within the current company boundary, creates a `documents` row with status `uploaded` and `virus_scan_status` set to `pending`, and returns `{ document, upload_state: "received", progress_percent: 100, failure: null }` so the UI can preserve upload progress and failure state. `GET /api/documents/:id` returns `virus_scan_status`; the browser detail/open control treats only `clean` as available and blocks release, download, approval, and external sharing affordances while scan state is `pending`, `unknown`, `failed`, or `infected`. Stable errors are `database_unconfigured`, `company_scope_required`, `document_type_required`, `invalid_document_type`, `file_name_required`, `content_type_required`, `unsupported_document_file_type`, `file_size_required`, `invalid_file_size`, `document_file_too_large`, `linked_record_required`, `invalid_linked_record_type`, `linked_record_not_found`, `linked_record_lookup_failed`, `invalid_file_hash`, and `document_upload_failed`. Audit requirements: this initial route writes the controlled document row only; future storage, scan updates, idempotency, CSRF, and audit tasks must add route-owned audit evidence with actor, route, operation, document id, linked record, source, scan state, timestamp, idempotency key, and correlation id before external release, download, approval, or sharing is enabled.

`POST /api/documents/duplicates/validate` checks upload metadata for likely duplicates before the browser completes upload submission. The route requires authentication, a non-empty company scope, and `search.documents`. It accepts the same upload metadata as `POST /api/documents`, including optional `file_hash`; hashes are normalized to lowercase and must be a safe 32-128 character hexadecimal-style token. It returns `{ duplicate_state, candidates }`, where candidates include document id, file name, document type, status, entity type/id, created_at, and `match_reasons`. Matching covers exact file hash, same linked record plus document type plus file name, and same linked record plus document type plus file size. Stable errors are `database_unconfigured`, `company_scope_required`, upload validation errors including `invalid_file_hash`, and `document_duplicate_lookup_failed`.

`POST /api/documents/:id/duplicates/mark` marks a company-scoped document as a duplicate of another company-scoped document. The route requires authentication, a non-empty company scope, and `search.documents`. Request fields are `duplicate_of_document_id` and `reason`; self-references are rejected. The route updates the duplicate document status to `duplicate`, stores duplicate source, actor, timestamp, and reason metadata, and writes `search_audit_log` evidence with route `/api/documents/:id/duplicates/mark`, operation `document_duplicate_marked`, document id, duplicate source id, reason, actor, timestamp, and correlation id. Stable errors are `database_unconfigured`, `company_scope_required`, `duplicate_document_required`, `document_duplicate_reason_required`, `document_duplicate_self_reference`, `duplicate_source_not_found`, `not_found`, `document_duplicate_mark_failed`, and `document_duplicate_audit_failed`.

Tasks table shell route contract:

```text
Browser route: /tasks
Session route: GET /api/auth/session
Data route:    GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Export route:  GET /api/dashboard/export?section=tasks&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Create route:  POST /api/dashboard/actions/create-task
```

The `/tasks` browser route currently renders its production table shell from the existing company-scoped dashboard task list route. It does not render demo or placeholder task rows. It calls `GET /api/auth/session` to scope local saved-view storage and permission-gate admin-only columns. The table uses only backend-returned task records from `tasks[]`, including `id`, `title`, `status`, `task_type`, `priority`, `owner`, `queue`, `due_at`, `source_record_id`, `source_record_kind`, `source`, `created_by`, `updated_at`, `sla_state`, and `route_target`; empty, loading, and error states remain separate table states. `created_by` is treated as an admin-visible column in the UI and is hidden when the user lacks `search.admin`. Saved views use the existing `GET /api/dashboard/tasks` route with the `view` query value set to one of `my_tasks`, `unassigned`, `overdue`, `due_today`, `exceptions`, `load_followups`, `document_followups`, `accounting_followups`, or `stloads_issues`; custom saved views persist client-side labels per user while preserving one of those backend view filters. Local storage keys are `sabertms.tasks.saved-views.{email}` and `sabertms.tasks.selected-view.{email}`, falling back to `.workspace` before session hydration. Migration `0027_task_table_columns.sql` adds nullable or defaulted task metadata columns for priority, queue, source, and creator; migration `0033_task_type_taxonomy.sql` adds the stable task taxonomy field. This adds no new backend route and keeps `GET /api/dashboard/tasks` as the read source until the dedicated Tasks API list route is implemented.

Tracking table shell route contract:

```text
Browser route: /tracking
Data route:    GET /api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=50
Detail route:  /loads/:load_id
```

The `/tracking` browser route renders its first production table shell from the existing company-scoped load read model. It does not render demo or placeholder tracking rows. The table uses only backend-returned load records from `loads[]`, including `id`, `load_number`, `status`, `customer`, `carrier`, `driver_contact`, `origin`, `destination`, `pickup_at`, `delivery_at`, `tracking`, `exception_state`, `owner`, and `updated_at`. The table also reserves production columns for `current_location`, `eta`, `eta_confidence`, `next_check_call_due`, `gps_status`, `temperature_status`, and `last_updated_by`; those values render empty until the backend emits them. Empty, loading, and error states remain separate table states. This task adds no dedicated Tracking API route yet. Later Tracking tasks may split this into purpose-built tracking list, detail, event, check-call, ETA, location, milestone, exception, customer update, provider health, geofence, export, and audit routes.

Tracking saved views:

```text
Browser route: /tracking
Session route: GET /api/auth/session
Data route:    GET /api/loadboard/loads
```

The `/tracking` browser route now provides compact saved views for Active Tracking, Needs Update, Late Pickup Risk, Late Delivery Risk, No GPS, Check Call Due, In Transit, Delivered Today, Customer Escalations, and STLoads Visibility Issues. Built-in views reuse the existing load read route with query filters such as `tracking_state`, `status`, `date_range`, `stloads_state`, `archive_scope`, `sort`, and `limit`; no new backend route is introduced. Custom saved views are frontend-owned labels that persist per authenticated user from `GET /api/auth/session` using local storage keys `sabertms.tracking.custom-views.{email}` and `sabertms.tracking.selected-view.{email}`, falling back to `.workspace` before session hydration. Custom views retain the selected built-in view's backend query contract and do not create new loadboard, tracking, STLoads, or mutation routes.

Tracking command bar:

```text
Browser route: /tracking?view={view}&q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}&driver={driver}&owner={owner}&mode={mode}&pickup_window={pickup_window}&delivery_window={delivery_window}&last_update_age={last_update_age}&eta_risk={eta_risk}&gps_status={gps_status}&exception={exception}&temperature_state={temperature_state}&stloads_state={stloads_state}&sort={sort}&limit={25|50|75|100}&cursor={cursor}&selected_id={load_id}
Session route: GET /api/auth/session
Data route:    GET /api/loadboard/loads?archive_scope=all&sort={sort}&limit={25|50|75|100}&cursor={cursor}&q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}&owner={owner}&stloads_state={stloads_state}&tracking_state={derived_tracking_state}
Export route:  GET /api/loadboard/loads/export?archive_scope=all&sort={sort}&limit=50&q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}&owner={owner}&stloads_state={stloads_state}&tracking_state={derived_tracking_state}
Create route:  /tasks?type=tracking_check
```

The `/tracking` browser route renders a compact command bar for search, status, date range, customer, carrier, driver, owner, mode, pickup window, delivery window, last update age, ETA risk, GPS status, exception, temperature state, STLoads visibility, sort, refresh, export, and Create Task. Filter, sort, page size, cursor, and selected load id state are preserved in the browser URL and visible as active chips where appropriate; each chip clears only its own value and keeps the remaining URL state. Search changes are debounced for 350 ms, and one-character searches stay in the browser route without forwarding `q` to the backend so broad accidental searches do not hit the load read route. Backend-supported filters are forwarded to the existing load read and export routes: `q`, `status`, `date_range`, `customer`, `carrier`, `owner`, `stloads_state`, and a derived `tracking_state` for no GPS, stale tracking, ETA risk, late pickup, late delivery, and open/escalated exception views. The Tracking pager uses the existing load read route's bounded cursor contract: `limit` is normalized to 25, 50, 75, or 100 rows; `cursor` is bounded from 0 through 5000; `next_cursor` drives the Next button; Previous subtracts the active page size without going below zero; changing page size clears cursor; and `selected_id` remains in the browser route so a selected row can be preserved after refresh and pagination when the selection model is active. The backend `q` filter covers load number, status, customer, origin, destination, reference values, carrier, driver/contact fields, current location, tracking text, STLoads state, and exception state. Tracking sort tokens are whitelisted and deterministic with `loads.id` tie breakers: `load_asc`, `load_desc`, `status_asc`, `status_desc`, `pickup_asc`, `pickup_desc`, `delivery_asc`, `delivery_desc`, `updated_asc`, `updated_desc`, `eta_asc`, `eta_desc`, `eta_confidence_asc`, `eta_confidence_desc`, `next_check_call_asc`, `next_check_call_desc`, `gps_status_asc`, `gps_status_desc`, `exception_asc`, `exception_desc`, `customer_asc`, `customer_desc`, `carrier_asc`, `carrier_desc`, `owner_asc`, and `owner_desc`; invalid backend sort tokens return `invalid_load_sort`. Driver, mode, pickup window, delivery window, last update age, ETA risk, GPS status, exception, and temperature state are currently preserved in the browser route for the Tracking tab where the existing load route has no dedicated typed parameter; the derived `tracking_state` keeps the supported tracking risk path server-backed until the dedicated Tracking API filter routes are implemented. Filter controls require load/search read permission. Export requires load/search export or admin permission and uses the existing load export route. Create Task requires task create/admin or search admin permission and routes to the Tasks tab with `type=tracking_check`. This task adds no new backend route.

Tracking row severity styling uses the existing `/tracking` browser route and `GET /api/loadboard/loads` data route. It adds no backend endpoint. Rows receive restrained dark-mode severity classes from backend-returned tracking fields for late pickup risk, late delivery risk, stale tracking, no GPS, check call due, customer escalation, route deviation, detention risk, temperature exception, and STLoads sync failure. Severity styling is visual only and does not mutate Tracking, Loads, STLoads, or Tasks records.

Tracking exception taxonomy is frontend-stable on the existing `/tracking` browser route and `GET /api/loadboard/loads` data route. It adds no backend endpoint. Supported stable exception keys are `no_tracking_update`, `gps_offline`, `gps_stale`, `late_pickup_risk`, `late_delivery_risk`, `missed_appointment`, `detention_risk`, `route_deviation`, `temperature_exception`, `driver_unreachable`, `carrier_non_responsive`, `customer_escalation`, and `stloads_sync_failure`. The taxonomy maps each key to an operator label, row severity class, and saved-view target: GPS exceptions route to `no_gps`, late pickup to `late_pickup`, late delivery and missed appointment to `late_delivery`, customer escalation to `customer_escalations`, STLoads sync failure to `stloads_visibility`, and the remaining review exceptions to `needs_update`. Unknown exception keys fall back to plain operator text and no taxonomy mapping.

Tracking customer escalation workflow:

```text
Browser route: /tracking?view=customer_escalations
Data route:    GET /api/loadboard/loads?tracking_state=customer&archive_scope=all&sort=updated_desc&limit=50
Create route:  POST /api/loadboard/loads/:id/tracking/customer-escalations
Update route:  PATCH /api/loadboard/loads/:id/tracking/customer-escalations/:escalation_id
Resolve route: POST /api/loadboard/loads/:id/tracking/customer-escalations/:escalation_id/resolve
Audit route:   GET /api/loadboard/loads/:id/tracking/customer-escalations/:escalation_id/audit
```

The `/tracking` browser route now treats customer escalations as a first-class tracking workflow. The Customer Escalations saved view remains backed by the existing company-scoped load read route using `tracking_state=customer`. Backend escalation records are expected on selected rows under `customer_escalations[]` with `escalation_id`, `owner`, `reason`, `severity`, `next_action`, `state`, `created_at`, optional `updated_at`, optional `resolved_at`, `route_target`, and `audit_route`. The inspector surfaces owner, reason, severity, next action, state, timestamps, open route, and audit route without demo rows. Creating a customer escalation requires tracking update permission, CSRF header `x-sabertms-csrf: loads.v1`, idempotency header `x-sabertms-idempotency-key`, and non-empty owner, reason, severity, and next action. Accepted severities are `low`, `medium`, `high`, and `critical`; invalid severities return `invalid_customer_escalation_severity`, and missing fields return `{field}_required`. Escalation create, update, and resolution must write route-owned audit events before the workflow is considered production complete.

Tracking STLoads visibility issue workflow:

```text
Browser route: /tracking?view=stloads_visibility
Data route:    GET /api/loadboard/loads?stloads_state=failed&archive_scope=all&sort=updated_desc&limit=50
Retry route:   POST /api/loadboard/loads/:id/tracking/stloads-visibility/:issue_id/retry
Suppress route: POST /api/loadboard/loads/:id/tracking/stloads-visibility/:issue_id/suppress
Resolve route: POST /api/loadboard/loads/:id/tracking/stloads-visibility/:issue_id/resolve
Audit route:   GET /api/loadboard/loads/:id/tracking/stloads-visibility/:issue_id/audit
Portal route:  https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/...
```

The `/tracking` browser route now treats failed STLoads visibility as a tracking workflow without making Saber TMS the board of record. The STLoads Visibility Issues saved view keeps the existing company-scoped load list route with `stloads_state=failed`. Selected rows may include `stloads_visibility_issues[]` with `issue_id`, `issue_type`, `loadboard_record_id`, `portal_route`, `status`, `failure_reason`, `retry_eligible`, `retry_count`, optional `next_retry_at`, `last_seen_at`, `action_route`, and `audit_route`. Supported issue types are `failed_publish`, `sync_mismatch`, `stale_visibility`, `rejected_update`, and `portal_update_failure`. The inspector links each issue to the STLoads record when present, shows retry eligibility, and exposes action and audit links without placeholder records. Retry, suppress, and resolve actions require tracking update permission, CSRF header `x-sabertms-csrf: loads.v1`, idempotency header `x-sabertms-idempotency-key`, a known visibility issue, a linked STLoads record, and route-owned audit evidence. Non-retryable issues return `stloads_visibility_retry_not_eligible`; invalid actions return `invalid_stloads_visibility_action`.

The `/tracking` browser route also normalizes failed external integrations into an Integration Failures inspector queue without changing the load list route. Selected records from `GET /api/loadboard/loads` may include `integration_failures[]` with `failure_id`, `failure_type`, `status`, `failure_reason`, `retry_eligible`, `retry_count`, optional `next_retry_at`, `last_seen_at`, optional `source_route`, and optional `audit_route`. Supported `failure_type` values are `gps_provider_sync`, `stloads_sync`, `customer_update_delivery`, `carrier_update`, and `webhook`; existing `stloads_visibility_issues[]` are mapped into the same queue as STLoads sync failures. Authorized retry and suppression actions use planned mutation routes `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry` and `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/suppress`; audit history uses `GET /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/audit`. Mutations require tracking update permission, CSRF header `x-sabertms-csrf: tracking.v1`, idempotency header `idempotency-key`, body fields `failure_id`, `failure_type`, `action`, `requested_at`, and `reason`, company-scoped load lookup, retry eligibility validation, and route-owned audit evidence. Stable errors should include `tracking_update_not_permitted`, `failure_id_required`, `action_required`, `invalid_integration_failure_action`, `requested_at_required`, `invalid_requested_at`, `reason_required`, `tracking_idempotency_key_required`, `integration_failure_not_found`, `integration_failure_retry_not_eligible`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_integration_failure_audit_failed`.

Tracking ETA confidence scoring:

```text
Browser route: /tracking
Data route:    GET /api/loadboard/loads?archive_scope=all&sort={sort}&limit={limit}&tracking_state={state}
Export route:  GET /api/loadboard/loads/export?archive_scope=all&sort={sort}&limit=50&tracking_state={state}
```

The `/tracking` browser route calculates ETA confidence from existing row data rather than trusting placeholder text. Inputs are ETA, location freshness timestamp, location freshness state, GPS status, location source, latest check call timestamp, route progress state and percent, pickup and delivery appointment windows, carrier response state, and manual override state. The table renders a compact label and score; the inspector renders the score plus terse reasons such as fresh location, recent check call, route on track, GPS unavailable, route progress behind, ETA misses appointment, carrier not responding, or manual override. Missing ETA returns Low 15. Missing or weak source data caps confidence so incomplete records cannot show high confidence. Invalid route progress percent returns `invalid_route_progress_percent`. This adds no new backend endpoint; future dedicated tracking routes should preserve these fields or provide an equivalent backend-owned confidence score.

Tracking stale detection uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, and existing task creation route `POST /api/dashboard/actions/create-task`. It adds no new backend endpoint. Stale policy evaluates active loads from status, customer, carrier, mode, priority, pickup schedule, last tracking timestamp, and next expected tracking timestamp. Terminal loads render current and do not create tasks. Active loads with a scheduled pickup and no tracking update render `missing` with task condition `tracking_gap`. Loads with last tracking older than the selected threshold, or a past-due expected tracking timestamp, render `stale` with task condition `stale_tracking`. Threshold selection takes the strictest applicable rule across status, mode, priority, customer, and carrier: critical priority 60 minutes; high or expedited priority 120 minutes; expedited/team mode 120 minutes; parcel 180 minutes; manual/watch carriers 180 minutes; in-transit or dispatched status 240 minutes; LTL and covered/assigned status 360 minutes; low priority, intermodal, rail, tendered, or planned status 480 minutes. When configured, stale and missing states create or update tracking tasks through the existing dashboard task action; otherwise the state is visual/read-model only.

Tracking late pickup risk detection uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, planned task route `POST /api/dashboard/actions/create-task`, and planned escalation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`. It adds no new backend endpoint. The risk policy evaluates pickup appointment time, latest ETA, current-location freshness, check-call freshness, carrier responsiveness, pickup completion state, and terminal load state. Completed or terminal pickups render clear and do not create follow-up work. Loads already past pickup appointment render `late` with tracking state `late_pickup`, row severity `late-risk`, and task condition `late_risk`. Active loads whose ETA is after pickup, whose latest location is stale, whose check call is stale, or whose carrier is non-responsive render `risk` with operator-facing reasons in the row and inspector. When configured, unresolved late pickup risk may create a tracking task through `POST /api/dashboard/actions/create-task` or escalate through `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`; otherwise the state remains read-model only. Invalid pickup timestamps return a policy error for tests and diagnostics instead of silently marking the load safe.

Tracking late delivery risk detection uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, planned task route `POST /api/dashboard/actions/create-task`, and planned escalation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`. It adds no new backend endpoint. The risk policy evaluates delivery appointment time, latest ETA, route progress state and percent, current-location freshness, check-call freshness, weather risk state, provider signal state, carrier responsiveness, delivery completion state, and terminal load state. Completed or terminal deliveries render clear and do not create follow-up work. Loads already past delivery appointment render `late` with tracking state `late_delivery`, row severity `late-risk`, and task condition `late_risk`. Active loads whose ETA is after delivery, whose route progress is behind the delivery plan, or whose carrier is non-responsive render `risk` with operator-facing reasons in the row and inspector. Weather and provider delay signals render `watch` against the Late Delivery saved view; stale current location and stale check-call signals route to the existing stale tracking and check-call task conditions. When configured, unresolved late delivery risk may create a tracking task through `POST /api/dashboard/actions/create-task` or escalate through `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`; otherwise the state remains read-model only. Invalid delivery timestamps return a policy error for tests and diagnostics instead of silently marking the load safe.

Tracking detention risk detection uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, planned task route `POST /api/dashboard/actions/create-task`, and planned escalation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`. It adds no new backend endpoint. The detention policy evaluates stop arrival time, appointment start, appointment end, current or departure time, dwell minutes, facility free-time rules, facility grace minutes, stop status, terminal load status, and whether billing/accessorial linkage is configured. Stops with no recorded arrival render clear. Completed stops calculate final dwell from arrival to departure, render clear, and do not create follow-up work. Active stops that arrived before the appointment window render `watch`; active stops inside the grace boundary render clear; active stops nearing facility free-time exhaustion render `watch`; active stops past free time render `risk` with row severity `detention`, saved view `needs_update`, task condition `detention_risk`, and a detention timer. When billing linkage is configured and detention minutes are greater than zero, the policy prepares an accessorial workflow without posting charges automatically. Invalid arrival, departure, or appointment timestamps return stable policy errors for tests and diagnostics instead of silently marking the stop safe.

Tracking route deviation detection uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, planned task route `POST /api/dashboard/actions/create-task`, and planned escalation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`. It adds no new backend endpoint. The route deviation policy evaluates current latitude/longitude, current location source, location confidence, terminal load status, expected route or milestone points, and a configured deviation threshold in miles. Terminal loads render clear. Loads without an expected route or without current location render clear so missing route data does not create false positives. Low-confidence location data renders `watch` and does not create a deviation task. Valid current locations farther than the configured threshold from the nearest expected route or milestone point render `risk` with row severity `route`, saved view `needs_update`, task condition `route_deviation`, location confidence, source, and nearest-route distance for the inspector. Invalid current coordinates or invalid route coordinates return stable policy errors for tests and diagnostics instead of silently marking the load safe.

Tracking temperature exception detection uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, planned task route `POST /api/dashboard/actions/create-task`, and planned escalation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`. It adds no new backend endpoint. The temperature policy evaluates terminal load status, equipment type, reefer or temperature-controlled applicability, latest temperature reading, minimum and maximum thresholds, reading timestamp, source, sensor state, customer history permission, and task creation policy. Non-temperature-controlled equipment renders clear. Terminal loads render clear. Missing readings, stale readings older than 120 minutes, and offline or failed sensors render `watch` with row severity `temperature` and tracking-gap task condition. Readings below minimum or above maximum render `exception` with row severity `temperature`, saved view `needs_update`, task condition `temperature_exception`, operator-facing reading, threshold, source, and timestamp values. Customer-sensitive temperature history renders `Restricted` unless the caller has permission. Invalid tracking timestamps or invalid temperature readings return stable policy errors for tests and diagnostics instead of silently marking the load safe.

Tracking driver unreachable workflow uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, planned task route `POST /api/dashboard/actions/create-task`, and planned escalation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`. It adds no new backend endpoint. The workflow evaluates terminal load status, contact attempt timestamps, contact methods, attempt outcomes, configured failed-attempt threshold, configured escalation threshold, task creation policy, and escalation policy. Successful outcomes such as answered, reached, connected, resolved, or callback render clear. Failed outcomes such as no answer, failed, voicemail, busy, undelivered, or no response increment the unresolved attempt count. Attempts below the task threshold render `watch` with row severity `check-call` and saved view `check_call_due`. Attempts at or above the task threshold render `unresolved` with row severity `customer`, saved view `needs_update`, and task condition `driver_unreachable`. Attempts at or above the escalation threshold render `escalate` and may create or update both the tracking task and escalation when enabled. Audit summaries preserve timestamp, method, and outcome only; free-form contact notes and sensitive driver contact details are not included. Invalid attempt timestamps return stable policy errors for tests and diagnostics instead of silently marking the workflow safe.

Tracking carrier non-responsive workflow uses the existing `/tracking` browser route, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, planned task route `POST /api/dashboard/actions/create-task`, planned escalation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`, and planned carrier performance reporting linkage. It adds no new backend endpoint. The workflow evaluates terminal load status, carrier name, update request timestamps, request channels, request outcomes, requested update type, configured failed-attempt threshold, configured escalation threshold, task creation policy, escalation policy, and performance reporting policy. Successful carrier outcomes such as received, responded, answered, updated, or resolved render clear. Unresolved outcomes such as no response, no answer, failed, pending, voicemail, or timeout increment the unresolved request count. Attempts below the task threshold render `watch` with row severity `check-call` and saved view `needs_update`. Attempts at or above the task threshold render `unresolved` with row severity `customer`, saved view `needs_update`, and task condition `carrier_non_responsive`. Attempts at or above the escalation threshold render `escalate` and may create or update both the tracking task and escalation when enabled. Performance reporting receives a sanitized event key containing carrier name and failed attempt count only when configured. Audit summaries preserve timestamp, channel, outcome, and requested update only; free-form notes and sensitive carrier contact details are not included. Invalid attempt timestamps return stable policy errors for tests and diagnostics instead of silently marking the workflow safe.

Tracking selection model uses the existing `/tracking?selected_id={load_id}` browser route and `GET /api/loadboard/loads` data route. It adds no backend endpoint. Tracking rows are focusable, click-selectable, and marked with `aria-selected`; Arrow Up and Arrow Down move selection within the loaded page. The inspector hydrates from the selected load record already returned by the list response. If a refresh or page change no longer contains the selected load id, the browser route clears `selected_id` without mutating backend data.

Tracking keyboard navigation uses the existing `/tracking?selected_id={load_id}` browser route and adds no backend endpoint. Focused tracking rows support Arrow Up and Arrow Down for row movement, Enter to select/open the inspector, and Escape to clear the active selection. Keyboard shortcuts are ignored when the event target is an input, textarea, select, or contenteditable element so filter and saved-view controls retain normal typing behavior.

Tracking right-side inspector uses the existing `/tracking?selected_id={load_id}` browser route and `GET /api/loadboard/loads` list response. It adds no backend endpoint. The inspector hydrates from the selected load row and shows summary, appointments, current tracking, route timeline rows derived from returned timestamps/location, related work links, and action links. Detail history actions route to existing surfaces: `/loads/:load_id?section=events&category=tracking`, `/loads/:load_id?section=events&category=customer_update`, `/loads/:load_id?section=events&category=audit`, `/documents?load_id=:load_id`, and `/tasks?type=tracking_check&related_type=load&related=:load_id`. The inspector is independently scrollable and keeps a no-selection state without demo or placeholder records.

Tracking load summary inspector uses the existing `/tracking?selected_id={load_id}` browser route and `GET /api/loadboard/loads` read model. It adds no backend endpoint. The summary displays load number, status, customer, carrier, driver/contact, owner, origin, destination, mode, equipment, pickup appointment, delivery appointment, and last update. Missing required values are shown as `Missing`; driver/contact is hidden as `Restricted` unless the session has `loads.contact`, `loads.admin`, or `search.admin`; equipment reads from `equipment_requirements` when the load read model returns it; mode is shown when returned and otherwise states `Not returned` so the UI does not invent operational data.

Tracking route timeline uses the existing `/tracking?selected_id={load_id}` browser route and the selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. When the load read model returns `route_timeline[]`, each event supports `label`, `timestamp`, `actor`, `source`, `stop_sequence`, and `location`; the inspector sorts events by backend timestamp, then stop sequence, then label, and renders stop context so multi-stop routes stay readable. If `route_timeline[]` is not returned yet, the inspector keeps the existing fallback rows from pickup, current location, ETA, delivery, and last update without inventing milestones.

Tracking multi-stop support uses the existing `/tracking?exception=next_stop_risk&selected_id={load_id}` browser route and `GET /api/loadboard/loads?tracking_state=next_stop_risk&archive_scope=all&sort={sort}&limit={limit}` data route. It adds no new backend endpoint. The load read model may return `tracking_stops[]` with `stop_sequence`, `stop_type`, `location`, `appointment_start`, `appointment_end`, `eta`, `arrival_status`, `departure_status`, `current_location`, and `exception_state`. The Tracking table shows a compact Stops column, and the inspector renders a Stops section with each stop plus stop-scoped timeline rows from `route_timeline[]`. Missing stop data renders as no returned stop records, not placeholder stops. The next-stop risk filter maps `exception=next_stop_risk` to `tracking_state=next_stop_risk` so the backend can return loads whose next pending stop has a risk state.

Tracking appointment detail inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The appointment section reads pickup and delivery appointment windows from `pickup_window_start`, `pickup_window_end`, `delivery_window_start`, `delivery_window_end`, and `appointment_timezone`, falling back to `pickup_at` and `delivery_at` when window boundaries are not present. It also supports `appointment_state`, pickup arrival/departure status, delivery arrival/departure status, `appointment_risk`, and `missed_appointment_reason`. Missing appointment windows are shown as `Missing`; absent optional status rows render empty operator-safe values rather than demo data.

Tracking current location inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The current location section supports `current_location`, `current_location_city`, `current_location_state`, `current_location_latitude`, `current_location_longitude`, `current_location_source`, `current_location_at`, `current_location_freshness`, `current_location_confidence`, and `location_service_state`. Missing location renders as `Missing`; stale, low-confidence, missing, and provider-unavailable states are shown in operator-facing text; precise coordinates are hidden as `Restricted` unless the session has `loads.location.precise`, `loads.admin`, or `search.admin`.

Tracking ETA history inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The ETA history section reads optional `eta_history[]` entries with `eta`, `previous_eta`, `timestamp`, `actor`, `source`, `confidence`, `reason`, `shift_minutes`, `customer_note`, and `customer_visible`. Rows sort by backend timestamp, show ETA changes over time, include actor/source/confidence/reason when present, and visually mark shifts of 60 minutes or more. Customer-facing notes are redacted as `Customer note restricted` unless the session has `loads.customer_notes`, `loads.admin`, or `search.admin`.

Tracking GPS ping history inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The GPS Pings section reads optional `gps_pings[]` entries with `timestamp`, `source`, `latitude`, `longitude`, `freshness`, `status`, `movement_state`, and `audit_id`. Rows sort newest first, show the source and freshness/status/movement state, hide coordinates as `Coordinates restricted` unless the session has `loads.location.precise`, `loads.admin`, or `search.admin`, and visually flag stale, offline, invalid, missing, failed, expired, or impossible movement values. Audit ids are rendered for traceability when returned by the read model. Manual GPS refresh is not rendered from this read-only inspector until a dedicated idempotent, rate-limited, audited mutation route is implemented, so this task introduces no unrate-limited refresh path.

Tracking check-call history inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The Check Calls section reads optional `check_calls[]` entries with `timestamp`, `caller`, `contact_method`, `contact_result`, `location`, `eta`, `notes`, `source`, and `audit_id`. Rows sort newest first, show manual and automated calls from the read model, include contact method/result/location/ETA/source/audit trace when returned, redact caller identity as `Caller restricted` unless the session has `loads.contact`, `loads.admin`, or `search.admin`, and redact notes as `Notes restricted` unless the session has `loads.customer_notes`, `loads.admin`, or `search.admin`. Check-call creation and edits remain mutation work for the planned action route and are not introduced by this read-only inspector task.

Tracking team handoff support uses the existing `/tracking?selected_id={load_id}` browser route, selected records from `GET /api/loadboard/loads`, and planned mutation route `POST /api/loadboard/loads/:id/tracking/handoffs`. The read model may return `tracking_handoffs[]` with `handoff_id`, `from_owner`, `to_owner`, optional `handoff_type`, optional `note`, optional `reason`, optional `created_by`, `created_at`, and optional `audit_id`. The inspector renders handoff history newest first and links audit evidence to `/loads/:id?section=events&category=audit&event_id={audit_id}` when an audit id is returned. Handoff creation requires tracking update permission, CSRF header `x-sabertms-csrf: tracking.v1`, idempotency header `idempotency-key`, valid `handoff_type` of `user`, `team`, or `shift`, non-empty `to_owner`, non-empty `reason`, and non-empty `created_at`. Notes are required when the load is high-risk, escalated, or customer-facing; missing required notes return `handoff_note_required`. Successful handoff routes must update the tracking owner and write audit evidence with from owner, to owner, note, actor, timestamp, idempotency key, and correlation id before this workflow is production complete.

Tracking closeout support uses the existing `/tracking?selected_id={load_id}` browser route, selected records from `GET /api/loadboard/loads`, and planned mutation route `POST /api/loadboard/loads/:id/tracking/closeout`. The read model may return `closeout_state`, `pod_required`, and `customer_update_state`; closeout readiness also reads delivery status/timestamp, current or destination location, related POD documents from `related_documents[]`, open tracking tasks from `related_tasks[]`, and unresolved exception state from `exception_state`. The inspector renders Status, Delivered, Final Location, POD, Customer Update, Open Exceptions, and Open Tasks in plain operator text. Closeout creation requires tracking update permission, CSRF header `x-sabertms-csrf: tracking.v1`, idempotency header `idempotency-key`, delivered or delivery-departed load state, non-empty `delivered_at`, non-empty `final_location`, accepted `customer_update_state` of `sent`, `delivered`, or `not_required`, non-empty reason, no unresolved exception, no open related task, and received POD evidence when `pod_required` is true. Stable frontend validation errors are `tracking_update_not_permitted`, `delivery_required_before_closeout`, `tracking_closeout_blocked`, `pod_required`, `customer_update_required`, `delivered_at_required`, `final_location_required`, `reason_required`, and `tracking_idempotency_key_required`. Successful closeout routes must close the tracking workflow, link POD evidence, preserve customer update state, write an audit event with actor/timestamp/reason/correlation id, and remain visible from Loads and Documents workflows before backend implementation is production complete.

Tracking data quality support uses the existing `/tracking?selected_id={load_id}&quality={issue_key}` browser route, selected records from `GET /api/loadboard/loads`, and planned scheduled route `POST /api/loadboard/tracking/data-quality/run`. The browser computes the same operator-visible quality rules from the selected read model until the backend returns durable quality results: `missing_pickup_window`, `missing_delivery_window`, `invalid_timezone`, `orphaned_tracking_event`, `impossible_location`, `stale_active_load`, `missing_carrier_contact`, and `invalid_eta`. The inspector renders a Data Quality section with summary counts, customer, carrier, queue, blocker count, issue scope, issue field, detail, and correction links that stay inside `/tracking`. Reports aggregate issues by company scope, customer, carrier, and queue. The scheduled backend route must run the same rule keys across company-scoped active tracking loads, write audit evidence for each run, create or update correction tasks where configured, and never fabricate quality rows when no issue is detected.

Tracking customer update history inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The Customer Updates section reads optional `customer_updates[]` entries with `timestamp`, `recipient`, `channel`, `message_summary`, `actor`, `delivery_state`, and `tracking_event_id`. Rows sort newest first, show customer-facing updates sent from Saber TMS, include channel, actor, delivery state, and a link to `/loads/:load_id?section=events&category=tracking&event_id=:tracking_event_id` when a related tracking event id is returned. Recipient values are redacted as `Recipient restricted` unless the session has `loads.contact`, `loads.admin`, or `search.admin`; message summaries are redacted as `Message restricted` unless the session has `loads.customer_notes`, `loads.admin`, or `search.admin`.

Tracking business-hours customer update SLA uses the existing `/tracking` browser route and selected records from `GET /api/loadboard/loads`. It adds no backend endpoint. The read model may provide `customer_updates[]`, `customer_update_sla_timezone`, `customer_update_sla_business_days`, `customer_update_sla_business_start`, `customer_update_sla_business_end`, `customer_update_sla_holiday_dates`, `customer_update_sla_interval_minutes`, and `customer_update_sla_due_soon_minutes`; missing SLA fields fall back to a Monday-Friday 08:00-17:00 company-calendar policy. The browser calculates the next customer update deadline using business minutes, weekend rules, holiday dates, after-hours rollover, and the latest customer update timestamp, then shows `Current`, `Due soon`, or `Overdue` in the Tracking inspector. Stable validation errors are `invalid_tracking_now`, `invalid_customer_update_at`, `invalid_customer_update_sla_minutes`, `invalid_customer_update_business_hours`, `invalid_customer_update_business_days`, and `customer_update_business_day_unavailable`. Future backend-owned SLA routes must preserve the same company/customer calendar inputs or return an equivalent precomputed SLA state.

Tracking automated check-call reminders use the existing `/tracking` browser route, selected records from `GET /api/loadboard/loads`, and planned task mutation route `POST /api/dashboard/actions/create-task`. The reminder planner evaluates status, customer, carrier, stale check-call timing, pickup and delivery appointment proximity, open exception state, owner, and existing `related_tasks[]`. It emits a `check_call_due` task plan only when a reminder is due or due soon, chooses the strictest matching customer/carrier/status interval, routes to the matching queue or assigned owner when configured, and suppresses duplicate open tasks for the same load and condition. Stable task fields are `related_type=load`, `related_id`, `condition_key=check_call_due`, `title`, `task_type=tracking_check`, `queue`, `priority`, `source=tracking`, `reason`, optional `owner`, and `due_at`. Reminder generation must write audit evidence for actor, route, operation, load id, matched rule, due timestamp, queue, owner, condition key, duplicate suppression state, idempotency key, and correlation id before backend automation is considered production complete. Stable validation errors are `invalid_tracking_now`, `invalid_tracking_timestamp`, `invalid_check_call_reminder_policy`, `active_tracking_task_already_exists`, and `tracking_task_creation_audit_failed`.

Tracking carrier and driver contact inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The Contacts section reads optional carrier and driver fields from the load read model: `carrier`, `driver_contact`, `carrier_dispatch_contact`, `carrier_dispatch_phone`, `carrier_dispatch_email`, `driver_name`, `driver_phone`, and `driver_email`. Carrier name remains visible as normal load context. Carrier dispatch and driver personal/contact details render as `Restricted` unless the session has `loads.contact`, `loads.admin`, or `search.admin`; missing contact values render empty operator-safe values. Contact action links are only rendered for permitted users and point to existing load contact surfaces: `/loads/:load_id?section=contacts&contact=carrier_dispatch` and `/loads/:load_id?section=contacts&contact=driver`, where audited contact workflows must be completed before external phone, email, or message actions are enabled.

Tracking related documents inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The Documents section reads optional `related_documents[]` entries with `document_id`, `document_type`, `file_name`, `status`, `updated_at`, `tracking_event_id`, and `sensitive`. Rows sort by newest document update, show POD, BOL, rate confirmation, lumper receipt, photo, temperature log, and other tracking-related document types returned by the read model, link permitted documents to `/documents/:document_id`, and link related timeline context to `/loads/:load_id?section=events&category=tracking&event_id=:tracking_event_id` when returned. Sensitive document file names and document routes are hidden as `Sensitive document restricted` unless the session has `search.documents`, `loads.documents`, `loads.admin`, or `search.admin`. Missing document arrays render an empty state and do not create placeholder rows.

Tracking related tasks inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The Tasks section reads optional `related_tasks[]` entries with `task_id`, `title`, `task_type`, `status`, `queue`, `owner`, `due_at`, `source`, and `condition_key`. Rows show only open active tasks tied to tracking, check calls, ETA, documents, exceptions, and customer updates; closed, completed, done, cancelled, or canceled tasks are omitted. Task links route to `/tasks/:task_id`. A `Create tracking task` link routes to `/tasks?type=tracking_check&related_type=load&related=:load_id` only when the session has task create/admin or search admin permission and no active tracking-check/tracking-gap task already exists for the load, preventing duplicate active follow-up tasks for the same unresolved condition.

Tracking audit trail inspector uses the existing `/tracking?selected_id={load_id}` browser route and selected record from `GET /api/loadboard/loads`. It adds no backend endpoint. The Audit Trail section reads optional `tracking_audit_events[]` entries with `timestamp`, `operation`, `route`, `actor`, `source`, `correlation_id`, `summary`, and `sensitive_value`. Rows sort newest first and show tracking mutations, source updates, GPS refreshes, ETA updates, check calls, exception changes, customer updates, integration retries, and other audit events returned by the read model. Sensitive values render as `Sensitive value redacted` unless the session has `loads.admin` or `search.admin`. Audit trail rows are read-only and do not create new mutation routes.

Tracking manual check-call action uses planned mutation route `POST /api/loadboard/loads/:id/tracking/check-calls`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `contact_result`, `location`, `timestamp`, optional `eta`, and optional `notes`. Frontend validation rejects missing `contact_result`, `location`, `timestamp`, or idempotency key and rejects invalid timestamp or ETA values before submission. A successful backend write must update tracking freshness from the check-call timestamp, may resolve active tracking-gap tasks, and must write sanitized audit evidence for actor, route, operation, load id, timestamp, idempotency key, correlation id, and redacted notes/contact values. Stable errors should include `tracking_update_not_permitted`, `contact_result_required`, `location_required`, `timestamp_required`, `invalid_timestamp`, `invalid_eta`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_rate_limited`, `tracking_cross_company_forbidden`, and `tracking_check_call_audit_failed`.

Tracking ETA update action uses planned mutation route `POST /api/loadboard/loads/:id/tracking/eta`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `eta`, `source`, `confidence`, `reason`, and `timezone`. Frontend validation rejects missing or invalid ETA, missing source, missing confidence, missing reason, missing timezone, timezone mismatch against the load appointment timezone, ETA before the pickup appointment window, and invalid delivery appointment windows before submission. A successful backend write must append an ETA audit event, preserve previous ETA for history, update current ETA and confidence, and keep appointment risk calculations consistent with pickup and delivery windows. Stable errors should include `tracking_update_not_permitted`, `eta_required`, `invalid_eta`, `source_required`, `confidence_required`, `reason_required`, `timezone_required`, `timezone_mismatch`, `eta_before_pickup_window`, `invalid_delivery_window`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_rate_limited`, `tracking_cross_company_forbidden`, and `tracking_eta_audit_failed`.

Tracking manual location update action uses planned mutation route `POST /api/loadboard/loads/:id/tracking/location`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `location`, `city`, `state`, `latitude`, `longitude`, `timestamp`, `source`, `reason`, and `movement_state`. Frontend validation rejects missing location, city, state, timestamp, source, reason, movement state, or idempotency key; rejects invalid latitude or longitude ranges; requires source `manual`; and blocks values marked as impossible movement before submission. A successful backend write must mark the update as manual source, update current location and freshness from the supplied timestamp, enforce company scope, reject cross-company load ids, and write sanitized audit evidence for actor, route, operation, load id, timestamp, location, source, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `location_required`, `city_required`, `state_required`, `latitude_required`, `longitude_required`, `invalid_latitude`, `invalid_longitude`, `timestamp_required`, `invalid_timestamp`, `source_required`, `manual_source_required`, `reason_required`, `movement_state_required`, `impossible_movement_requires_review`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_rate_limited`, `tracking_cross_company_forbidden`, and `tracking_location_audit_failed`.

Tracking pickup milestone actions use planned mutation routes `POST /api/loadboard/loads/:id/tracking/pickup-arrival` and `POST /api/loadboard/loads/:id/tracking/pickup-departure`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `milestone`, `timestamp`, `location`, and `reason`. Frontend validation rejects missing milestone, timestamp, location, reason, or idempotency key; rejects invalid timestamps; rejects invalid pickup milestone values; requires pickup arrival before pickup departure; rejects pickup departure timestamps before the recorded pickup arrival timestamp; and rejects arrival after departure is already recorded. Successful backend writes must update the route timeline, update pickup arrival/departure status, clear or adjust pickup exception state where appropriate, enforce company scope, reject cross-company load ids, and write sanitized audit evidence for actor, route, operation, load id, milestone, timestamp, location, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `milestone_required`, `invalid_pickup_milestone`, `timestamp_required`, `invalid_timestamp`, `location_required`, `reason_required`, `tracking_idempotency_key_required`, `pickup_arrival_required_before_departure`, `pickup_departure_before_arrival`, `pickup_departure_already_recorded`, `tracking_csrf_required`, `tracking_rate_limited`, `tracking_cross_company_forbidden`, and `tracking_pickup_milestone_audit_failed`.

Tracking delivery milestone actions use planned mutation routes `POST /api/loadboard/loads/:id/tracking/delivery-arrival` and `POST /api/loadboard/loads/:id/tracking/delivery-departure`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `milestone`, `timestamp`, `location`, and `reason`. Frontend validation rejects missing milestone, timestamp, location, reason, or idempotency key; rejects invalid timestamps; rejects invalid delivery milestone values; requires pickup departure before any delivery milestone; requires delivery arrival before delivery departure; rejects delivery departure timestamps before the recorded delivery arrival timestamp; and rejects arrival after departure is already recorded. Successful backend writes must update the route timeline, update delivery arrival/departure status, update closeout readiness, enforce company scope, reject cross-company load ids, and write sanitized audit evidence for actor, route, operation, load id, milestone, timestamp, location, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `milestone_required`, `invalid_delivery_milestone`, `timestamp_required`, `invalid_timestamp`, `location_required`, `reason_required`, `tracking_idempotency_key_required`, `pickup_departure_required_before_delivery`, `delivery_arrival_required_before_departure`, `delivery_departure_before_arrival`, `delivery_departure_already_recorded`, `tracking_csrf_required`, `tracking_rate_limited`, `tracking_cross_company_forbidden`, and `tracking_delivery_milestone_audit_failed`.

Tracking route milestone validation uses the existing `/tracking` browser route, selected records from `GET /api/loadboard/loads`, existing milestone mutation routes, and correction workflow route `/loads/:load_id?section=events&correction=route_milestone`. It adds no backend endpoint. The validator accepts route event keys `pickup_arrival`, `pickup_departure`, `in_transit`, `delivery_arrival`, `delivery_departure`, and `closeout`; rejects unknown milestones; requires timestamps to be valid RFC3339 values; rejects duplicate milestones, timestamps before the prior milestone, delivery before pickup departure, departure before arrival, and closeout before delivery departure; and returns the next expected milestone for the inspector/correction workflow. Correction workflow links must be permission-gated by tracking update permissions before mutation and must write audit evidence for actor, route, operation, load id, invalid milestone, blocker code, correction action, idempotency key, and correlation id. Stable errors are `invalid_route_milestone`, `invalid_route_milestone_timestamp`, `source_required`, `pickup_arrival_required`, `pickup_departure_required`, `delivery_arrival_required`, `delivery_departure_required`, `route_milestone_out_of_order`, `duplicate_route_milestone`, and `milestone_timestamp_before_prior_event`.

Tracking carrier update request action uses planned mutation route `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `channel`, `recipient`, `requested_at`, `requested_by`, `reason`, and `response_state`. Frontend validation rejects missing channel, recipient, requested timestamp, request actor, reason, response state, rate-limit state, or idempotency key; rejects invalid request timestamps; rejects unsupported channels outside `email`, `phone`, `sms`, `portal`, and `edi`; rejects response states outside `pending` and `requested`; and blocks submissions when the rate-limit state is `blocked` or `limited`. Successful backend writes must create the request record, link carrier responses back to `/loads/:id?section=events&category=carrier_update_request`, set the response state to pending/requested, enforce company scope, reject cross-company load ids, apply per-load/per-recipient request rate limits, and write sanitized audit evidence for actor, route, operation, load id, channel, recipient, requested timestamp, response state, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `channel_required`, `invalid_carrier_update_channel`, `recipient_required`, `requested_at_required`, `invalid_requested_at`, `requested_by_required`, `reason_required`, `response_state_required`, `invalid_carrier_update_response_state`, `rate_limit_state_required`, `carrier_update_request_rate_limited`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_carrier_update_request_audit_failed`.

Tracking customer update action uses planned mutation route `POST /api/loadboard/loads/:id/tracking/customer-updates`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `recipient`, `channel`, `message_mode`, `message`, `delivery_state`, `requested_at`, `redaction_state`, optional `template_id`, and optional `customer_visible_eta`. Frontend validation rejects missing recipient, channel, message mode, message, delivery state, requested timestamp, redaction state, or idempotency key; rejects invalid requested timestamps or customer-visible ETA values; rejects unsupported channels outside `email`, `portal`, `sms`, and `edi`; rejects message modes outside `template` and `free_text`; requires `template_id` when message mode is `template`; rejects delivery states outside `queued`, `sent`, `delivered`, and `failed`; and requires redaction state `redacted` before submission. Successful backend writes must send or queue the customer update, record recipient and delivery state, store sanitized customer-facing content, redact restricted tracking fields, enforce company scope, reject cross-company load ids, and write sanitized audit evidence for actor, route, operation, load id, channel, recipient, delivery state, requested timestamp, template id when present, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `recipient_required`, `channel_required`, `invalid_customer_update_channel`, `message_mode_required`, `invalid_customer_update_message_mode`, `template_id_required`, `message_required`, `delivery_state_required`, `invalid_customer_update_delivery_state`, `requested_at_required`, `invalid_requested_at`, `invalid_customer_visible_eta`, `redaction_state_required`, `customer_update_redaction_required`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_customer_update_audit_failed`.

Tracking task creation action uses planned mutation route `POST /api/dashboard/actions/create-task`. The frontend submission contract requires session permission `tasks.create`, `tasks.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `related_type=load`, `related_id`, `condition_key`, `title`, `task_type`, `queue`, `priority`, `source`, `reason`, and optional `due_at`. Frontend validation rejects missing condition, title, task type, queue, priority, source, reason, or idempotency key; rejects invalid due timestamps; only allows condition keys `stale_tracking`, `no_gps`, `late_risk`, `missed_appointment`, `customer_escalation`, `route_deviation`, `detention_risk`, `integration_failure`, and `tracking_gap`; and blocks active duplicate tasks for the same load and condition key. Successful backend writes must create an open task, link it to the tracking load, persist the tracking condition key, prevent duplicate active tasks for unresolved conditions, enforce company scope, reject cross-company load ids, and write sanitized audit evidence for actor, route, operation, load id, condition key, task type, queue, priority, idempotency key, and correlation id. Stable errors should include `tracking_task_create_not_permitted`, `condition_key_required`, `invalid_tracking_task_condition`, `active_tracking_task_already_exists`, `title_required`, `task_type_required`, `queue_required`, `priority_required`, `source_required`, `reason_required`, `invalid_due_at`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_task_creation_audit_failed`.

Tracking exception escalation action uses planned mutation route `POST /api/loadboard/loads/:id/tracking/exceptions/escalations`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `exception_key`, `target_queue`, `target_user`, `escalated_at`, and `reason`. Frontend validation requires an unresolved tracking exception on the load; rejects missing exception key, target queue, target user, escalation timestamp, reason, or idempotency key; rejects invalid escalation timestamps; only allows tracking exception keys `stale_tracking`, `no_gps`, `late_risk`, `missed_appointment`, `customer_escalation`, `route_deviation`, `detention_risk`, `integration_failure`, and `tracking_gap`; and blocks active duplicate escalations for the same load and exception key. Successful backend writes must create or update the escalation record, assign owner queue and user, record escalation timestamp and reason, enforce company scope, reject cross-company load ids, prevent repeated duplicate escalations, and write sanitized audit evidence for actor, route, operation, load id, exception key, target queue, target user, escalation timestamp, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `unresolved_tracking_exception_required`, `exception_key_required`, `invalid_tracking_task_condition`, `active_tracking_escalation_already_exists`, `target_queue_required`, `target_user_required`, `escalated_at_required`, `invalid_escalated_at`, `reason_required`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_exception_escalation_audit_failed`.

Tracking exception resolution action uses planned mutation route `POST /api/loadboard/loads/:id/tracking/exceptions/resolutions`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `exception_key`, `resolved_at`, `resolved_by`, `reason`, `blocking_state`, and `related_task_action`. Frontend validation requires an unresolved tracking exception on the load; rejects missing exception key, resolution timestamp, actor, reason, blocking state, related task action, or idempotency key; rejects invalid resolution timestamps; only allows tracking exception keys `stale_tracking`, `no_gps`, `late_risk`, `missed_appointment`, `customer_escalation`, `route_deviation`, `detention_risk`, `integration_failure`, and `tracking_gap`; requires blocking state `cleared` or `resolved`; and only allows related task actions `close_matching_tasks`, `update_matching_tasks`, and `none`. Successful backend writes must resolve the exception, update row severity and exception state, close or update matching related tasks when requested, enforce company scope, reject cross-company load ids, and write sanitized audit evidence for actor, route, operation, load id, exception key, resolution timestamp, blocking state, related task action, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `unresolved_tracking_exception_required`, `exception_key_required`, `invalid_tracking_task_condition`, `resolved_at_required`, `invalid_resolved_at`, `resolved_by_required`, `reason_required`, `blocking_state_required`, `blocking_conditions_not_cleared`, `related_task_action_required`, `invalid_related_task_action`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_exception_resolution_audit_failed`.

Tracking attachment action uses planned mutation routes `POST /api/loadboard/loads/:id/tracking/events/:event_id/attachments`, `POST /api/loadboard/loads/:id/tracking/events/:event_id/attachments/download`, and `POST /api/loadboard/loads/:id/tracking/events/:event_id/attachments/remove`. The frontend submission contract requires session document permission `search.documents`, `loads.documents`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `tracking_event_id`, `attachment_kind`, `file_name`, `content_type`, `file_size_bytes`, `scan_state`, `tenant_scope`, `operation`, and `uploaded_by`. Frontend validation rejects missing event id, attachment kind, file name, content type, file size, scan state, tenant scope, operation, actor, or idempotency key; only allows attachment kinds `document`, `photo`, and `image`; only allows content types `application/pdf`, `image/jpeg`, `image/png`, `image/webp`, `text/plain`, and `text/csv`; rejects zero, invalid, or over-50 MiB files; requires scan state `clean`; only allows tenant scopes `company` and `tenant`; and only allows operations `upload`, `download`, `remove`, and `delete`. Successful backend writes must link attachment metadata to the tracking event, enforce company scope, reject cross-company load and event ids, enforce file type/size/scan policy, preserve tenant isolation, and write sanitized audit evidence for upload, download, and removal operations with actor, route, operation, load id, event id, file name, content type, file size, idempotency key, and correlation id. Stable errors should include `tracking_attachment_not_permitted`, `tracking_event_id_required`, `attachment_kind_required`, `invalid_tracking_attachment_kind`, `file_name_required`, `content_type_required`, `invalid_tracking_attachment_file_type`, `file_size_bytes_required`, `invalid_tracking_attachment_file_size`, `tracking_attachment_file_too_large`, `scan_state_required`, `tracking_attachment_scan_required`, `tenant_scope_required`, `invalid_tracking_attachment_tenant_scope`, `operation_required`, `invalid_tracking_attachment_operation`, `uploaded_by_required`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_attachment_audit_failed`.

Tracking GPS refresh and retry action uses planned mutation routes `POST /api/loadboard/loads/:id/tracking/gps/refresh` and `POST /api/loadboard/loads/:id/tracking/gps/retry`. The frontend submission contract requires session permission `loads.tracking`, `loads.admin`, or `search.admin`; header `x-sabertms-csrf: tracking.v1`; header `idempotency-key`; and body fields `provider`, `action`, `requested_at`, `rate_limit_state`, `sync_state`, and `last_failure_reason`. Frontend validation rejects missing provider, action, request timestamp, rate-limit state, sync state, last failure reason, or idempotency key; rejects invalid request timestamps; only allows actions `refresh` and `retry`; requires an eligible visibility provider sync on the load; blocks rate-limit states `blocked` and `limited`; allows refresh only for sync states `eligible`, `stale`, and `ready`; and allows retry only for sync states `failed` and `retryable`. Successful backend writes must queue the provider sync, preserve retry state and last failure reason, update tracking freshness when the provider responds, enforce company scope, reject cross-company load ids, apply provider rate limits, and write sanitized audit evidence for actor, route, operation, load id, provider, action, requested timestamp, sync state, idempotency key, and correlation id. Stable errors should include `tracking_update_not_permitted`, `provider_required`, `action_required`, `invalid_tracking_gps_action`, `requested_at_required`, `invalid_requested_at`, `rate_limit_state_required`, `tracking_gps_refresh_rate_limited`, `sync_state_required`, `visibility_provider_sync_not_eligible`, `last_failure_reason_required`, `tracking_idempotency_key_required`, `tracking_csrf_required`, `tracking_cross_company_forbidden`, and `tracking_gps_refresh_audit_failed`.

Tasks command bar:

The `/tasks` browser route renders a compact command bar for task search, assignee, status, priority, due date, sort, task type, related entity, refresh, export, and New Task. Advanced filters add queue, source, related entity type, SLA state, and escalation state without adding a new route. Filter and sort state is preserved in the `/tasks` URL using `q`, `owner`, `status`, `priority`, `queue`, `due`, `type`, `source`, `related_type`, `related`, `sla`, `escalation`, and `sort`, and those values are forwarded to `GET /api/dashboard/tasks` with the selected saved-view `view` value. Supported due values are `overdue`, `due_soon`, `today`, `tomorrow`, `this_week`, and `no_due_date`; supported SLA values are `overdue`, `due_soon`, `stale`, `blocked`, and `open`; supported escalation values are `escalated` and `normal`. Supported sort values are `priority_desc`, `priority_asc`, `due_asc`, `due_desc`, `status_asc`, `status_desc`, `owner_asc`, `owner_desc`, `queue_asc`, `queue_desc`, `related_asc`, `related_desc`, `source_asc`, `source_desc`, `updated_desc`, `updated_asc`, `sla_desc`, and `sla_asc`; invalid backend sort tokens return `invalid_sort`. Active filter chips show the applied filters and can clear one filter or all filters. Filter controls require `search.read`; assignee filtering and the owner chip require `search.admin`; export requires `search.export` or `search.admin` and uses the existing dashboard CSV route with `section=tasks`; New Task is permission-gated to `search.read` and records the existing create action route `POST /api/dashboard/actions/create-task`. STLoads remains represented as the task source/loadboard-of-record filter path through the `STLoads Issues` saved view and task `source` data returned by the backend.

Tasks responsive layout:

```text
Browser route:       /tasks
Session route:       GET /api/auth/session
Data route:          GET /api/dashboard/tasks
Export route:        GET /api/dashboard/export?section=tasks
Create route:        POST /api/dashboard/actions/create-task
Selected task route: /tasks?selected_id={task_id}&inspector=open
```

The `/tasks` browser route keeps the desktop operator view as a dense table plus inspector grid. Tablet widths keep the command bar usable by wrapping search, filters, bulk controls, export, refresh, and New Task controls without changing the backend contract. Narrow widths preserve the table as a wide, horizontally scrollable table instead of converting task rows into cards, and the open inspector becomes a full-height sheet scoped to the selected task. This layout work adds no backend route; it reuses `GET /api/auth/session`, `GET /api/dashboard/tasks`, `GET /api/dashboard/export?section=tasks`, and the existing/planned task action routes documented below. STLoads remains the loadboard of record; responsive layout changes only affect Saber TMS presentation and do not create, publish, withdraw, close, or mutate STLoads board state.

Tasks accessibility coverage:

```text
Browser route:       /tasks
Session route:       GET /api/auth/session
Data route:          GET /api/dashboard/tasks
Export route:        GET /api/dashboard/export?section=tasks
Create route:        POST /api/dashboard/actions/create-task
Selected task route: /tasks?selected_id={task_id}&inspector=open
```

The `/tasks` browser route keeps native table semantics for the production task board with scoped column headers, a named grid, keyboard-focusable task rows, selected-row state, concise row labels, and live alert summary updates. Command, bulk, export, create, filter-clear, pagination, saved-view, and inspector controls expose accessible labels while preserving terse visible operator copy. Dark-theme focus-visible styling is explicit for the Tasks page root, command controls, filter chips, pagination controls, table rows, and inspector controls, and task table text/chips retain contrast-safe foreground colors against the existing dark operational palette. This task adds no backend route; it documents accessibility behavior over `GET /api/auth/session`, `GET /api/dashboard/tasks`, `GET /api/dashboard/export?section=tasks`, and the existing/planned task action routes. STLoads remains the loadboard of record; accessibility changes only affect Saber TMS browser semantics and do not create, publish, withdraw, close, or mutate STLoads board state.

Tasks user preference persistence:

```text
Browser route:           /tasks
Session route:           GET /api/auth/session
Preferences read route:  GET /api/dashboard/preferences
Preferences write route: PUT /api/dashboard/preferences
Task data route:         GET /api/dashboard/tasks
Export route:            GET /api/dashboard/export?section=tasks
Create route:            POST /api/dashboard/actions/create-task
Selected task route:     /tasks?selected_id={task_id}&inspector=open
```

The `/tasks` browser route restores per-user task preferences from `GET /api/dashboard/preferences` after session hydration, then falls back to authenticated browser storage keys when the backend preference route is unavailable. Persisted task preferences include visible task column ids, density, selected saved view, sort, filter values, inspector width, and custom saved views. Preference writes use `PUT /api/dashboard/preferences` with the existing dashboard CSRF contract and encode Tasks-specific values inside the dashboard preference shape without adding a Tasks-only preference route. Reset returns the Tasks page to production defaults: dense table, all permitted columns, `my_tasks`, no sort, no filters, 360px inspector width, and no custom saved views. STLoads remains the loadboard of record; preference persistence changes only per-user Saber TMS presentation state and does not create, publish, withdraw, close, or mutate STLoads board state.

Tasks observability:

```text
Browser route:       /tasks
Task data route:     GET /api/dashboard/tasks
Export route:        GET /api/dashboard/export?section=tasks
Task list route:     GET /api/tasks
Create route:        POST /api/tasks
Detail route:        GET /api/tasks/:id
Update route:        PATCH /api/tasks/:id
Comments route:      GET /api/tasks/:id/comments
Comment route:       POST /api/tasks/:id/comments
Activity route:      GET /api/tasks/:id/activity
Dashboard actions:   POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Runbook:             docs/tasks-observability.md
```

Task observability uses structured route events with source `saber_tms`, scope `tasks`, route, operation, company, actor, task id when available, correlation id, result, and duration in milliseconds. Metrics are `tasks_query_latency_ms`, `tasks_mutation_failures_total`, `tasks_overdue_count`, `tasks_unassigned_count`, `tasks_escalation_count`, and `tasks_bulk_action_failures_total`. Alert thresholds and response anchors are documented in `docs/tasks-observability.md` for slow queries, mutation failures, overdue spikes, unassigned backlog, escalation spikes, and bulk action failures. Logs and metrics must use redacted task audit values and must not include credentials, tokens, cookies, contact values, rates, margins, invoice values, restricted notes, or raw provider payloads. STLoads remains the loadboard of record; observability can record Saber task references to STLoads-origin issues but must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks monitoring alerts:

```text
Browser route:       /tasks
Task data route:     GET /api/dashboard/tasks
Export route:        GET /api/dashboard/export?section=tasks
Task list route:     GET /api/tasks
Create route:        POST /api/tasks
Detail route:        GET /api/tasks/:id
Update route:        PATCH /api/tasks/:id
Comments route:      GET /api/tasks/:id/comments
Comment route:       POST /api/tasks/:id/comments
Activity route:      GET /api/tasks/:id/activity
Dashboard actions:   POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Alert plan:          docs/tasks-monitoring-alerts.md
```

Task monitoring alerts cover high error rate, slow task queries, escalation spikes, overdue spikes, failed exports, and auth failures. Each required alert has an owner, severity, threshold, and response step in `docs/tasks-monitoring-alerts.md`. Release is blocked when alert coverage, route coverage, ownership, severity, threshold, or response evidence is missing. STLoads remains the loadboard of record; monitoring alerts may report Saber task pressure from STLoads-origin follow-up work but must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks runbook:

```text
Browser route:       /tasks
Session route:       GET /api/auth/session
Task data route:     GET /api/dashboard/tasks
Export route:        GET /api/dashboard/export?section=tasks
Preferences routes:  GET /api/dashboard/preferences, PUT /api/dashboard/preferences
Task list route:     GET /api/tasks
Create route:        POST /api/tasks
Detail route:        GET /api/tasks/:id
Update route:        PATCH /api/tasks/:id
Comments route:      GET /api/tasks/:id/comments
Comment route:       POST /api/tasks/:id/comments
Activity route:      GET /api/tasks/:id/activity
Dashboard actions:   POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Runbook:             docs/tasks-runbook.md
```

The Tasks incident runbook covers auth failure, queue backlog, task mutation failure, export failure, and database issue recovery actions plus rollback steps and smoke test commands. Rollback guidance requires identifying the last known good Code Engine revision/image, checking schema compatibility before traffic changes, using task migration rollback notes only when compatible, and rerunning task smoke tests before marking recovery complete. STLoads remains the loadboard of record; runbook actions may triage STLoads-origin follow-up tasks but must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks API contract versioning:

```text
Contract version:    tasks.v1
Browser route:       /tasks
List route:          GET /api/tasks
Create route:        POST /api/tasks
Detail route:        GET /api/tasks/:id
Update route:        PATCH /api/tasks/:id
Comments route:      GET /api/tasks/:id/comments
Comment route:       POST /api/tasks/:id/comments
Activity route:      GET /api/tasks/:id/activity
Export route:        GET /api/dashboard/export?section=tasks
Compatibility list:  GET /api/dashboard/tasks
Contract document:   docs/tasks-api-contract-versioning.md
```

Contract version: tasks.v1. Task API responses use `contract_version: "tasks.v1"` for list, create, detail, update, comments, comment create, activity, and task export contracts. `GET /api/tasks` also returns contract metadata naming stable read models, mutation models, backward-compatible fields, and breaking-change rules. Detail, create, update, and comment-create responses keep existing record fields at the top level while adding `contract_version` as additive metadata, so older supported clients can keep reading the same v1 field names. Breaking changes require a new contract version and route documentation before deployment; v1 permits additive optional fields, ignorable metadata, and new routes that preserve existing behavior. Older supported clients may omit or ignore `contract_version` and `contract`, and Tasks consumers must treat omitted version metadata as `tasks.v1` while v1 is the only supported Tasks contract. STLoads remains the loadboard of record; Tasks API contract versioning governs Saber TMS task workflow responses only and does not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks command and event boundaries:

```text
Browser route:        /tasks?selected_id={task_id}&inspector=open
Command routes:       POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments
Dashboard commands:   POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Activity route:       GET /api/tasks/:id/activity
Dashboard feed:       GET /api/dashboard/activity
Audit/event store:    search_audit_log
Boundary document:    docs/tasks-command-event-boundaries.md
```

Tasks mutations are commands: authenticated, permission-gated, company-scoped operator intent that must pass CSRF, idempotency, rate-limit, and concurrency requirements before task side effects. Task activity and audit rows are events: backend-recorded facts with `command.kind=mutation_request`, `event.kind=recorded_fact`, `event.source_of_truth=backend`, route, operation, actor, company, task id, related entity, correlation id, and redacted before/after values where available. UI-only state from `/tasks`, including selected row, inspector state, saved view, density, visible columns, active tab, drawer state, scroll position, transient optimistic rows, and loading labels, must never become source-of-truth fact data. `GET /api/tasks/:id/activity` and `GET /api/dashboard/activity` read recorded facts only and are not command sources. STLoads remains the loadboard of record; task command/event separation may reference STLoads-origin follow-up tasks but must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks action buttons:

```text
Browser route:       /tasks?selected_id={task_id}&inspector=open
Create route:        POST /api/dashboard/actions/create-task
Assign route:        POST /api/dashboard/actions/assign
Status route:        POST /api/dashboard/actions/status
Export route:        GET /api/dashboard/export?section=tasks
Reassign route:      PATCH /api/tasks/:task_id/assignment (planned)
Priority route:      PATCH /api/tasks/:task_id/priority (planned)
Due date route:      PATCH /api/tasks/:task_id/due-date (planned)
Comment route:       POST /api/tasks/:task_id/comments (planned)
Link route:          POST /api/tasks/:task_id/links (planned)
Task status route:   PATCH /api/tasks/:task_id/status (planned)
Escalation route:    POST /api/tasks/:task_id/escalations (planned)
Activity route:      GET /api/tasks/:task_id/activity (planned)
```

The `/tasks` inspector Actions section is driven by the selected backend task row and exposes create, assign, reassign, update status, change priority, change due date, add comment, link entity, complete, cancel, reopen, escalate, and export actions with explicit route targets. Unsafe actions are disabled with reason text such as missing permission, no selected task, already complete, already cancelled, or task not closed. Retryable task mutation routes require an idempotency key and must write task action audit/activity records with actor, company, route, task id, operation, before/after values, correlation id, and redacted payload values before returning success. Existing dashboard action routes continue to use `dashboard.v1` CSRF, dashboard action rate limits, idempotency-key enforcement, company-scope validation, and dashboard audit logging. Planned task-owned routes must preserve those same semantics before replacing the dashboard action compatibility routes. `GET /api/dashboard/export?section=tasks` remains a read/export route: it requires export permission and audit logging but does not require an idempotency key. STLoads remains the loadboard of record; task actions may reference STLoads-origin workflow issues but must not mutate STLoads board state except through explicit STLoads handoff routes documented under Loads.

Tasks optimistic updates:

```text
Browser route:             /tasks?selected_id={task_id}&inspector=open
Assign action route:       POST /api/dashboard/actions/assign
Status action route:       POST /api/dashboard/actions/status
Reassign route:            PATCH /api/tasks/:task_id/assignment (planned)
Priority route:            PATCH /api/tasks/:task_id/priority (planned)
Due date route:            PATCH /api/tasks/:task_id/due-date (planned)
Task status route:         PATCH /api/tasks/:task_id/status (planned)
Reconcile data route:      GET /api/dashboard/tasks?selected_id={task_id}
Activity route:            GET /api/tasks/:task_id/activity (planned)
```

The `/tasks` frontend may optimistically reflect safe status, assignment, priority, and due-date edits for the selected row while the mutation route is in flight. Optimistic rows preserve task id, current table rows, filters, selected task id, inspector context, and route target; the pending row uses a terse `Saving` state and `Pending` updated timestamp. Successful backend responses reconcile the optimistic row with the backend task row returned by the mutation response or by `GET /api/dashboard/tasks?selected_id={task_id}`. Backend rejection, permission failure, validation failure, conflict, rate limit, or network failure rolls the row back to the pre-mutation snapshot and shows `Action failed` without clearing the table or inspector. STLoads remains the loadboard of record; optimistic task UI state is temporary Saber TMS operator feedback and must not create, publish, or mutate STLoads board state.

Tasks undo-safe mutation feedback:

```text
Task update route:        PATCH /api/tasks/:id
Task assignment route:    PATCH /api/tasks/:task_id/assignment
Task priority route:      PATCH /api/tasks/:task_id/priority
Task due-date route:      PATCH /api/tasks/:task_id/due-date
Task status route:        PATCH /api/tasks/:task_id/status
Task comment route:       POST /api/tasks/:task_id/comments
Task escalation route:    POST /api/tasks/:task_id/escalations
Dashboard assign route:   POST /api/dashboard/actions/assign
Dashboard status route:   POST /api/dashboard/actions/status
Dashboard bulk route:     POST /api/dashboard/bulk
Feedback document:        docs/tasks-undo-safe-mutation-feedback.md
```

Tasks undo-safe mutation feedback shows clear success and failure states after task actions. The `/tasks` browser route keeps route-scoped feedback for successful actions, backend rejection, validation failure, rate limit, conflict, and network failure. Optimistic row updates roll back to the pre-mutation snapshot when the backend rejects the change, while validation failures preserve the attempted field/value draft so operators can correct input without losing table, filter, selection, or inspector context. All affected routes must surface `Action saved`, `Action failed`, or `Validation failed`; silent mutation failure is not an acceptable state. STLoads remains the loadboard of record; undo-safe feedback is local Saber TMS presentation state and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks stale data protection:

```text
Task update route:       PATCH /api/tasks/:id
Task detail route:       GET /api/tasks/:id
Task assignment route:   PATCH /api/tasks/:task_id/assignment (planned)
Task priority route:     PATCH /api/tasks/:task_id/priority (planned)
Task due-date route:     PATCH /api/tasks/:task_id/due-date (planned)
Task status route:       PATCH /api/tasks/:task_id/status (planned)
Dashboard refresh route: GET /api/dashboard/tasks?selected_id={task_id}
Stale document:          docs/tasks-stale-data-protection.md
```

Tasks stale data protection requires task mutation requests to send the row timestamp the operator last reviewed, such as `expected_updated_at` on `PATCH /api/tasks/:id` and `expected_task_updated_at` on task comment creation. If another user has updated the task, the backend rejects the write with HTTP 409 `stale_task_update_conflict` and returns `current_updated_at` plus a `refresh_route`; the browser shows `Refresh required`, keeps the attempted draft, and offers Refresh and Reapply actions after the current task row is reloaded through `GET /api/tasks/:id` or `GET /api/dashboard/tasks?selected_id={task_id}`. STLoads remains the loadboard of record; stale-write protection guards Saber TMS task workflow state only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks validation rules:

```text
Task create route:       POST /api/tasks
Task update route:       PATCH /api/tasks/:id
Task detail route:       GET /api/tasks/:id
Dashboard create route:  POST /api/dashboard/actions/create-task
Dashboard assign route:  POST /api/dashboard/actions/assign
Dashboard status route:  POST /api/dashboard/actions/status
Validation document:     docs/tasks-validation-rules.md
```

Tasks validation rules require valid title, status, priority, task type, owner or queue, due date, and related entity values before any task mutation writes. `POST /api/tasks` and `PATCH /api/tasks/:id` return HTTP 400 `task_validation_failed` with `field_errors[]` entries containing `field`, `code`, and `message` for invalid request fields such as `invalid_task_title`, `invalid_task_status`, `invalid_task_priority`, `invalid_task_type`, `invalid_task_queue`, `invalid_task_due_at`, `invalid_task_assignee`, `invalid_task_related_entity`, or `invalid_task_status_transition`. Related entity and assignee references are checked inside the current company boundary, and invalid status transitions are rejected before audit, notification, or workflow side effects. STLoads remains the loadboard of record; validation protects Saber TMS task workflow state only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks refresh behavior:

```text
Browser route:        /tasks?selected_id={task_id}&inspector=open
Data route:           GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Selected data route:  GET /api/dashboard/tasks?selected_id={task_id}
Export route:         GET /api/dashboard/export?section=tasks
SLA route:            GET /api/tasks/:task_id/sla (planned)
Activity route:       GET /api/tasks/:task_id/activity (planned)
```

The `/tasks` refresh control reuses the current browser URL state and the existing `GET /api/dashboard/tasks` list contract; it does not introduce a mutation route. Successful refresh reconciles rows, pagination cursor, selected task, and inspector state against the returned page. If the selected task remains in `tasks[]`, the inspector stays open and refreshes from the returned row; if the selected task is absent, `selected_id` and `inspector` are cleared while filters and table context remain. Refresh failures after usable rows already exist keep the current rows visible, preserve selected task and inspector context, mark the table and open inspector stale, and show the terse state `Refresh failed`. Initial load failures without usable rows continue to show `Tasks unavailable`. STLoads remains the loadboard of record; refresh only re-reads Saber TMS task state and does not mutate STLoads board state.

Tasks loading states:

```text
Initial table route:       GET /api/dashboard/tasks?limit={limit}&view={view}
Refresh route:             GET /api/dashboard/tasks?limit={limit}&view={view}&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Pagination route:          GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}&sort={sort_key}
Inspector hydration route: GET /api/dashboard/tasks?selected_id={task_id}
Comments route:            GET /api/tasks/:task_id/comments (planned)
Bulk assign route:         POST /api/dashboard/bulk
Bulk status route:         POST /api/dashboard/bulk
Bulk priority route:       PATCH /api/tasks/bulk/priority (planned)
```

The `/tasks` frontend distinguishes initial table load, refresh, pagination, inspector hydration, comments loading, and bulk action loading with terse labels: `Loading`, `Refreshing`, `Loading page`, `Hydrating`, and `Applying`. Table loading states render a single table state row using the current visible column count so column widths do not resize. Inspector hydration renders inside the existing inspector shell when a selected task is being re-read. Comments loading is scoped to the task comments route and never emits fake comments. Bulk loading is scoped to the selected task ids and route target while the route action is pending. STLoads remains the loadboard of record; all loading states are transient Saber TMS UI states and do not create, publish, or mutate STLoads board records.

Tasks error states:

```text
Browser route:          /tasks?selected_id={task_id}&inspector=open
List retry route:       GET /api/dashboard/tasks?limit={limit}&view={view}&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Selected retry route:   GET /api/dashboard/tasks?selected_id={task_id}
Export route:           GET /api/dashboard/export?section=tasks
Comments route:         GET /api/tasks/:task_id/comments (planned)
Related entity routes:  /loads/:load_id, /documents/:document_id, /invoices/:invoice_id, /load-boards/stloads/:record_id
```

The `/tasks` frontend maps task read failures into scoped operator-safe states: permission denied, offline, stale data, backend unavailable, partial failure, rate limited, and related entity unavailable. Initial failures without rows keep the failure inside the Tasks surface and provide a retry action for the current list or selected-task read route. Refresh, rate-limit, offline, backend, or related-entity failures after usable rows already exist preserve the current table rows and open inspector, mark the visible data stale where appropriate, and show a scoped retry action instead of clearing the work queue. Error copy must not expose SQL, stack traces, tokens, credentials, or raw provider payloads. STLoads remains the loadboard of record; task error states never synthesize STLoads rows and never mutate STLoads board state.

Tasks feature degradation policy:

```text
Browser route:              /tasks?selected_id={task_id}&inspector=open
Task list routes:           GET /api/dashboard/tasks, GET /api/tasks
Task detail route:          GET /api/tasks/:id
Comments routes:            GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Activity route:             GET /api/tasks/:id/activity
Export route:               GET /api/dashboard/export?section=tasks
Related load routes:        /loads/:load_id, /load-boards/stloads/:record_id
Related document route:     /documents/:document_id
Related invoice route:      /invoices/:invoice_id
Policy document:            docs/tasks-feature-degradation-policy.md
```

Tasks degradation keeps unaffected task workflows usable when related entity, comments, or export dependencies fail. Related load data unavailable surfaces `related_load_unavailable`, marks only the Related inspector section unavailable, and uses `Retry related load` while list, detail, task mutations, comments, activity, refresh, filters, and export remain usable when their own routes are healthy. Comments failures surface `task_comments_unavailable`, mark only the Comments inspector section unavailable, preserve local draft text, and use `Retry comments` while list, detail, updates, activity, export, filters, and saved views remain usable. Export failures surface `task_export_unavailable`, disable only export controls, and use `Retry export` while task reads, updates, comments, activity, filters, refresh, and inspector workflows remain usable. All degraded states preserve table rows, selected task, filters, pagination, and inspector context when usable rows already exist; initial hard failure may show `Tasks unavailable` only when no usable task rows exist. Error copy must not expose SQL, stack traces, credentials, tokens, connection strings, raw provider payloads, or STLoads internals. STLoads remains the loadboard of record; degradation states may mark STLoads-origin related links unavailable but must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks permission-aware UI:

```text
Browser route:        /tasks?selected_id={task_id}&inspector=open
Session route:        GET /api/auth/session
List route:           GET /api/dashboard/tasks?limit={limit}&view={view}&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Create route:         POST /api/dashboard/actions/create-task
Assign route:         POST /api/dashboard/actions/assign
Reassign route:       PATCH /api/tasks/:task_id/assignment (planned)
Status route:         POST /api/dashboard/actions/status
Task status route:    PATCH /api/tasks/:task_id/status (planned)
Priority route:       PATCH /api/tasks/:task_id/priority (planned)
Due date route:       PATCH /api/tasks/:task_id/due-date (planned)
Comments route:       POST /api/tasks/:task_id/comments (planned)
Link route:           POST /api/tasks/:task_id/links (planned)
Escalation route:     POST /api/tasks/:task_id/escalations (planned)
Export route:         GET /api/dashboard/export?section=tasks
```

The `/tasks` frontend gates controls from `GET /api/auth/session` permissions using task-specific capabilities with legacy admin/export compatibility. `tasks.read` or legacy `search.read` can read/filter tasks; `tasks.create`, `tasks.assign`, `tasks.status`, `tasks.priority`, `tasks.due_date`, `tasks.comment`, `tasks.link`, `tasks.escalate`, and `tasks.export` gate create, assignment, status, priority, due date, comment, link, escalation, and export controls respectively; `tasks.admin` or legacy `search.admin` may administer all controls and view admin-only data. Restricted data remains hidden: `created_by` is admin-only, sensitive comments stay redacted without admin permission, denied related/link routes render `Not permitted`, and disabled actions show a short reason rather than disappearing when the reason helps the operator. STLoads remains the loadboard of record; permission gating only controls Saber TMS task UI and does not mutate STLoads board state.

Tasks tenant isolation:

```text
Browser route:         /tasks?selected_id={task_id}&inspector=open
Session route:         GET /api/auth/session
List route:            GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Detail route:          GET /api/tasks/:id
Selected record route: GET /api/dashboard/records/task/:task_id
Refresh route:         POST /api/dashboard/refresh
Stream route:          GET /api/dashboard/stream?sections=tasks
Create route:          POST /api/dashboard/actions/create-task
Assign route:          POST /api/dashboard/actions/assign
Status route:          POST /api/dashboard/actions/status
Bulk route:            POST /api/dashboard/bulk
Export route:          GET /api/dashboard/export?section=tasks
STLoads handoff route: POST /api/dashboard/actions/push-loadboard
```

All implemented task reads and mutations require an authenticated user with a non-empty `company_name`; missing or blank tenant scope is rejected before task rows are queried or changed. Task list, detail, selected-record hydration, refresh/stream hydration, create, assign, status, bulk, and export paths scope task SQL by `tasks.company_name = user.company_name`, bind the tenant as a required value, and return not-found/no-change semantics for cross-company task ids. Related joins for loads, customers, documents, and invoices require the related row company to match the task company and do not allow `tasks.company_name is null` fallbacks. `POST /api/dashboard/actions/push-loadboard` remains the explicit STLoads handoff path; tenant enforcement on task routes does not publish, withdraw, close, or otherwise mutate STLoads board state.

Tasks backend routes:

```text
List route:            GET /api/tasks?limit={limit}&cursor={cursor}&q={query}&status={status}&priority={priority}&owner={owner}&queue={queue}&due={due}&type={task_type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
Create route:          POST /api/tasks
Detail route:          GET /api/tasks/:id
Update route:          PATCH /api/tasks/:id
Comments list route:   GET /api/tasks/:id/comments
Comment create route:  POST /api/tasks/:id/comments
Activity route:        GET /api/tasks/:id/activity
Compatibility list:    GET /api/dashboard/tasks
Compatibility create:  POST /api/dashboard/actions/create-task
Compatibility assign:  POST /api/dashboard/actions/assign
Compatibility status:  POST /api/dashboard/actions/status
Compatibility bulk:    POST /api/dashboard/bulk
Compatibility export:  GET /api/dashboard/export?section=tasks
STLoads handoff route: POST /api/dashboard/actions/push-loadboard
```

The task-owned backend API is mounted under `/api/tasks` for company-scoped task operations. `GET /api/tasks` returns a bounded `tasks[]` response with optional `next_cursor`; it validates `limit` to 1-100, `cursor` to 0-5000, normalizes status, priority, task type, due, SLA, escalation, and sort tokens, and supports search plus owner, queue, source, related type, and related record filters. `POST /api/tasks` creates a Saber TMS task row with normalized task type and priority and writes a route-level audit row with actor, company, route, operation, task id, related entity, correlation id, and after state. `GET /api/tasks/:id` returns a single task detail row. `PATCH /api/tasks/:id` updates task title, status, type, priority, queue, assignee, due date, and timestamp for the current company only and writes a route-level audit row with before and after state. `GET /api/tasks/:id/comments` is a durable route-owned read that verifies the task exists in the current company and returns comments ordered by `created_at asc, id asc`; each comment includes id, task id, author user id/email when available, body, created_at, and updated_at. `POST /api/tasks/:id/comments` authenticates, validates a non-empty body, enforces task comment permissions with legacy read/admin compatibility, verifies tenant-scoped task ownership, inserts a durable comment, and writes redacted audit metadata with actor, company, route, task id, comment id, and correlation id. `GET /api/tasks/:id/activity` remains a route-owned read that verifies the task exists in the current company and returns an empty collection until the later activity storage task adds persisted rows. Existing dashboard routes remain compatibility routes for the current UI and bulk workflows. STLoads remains the loadboard of record; task-owned routes create and mutate Saber TMS task workflow state only and do not publish, withdraw, close, requeue, or otherwise mutate STLoads board records.

Tasks API route catalog:

Auth: required user session and non-empty company scope on every route listed below. CSRF: x-sabertms-csrf: tasks.v1 on mutating task-owned routes. Compatibility CSRF: x-sabertms-csrf: dashboard.v1 on dashboard compatibility mutations. Read routes use the Tasks read rate-limit bucket unless a route-specific bucket is named. Mutations use write, comment, bulk, or escalation buckets as noted. All task-owned routes are company scoped, redact restricted values in audit records, and return stable machine error codes instead of stack traces.

```text
GET /api/tasks
Status: implemented
Permissions: tasks.read, search.read, tasks.admin, or search.admin
Query params: limit, cursor, archive_scope, q, status, priority, owner, queue, due, type, source, related_type, related, sla, escalation, sort
Request body: none
Response: { tasks: TaskRecord[], next_cursor, contract_version, contract }
Stable errors: invalid_limit, invalid_cursor, invalid_sort, invalid_task_status, invalid_task_priority, invalid_task_type, invalid_task_due_filter, invalid_task_sla_filter, invalid_task_escalation_filter, task_archive_scope_forbidden

POST /api/tasks
Status: implemented
Permissions: tasks.create, tasks.admin, or search.admin
Query params: none
Request body: { title, task_type, priority, status, queue, assigned_user_id, due_at, entity_type, entity_id, source, source_record_ref }
Response: TaskRecord with contract_version and task_create audit metadata
Stable errors: task_csrf_required, task_idempotency_key_required, invalid_task_title, invalid_task_type, invalid_task_priority, invalid_task_status, task_create_audit_failed

GET /api/tasks/:id
Status: implemented
Permissions: tasks.read, search.read, tasks.admin, or search.admin
Query params: none
Request body: none
Response: TaskRecord detail for the current company
Stable errors: task_not_found

PATCH /api/tasks/:id
Status: implemented
Permissions: tasks.update, tasks.status, tasks.priority, tasks.due_date, tasks.assign, tasks.admin, or search.admin depending on changed fields
Query params: none
Request body: partial task mutation with title, status, task_type, priority, queue, assigned_user_id, due_at, updated_at concurrency guard
Response: updated TaskRecord with contract_version and task_update audit metadata
Stable errors: task_csrf_required, task_idempotency_key_required, stale_task_update_conflict, invalid_task_status_transition, task_update_audit_failed

GET /api/tasks/:id/comments
Status: implemented
Permissions: tasks.read, tasks.comment, search.read, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { comments: TaskComment[], contract_version }
Stable errors: task_not_found

POST /api/tasks/:id/comments
Status: implemented
Permissions: tasks.comment, tasks.admin, or search.admin
Query params: none
Request body: { body }
Response: TaskComment with contract_version and task_comment_create audit metadata
Stable errors: task_csrf_required, task_idempotency_key_required, invalid_task_comment_body, task_comment_audit_failed

GET /api/tasks/:id/activity
Status: implemented
Permissions: tasks.read, search.read, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { activity: TaskActivity[], contract_version }
Stable errors: task_not_found

GET /api/tasks/:id/attachments
Status: implemented
Permissions: tasks.read, tasks.attachments, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { attachments: TaskAttachment[] }
Stable errors: task_not_found

POST /api/tasks/:id/attachments
Status: implemented
Permissions: tasks.attachments, tasks.admin, or search.admin
Query params: none
Request body: { file_name, content_type, size_bytes, virus_scan_status, storage_key }
Response: TaskAttachment metadata with upload audit event
Stable errors: task_csrf_required, invalid_task_attachment_file_name, invalid_task_attachment_content_type, invalid_task_attachment_size, task_attachment_virus_scan_required

GET /api/tasks/:id/attachments/:attachment_id/download
Status: implemented
Permissions: tasks.read, tasks.attachments, tasks.admin, or search.admin
Query params: none
Request body: none
Response: attachment download metadata or file handoff response
Stable errors: task_not_found, task_attachment_not_found

DELETE /api/tasks/:id/attachments/:attachment_id
Status: implemented
Permissions: tasks.attachments, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { removed: true, attachment_id }
Stable errors: task_csrf_required, task_attachment_not_found

GET /api/tasks/workload
Status: implemented
Permissions: tasks.read, search.read, tasks.admin, or search.admin
Query params: owner, queue, status, priority, due, type, source
Request body: none
Response: { users: TaskWorkloadUser[], queues: TaskWorkloadQueue[], totals }
Stable errors: task_company_scope_required

GET /api/tasks/service-level-widgets
Status: implemented
Permissions: tasks.read, search.read, tasks.admin, or search.admin
Query params: owner, queue, source, type
Request body: none
Response: { widgets: TaskServiceLevelWidget[] } with filter routes back to /tasks
Stable errors: task_company_scope_required

GET /api/tasks/calendar
Status: implemented
Permissions: tasks.read, search.read, tasks.admin, or search.admin
Query params: start, end, owner, queue, status, priority, type, related_type, related
Request body: none
Response: { entries: TaskCalendarEntry[], start, end, contract_version }
Stable errors: invalid_task_calendar_range, invalid_task_status, invalid_task_priority, invalid_task_type, task_calendar_query_failed

POST /api/tasks/bulk/review
Status: implemented
Permissions: tasks.bulk, tasks.admin, or search.admin
Query params: none
Request body: { action, task_ids[], status, priority, assignee_email }
Response: { action, selected_count, changed_count, skipped_count, failed_count, warnings[], results[] }
Stable errors: task_csrf_required, invalid_task_bulk_action, invalid_task_bulk_selection

POST /api/dashboard/bulk
Status: implemented compatibility route
Permissions: tasks.bulk, task action permission, search.admin, or dashboard-compatible admin permission
Query params: none
Request body: { action, record_kind: "task", record_ids[], status, priority, assignee_email }
Response: dashboard bulk outcome with changed, skipped, failed, and per-record result rows
Stable errors: dashboard_csrf_required, dashboard_bulk_invalid_record_kind, dashboard_bulk_no_records, rate_limited

GET /api/dashboard/export?section=tasks
Status: implemented compatibility export route
Permissions: tasks.export, search.export, tasks.admin, or search.admin
Query params: section=tasks, q, owner, status, priority, queue, due, type, source, related_type, related, sla, escalation, view, sort, selected_ids
Request body: none
Response: text/csv with stable task export headers
Stable errors: invalid_dashboard_export_section, dashboard_export_forbidden, invalid_sort, rate_limited

GET /api/tasks/templates
Status: implemented
Permissions: tasks.templates, tasks.admin, or search.admin
Query params: active, type, queue
Request body: none
Response: { templates: TaskTemplate[] }
Stable errors: task_company_scope_required

POST /api/tasks/templates
Status: implemented
Permissions: tasks.templates, tasks.admin, or search.admin
Query params: none
Request body: { name, title_template, task_type, priority, queue, due_offset_minutes, default_assignment_rule }
Response: TaskTemplate with audit metadata
Stable errors: task_csrf_required, invalid_task_template_name, invalid_task_template_title, invalid_task_type, invalid_task_priority

PATCH /api/tasks/templates/:id
Status: implemented
Permissions: tasks.templates, tasks.admin, or search.admin
Query params: none
Request body: partial template update
Response: updated TaskTemplate
Stable errors: task_csrf_required, task_template_not_found, invalid_task_template_name

DELETE /api/tasks/templates/:id
Status: implemented
Permissions: tasks.templates, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { removed: true, template_id }
Stable errors: task_csrf_required, task_template_not_found

POST /api/tasks/templates/:id/create-task
Status: implemented
Permissions: tasks.create, tasks.templates, tasks.admin, or search.admin
Query params: none
Request body: { related_type, related_id, overrides }
Response: created TaskRecord
Stable errors: task_csrf_required, task_template_not_found, task_create_audit_failed

GET /api/tasks/recurrences
Status: implemented
Permissions: tasks.recurrences, tasks.admin, or search.admin
Query params: active, owner, queue, type
Request body: none
Response: { recurrences: TaskRecurrence[] }
Stable errors: task_company_scope_required

POST /api/tasks/recurrences
Status: implemented
Permissions: tasks.recurrences, tasks.admin, or search.admin
Query params: none
Request body: { template_id, cadence, timezone, next_run_at, owner, queue }
Response: TaskRecurrence
Stable errors: task_csrf_required, invalid_task_recurrence_cadence, invalid_task_recurrence_timezone

PATCH /api/tasks/recurrences/:id
Status: implemented
Permissions: tasks.recurrences, tasks.admin, or search.admin
Query params: none
Request body: partial recurrence update
Response: updated TaskRecurrence
Stable errors: task_csrf_required, task_recurrence_not_found

POST /api/tasks/recurrences/:id/pause
Status: implemented
Permissions: tasks.recurrences, tasks.admin, or search.admin
Query params: none
Request body: { reason }
Response: paused TaskRecurrence
Stable errors: task_csrf_required, task_recurrence_not_found

POST /api/tasks/recurrences/run-due
Status: implemented
Permissions: tasks.recurrences, tasks.admin, or search.admin
Query params: dry_run
Request body: none
Response: { generated_count, skipped_count, recurrence_results[] }
Stable errors: task_csrf_required, task_recurrence_run_failed

GET /api/tasks/notification-preferences
Status: implemented
Permissions: tasks.notifications, tasks.admin, or search.admin
Query params: none
Request body: none
Response: TaskNotificationPreferences with company controls
Stable errors: task_company_scope_required

PUT /api/tasks/notification-preferences
Status: implemented
Permissions: tasks.notifications, tasks.admin, or search.admin
Query params: none
Request body: preferences for assignments, mentions, due soon, overdue, comments, escalations, and queue changes
Response: updated TaskNotificationPreferences
Stable errors: task_csrf_required, invalid_task_notification_kind, invalid_task_notification_quiet_hours

GET /api/tasks/notifications
Status: implemented
Permissions: tasks.notifications, tasks.read, tasks.admin, or search.admin
Query params: unread_only, limit, cursor
Request body: none
Response: { notifications: TaskNotification[], next_cursor }
Stable errors: invalid_limit, invalid_cursor

GET /api/tasks/notifications/external-deliveries
Status: implemented
Permissions: tasks.notifications, tasks.admin, or search.admin
Query params: status, channel, limit
Request body: none
Response: { deliveries: TaskExternalNotificationDelivery[], contract_version }
Stable errors: invalid_task_notification_delivery_status, invalid_task_notification_channel, task_notification_delivery_query_failed

PATCH /api/tasks/notifications/:id/read
Status: implemented
Permissions: tasks.notifications, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { id, read: true }
Stable errors: task_csrf_required, task_notification_not_found

PATCH /api/tasks/notifications/:id/unread
Status: implemented
Permissions: tasks.notifications, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { id, read: false }
Stable errors: task_csrf_required, task_notification_not_found

POST /api/tasks/notifications/run-due
Status: implemented
Permissions: tasks.notifications, tasks.admin, or search.admin
Query params: dry_run
Request body: none
Response: { created_count, suppressed_count, notification_results[] }
Stable errors: task_csrf_required, task_notification_run_failed

GET /api/tasks/loads/:load_id/tasks
Status: implemented
Permissions: tasks.read, search.loads, tasks.admin, or search.admin
Query params: status, priority, queue
Request body: none
Response: { tasks: TaskRecord[] }
Stable errors: related_load_not_found

POST /api/tasks/loads/:load_id/tasks
Status: implemented
Permissions: tasks.create, search.loads, tasks.admin, or search.admin
Query params: none
Request body: task create payload linked to the load
Response: created TaskRecord
Stable errors: task_csrf_required, related_load_not_found, task_create_audit_failed

GET /api/tasks/loads/:load_id/blockers
Status: implemented
Permissions: tasks.read, search.loads, tasks.admin, or search.admin
Query params: blocking_only
Request body: none
Response: { blockers: TaskBlocker[] }
Stable errors: related_load_not_found

GET /api/tasks/documents/:document_id/tasks
Status: implemented
Permissions: tasks.read, search.documents, tasks.admin, or search.admin
Query params: status, queue
Request body: none
Response: { tasks: TaskRecord[] }
Stable errors: related_document_not_found

POST /api/tasks/documents/:document_id/tasks
Status: implemented
Permissions: tasks.create, search.documents, tasks.admin, or search.admin
Query params: none
Request body: task create payload linked to the document
Response: created TaskRecord
Stable errors: task_csrf_required, related_document_not_found, task_create_audit_failed

POST /api/tasks/documents/:document_id/sync
Status: implemented
Permissions: tasks.create, search.documents, tasks.admin, or search.admin
Query params: dry_run
Request body: none
Response: { created_count, closed_count, skipped_count }
Stable errors: task_csrf_required, related_document_not_found

GET /api/tasks/accounting/:record_kind/:record_id/tasks
Status: implemented
Permissions: tasks.read, search.accounting, tasks.admin, or search.admin
Query params: status, queue
Request body: none
Response: { tasks: TaskRecord[] }
Stable errors: related_accounting_record_not_found

POST /api/tasks/accounting/:record_kind/:record_id/tasks
Status: implemented
Permissions: tasks.create, search.accounting, tasks.admin, or search.admin
Query params: none
Request body: task create payload linked to the accounting record
Response: created TaskRecord
Stable errors: task_csrf_required, related_accounting_record_not_found, task_create_audit_failed

POST /api/tasks/accounting/:record_kind/:record_id/complete
Status: implemented
Permissions: tasks.status, search.accounting, tasks.admin, or search.admin
Query params: none
Request body: { resolution_note }
Response: { completed_count, blocked_count, task_results[] }
Stable errors: task_csrf_required, related_accounting_record_not_found

GET /api/tasks/tracking/:tracking_event_id/tasks
Status: implemented
Permissions: tasks.read, search.loads, tasks.admin, or search.admin
Query params: status, queue
Request body: none
Response: { tasks: TaskRecord[] }
Stable errors: related_tracking_event_not_found

POST /api/tasks/tracking/:tracking_event_id/tasks
Status: implemented
Permissions: tasks.create, search.loads, tasks.admin, or search.admin
Query params: none
Request body: task create payload linked to the tracking event
Response: created TaskRecord
Stable errors: task_csrf_required, related_tracking_event_not_found, task_create_audit_failed

POST /api/tasks/tracking/:tracking_event_id/sync
Status: implemented
Permissions: tasks.create, search.loads, tasks.admin, or search.admin
Query params: dry_run
Request body: none
Response: { created_count, resolved_count, skipped_count }
Stable errors: task_csrf_required, related_tracking_event_not_found

GET /api/tasks/loadboard/:loadboard_event_id/tasks
Status: implemented
Permissions: tasks.read, search.loads, tasks.admin, or search.admin
Query params: status, queue
Request body: none
Response: { tasks: TaskRecord[] }
Stable errors: related_loadboard_event_not_found

POST /api/tasks/loadboard/:loadboard_event_id/tasks
Status: implemented
Permissions: tasks.create, search.loads, tasks.admin, or search.admin
Query params: none
Request body: task create payload linked to the loadboard event
Response: created TaskRecord
Stable errors: task_csrf_required, related_loadboard_event_not_found, task_create_audit_failed

POST /api/tasks/loadboard/:loadboard_event_id/retry
Status: implemented
Permissions: tasks.status, search.loads, tasks.admin, or search.admin
Query params: none
Request body: { reason }
Response: { retried: true, task_results[] }
Stable errors: task_csrf_required, related_loadboard_event_not_found

GET /api/tasks/:id/dependencies
Status: implemented
Permissions: tasks.read, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { dependencies: TaskDependency[] }
Stable errors: task_not_found

POST /api/tasks/:id/dependencies
Status: implemented
Permissions: tasks.update, tasks.admin, or search.admin
Query params: none
Request body: { depends_on_task_id, dependency_type, reason }
Response: TaskDependency
Stable errors: task_csrf_required, task_dependency_cycle, task_dependency_duplicate

GET /api/tasks/:id/links
Status: implemented
Permissions: tasks.read, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { dependencies: TaskDependency[] }
Stable errors: task_not_found

POST /api/tasks/:id/links
Status: implemented
Permissions: tasks.update, tasks.admin, or search.admin
Query params: none
Request body: { related_task_id, reason }
Response: TaskDependency
Stable errors: task_csrf_required, invalid_task_link, task_link_audit_failed

POST /api/tasks/:id/merge
Status: implemented
Permissions: tasks.update, tasks.admin, or search.admin
Query params: none
Request body: { retained_task_id, reason, expected_updated_at }
Response: { duplicate_task_id, retained_task_id, comments_moved, attachments_moved, links_moved, contract_version }
Stable errors: task_csrf_required, task_idempotency_key_required, invalid_task_merge, stale_task_update_conflict, task_merge_audit_failed

DELETE /api/tasks/:id/dependencies/:dependency_id
Status: implemented
Permissions: tasks.update, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { removed: true, dependency_id }
Stable errors: task_csrf_required, task_dependency_not_found

GET /api/tasks/:id/escalations
Status: implemented
Permissions: tasks.read, tasks.escalate, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { escalations: TaskEscalationHistory[] }
Stable errors: task_not_found

POST /api/tasks/:id/escalations
Status: implemented
Permissions: tasks.escalate, tasks.admin, or search.admin
Query params: none
Request body: { reason, owner, severity }
Response: TaskEscalationHistory
Stable errors: task_csrf_required, task_escalation_duplicate, task_escalation_audit_failed

GET /api/tasks/assignment-rules
Status: implemented
Permissions: tasks.assign, tasks.admin, or search.admin
Query params: active, queue, type
Request body: none
Response: { rules: TaskAssignmentRule[] }
Stable errors: task_company_scope_required

POST /api/tasks/assignment-rules
Status: implemented
Permissions: tasks.assign, tasks.admin, or search.admin
Query params: none
Request body: { name, conditions, assignee_email, queue, priority }
Response: TaskAssignmentRule
Stable errors: task_csrf_required, invalid_task_assignment_rule

PATCH /api/tasks/assignment-rules/:id
Status: implemented
Permissions: tasks.assign, tasks.admin, or search.admin
Query params: none
Request body: partial assignment rule update
Response: updated TaskAssignmentRule
Stable errors: task_csrf_required, task_assignment_rule_not_found

DELETE /api/tasks/assignment-rules/:id
Status: implemented
Permissions: tasks.assign, tasks.admin, or search.admin
Query params: none
Request body: none
Response: { removed: true, rule_id }
Stable errors: task_csrf_required, task_assignment_rule_not_found

PATCH /api/tasks/bulk/priority
Status: planned
Permissions: tasks.bulk, tasks.priority, tasks.admin, or search.admin
Query params: none
Request body: { task_ids[], priority, idempotency_key }
Response: { changed_count, skipped_count, failed_count, results[] }
Stable errors: task_csrf_required, invalid_task_priority, task_bulk_priority_not_implemented

GET /api/tasks/export
Status: planned
Permissions: tasks.export, search.export, tasks.admin, or search.admin
Query params: q, owner, status, priority, queue, due, type, source, related_type, related, sla, escalation, view, sort, selected_ids
Request body: none
Response: text/csv using the same stable task export columns as GET /api/dashboard/export?section=tasks
Stable errors: task_export_not_implemented
```

STLoads remains the loadboard of record. The route catalog above records Saber TMS task workflow routes only; those routes may reference STLoads-origin follow-up work through task source metadata, but they must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records. Any STLoads board mutation remains restricted to explicit STLoads handoff routes documented under Loads.

Tasks API integration test coverage:

```text
Test suite:             tasks.api.integration
Mounted route test:     task_api_routes_require_authentication_before_task_data_access
Backend command:        cargo test -p broker-backend task_api_routes_require_authentication_before_task_data_access
Full task command:      cargo test -p broker-backend task_
Live database command:  cargo test -p broker-backend task_api_live_database_integration -- --ignored
Route source:           backend/src/api/mod.rs
Contract source:        backend/src/api/tasks.rs
```

Unauthenticated access is covered by the mounted Axum router integration test `task_api_routes_require_authentication_before_task_data_access`. The test sends real HTTP requests through `/api/tasks` and asserts JSON `401 authentication_required` responses before task data access for list, detail, create, update, comments, activity, attachments, workload, service-level widgets, bulk review, templates, recurrence, import validation, notification preferences, notifications, load task routes, and loadboard task routes.

Authenticated access is covered by live database integration scenarios under `tasks.api.integration`: sign in through `POST /api/auth/login`, reuse the `sabertms_session` cookie, then verify `GET /api/tasks`, `POST /api/tasks`, `GET /api/tasks/:id`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/comments`, `POST /api/tasks/:id/comments`, `GET /api/tasks/:id/activity`, `GET /api/tasks/templates`, `POST /api/tasks/templates`, `POST /api/tasks/bulk/review`, and `GET /api/dashboard/export?section=tasks` return route-owned JSON or CSV contracts for an authenticated operator.

Tenant isolation scenarios seed two companies and verify company A cannot list, detail, update, comment, attach, export, template-create-from, or bulk-review company B task ids. Cross-company attempts must return not found, no-op, or forbidden semantics without leaking title, comment body, attachment metadata, source record ids, STLoads source details, or audit payloads from the other company.

Permission coverage scenarios verify read, create, update, assign, export, template, recurrence, notification, attachment, escalation, bulk, archive, and admin actions. Read-only users can list/read permitted tasks and are denied create, update, assign, export, template, recurrence, notification preference, attachment mutation, escalation, and bulk actions. Export-only users can call `GET /api/dashboard/export?section=tasks` but cannot mutate tasks. Template-only users can manage templates but cannot update unrelated task rows. Admin-compatible users can perform every documented task workflow within their company.

Invalid input coverage scenarios exercise `GET /api/tasks?limit=bad`, invalid cursor, invalid sort, invalid status, invalid priority, invalid task type, invalid due filter, invalid SLA filter, invalid escalation filter, `POST /api/tasks` with blank title, malformed due dates, invalid owners, invalid related entities, `POST /api/tasks/:id/comments` with blank body, invalid attachment content type/size/virus scan state, invalid template payloads, invalid recurrence cadence/timezone, invalid notification quiet hours, and invalid import rows. Each case must return the stable machine error documented for its route.

Conflict coverage scenarios exercise stale `PATCH /api/tasks/:id` writes with an old `updated_at`, duplicate idempotency keys with mismatched payload hashes, duplicate active dependency creation, dependency cycles, duplicate escalation conditions, duplicate recurrence generation keys, duplicate notification dedupe keys, and repeated import validation attempts. Expected conflict responses include `stale_task_update_conflict`, `task_idempotency_conflict`, `task_dependency_cycle`, `task_dependency_duplicate`, `task_escalation_duplicate`, and `task_recurrence_generation_conflict`.

STLoads remains the loadboard of record. Task API integration tests may seed task rows with `source=stloads` and verify STLoads-origin workflow visibility, but those tests must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records. Any test that exercises STLoads handoff behavior must use the explicit loadboard handoff routes documented under Loads and must not treat Saber Tasks as the board of record.

Tasks smoke tests:

```text
Browser smoke route:        /tasks
Session smoke route:        GET /api/auth/session
List smoke route:           GET /api/dashboard/tasks
Task-owned list smoke route: GET /api/tasks
Create smoke route:         POST /api/tasks
Assign smoke route:         POST /api/dashboard/actions/assign
Comment smoke route:        POST /api/tasks/:id/comments
Complete smoke route:       POST /api/dashboard/actions/status
Reopen smoke route:         POST /api/dashboard/actions/status
Unauthenticated smoke route: GET /api/tasks
```

Tasks smoke tests verify the `/tasks` tab loads for an authenticated user through `GET /api/auth/session`, renders the dense enterprise task workspace without demo rows or placeholder records, and hydrates the current board through `GET /api/dashboard/tasks`. API smoke checks may also call the task-owned list route `GET /api/tasks` to confirm route-owned JSON remains available for direct task workflows.

Company scope smoke checks verify list responses contain only company-scoped task rows for the signed-in operator. Smoke evidence must record the route family, environment, approved test company identifier, response status, and result counts only; it must not record credentials, session cookies, contact values, rates, notes, customer-sensitive text, or unrestricted task bodies.

Action smoke checks cover create, assign, comment, complete, and reopen using `POST /api/tasks`, `POST /api/dashboard/actions/assign`, `POST /api/tasks/:id/comments`, and `POST /api/dashboard/actions/status`. These checks must use approved test-company task records, `x-sabertms-csrf` headers, idempotency keys on retryable mutations, permissioned operator credentials, and audit verification where available. Smoke-created records must be completed, cancelled, archived, or otherwise cleaned up according to the task retention policy after evidence is captured.

Unauthenticated smoke checks call `GET /api/tasks` without a valid session and must receive `401 authentication_required` or the configured sign-in redirect before any task payload, tenant data, comments, audit details, source references, or STLoads-origin metadata is returned.

No smoke test may create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records. STLoads remains the loadboard of record; Tasks smoke tests may verify Saber TMS follow-up tasks that reference STLoads source metadata, but STLoads board mutation is allowed only through explicit STLoads handoff routes documented under Loads and only when a separate STLoads smoke policy authorizes it.

Tasks migration rollback plan:

```text
Document:         docs/tasks-migration-rollback-plan.md
Route impact:     No new backend route
Verification:     migration verification before deployment
Affected routes:  GET /api/tasks, POST /api/tasks, PATCH /api/tasks/:id,
                  GET /api/tasks/:id/comments, POST /api/tasks/:id/comments,
                  GET /api/tasks/templates, POST /api/tasks/templates,
                  GET /api/tasks/recurrences, POST /api/tasks/recurrences,
                  GET /api/tasks/notifications,
                  GET /api/tasks/:id/attachments, POST /api/tasks/:id/attachments,
                  GET /api/dashboard/export?section=tasks
```

The Tasks migration rollback plan documents rollback and forward-fix handling for task tables, task indexes, task templates, task recurrence, task comments, task attachments, task notifications, and task mention records. It identifies irreversible migration steps as any rollback that deletes operator-entered or system-generated task data without a verified backup restore path. Production deployment remains blocked until migration verification before deployment confirms schema order, company scope, permissions, CSRF, idempotency, audit behavior, query plans, smoke checks, and compatible rollback or forward-fix evidence.

STLoads remains the loadboard of record. The rollback plan governs local Saber TMS task workflow schema only; it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks frontend interaction test coverage:

```text
Browser route:                 /tasks?selected_id={task_id}&inspector=open
Session route:                 GET /api/auth/session
List route:                    GET /api/dashboard/tasks
Inspector route:               GET /api/tasks/:id
Create route:                  POST /api/tasks
Assign route target:           PATCH /api/tasks/:id/assignment
Complete/status route target:  PATCH /api/tasks/:id/status
Comment route:                 POST /api/tasks/:id/comments
Review route:                  POST /api/tasks/bulk/review
Bulk compatibility route:      POST /api/dashboard/bulk
Export route:                  GET /api/dashboard/export?section=tasks
```

Saved views, filters, and sorting are covered by frontend contract tests that keep the task board dense, URL-addressable, and stable across reloads. Built-in views, advanced filter chips, clear actions, sort keys, and compact labels must preserve the enterprise TMS visual contract without placeholder rows or marketing copy.

Selection and inspector coverage verifies the selected task id is reflected by `/tasks?selected_id={task_id}&inspector=open`, invalid selections are cleared without leaking data, and inspector sections hydrate through `GET /api/tasks/:id` while preserving existing list rows during loading or error states.

Create, assign, complete, comment, and bulk actions are covered through route-aware frontend tests. Task creation uses `POST /api/tasks`; comments use `POST /api/tasks/:id/comments`; review uses `POST /api/tasks/bulk/review`; assign and complete/status buttons target planned task-owned routes `PATCH /api/tasks/:id/assignment` and `PATCH /api/tasks/:id/status`; bulk assign/status continue to use `POST /api/dashboard/bulk` until the task-owned mutations are implemented. All mutation contracts must carry permission gates, CSRF, idempotency where applicable, and audit metadata.

Empty, loading, error, partial failure, and permission-restricted states are covered so operators can distinguish no-results, no-access, stale inspector, scoped action failure, and partial bulk outcomes without losing context. Restricted controls must be hidden or disabled according to task permissions while still preventing unauthorized route calls.

Keyboard navigation coverage keeps row focus, inspector open/close, saved-view switching, filter clearing, and command shortcuts page scoped so the task board remains operable without breaking adjacent TMS surfaces.

Responsive layout coverage keeps the desktop table, compact command bar, inspector sheet, mobile list, and bulk action affordances aligned to the established visual contract. STLoads remains the loadboard of record; task frontend interaction tests may surface STLoads-origin task metadata, but task routes must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks audit logging:

```text
Create audit route context:  POST /api/tasks
Update audit route context:  PATCH /api/tasks/:id
Comment audit route context: POST /api/tasks/:id/comments
Audit sink:                 search_audit_log
```

Task mutation routes write audit rows through `search_audit_log` using source `saber_tms` and scope `tasks`. Create uses operation `task_create`, update uses `task_update`, and comment create uses `task_comment_create`. Audit filters include task id, related entity type/id, before state when present, after state, route, operation, actor, company, result record, and correlation id from `x-correlation-id`. Values containing credential, secret, token, session, cookie, authorization, bearer, password, or API key material are redacted before persistence. Audit write failures return stable machine errors: `task_create_audit_failed`, `task_update_audit_failed`, or `task_comment_audit_failed`. This adds no new HTTP route and does not mutate STLoads board records.

Tasks route pagination and filters:

```text
List route: GET /api/tasks?limit={1-100}&cursor={0-5000}&q={query}&status={open|in_progress|blocked|completed|cancelled}&priority={critical|high|normal|low}&owner={email_or_name}&queue={queue}&due={overdue|due_soon|today|tomorrow|this_week|no_due_date}&type={task_type}&source={source}&related_type={related_type}&related={related_id_or_ref}&sla={overdue|due_soon|stale|blocked|open}&escalation={escalated|normal}&sort={priority_desc|priority_asc|due_asc|due_desc|status_asc|status_desc|queue_asc|queue_desc|updated_asc|updated_desc}
```

The task-owned list route validates query parameters before database work and returns stable machine errors: `invalid_limit`, `invalid_cursor`, `invalid_sort`, `invalid_task_status`, `invalid_task_priority`, `invalid_task_type`, `invalid_task_due_filter`, `invalid_task_sla_filter`, or `invalid_task_escalation_filter`. It fetches one extra row to calculate `next_cursor`, uses deterministic ordering with `tasks.updated_at desc, tasks.id asc` as the final tie breaker, and resets no UI state itself. Filters are applied inside the current company boundary and cover task text/id/source record search, status, priority, owner email, queue, due window, task type, source, related entity type/ref, SLA state, and escalation state. STLoads remains the loadboard of record; these filters may find STLoads-origin follow-up tasks through `source=stloads` or `type=stloads_sync_issue`, but they do not query or mutate STLoads board records.

Tasks bulk operations:

```text
Browser route:       /tasks?selected_id={task_id}
Bulk assign route:   POST /api/dashboard/bulk
Bulk status route:   POST /api/dashboard/bulk
Bulk priority route: PATCH /api/tasks/bulk/priority (planned)
Bulk export route:   GET /api/dashboard/export?section=tasks&selected_ids={task_ids}
```

The `/tasks` command bar exposes compact bulk assign, bulk status, bulk priority, and bulk export actions. The current UI maps the selected task row into the bulk selected-id list, and the bulk action contract accepts multiple task ids so future checkbox multi-select can reuse the same route model without changing operator copy. Bulk assign and bulk status use the existing `POST /api/dashboard/bulk` compatibility route with `record_kind=task`, server-side selected id validation, company scope, dashboard bulk rate limiting, `dashboard.v1` CSRF, idempotency-key enforcement, and audit logging. Bulk priority is a planned task-owned mutation route and must preserve the same idempotency, permission, company-scope, validation, and audit semantics. Bulk export remains read/export via `GET /api/dashboard/export?section=tasks`, carries selected task ids in the query string, requires export permission, and writes export audit metadata without an idempotency key. Bulk outcomes surface changed, failed, and skipped counts plus per-task failure reason and route so partial success is visible without hiding failed task ids. STLoads remains the loadboard of record; bulk task actions only update Saber TMS task workflow state and must not mutate STLoads board state.

Tasks export controls:

```text
Export route: GET /api/dashboard/export?section=tasks&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={task_type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&sort={sort_key}
```

Task CSV export stays on the existing dashboard export route and requires `search.export` or `search.admin`. The route uses the dashboard export rate-limit bucket, caps task exports at `DASHBOARD_EXPORT_MAX_ROWS`, and writes sanitized `search_audit_log` metadata with `section=tasks`, query/filter values, row count, max rows, frequency bucket, route context `GET /api/dashboard/export?section=tasks`, and the exact allowlisted CSV columns. Task export columns are limited to `id`, `title`, `status`, `priority`, `owner`, `queue`, `due`, `source_kind`, `source_id`, `source`, `updated`, `sla`, and `route`. Restricted fields such as `company_name`, `created_by`, `created_by_user_id`, `assigned_user_id`, internal notes, comment bodies, credentials, tokens, sessions, cookies, authorization values, and API keys are excluded or redacted from export and audit metadata. STLoads remains the loadboard of record; task export only reads Saber TMS task workflow rows and does not mutate STLoads board state.

Tasks CSV export:

```text
Browser route:     /tasks
List route:        GET /api/dashboard/tasks?q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={task_type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&view={view_id}&sort={sort_key}
CSV export route:  GET /api/dashboard/export?section=tasks&q={query}&owner={owner}&status={status}&priority={priority}&queue={queue}&due={due}&type={task_type}&source={source}&related_type={related_type}&related={related}&sla={sla}&escalation={escalation}&view={view_id}&sort={sort_key}
Stream behavior:   one stable header chunk plus one CSV row chunk per exported task
Permission gate:   tasks.export, search.export, or admin-compatible export permission
Document:          docs/tasks-csv-export.md
```

The `/tasks` export control sends the current filtered and sorted task result set to the existing `GET /api/dashboard/export?section=tasks` route. The backend normalizes the same task filters and sort keys used by `GET /api/dashboard/tasks`, caps output at `DASHBOARD_EXPORT_MAX_ROWS`, emits stable allowlisted CSV columns, excludes restricted fields, and streams task CSV rows as response chunks so browser download behavior stays separate from the interactive task table render. STLoads remains the loadboard of record; task CSV export only reads Saber TMS task workflow rows and must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks export audit controls:

```text
Task export route:       GET /api/dashboard/export?section=tasks
Audit sink:              search_audit_log
Audit operation:         export
Permission gate:         search.export, tasks.export, or admin-compatible export permission
Rate-limit bucket:       dashboard export
Row cap:                 DASHBOARD_EXPORT_MAX_ROWS
Audit fields:            actor, company, route, operation, correlation id, filters, row_count, max_rows, frequency_bucket, restricted_fields_excluded, route_context, columns
Audit control document:  docs/tasks-export-audit-controls.md
```

Tasks export audit controls record who exported task data, when, with which filters, and how many rows through the existing `GET /api/dashboard/export?section=tasks` route. The route enforces export permission, uses the dashboard export rate-limit bucket, caps large exports at `DASHBOARD_EXPORT_MAX_ROWS`, redacts restricted audit values, excludes restricted CSV fields, and writes `search_audit_log` metadata containing `row_count`, `max_rows`, `frequency_bucket`, `route_context`, allowlisted `columns`, and `restricted_fields_excluded=true`. STLoads remains the loadboard of record; task export audit controls only read Saber TMS task workflow rows and must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks import validation:

```text
Browser route:             /tasks
Validation route:          POST /api/tasks/import/validate
Single create route:       POST /api/tasks
Task list route:           GET /api/tasks
Compatibility list route:  GET /api/dashboard/tasks
Audit sink:                search_audit_log
Policy document:           docs/tasks-import-validation.md
```

`POST /api/tasks/import/validate` validates bulk task intake rows before task creation and creates no task records. The route requires authentication, non-empty company scope, `tasks.create` or task admin permission, `x-sabertms-csrf: tasks.v1`, and the Tasks write rate-limit bucket. Request rows validate task title, task type, owner, queue, due date, priority, and related entity. Invalid rows are rejected with row-level errors containing row number, field, and machine code; valid rows are accepted only for a later explicit creation workflow. The response reports `valid`, `accepted_count`, `rejected_count`, `created_count`, and `errors[]`, with `created_count: 0` for every validation response so partial unsafe tasks cannot be created through import validation. Every validation attempt writes `search_audit_log` with route `POST /api/tasks/import/validate`, operation `task_import_validate`, row count, accepted count, rejected count, error count, `created_count`, and `validation_only: true`; audit failure returns `task_import_audit_failed`. STLoads remains the loadboard of record; task import validation can reference STLoads-origin related metadata but must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks release phasing:

```text
Browser route:                /tasks
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Phasing document:             docs/tasks-release-phasing.md
```

Tasks release phasing adds no backend route. It defines `scope: v1 required`, `scope: v1 blocker`, `scope: later hardening`, and first production release cut scope for the `/tasks` workflow and task-owned API. V1 required work includes authenticated company-scoped task table reads, task-owned list/detail/comment/activity routes, create/update/comment mutations, dashboard compatibility actions, task CSV export, validation-only task import, observability, monitoring, runbook, feature degradation, stale update behavior, route documentation, migration safety, rollback evidence, and smoke-test evidence. V1 blockers include failed tests, missing route documentation, broken auth, missing permissions, weak CSRF, cross-company exposure, unsafe migrations, unbounded list/export/import behavior, demo data, missing feature degradation, failed smoke checks, missing monitoring owner, missing rollback path, missing production signoff, or any Tasks workflow that mutates STLoads board state outside explicit STLoads handoff routes documented under Loads. Later hardening includes dedicated task-owned assignment/status/priority/due-date/bulk/escalation/SLA/link/history/comment-delete routes, durable activity storage, advanced automation, and noncritical personalization after v1. STLoads remains the loadboard of record; Tasks v1 may reference STLoads-origin task work but must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Tasks owner labels:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Owner document:               docs/tasks-owner-labels.md
```

Tasks owner labels add no backend route. They define `frontend owner`, `backend owner`, `database owner`, `middleware owner`, `qa owner`, `devops owner`, `docs owner`, and `business owner` accountability for the `/tasks` workflow and task-owned API. Every task must carry one accountable owner, supporting reviewers can be listed separately, and ownership must remain visible in the task text or release tracker for production signoff. STLoads remains the loadboard of record; owner labels govern Saber TMS task workflow verification and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks risk labels:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Risk document:                docs/tasks-risk-labels.md
```

Tasks risk labels add no backend route. They define `risk: security`, `risk: migration`, `risk: performance`, `risk: external dependency`, `risk: production deploy`, `risk: compliance`, and `risk: data quality` for the `/tasks` workflow and task-owned API. High-risk tasks require extra verification, labels must stay current when implementation scope changes, and missing or stale verification becomes a release blocker before production signoff. STLoads remains the loadboard of record; risk labels classify Saber TMS task workflow risk and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks task dependency labels:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Dependency document:          docs/tasks-task-dependencies.md
```

Tasks task dependency labels add no backend route. They define `depends on: task route contracts`, `depends on: task migrations`, `depends on: related entity routes`, `depends on: route documentation`, `depends on: owner labels`, `depends on: risk labels`, and `depends on: production blockers` for the `/tasks` workflow and task-owned API. Backend and API prerequisites must be complete before UI tasks are marked production ready; migration prerequisites must be complete before route use; related entity route prerequisites must be complete before inspector workflows; and route documentation prerequisites must be complete before production signoff. STLoads remains the loadboard of record; dependency labels order Saber TMS task workflow work and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks ready and done standards:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Ready/done document:          docs/tasks-ready-done-standards.md
```

Tasks ready and done standards add no backend route. They define ready-to-start gates, definition of done gates, route gates, tests for changed behavior, `apiroutes.md` updates, no placeholder or demo data, auth, permission, tenant isolation, smoke-check evidence, accepted UX behavior on desktop and tablet, and removal rules for `tasks.md`. Every touched Tasks route family must be checked against the standard before production signoff. STLoads remains the loadboard of record; ready/done standards govern Saber TMS task workflow completion and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks production blockers:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Blocker document:             docs/tasks-production-blockers.md
```

Tasks production blockers add no backend route. They define release stop conditions for failed tests, missing routes, broken auth, cross-company leak risk, unverified migrations, missing rollback path, failed queue workflows, failed Code Engine smoke checks, missing release documentation, missing blocker owner, missing risk label, and unresolved STLoads side-effect risk. Every blocker requires explicit resolution before deploy and must remain visible in release documentation with affected route and owner evidence. STLoads remains the loadboard of record; production blockers must stop release if Tasks workflows can create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks manual QA credential policy:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Credential policy document:   docs/tasks-manual-qa-credential-policy.md
```

Tasks manual QA credential policy adds no backend route. It requires that credentials are never stored in the repo, issue tracker, screenshots, logs, fixtures, release notes, chat, local docs, task imports, task exports, or task comments. Smoke tests must use environment variables or secret manager references, least-privilege QA accounts are required when possible, and teams must Rotate any credential accidentally exposed before production signoff. STLoads remains the loadboard of record; credential policy governs Saber TMS task QA and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks production signoff checklist:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Signoff checklist document:   docs/tasks-production-signoff-checklist.md
```

Tasks production signoff checklist adds no backend route. It requires engineering signoff for tests, migrations, route contracts, tenant isolation, rollback, and STLoads side-effect safety; ops signoff for Code Engine, secrets, monitoring, smoke tests, and rollback command paths; dispatcher signoff for workflow correctness, queue usability, comments, activity, import/export, and related links; and business signoff for production risk, accepted deferrals, release documentation, and signoff status before deployment. STLoads remains the loadboard of record; signoff can approve Saber TMS task workflow readiness only and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks production readiness review:

```text
Browser route:                /tasks
Session route:                GET /api/auth/session
Compatibility data route:     GET /api/dashboard/tasks
Task-owned routes:            GET /api/tasks, POST /api/tasks, GET /api/tasks/:id, PATCH /api/tasks/:id
Task comments routes:         GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:          GET /api/tasks/:id/activity
Export route:                 GET /api/dashboard/export?section=tasks
Import validation route:      POST /api/tasks/import/validate
Dashboard action routes:      POST /api/dashboard/actions/create-task, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Route impact:                 No new backend route
Readiness review document:    docs/tasks-production-readiness-review.md
```

Tasks production readiness review adds no backend route. It verifies no demo data or placeholder records appear, all routes are documented, tests, smoke checks, tenant isolation, permissions, observability, and rollback are complete, and signoff before the Tasks tab is considered production ready is recorded. Missing route evidence, stale tests, failed smoke checks, cross-company leakage, missing permission gates, missing observability, missing rollback evidence, open production blockers, or missing engineering, ops, dispatcher, or business signoff keeps the release blocked. STLoads remains the loadboard of record; readiness review can approve Saber TMS task workflow readiness only and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks queue management:

```text
Browser queue route:          /tasks?queue={queue}
Compatibility data route:     GET /api/dashboard/tasks?queue={queue}
Task-owned list route:        GET /api/tasks?queue={queue}
Task queue move route:        PATCH /api/tasks/:id
Export route:                 GET /api/dashboard/export?section=tasks&queue={queue}
Dashboard assign route:       POST /api/dashboard/actions/assign
Dashboard bulk route:         POST /api/dashboard/bulk
Queue document:               docs/tasks-queue-management.md
```

Tasks queue management uses existing routes and adds no standalone queue endpoint. Supported operational queues are dispatch, tracking, documents, billing, compliance, customer service, and STLoads exceptions. Task-owned create/update routes normalize supported queue aliases, reject invalid queue values with `invalid_task_queue`, require assignment authority for queue moves, and write queue-change audit events as `task_queue_move` with before/after queue state. Filter and report by queue through `/tasks?queue={queue}`, `GET /api/dashboard/tasks?queue={queue}`, `GET /api/tasks?queue={queue}`, and `GET /api/dashboard/export?section=tasks&queue={queue}`. STLoads remains the loadboard of record; queue management routes Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks team workload view:

```text
Browser route:                /tasks
Filtered browser route:       /tasks?owner={owner}&queue={queue}&priority={priority}
Workload route:               GET /api/tasks/workload
Task-owned list route:        GET /api/tasks?owner={owner}&queue={queue}&priority={priority}
Compatibility list route:     GET /api/dashboard/tasks?owner={owner}&queue={queue}&priority={priority}
Workload document:            docs/tasks-team-workload-view.md
```

Tasks team workload view adds `GET /api/tasks/workload` as an authenticated, task-read-permissioned, company-scoped, rate-limited route that returns live backend counts by owner, queue, priority, overdue state, and due-today state. The workload route excludes users and queues outside the current company by joining task owners inside the same company scope, and each row links back to filtered task views with `owner={owner}&queue={queue}&priority={priority}`. STLoads remains the loadboard of record; workload counts report Saber TMS task workflow pressure only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks service-level dashboard widgets:

```text
Service-level widgets route: GET /api/tasks/service-level-widgets
Tasks browser route:         /tasks
Widgets document:            docs/tasks-service-level-widgets.md
```

Tasks service-level dashboard widgets show overdue tasks, due-today tasks, unassigned high-priority tasks, escalated tasks, blocked tasks, and queue backlog in the `/tasks` workspace. `GET /api/tasks/service-level-widgets` is authenticated, task-read-permissioned, company-scoped, and rate-limited in the Tasks read bucket. It drives widgets from backend aggregates, excludes completed/cancelled/closed work, joins escalation and dependency state for escalated and blocked counts, and returns filter links back to task views such as `/tasks?due=overdue`, `/tasks?due=today`, `/tasks?priority=high`, `/tasks?escalation=escalated`, `/tasks?status=blocked`, and `/tasks?queue={queue}`. The browser hides widgets the user cannot access by rendering them only for task read/filter permission. STLoads remains the loadboard of record; service-level widgets are read-only local Saber TMS task pressure indicators and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks calendar view:

```text
Calendar data route:        GET /api/tasks/calendar
Browser calendar route:     /tasks?view=calendar
Task inspector route:       /tasks?selected_id={task_id}&inspector=open
Calendar document:          docs/tasks-calendar-view.md
Route impact:               No new STLoads route and no STLoads mutation
```

Tasks calendar view projects local task workflow dates into a compact calendar mode for the existing `/tasks` workspace. `GET /api/tasks/calendar` returns company-scoped entries for task due dates, recurring task next runs, escalation timestamps, and shift handoff timestamps. The route accepts `start`, `end`, `owner`, `queue`, `status`, `priority`, `type`, `related_type`, and `related` filters, requires task read permission, and links task-backed entries to `/tasks?selected_id={task_id}&inspector=open`. STLoads remains the loadboard of record; calendar entries are read-only Saber TMS task projections and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks business-hours SLA calendars:

```text
Document:                  docs/tasks-business-hours-sla-calendars.md
Browser route:             /tasks
Compatibility data route:  GET /api/dashboard/tasks
Task-owned list route:     GET /api/tasks
Service-level route:       GET /api/tasks/service-level-widgets
Export route:              GET /api/dashboard/export?section=tasks
Route impact:              No new STLoads route and no STLoads mutation
```

Tasks business-hours SLA calendars calculate due soon and overdue states using company operating hours, weekends, holidays, timezone rules, and customer-specific SLA calendars where required. Calendar settings produce a stable recalculation key so SLA state can be recalculated when company or customer calendar settings change. The same calendar interpretation must drive `/tasks`, task list filters, service-level widgets, and task export SLA values. STLoads remains the loadboard of record; SLA calendars classify local Saber TMS task workflow pressure only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks shift handoff workflow:

```text
Document:                  docs/tasks-shift-handoff-workflow.md
Browser inspector route:   /tasks?selected_id={task_id}&inspector=open
Create handoff route:      POST /api/tasks/:id/handoffs
Handoff history route:     GET /api/tasks/:id/handoffs
Task update route:         PATCH /api/tasks/:id
Dashboard assign route:    POST /api/dashboard/actions/assign
Task activity route:       GET /api/tasks/:id/activity
Route impact:              No new STLoads route and no STLoads mutation
```

Tasks shift handoff workflow allows unresolved tasks to be handed off between users, teams, or queues. `POST /api/tasks/:id/handoffs` requires assignment permission, Tasks CSRF, idempotency, company scope, and the Tasks write rate-limit bucket; completed or cancelled tasks are rejected. Handoff notes are required for high-priority, overdue, escalated, or blocking tasks. The `task_shift_handoff` audit event records sender, receiver, timestamp, handoff reason, note, route, correlation id, and before/after assignment state. `GET /api/tasks/:id/handoffs` feeds handoff history in the task inspector, while `GET /api/tasks/:id/activity` exposes the related audit timeline. STLoads remains the loadboard of record; shift handoffs mutate local Saber TMS task owner and queue state only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks duplicate detection:

```text
Document:                  docs/tasks-duplicate-detection.md
Browser route:             /tasks
Create route:              POST /api/tasks
Import validation route:   POST /api/tasks/import/validate
Task-owned search route:   GET /api/tasks
Compatibility search route: GET /api/dashboard/tasks
Conflict code:             duplicate_active_task
Route impact:              No new STLoads route and no STLoads mutation
```

Tasks duplicate detection blocks duplicate active tasks by company, task type, source, related entity, blocker category, and normalized title before `POST /api/tasks` inserts local task workflow rows. Active duplicate checks ignore completed and cancelled tasks, return `409 duplicate_active_task`, and run before notification or create-audit side effects. The `/tasks` browser warns users before creating likely duplicates by reading backend-owned rows from `GET /api/tasks` or `GET /api/dashboard/tasks`; import validation through `POST /api/tasks/import/validate` remains validation-only and must report duplicate risk without partial task creation. STLoads remains the loadboard of record; duplicate detection protects Saber TMS task rows only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks merge and link workflow:

```text
Document:                  docs/tasks-merge-link-workflow.md
Browser route:             /tasks?selected_id={task_id}&inspector=open
Link list route:           GET /api/tasks/:id/links
Link create route:         POST /api/tasks/:id/links
Merge route:               POST /api/tasks/:id/merge
Activity route:            GET /api/tasks/:id/activity
Comments route:            GET /api/tasks/:id/comments
Attachments route:         GET /api/tasks/:id/attachments
Route impact:              No new STLoads route and no STLoads mutation
```

Tasks merge and link workflow allows authorized users to link related tasks and safely merge duplicate tasks into a single retained task. `POST /api/tasks/:id/links` creates a same-company `related` dependency row and writes `task_link_create`; `GET /api/tasks/:id/links` returns the active related task links for the inspector. `POST /api/tasks/:id/merge` moves comments, attachments, and related task links to the retained task, cancels the duplicate task, preserves activity history and audit records in `search_audit_log`, and writes `task_merge` with duplicate and retained task ids. STLoads remains the loadboard of record; merge and link actions mutate local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks bulk action review step:

```text
Bulk review route:        POST /api/tasks/bulk/review
Bulk assign route:        POST /api/dashboard/bulk
Bulk status route:        POST /api/dashboard/bulk
Bulk priority route:      PATCH /api/tasks/bulk/priority
Bulk review document:     docs/tasks-bulk-action-review.md
```

Tasks bulk action review step shows affected task count before bulk assign, status, priority, queue, due date, or escalation changes. `POST /api/tasks/bulk/review` is authenticated, task-read and task-bulk permissioned, company-scoped, and rate-limited in the Tasks read bucket. It returns selected count, affected count, blocked count, queue spread, related entity spread, warning codes, high-risk/confirmation flags, mutation route, and `per_task[]` eligibility results before the browser starts the existing mutation route. Cross-queue and cross-entity selected sets return warning codes; status, due-date, queue, escalation, large, cross-queue, and cross-entity changes require confirmation before mutation. STLoads remains the loadboard of record; bulk review is a read-only Saber TMS task preflight and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks assignment rules:

```text
Rule list route:              GET /api/tasks/assignment-rules
Rule create route:            POST /api/tasks/assignment-rules
Rule update route:            PATCH /api/tasks/assignment-rules/:id
Rule delete route:            DELETE /api/tasks/assignment-rules/:id
Task create route:            POST /api/tasks
Rule migration:               backend/migrations/0044_task_assignment_rules.sql
Rule document:                docs/tasks-assignment-rules.md
```

Tasks assignment rules add company-scoped backend records that route new `POST /api/tasks` work to a default owner or queue by task type, source, customer, lane, or related entity when the create request does not explicitly choose an owner or queue. Rule changes require `tasks.rules`, `tasks.admin`, or `search.admin`, the Tasks CSRF token, company scope, and the Tasks write rate-limit bucket. Rule creation, update, and deletion write task audit events as `task_assignment_rule_create`, `task_assignment_rule_update`, and `task_assignment_rule_delete`. If no active rule matches, task creation falls back to the `unassigned` queue with no owner. STLoads remains the loadboard of record; assignment rules route Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks templates:

```text
Template list route:          GET /api/tasks/templates
Template create route:        POST /api/tasks/templates
Template update route:        PATCH /api/tasks/templates/:id
Template delete route:        DELETE /api/tasks/templates/:id
Template use route:           POST /api/tasks/templates/:id/create-task
Template migration:           backend/migrations/0037_task_templates.sql
Template document:            docs/tasks-templates.md
```

Tasks templates add company-scoped reusable task blueprints for common operational tasks with title pattern, task type, default priority, default queue, due offset, and required related entity rules. Template management requires `tasks.templates`, `tasks.admin`, or `search.admin`, the Tasks CSRF token, company scope, and the Tasks write rate-limit bucket. `POST /api/tasks/templates/:id/create-task` creates a local Saber TMS task from an active template only after validating the required related entity rule and writes `task_created_from_template`; template management writes `task_template_create`, `task_template_update`, and `task_template_delete`. STLoads remains the loadboard of record; templates create local task workflow records only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks recurrences:

```text
Recurrence list route:        GET /api/tasks/recurrences
Recurrence create route:      POST /api/tasks/recurrences
Recurrence update route:      PATCH /api/tasks/recurrences/:id
Recurrence pause route:       POST /api/tasks/recurrences/:id/pause
Run due route:                POST /api/tasks/recurrences/run-due
Recurrence migration:         backend/migrations/0038_task_recurrences.sql
Recurrence document:          docs/tasks-recurrences.md
```

Tasks recurrences add company-scoped daily, weekly, monthly, and custom schedules for local Saber TMS task generation. Recurrence management requires `tasks.recurrence`, `tasks.admin`, or `search.admin`, the Tasks CSRF token, company scope, and the Tasks write rate-limit bucket. `POST /api/tasks/recurrences/run-due` generates due task instances idempotently using `task_recurrence_generations` and a unique `(company_name, recurrence_id, generation_key)` key, updates `next_run_at`, and writes `task_recurrence_generated`; schedule changes write `task_recurrence_create`, `task_recurrence_update`, and `task_recurrence_pause`. STLoads remains the loadboard of record; recurring tasks create local workflow records only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks dependency and blocking logic:

```text
Dependency list route:        GET /api/tasks/:id/dependencies
Dependency create route:      POST /api/tasks/:id/dependencies
Dependency resolve route:     DELETE /api/tasks/:id/dependencies/:dependency_id
Task completion route:        PATCH /api/tasks/:id
Dependency migration:         backend/migrations/0039_task_dependencies.sql
Dependency document:          docs/tasks-dependency-blocking.md
```

Tasks dependency and blocking logic adds durable company-scoped task dependency rows so one task can block another task or a related workflow step. `GET /api/tasks/:id/dependencies` hydrates the inspector relationships, `POST /api/tasks/:id/dependencies` validates same-company blocker task references or related workflow step references, rejects self-dependencies, invalid references, and active dependency cycles, and writes `task_dependency_create`; `DELETE /api/tasks/:id/dependencies/:dependency_id` resolves the relationship and writes `task_dependency_delete`. `PATCH /api/tasks/:id` rejects completion with `blocked_by_open_dependency` while an active `blocks_completion` dependency points at an open blocker task. STLoads remains the loadboard of record; dependency rows gate local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks escalation policies:

```text
Policy list route:            GET /api/tasks/escalation-policies
Policy create route:          POST /api/tasks/escalation-policies
Policy update route:          PATCH /api/tasks/escalation-policies/:id
Policy delete route:          DELETE /api/tasks/escalation-policies/:id
Run due route:                POST /api/tasks/escalations/run-due
Task history route:           GET /api/tasks/:id/escalations
Manual escalation route:      POST /api/tasks/:id/escalations
Policy migration:             backend/migrations/0040_task_escalation_policies.sql
Policy document:              docs/tasks-escalation-policies.md
```

Tasks escalation policies define company-scoped escalation rules by priority, queue, task type, due date state, and SLA state. Policies can escalate matching tasks to configured users or queues. `POST /api/tasks/escalations/run-due` evaluates active policies, records `task_escalation_created`, and suppresses duplicate escalations through the `(company_name, task_id, condition_key)` history key; duplicate attempts are treated as `task_escalation_duplicate`. Policy mutations write `task_escalation_policy_create`, `task_escalation_policy_update`, and `task_escalation_policy_delete`, while `GET /api/tasks/:id/escalations` exposes route-owned escalation history for the inspector. STLoads remains the loadboard of record; escalation policies route local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks notification preferences:

```text
Preference read route:        GET /api/tasks/notification-preferences
Preference update route:      PUT /api/tasks/notification-preferences
Preference migration:         backend/migrations/0041_task_notification_preferences.sql
Preference document:          docs/tasks-notification-preferences.md
```

Tasks notification preferences store per-user notification settings for assignments, mentions, due-soon tasks, overdue tasks, comments, escalations, and queue changes. `GET /api/tasks/notification-preferences` returns user preferences, company notification controls, effective enabled kinds, and channel readiness; `PUT /api/tasks/notification-preferences` normalizes quiet hours and kind tokens, stores the company-scoped user row, and writes `task_notification_preferences_update`. Preference reads require `tasks.notifications`, `tasks.admin`, or `search.admin` plus the Tasks read rate-limit bucket. Preference writes require the same permission, `x-sabertms-csrf: tasks.v1`, company scope, and the Tasks write rate-limit bucket. Company controls can disable notification categories tenant-wide, and effective preferences are always filtered through those controls. STLoads remains the loadboard of record; task notification preferences configure local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks in-app notifications:

```text
Notification feed route:      GET /api/tasks/notifications
Mark read route:              PATCH /api/tasks/notifications/:id/read
Mark unread route:            PATCH /api/tasks/notifications/:id/unread
Run due-soon route:           POST /api/tasks/notifications/run-due
Notification migration:       backend/migrations/0042_task_in_app_notifications.sql
Notification document:        docs/tasks-in-app-notifications.md
```

Tasks in-app notifications provide a company-scoped feed for the authenticated recipient and link each row directly to the task inspector through `route_target`. Task mutations create deduped in-app rows for assigned users when tasks are created, reassigned, commented on, escalated, completed, reopened, or due soon. `GET /api/tasks/notifications` supports `unread_only` and bounded `limit` query parameters; `PATCH /api/tasks/notifications/:id/read` and `PATCH /api/tasks/notifications/:id/unread` toggle read state only for the owning recipient and write `task_notification_mark_read` or `task_notification_mark_unread`. `POST /api/tasks/notifications/run-due` generates due-soon rows for assigned open tasks due within 24 hours. Notification creation respects task notification preferences and company controls, writes `task_notification_created`, and suppresses duplicate notification spam with the unique `(company_name, task_id, recipient_user_id, kind, dedupe_key)` key as `task_notification_duplicate_suppressed`. STLoads remains the loadboard of record; in-app task notifications configure local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks external notification channels:

```text
Delivery list route:          GET /api/tasks/notifications/external-deliveries
Preference read route:        GET /api/tasks/notification-preferences
Preference update route:      PUT /api/tasks/notification-preferences
Notification feed route:      GET /api/tasks/notifications
Run due-soon route:           POST /api/tasks/notifications/run-due
Delivery migration:           backend/migrations/0052_task_external_notification_deliveries.sql
Delivery document:            docs/tasks-external-notification-channels.md
Route impact:                 No new STLoads route and no STLoads mutation
```

Tasks external notification channels queue delivery evidence for email, SMS, and webhook channels when enabled by recipient preferences and company controls. Quiet hours suppress external delivery while preserving a `suppressed` row and audit evidence; queued rows carry redacted payload fields only, task inspector route targets, channel, kind, and `tasks.v1` metadata. `GET /api/tasks/notifications/external-deliveries` exposes company-scoped delivery rows to notification operators with optional `status`, `channel`, and bounded `limit` filters. Delivery audit operations are `task_notification_delivery_attempt`, `task_notification_delivery_suppressed`, and `task_notification_delivery_failed`. STLoads remains the loadboard of record; external task notification delivery mutates local Saber TMS delivery evidence only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks mentions:

```text
Comment create route:         POST /api/tasks/:id/comments
Notification feed route:      GET /api/tasks/notifications
Mention migration:            backend/migrations/0043_task_mentions.sql
Mention document:             docs/tasks-mentions.md
```

Tasks mentions are created through the existing task comment route. `POST /api/tasks/:id/comments` parses `@email` tokens, validates each mentioned user against the authenticated company boundary, rejects unresolved or cross-company mentions with `task_mention_visibility_forbidden`, stores durable `task_comment_mentions` rows, writes `task_mention_create`, and creates `mentions` in-app notifications as `task_mention_created`. Mention notification delivery uses `GET /api/tasks/notifications` and the existing notification read/unread routes. STLoads remains the loadboard of record; task mentions are local Saber TMS collaboration records and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks attachments:

```text
Attachment list route:        GET /api/tasks/:id/attachments
Attachment create route:      POST /api/tasks/:id/attachments
Attachment download route:    GET /api/tasks/:id/attachments/:attachment_id/download
Attachment remove route:      DELETE /api/tasks/:id/attachments/:attachment_id
Attachment migration:         backend/migrations/0045_task_attachments.sql
Attachment document:          docs/tasks-attachments.md
```

Tasks attachments store company-scoped metadata for permitted documents, images, and files already accepted by the storage and virus-scan path. `GET /api/tasks/:id/attachments` hydrates inspector metadata, `POST /api/tasks/:id/attachments` validates safe file name, allowed content type, 1 byte through 25 MB size, storage key, and `clean` virus scan state before writing `task_attachment_uploaded`, `GET /api/tasks/:id/attachments/:attachment_id/download` returns the permissioned metadata download target and writes `task_attachment_downloaded`, and `DELETE /api/tasks/:id/attachments/:attachment_id` soft-removes the metadata row and writes `task_attachment_removed`. All routes are company- and task-scoped; upload and removal require `tasks.comment`, `tasks.admin`, or `search.admin`, the Tasks CSRF token, and the Tasks write rate-limit bucket. STLoads remains the loadboard of record; task attachments are local Saber TMS task evidence and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks document workflow integration:

```text
Document task list route:      GET /api/tasks/documents/:document_id/tasks
Document task create route:    POST /api/tasks/documents/:document_id/tasks
Document task sync route:      POST /api/tasks/documents/:document_id/sync
Document link migration:       backend/migrations/0046_task_document_links.sql
Document workflow document:    docs/tasks-document-workflow.md
```

Tasks document workflow integration creates company-scoped `document_request` tasks from missing, rejected, expired, or unreadable documents and links them back to the source document through `task_document_links`. `GET /api/tasks/documents/:document_id/tasks` returns linked task records and link metadata for the authenticated company. `POST /api/tasks/documents/:document_id/tasks` requires task create permission, `x-sabertms-csrf: tasks.v1`, an idempotency key, and the Tasks write rate-limit bucket before writing `task_document_task_created` and `task_document_link_created`. `POST /api/tasks/documents/:document_id/sync` requires task update permission, idempotency, CSRF, company scope, and the write bucket, updates link `document_status`, and writes `task_document_task_synced`; received/approved/complete document states resolve open linked document tasks, while missing/rejected/expired/unreadable states keep them open. Missing or cross-company document ids fail closed with `task_document_cross_company_forbidden`, so tasks cannot link to another tenant's document. STLoads remains the loadboard of record; document workflow tasks are local Saber TMS follow-up records and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks load workflow integration:

```text
Load task list route:          GET /api/tasks/loads/:load_id/tasks
Load task create route:        POST /api/tasks/loads/:load_id/tasks
Load blocker list route:       GET /api/tasks/loads/:load_id/blockers
Load status guard route:       PATCH /api/loadboard/loads/:id/status
Load link migration:           backend/migrations/0047_task_load_links.sql
Load workflow document:        docs/tasks-load-workflow.md
```

Tasks load workflow integration creates company-scoped `load_follow_up` tasks from load exceptions, appointment misses, tracking gaps, tender issues, carrier issues, and closeout blockers. `POST /api/tasks/loads/:load_id/tasks` requires task create permission, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket, then links the task to the load through `task_load_links` and appends a local `task_load_task_created` record to the load timeline. `GET /api/tasks/loads/:load_id/tasks` returns linked task records and load link metadata. `GET /api/tasks/loads/:load_id/blockers` returns open linked tasks where `blocks_closeout=true` so the related load can surface active closeout blockers. `PATCH /api/loadboard/loads/:id/status` and bulk status changes reject `closed` with `load_closeout_blocked_by_tasks` while required blocking tasks remain open. Missing or cross-company load ids fail closed with `task_load_cross_company_forbidden`, and load-event links must belong to the same company-scoped load. STLoads remains the loadboard of record; load workflow tasks are local Saber TMS follow-up records and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks accounting workflow integration:

```text
Accounting task list route:      GET /api/tasks/accounting/:record_kind/:record_id/tasks
Accounting task create route:    POST /api/tasks/accounting/:record_kind/:record_id/tasks
Accounting task complete route:  POST /api/tasks/accounting/:record_kind/:record_id/complete
Accounting link migration:       backend/migrations/0048_task_accounting_links.sql
Accounting workflow document:    docs/tasks-accounting-workflow.md
```

Tasks accounting workflow integration creates company-scoped `billing_review` tasks for billing holds, missing rate confirmations, invoice disputes, customer approval delays, and carrier pay review. `GET /api/tasks/accounting/:record_kind/:record_id/tasks` returns linked task records and accounting link metadata for invoice or settlement records visible to the authenticated company and requires task read plus `search.accounting` or admin visibility. `POST /api/tasks/accounting/:record_kind/:record_id/tasks` requires task create permission, accounting visibility, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket before writing `task_accounting_task_created` and `task_accounting_link_created`. `POST /api/tasks/accounting/:record_kind/:record_id/complete` requires task update permission plus accounting visibility, completes the linked task, stamps completion metadata on `task_accounting_links`, and writes `task_accounting_task_completed`. Restricted accounting fields are stored only on the accounting link and are redacted from generic task audit snapshots. Missing or cross-company invoices fail closed with `task_accounting_cross_company_forbidden`; settlement references remain company-scoped task accounting references. STLoads remains the loadboard of record; accounting workflow tasks are local Saber TMS follow-up records and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks tracking workflow integration:

```text
Tracking task list route:       GET /api/tasks/tracking/:tracking_event_id/tasks
Tracking task create route:     POST /api/tasks/tracking/:tracking_event_id/tasks
Tracking task sync route:       POST /api/tasks/tracking/:tracking_event_id/sync
Tracking link migration:        backend/migrations/0049_task_tracking_links.sql
Tracking workflow document:     docs/tasks-tracking-workflow.md
```

Tasks tracking workflow integration creates company-scoped `tracking_check` tasks for stale check calls, missing GPS events, late pickup risk, late delivery risk, and unresolved tracking exceptions. `GET /api/tasks/tracking/:tracking_event_id/tasks` returns linked task records and tracking link metadata for load tracking events visible to the authenticated company. `POST /api/tasks/tracking/:tracking_event_id/tasks` requires task create permission, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket before writing `task_tracking_task_created` and `task_tracking_link_created`. `POST /api/tasks/tracking/:tracking_event_id/sync` requires task update permission, CSRF, idempotency, company scope, and the write bucket; resolved/current/cleared tracking states complete linked open tasks and write `task_tracking_task_synced`. Duplicate active tracking tasks for the same company, tracking event, and issue kind return `duplicate_active_tracking_task`; missing or cross-company tracking events fail closed with `task_tracking_cross_company_forbidden`. STLoads remains the loadboard of record; tracking workflow tasks are local Saber TMS follow-up records and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks loadboard workflow integration:

```text
Loadboard task list route:       GET /api/tasks/loadboard/:loadboard_event_id/tasks
Loadboard task create route:     POST /api/tasks/loadboard/:loadboard_event_id/tasks
Loadboard retry route:           POST /api/tasks/loadboard/:loadboard_event_id/retry
Loadboard link migration:        backend/migrations/0050_task_loadboard_links.sql
Loadboard workflow document:     docs/tasks-loadboard-workflow.md
```

Tasks loadboard workflow integration creates company-scoped `stloads_sync_issue` tasks for failed STLoads publish, sync mismatch, posting rejection, stale posting, and loadboard response follow-up. `GET /api/tasks/loadboard/:loadboard_event_id/tasks` returns linked task records and loadboard link metadata for a STLoads/loadboard event visible to the authenticated company. `POST /api/tasks/loadboard/:loadboard_event_id/tasks` requires task create permission, load visibility, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket before writing `task_loadboard_task_created` and `task_loadboard_link_created`. `POST /api/tasks/loadboard/:loadboard_event_id/retry` requires task update permission, load visibility, CSRF, idempotency, company scope, and a retryable STLoads/loadboard event; it records `task_loadboard_retry_requested` on the load timeline and audits the task action as `task_loadboard_action_audited`. Missing or cross-company loadboard event ids fail closed with `task_loadboard_cross_company_forbidden`, and non-retryable events return `task_loadboard_retry_not_eligible`. STLoads remains the loadboard of record; loadboard workflow tasks are local Saber TMS follow-up and retry-intent records and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Task idempotency:

```text
Task create route:              POST /api/tasks
Task update route:              PATCH /api/tasks/:id
Task comment route:             POST /api/tasks/:id/comments
Compatibility create route:     POST /api/dashboard/actions/create-task
Compatibility assign route:     POST /api/dashboard/actions/assign
Compatibility status route:     POST /api/dashboard/actions/status
Compatibility bulk route:       POST /api/dashboard/bulk
```

Task-owned create, update, and comment mutations require the `idempotency-key` header before task side effects. Keys are scoped by user, route, request hash, and tenant through the existing `dashboard_idempotency_keys` store. Exact duplicate retries replay the stored JSON response with `x-sabertms-idempotency-replay: true`; conflicting retries with the same key and different payload return `task_idempotency_conflict`; repeated retries while the original request is still in flight return `task_idempotency_in_progress`; missing or malformed keys return `task_idempotency_required`. Dashboard compatibility task actions continue to use the existing dashboard idempotency errors and replay header. Task idempotency applies to task create, assignment, status update, priority update, due date update, comments, bulk actions, reopen, cancel, and complete semantics through the currently implemented task-owned and dashboard compatibility mutation routes. STLoads remains the loadboard of record; idempotent task retries only guard Saber TMS task workflow mutations and must not publish, withdraw, close, requeue, or otherwise mutate STLoads board records.

Task concurrency control:

```text
Task update route:              PATCH /api/tasks/:id
Task comment route:             POST /api/tasks/:id/comments
Compatibility assign route:     POST /api/dashboard/actions/assign
Compatibility status route:     POST /api/dashboard/actions/status
Compatibility bulk route:       POST /api/dashboard/bulk
Planned assignment route:       PATCH /api/tasks/:task_id/assignment
Planned priority route:         PATCH /api/tasks/:task_id/priority
Planned due date route:         PATCH /api/tasks/:task_id/due-date
Planned status route:           PATCH /api/tasks/:task_id/status
```

Task-owned update mutations use the task row `updated_at` value as the concurrency token. `PATCH /api/tasks/:id` requires `expected_updated_at` in the JSON body, compares it with the current company-scoped task row before mutation, and keeps `tasks.updated_at = expected_updated_at` in the SQL update predicate so a concurrent write between read and update is rejected. `POST /api/tasks/:id/comments` requires `expected_task_updated_at`, verifies the task row before inserting the comment, and keeps the same updated-at predicate inside the comment insert CTE. Missing guards return `task_concurrency_required`; stale guards return `409 task_concurrency_conflict`. The `/tasks` UI maps 409 task mutation failures into its existing updated-by-another-user stale-data state, preserves visible rows, and prompts refresh instead of overwriting the table or inspector. Dashboard compatibility routes continue using their existing selected-row backend validation until task-owned assignment/status/bulk routes replace them, and those planned routes must carry the same updated-at guard. STLoads remains the loadboard of record; concurrency failures only protect Saber TMS task workflow state and never mutate STLoads board state.

Tasks multi-tab and multi-user behavior:

```text
Browser route:                  /tasks?selected_id={task_id}&inspector=open
Task list routes:               GET /api/dashboard/tasks, GET /api/tasks
Task detail route:              GET /api/tasks/:id
Task update route:              PATCH /api/tasks/:id
Task comments routes:           GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:            GET /api/tasks/:id/activity
Compatibility create route:     POST /api/dashboard/actions/create-task
Compatibility assign route:     POST /api/dashboard/actions/assign
Compatibility status route:     POST /api/dashboard/actions/status
Compatibility bulk route:       POST /api/dashboard/bulk
Conflict behavior document:     docs/tasks-multi-user-conflict-behavior.md
```

Tasks multi-tab and multi-user behavior is owned by the existing task updated-at concurrency contract. Same user editing a task in two tabs and two users editing the same task both submit the backend row timestamp they last read: `expected_updated_at` for `PATCH /api/tasks/:id` and `expected_task_updated_at` for `POST /api/tasks/:id/comments`. Current requests may proceed; stale requests return `409 task_concurrency_conflict` and must not overwrite newer task state. The `/tasks` UI preserves selected task, filters, pagination, visible rows, draft comment text where applicable, and inspector context, then shows `Updated by another user. Refresh.` before retry. Refresh reuses the current `GET /api/dashboard/tasks` or task-owned read route and replaces the stale row with backend-authoritative data. Dashboard compatibility task actions continue using their current selected-row backend validation until task-owned assignment, status, priority, due-date, and bulk mutation routes replace them; those planned routes must carry the same updated-at guard before production use. STLoads remains the loadboard of record; task conflict handling only protects Saber TMS task workflow state and does not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Task CSRF protection:

```text
CSRF header:                   x-sabertms-csrf: tasks.v1
Task create route:             POST /api/tasks
Task update route:             PATCH /api/tasks/:id
Task comment route:            POST /api/tasks/:id/comments
Safe reads:                    GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Planned assignment route:      PATCH /api/tasks/:task_id/assignment
Planned priority route:        PATCH /api/tasks/:task_id/priority
Planned due date route:        PATCH /api/tasks/:task_id/due-date
Planned status route:          PATCH /api/tasks/:task_id/status
Planned escalation route:      POST /api/tasks/:task_id/escalations
Planned bulk priority route:   PATCH /api/tasks/bulk/priority
```

Task-owned mutation routes require `x-sabertms-csrf: tasks.v1` before idempotency reservation, concurrency checks, audit writes, or task side effects. Missing, malformed, or mismatched CSRF tokens return the machine-readable `403 task_csrf_required` error. Safe task reads remain CSRF-exempt: list, detail, comments list, and activity reads require authentication, permissions, and company scope but do not require a CSRF header. Dashboard compatibility task actions continue to use `x-sabertms-csrf: dashboard.v1` until the task-owned routes replace them. Planned task assignment, status, priority, due-date, comment deletion, link, escalation, and bulk mutation routes must use the task CSRF token, task idempotency, company scope, permission checks, audit/activity logging, and updated-at concurrency guards. STLoads remains the loadboard of record; task CSRF only protects Saber TMS task workflow mutations and never publishes, withdraws, closes, requeues, or otherwise mutates STLoads board records.

Task permissions policy:

```text
Read permission:                tasks.read, legacy search.read
Create permission:              tasks.create
Update permission:              tasks.update
Assign permission:              tasks.assign
Comment permission:             tasks.comment
Escalate permission:            tasks.escalate
Notification permission:        tasks.notifications
Admin permission:               tasks.admin, legacy search.admin
Export permission:              tasks.export, legacy search.export
Bulk permission:                tasks.bulk plus the specific action permission
Read routes:                    GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity, GET /api/tasks/notification-preferences
Create route:                   POST /api/tasks
Update route:                   PATCH /api/tasks/:id, PUT /api/tasks/notification-preferences
Comment route:                  POST /api/tasks/:id/comments
Compatibility assign route:     POST /api/dashboard/actions/assign
Compatibility status route:     POST /api/dashboard/actions/status
Compatibility bulk route:       POST /api/dashboard/bulk
Compatibility export route:     GET /api/dashboard/export?section=tasks
Planned assignment route:       PATCH /api/tasks/:task_id/assignment
Planned priority route:         PATCH /api/tasks/:task_id/priority
Planned due date route:         PATCH /api/tasks/:task_id/due-date
Planned status route:           PATCH /api/tasks/:task_id/status
Planned escalation route:       POST /api/tasks/:task_id/escalations
Planned bulk priority route:    PATCH /api/tasks/bulk/priority
Planned task export route:      GET /api/tasks/export
```

Task-owned backend routes require the matching task permission before CSRF, rate-limit, idempotency, concurrency, audit, or task database side effects. `tasks.admin` and legacy `search.admin` satisfy every task permission. `search.read` remains a compatibility alias for task reads only, and `search.export` remains a compatibility alias for task export only; legacy read permission no longer permits task comments or task mutations. `PATCH /api/tasks/:id` requires `tasks.update`, and assignment changes on that route additionally require `tasks.assign`. `POST /api/tasks/:id/comments` requires `tasks.comment`. `GET /api/tasks/notification-preferences` and `PUT /api/tasks/notification-preferences` require `tasks.notifications` because notification settings are user-specific operational controls filtered by company policy. Planned task-owned assignment, status, priority, due-date, escalation, export, and bulk routes must enforce the same policy before replacing dashboard compatibility routes; bulk mutations require `tasks.bulk` plus the specific action permission such as `tasks.assign` or `tasks.update`. The `/tasks` UI disables command, row, inspector, and bulk controls with terse reason text when the matching task permission is missing. STLoads remains the loadboard of record; task permissions authorize Saber TMS workflow state only and never grant implicit STLoads board mutation rights.

Tasks role matrix:

```text
Role matrix document:           docs/tasks-role-matrix.md
Route impact:                   No new backend route
STLoads impact:                 No new STLoads route and no STLoads mutation
```

The Tasks role matrix records the production role/action contract for dispatcher, supervisor, accounting, compliance, read_only, and admin users. It maps read, create, assign, reassign, update, complete, cancel, reopen, escalate, comment, export, archive, manage templates, manage rules, and manage queues to the backend task permission tokens already enforced by task routes and mirrored by `/tasks` UI controls. This is governance documentation only and does not add a new route. STLoads remains the loadboard of record; task role governance never creates, publishes, withdraws, closes, requeues, books, chats, or mutates STLoads board records.

Tasks performance targets:

```text
Performance target document:    docs/tasks-performance-targets.md
Route impact:                   No new backend route
STLoads impact:                 No new STLoads route and no STLoads mutation
Covered read routes:            GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity, GET /api/tasks/calendar, GET /api/tasks/service-level-widgets
Covered mutation routes:        POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments, POST /api/tasks/bulk/review
Covered export route:           GET /api/dashboard/export?section=tasks
```

Tasks performance targets define maximum acceptable list load time, filter response time, sort response time, mutation latency, inspector hydration time, and export generation time for the `/tasks` workspace and task API routes. The document records the tested maximum queue size and task volume, load-test scenarios for common task views and high-volume queues, evidence fields, and the production readiness gate that blocks release when targets are not met. This is governance documentation only and does not add a backend route. STLoads remains the loadboard of record; task performance testing may include STLoads-origin issue references but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks webhook and event publishing:

```text
Event contract document:        docs/tasks-webhook-event-publishing.md
Route impact:                   No new inbound webhook route
STLoads impact:                 No new STLoads route and no STLoads mutation
Event evidence read route:      GET /api/tasks/:id/activity
Event producer routes:          POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments, POST /api/tasks/:id/escalations, POST /api/tasks/:id/handoffs, POST /api/tasks/bulk/review, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
```

Tasks webhook and event publishing emits outbound integration events for task.created, task.assigned, task.updated, task.commented, task.escalated, task.completed, task.canceled, task.reopened, task.archived, task.merged, and task.deleted where supported by the underlying workflow. Events use tenant-safe `tasks.v1` payloads with stable `event_id`, `event_type`, `company_name`, `task_id`, `occurred_at`, route, operation, correlation id, and idempotency metadata. Delivery must support retry, dead-letter handling, idempotent consumers, redacted payloads, and duplicate suppression without rolling back committed task mutations after an outbound delivery failure. This adds no inbound webhook route. STLoads remains the loadboard of record; task event publishing may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks legacy migration and import path:

```text
Migration/import document:      docs/tasks-legacy-migration-import.md
Route impact:                   No new backend route
STLoads impact:                 No new STLoads route and no STLoads mutation
Validation route:               POST /api/tasks/import/validate
Approved creation route:        POST /api/tasks
Verification routes:            GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity, GET /api/dashboard/tasks
```

Tasks legacy migration and import path defines accepted source formats for open work items from legacy systems, including CSV, JSON Lines, XLSX, and legacy API export payloads. It maps legacy status, priority, owner, queue, due date, comments, and related entity fields into Saber TMS task records only after validation-only dry runs return row-level errors and `created_count: 0` through `POST /api/tasks/import/validate`. Production import execution must use a separately approved creation workflow, preserve `migration_run_id` audit evidence, prevent unsafe partial imports, and document rollback or correction procedures before release. This adds no backend route. STLoads remains the loadboard of record; legacy task import may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks deletion policy:

```text
Policy document:                docs/tasks-deletion-policy.md
Route impact:                   No new backend route
STLoads impact:                 No new STLoads route and no STLoads mutation
Normal removal routes:          PATCH /api/tasks/:id, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Archive review route:           GET /api/tasks?archive_scope={active|archived|all}
Evidence routes:                GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity, GET /api/dashboard/export?section=tasks
Hard-delete route:              No DELETE /api/tasks/:id
```

Tasks deletion policy states that normal operational removal must prefer cancel or archive workflows. No normal operator route may hard-delete a task. Hard deletion is restricted to authorized administrative or compliance workflows after retention, legal hold, regulatory retention hold, dispute, claim, billing, document, insurance, settlement, and STLoads reconciliation checks pass. Every delete, cancel, and archive action must be audited with operations such as `task_cancel`, `task_archive`, `task_unarchive`, `task_delete_approved_cleanup`, or `task_delete_rejected`. This adds no backend route. STLoads remains the loadboard of record; task deletion policy governs local Saber TMS task workflow records and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks supervisor review queue:

```text
Review queue document:          docs/tasks-supervisor-review-queue.md
Route impact:                   No new backend route
STLoads impact:                 No new STLoads route and no STLoads mutation
Review queue route:             GET /api/tasks?view=supervisor_review
Review filter routes:           GET /api/tasks?priority=critical&status=blocked, GET /api/tasks?escalation=escalated
Review detail route:            GET /api/tasks/:id
Review activity route:          GET /api/tasks/:id/activity
Escalation routes:              GET /api/tasks/:id/escalations, POST /api/tasks/:id/escalations
Merge/link routes:              GET /api/tasks/:id/links, POST /api/tasks/:id/links, POST /api/tasks/:id/merge
Mutation routes:                PATCH /api/tasks/:id, POST /api/dashboard/actions/status, POST /api/dashboard/bulk
Export route:                   GET /api/dashboard/export?section=tasks
```

Tasks supervisor review queue uses existing task routes to surface manager review, escalation approval, merge approval, blocked critical workflow review, and failed automation review. Supervisor actions are restricted by role and task permissions such as `tasks.escalate`, `tasks.assign`, `tasks.update`, `tasks.archive`, `tasks.export`, and `tasks.admin`. Review decisions must track review outcome, reviewer, timestamp, reason, route, operation, before/after state, and related entity context, then link results back to `GET /api/tasks/:id/activity` through durable activity or auditable route evidence. This adds no backend route. STLoads remains the loadboard of record; supervisor review governs local Saber TMS task workflow and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks data quality checks:

```text
Data quality document:          docs/tasks-data-quality-checks.md
Route impact:                   No new backend route
STLoads impact:                 No new STLoads route and no STLoads mutation
Quality view route:             GET /api/tasks?view=data_quality
Quality filter route:           GET /api/tasks?queue={queue}&quality={rule}
Correction route:               PATCH /api/tasks/:id
Evidence route:                 GET /api/tasks/:id/activity
Export route:                   GET /api/dashboard/export?section=tasks
Admin health route:             GET /api/dashboard/health
```

Tasks data quality checks detect missing owner or queue, impossible due dates, orphaned related entities, invalid source records, invalid status values, and stale unresolved blockers. Findings are reported by company and queue through existing task list/report views, corrected through authorized task update/assignment/escalation/archive workflows, and linked back to task activity or audit evidence. Scheduled checks must run company-scoped, emit stable rule codes such as `task_data_quality_missing_owner_queue`, `task_data_quality_impossible_due_date`, `task_data_quality_orphaned_related_entity`, `task_data_quality_invalid_source_record`, `task_data_quality_invalid_status`, and `task_data_quality_stale_unresolved_blocker`, and include tests for each quality rule. This adds no backend route. STLoads remains the loadboard of record; task data quality checks may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks automation guardrails:

```text
Automation guardrail document:  docs/tasks-automation-guardrails.md
Route impact:                   No new backend route
STLoads impact:                 No new STLoads route and no STLoads mutation
Automation read routes:         GET /api/tasks, GET /api/tasks/:id/activity
Automation mutation routes:     POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments, POST /api/tasks/:id/escalations
Automation export route:        GET /api/dashboard/export?section=tasks
```

Tasks automation guardrails require source links, confidence indicators, and audit records for automated task creation, automated task updates, automated summaries, and automated recommendations. Human override is required before automation-created recommendations become operator workflow mutations unless an explicit approved policy allows otherwise. Automation may not complete, delete, export, or escalate tasks without explicit policy. Failures and rejected recommendations write sanitized audit evidence. This adds no backend route. STLoads remains the loadboard of record; task automation guardrails govern local Saber TMS task workflow and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks disaster recovery validation:

```text
Disaster recovery document:    docs/tasks-disaster-recovery-validation.md
Route impact:                  No new backend route
STLoads impact:                No new STLoads route and no STLoads mutation
Session route:                 GET /api/auth/session
Task recovery read routes:     GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Task recovery write routes:    POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments, POST /api/tasks/:id/escalations
Export route:                  GET /api/dashboard/export?section=tasks
Health route:                  GET /api/dashboard/health
```

Tasks disaster recovery validation verifies restored tasks, comments, attachments, notifications, audit logs, templates, recurrence schedules, and queue settings after database restore, Code Engine rollback, or recovery drill. It requires recovery time target and recovery point target approval, restore validation before production readiness signoff, disaster recovery procedure and evidence, tenant isolation checks, route evidence, and recovery gaps with owner and disposition. This adds no backend route. STLoads remains the loadboard of record; task disaster recovery validation may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks dependency map:

```text
Dependency map document:       docs/tasks-dependency-map.md
Route impact:                  No new backend route
STLoads impact:                No new STLoads route and no STLoads mutation
Auth dependency route:         GET /api/auth/session
Task dependency routes:        GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/activity
Loads dependency routes:       GET /api/loadboard/loads, GET /api/loadboard/loads/:id
Documents dependency route:    GET /api/documents
Tracking dependency route:     GET /api/tracking
Accounting dependency route:   GET /api/accounting
Health route:                  GET /api/dashboard/health
```

Tasks dependency map records dependencies on Loads, Documents, Tracking, Accounting, Loadboards, auth, notifications, database migrations, and external integrations. It requires dependency labels visible in the implementation tracker, identifies which dependencies are a v1 release blocker, and requires dependency review when route contract change or workflow ownership change occurs. This adds no backend route. STLoads remains the loadboard of record; task dependency mapping governs local Saber TMS readiness and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks v1 cut line:

```text
V1 cut-line document:          docs/tasks-v1-cut-line.md
Route impact:                  No new backend route
STLoads impact:                No new STLoads route and no STLoads mutation
Dashboard task route:          GET /api/dashboard/tasks
Task v1 read routes:           GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Task v1 mutation routes:       POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments
Task v1 export route:          GET /api/dashboard/export?section=tasks
Task v1 import route:          POST /api/tasks/import/validate
Health route:                  GET /api/dashboard/health
```

Tasks v1 cut line separates required production scope from later enterprise hardening. Every Tasks tab item must be marked `scope: v1`, `scope: v1 blocker`, `scope: hardening`, or `scope: later`, with the cut line visible during implementation and release planning. Moving a blocker out of v1 requires explicit business owner approval, engineering owner approval, and release owner approval tied to route contract, workflow ownership, accepted risk, and compensating controls. This adds no backend route. STLoads remains the loadboard of record; the Tasks v1 cut line must keep loadboard-of-record separation visible and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks operator acceptance script:

```text
Acceptance script document:    docs/tasks-operator-acceptance-script.md
Route impact:                  No new backend route
STLoads impact:                No new STLoads route and no STLoads mutation
Session route:                 GET /api/auth/session
Task workspace routes:         GET /api/dashboard/tasks, GET /api/tasks
Task detail route:             GET /api/tasks/:id
Task mutation routes:          POST /api/tasks, PATCH /api/tasks/:id
Task comment routes:           GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task evidence route:           GET /api/tasks/:id/activity
Task escalation route:         POST /api/tasks/:id/escalations
Bulk compatibility route:      POST /api/dashboard/bulk
Export route:                  GET /api/dashboard/export?section=tasks
```

Tasks operator acceptance script walks dispatcher and supervisor users through create task, assign, comment, escalate, complete, reopen, bulk update, export, and audit verification. Each step records expected result, actual result, route evidence, visual contract impact, and pass/fail decision. Dispatcher acceptance, supervisor acceptance, and business owner signoff are required before production release. This adds no backend route. STLoads remains the loadboard of record; acceptance validates local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks negative test script:

```text
Negative test document:        docs/tasks-negative-test-script.md
Route impact:                  No new backend route
STLoads impact:                No new STLoads route and no STLoads mutation
Session route:                 GET /api/auth/session
Task read routes:              GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Task mutation routes:          POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments, POST /api/tasks/:id/escalations
Bulk compatibility route:      POST /api/dashboard/bulk
Export route:                  GET /api/dashboard/export?section=tasks
```

Tasks negative test script verifies cross-company access fails, unauthorized actions fail, stale writes fail, duplicate active task creation is blocked, and exports redact restricted fields. Expected results include tenant-safe HTTP 401, HTTP 403, HTTP 404, and HTTP 409 responses with stable machine codes such as `task_permission_denied`, `stale_task_update_conflict`, and `duplicate_active_task`. This adds no backend route. STLoads remains the loadboard of record; negative tests validate local Saber TMS task safety and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Tasks post-deploy monitoring checklist:

```text
Post-deploy checklist:         docs/tasks-post-deploy-monitoring-checklist.md
Route impact:                  No new backend route
STLoads impact:                No new STLoads route and no STLoads mutation
Session route:                 GET /api/auth/session
Task monitoring read routes:   GET /api/dashboard/tasks, GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Task monitoring mutations:     PATCH /api/tasks/:id, POST /api/tasks/:id/comments, POST /api/tasks/:id/escalations
Bulk compatibility route:      POST /api/dashboard/bulk
Export route:                  GET /api/dashboard/export?section=tasks
Health route:                  GET /api/dashboard/health
```

Tasks post-deploy monitoring checklist observes task route error rates, query latency, mutation failures, queue backlog, overdue spikes, notification failures, and export failures after release. It defines first-hour review window and first-day review window checks, assigns owners for monitoring response, and requires post-deploy findings in release documentation with owner, severity, mitigation, and follow-up. This adds no backend route. STLoads remains the loadboard of record; monitoring validates local Saber TMS task workflow health and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Task rate limiting:

```text
Read bucket:                    GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Write bucket:                   POST /api/tasks, PATCH /api/tasks/:id
Comment bucket:                 POST /api/tasks/:id/comments
Export bucket:                  GET /api/tasks/export (planned)
Bulk bucket:                    PATCH /api/tasks/bulk/priority (planned)
Escalation bucket:              POST /api/tasks/:task_id/escalations (planned)
```

Task rate limiting runs after authentication and company-scope validation, after CSRF checks on unsafe task mutations, and before task idempotency reservation or task database work. Current route-owned task reads use the `read` bucket; create/update mutations use the `write` bucket; comment creation uses the `comment` bucket. Planned task-owned export, bulk, and escalation routes must use their separate `export`, `bulk`, and `escalation` buckets while preserving permissions, CSRF where unsafe, idempotency where retryable, company scope, audit/activity logging, and updated-at concurrency guards. Each bucket enforces both user and company limits. Limited requests return HTTP 429 with `{ "error": "rate_limited", "message": "Try again shortly", "retryable": true }` plus `correlation_id` and `x-correlation-id` when supplied. Rate-limit denials write sanitized audit events with route `task_rate_limit`, operation `rate_limited`, scope `tasks`, source `saber_tms`, success `false`, and the bucket tier when a database is configured. STLoads remains the loadboard of record; task throttling only protects Saber TMS task workflow routes and never publishes, withdraws, closes, requeues, or otherwise mutates STLoads board records.

Task database indexes:

```text
Migration:                     0035_task_query_indexes.sql
Migration:                     0051_task_saved_view_indexes.sql
Query plan notes:              docs/tasks-query-plans.md
Rollback notes:                docs/migration-rollbacks/0035_task_query_indexes.sql
Rollback notes:                docs/migration-rollbacks/0051_task_saved_view_indexes.sql
Indexed read routes:           GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Indexed write routes:          POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments
Company/status index:          tasks_query_company_status_updated_idx
Company/priority index:        tasks_query_company_priority_updated_idx
Company/owner index:           tasks_query_company_owner_updated_idx
Company/queue index:           tasks_query_company_queue_updated_idx
Company/due index:             tasks_query_company_due_updated_idx
Company/type index:            tasks_query_company_type_updated_idx
Company/related index:         tasks_query_company_related_updated_idx
Company/source-ref index:      tasks_query_company_source_ref_updated_idx
Company/updated index:         tasks_query_company_updated_idx
Partial open index:            tasks_query_open_idx
Partial overdue index:         tasks_query_overdue_idx
Partial unassigned index:      tasks_query_unassigned_idx
Partial escalated index:       tasks_query_escalated_idx
SLA overdue index:             tasks_query_sla_overdue_idx
SLA stale index:               tasks_query_sla_stale_idx
Saved my-open index:           tasks_query_saved_view_my_open_idx
Saved STLoads issues index:    tasks_query_saved_view_stloads_issues_idx
```

Task database indexes are company-prefixed and idempotent to preserve tenant-safe task route plans. `GET /api/tasks` uses the dedicated task index family for status, priority, owner, queue, due date, type, related entity, SLA/due windows, escalation, source reference, updated ordering, and stable pagination. SLA views use `tasks_query_sla_overdue_idx` and `tasks_query_sla_stale_idx`; common saved views use `tasks_query_saved_view_my_open_idx` and `tasks_query_saved_view_stloads_issues_idx` from `0051_task_saved_view_indexes.sql`. `GET /api/tasks/:id` and `GET /api/tasks/:id/activity` continue to use task id plus company scope; `GET /api/tasks/:id/comments` keeps using the task comments company/task/created index from `0034_task_comments.sql`. Task writes maintain the same index set after `POST /api/tasks`, `PATCH /api/tasks/:id`, and `POST /api/tasks/:id/comments`; query-plan checks in `docs/tasks-query-plans.md` must be reviewed when large task volumes or write latency regress. These migrations add no HTTP route. STLoads remains the loadboard of record; task indexes only accelerate Saber TMS task workflow rows and never query, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.

Tasks archival policy:

```text
Task list route:        GET /api/tasks?archive_scope={active|archived|all}
Task detail route:      GET /api/tasks/:id
Task comments route:    GET /api/tasks/:id/comments
Task activity route:    GET /api/tasks/:id/activity
Dashboard list route:   GET /api/dashboard/tasks
Dashboard export route: GET /api/dashboard/export?section=tasks
Archival document:      docs/tasks-archival-policy.md
```

Tasks archival policy treats `completed`, `cancelled`, `closed`, and `done` task rows as archived for active operational views. `GET /api/tasks` defaults to `archive_scope=active`, excluding archived tasks unless the caller requests `archive_scope=archived` or `archive_scope=all`; archived/all scopes require archive permission and invalid values return `invalid_task_archive_scope`. Archived tasks remain searchable for authorized users through list, detail, comments, activity, and export routes, and archival never removes mutation audit rows, task comments, escalation history, related entity links, or notification evidence. This adds no backend mutation route. STLoads remains the loadboard of record; task archival changes local Saber TMS task visibility only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks retention policy:

```text
Policy doc:                    docs/tasks-retention-policy.md
Task record routes:            GET /api/tasks, GET /api/tasks/:id, POST /api/tasks, PATCH /api/tasks/:id
Task comment routes:           GET /api/tasks/:id/comments, POST /api/tasks/:id/comments
Task activity route:           GET /api/tasks/:id/activity
Task attachment routes:        GET /api/tasks/:id/attachments, POST /api/tasks/:id/attachments, GET /api/tasks/:id/attachments/:attachment_id/download, DELETE /api/tasks/:id/attachments/:attachment_id
Task notification routes:      GET /api/tasks/notifications, PATCH /api/tasks/notifications/:id/read, PATCH /api/tasks/notifications/:id/unread, POST /api/tasks/notifications/run-due
Task export route:             GET /api/dashboard/export?section=tasks
Compatibility assign route:    POST /api/dashboard/actions/assign
Compatibility status route:    POST /api/dashboard/actions/status
Compatibility bulk route:      POST /api/dashboard/bulk
Planned task export route:     GET /api/tasks/export
Data classes:                  tasks, task_comments, task_attachments, task_notifications, activity events, search_audit_log export/audit rows
```

Tasks retention policy is documented in `docs/tasks-retention-policy.md`. Retention classes cover task records in `tasks`, task comments in `task_comments`, task attachments in `task_attachments`, task notifications in `task_notifications`, future durable activity events, task export metadata, and task-scoped audit rows in `search_audit_log`. Cleanup is owned by a scheduled cleanup task outside request handling and must honor company and compliance requirements, legal hold, regulatory retention hold, related load/document/accounting/customer/carrier holds, open claims, billing disputes, customer disputes, insurance review, carrier settlement, document issues, and STLoads reconciliation. Held task data must not be deleted, anonymized, or detached from related records until the hold is released and audited. Prevent unauthorized hard deletion: normal task routes must not hard-delete retained task records, comments, attachments, notifications, audit rows, or export evidence outside an approved cleanup plan. Current route impact covers `GET /api/tasks`, `GET /api/tasks/:id`, `POST /api/tasks`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/comments`, `POST /api/tasks/:id/comments`, `GET /api/tasks/:id/activity`, `GET /api/tasks/:id/attachments`, `DELETE /api/tasks/:id/attachments/:attachment_id`, `GET /api/tasks/notifications`, `GET /api/dashboard/export?section=tasks`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, and `POST /api/dashboard/bulk`. This adds no backend route. STLoads remains the loadboard of record; task retention governs Saber TMS workflow evidence and never publishes, withdraws, closes, requeues, or otherwise mutates STLoads board records.

Tasks sensitive data redaction:

```text
Policy doc:                    docs/tasks-redaction-policy.md
Task read routes:              GET /api/tasks, GET /api/tasks/:id, GET /api/tasks/:id/comments, GET /api/tasks/:id/activity
Task mutation routes:          POST /api/tasks, PATCH /api/tasks/:id, POST /api/tasks/:id/comments
Task export route:             GET /api/dashboard/export?section=tasks
Compatibility assign route:    POST /api/dashboard/actions/assign
Compatibility status route:    POST /api/dashboard/actions/status
Compatibility bulk route:      POST /api/dashboard/bulk
Protected classes:             credentials, restricted notes, contact data, financial data, sensitive related entity fields
Audit sink:                    search_audit_log
Comment store:                 task_comments
```

Tasks sensitive data redaction is documented in `docs/tasks-redaction-policy.md`. Backend task audit filters and logs redact credentials, restricted notes, contact data, financial data, and sensitive related entity fields before persistence to `search_audit_log`. Current coverage includes `POST /api/tasks`, `PATCH /api/tasks/:id`, `POST /api/tasks/:id/comments`, `GET /api/dashboard/export?section=tasks`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, and `POST /api/dashboard/bulk`. Task read and inspector surfaces must keep unauthorized responses terse and must not expose SQL, stack traces, raw provider payloads, credentials, contact details, financial values, restricted notes, comment bodies, or sensitive related entity values through `GET /api/tasks`, `GET /api/tasks/:id`, `GET /api/tasks/:id/comments`, or `GET /api/tasks/:id/activity`. Task exports remain allowlist-based and exclude restricted task fields unless a future accounting/admin export route defines an explicit allowlist. This adds no backend route. STLoads remains the loadboard of record; redaction protects Saber TMS task workflow evidence and never publishes, withdraws, closes, requeues, or otherwise mutates STLoads board records.

Tasks lifecycle state machine:

```text
Browser route:          /tasks?selected_id={task_id}&inspector=open
Status action route:    POST /api/dashboard/actions/status
Bulk status route:      POST /api/dashboard/bulk
Task status route:      PATCH /api/tasks/:task_id/status (planned)
Task activity route:    GET /api/tasks/:task_id/activity (planned)
```

Task lifecycle statuses are `open`, `in_progress`, `blocked`, `completed`, and `cancelled`. The `/tasks` inspector derives legal next actions from the state machine instead of showing unsafe status actions: open and in-progress tasks may complete or cancel, blocked tasks must move back to open/in-progress before completion, and completed/cancelled tasks may only reopen. Existing dashboard status routes validate task target statuses, reject unknown task status values with `invalid_task_status`, and check the current task status before writing single or bulk task status changes. Invalid lifecycle transitions do not update task rows and must be surfaced as failed status changes rather than silently mutating workflow state. Task-owned status routes must preserve the same permission, company-scope, CSRF, idempotency, audit/activity, and current-state validation behavior before replacing the dashboard compatibility route. STLoads remains the loadboard of record; task status changes represent Saber TMS operator workflow only and must not mutate STLoads board lifecycle state.

Tasks lifecycle state machine tests:

```text
Task create route:       POST /api/tasks
Task update route:       PATCH /api/tasks/:id
Task escalation route:   POST /api/tasks/:id/escalations
Dashboard status route:  POST /api/dashboard/actions/status
Dashboard bulk route:    POST /api/dashboard/bulk
Lifecycle test document: docs/tasks-lifecycle-state-machine-tests.md
```

Tasks lifecycle state machine tests cover create, assign, start, pause, complete, cancel, reopen, escalate, and close transitions through the backend helper `task_lifecycle_transition_is_valid`. The contract verifies invalid transitions such as blocked-to-completed and completed-to-cancelled, maps restricted actions to `TaskPermission::Create`, `TaskPermission::Assign`, `TaskPermission::Update`, or `TaskPermission::Escalate`, and pins audit operation names including `task_create`, `task_update`, and `task_escalation_created`. Existing dashboard compatibility status and bulk routes remain documented until task-owned status routes replace them. STLoads remains the loadboard of record; lifecycle tests guard Saber TMS task workflow state only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

Tasks type taxonomy:

```text
Browser route:       /tasks?type={task_type}
Data route:          GET /api/dashboard/tasks?type={task_type}
Export route:        GET /api/dashboard/export?section=tasks&type={task_type}
Task detail route:   GET /api/tasks/:id
Migration:           0033_task_type_taxonomy.sql
```

Task types are stable operator workflow tokens: `load_follow_up`, `carrier_call`, `customer_update`, `tracking_check`, `document_request`, `billing_review`, `rate_confirmation`, `stloads_sync_issue`, `exception_resolution`, `claim_osd_follow_up`, and `internal_admin`. The dashboard task list and export routes normalize `type` query aliases such as `load follow-up`, `claim/OS&D follow-up`, and `STLoads sync issue`; unknown values return `invalid_task_type`. `GET /api/dashboard/tasks` returns `task_type` for each task and falls back to deterministic type classification from task source, title, and related entity when older rows were created before the migration. `GET /api/tasks/:id` includes `task_type` in the task detail response and rejects restricted task types with `task_type_forbidden` when the operator lacks the required permission. Type-specific filters and detail reads are permission-gated: document requests require `search.documents` or admin, billing review and claim/OS&D follow-up require `search.accounting` or admin, STLoads sync issue, exception resolution, and rate confirmation require `search.loads` or admin, and internal admin tasks require admin. STLoads remains the loadboard of record; `stloads_sync_issue` is a Saber TMS follow-up task type and does not mutate STLoads board state.

Tasks priority rules:

```text
Browser route:       /tasks?priority={priority}&sort={priority_desc|priority_asc}
Data route:          GET /api/dashboard/tasks?priority={priority}&sort={priority_desc|priority_asc}
Export route:        GET /api/dashboard/export?section=tasks&priority={priority}&sort={priority_desc|priority_asc}
Bulk priority route: POST /api/dashboard/bulk
Task priority route: PATCH /api/tasks/:task_id/priority (planned)
Bulk task route:     PATCH /api/tasks/bulk/priority (planned)
```

Task priority values are `critical`, `high`, `normal`, and `low`. The `/tasks` route keeps priority filter and priority sort state in the URL and forwards it to `GET /api/dashboard/tasks` and the task export route. The dashboard task list and export routes normalize aliases such as `urgent`, `P1`, and `medium`; unknown priority values return `invalid_task_priority`. Priority sort rank is critical, high, normal, low, with stable task due date, updated time, and id tie breakers. The `/tasks` table marks high or critical unassigned tasks with a compact left-edge priority indicator without changing the dense table contract. `POST /api/dashboard/bulk` now accepts `action=priority`, `record_kind=task`, selected task ids, and a normalized priority; it is company-scoped, permission-gated through the dashboard bulk action policy, CSRF-protected with `dashboard.v1`, idempotency-key protected, rate-limited in the dashboard bulk bucket, and audited through `dashboard_bulk_audit_filters` with the target priority. Planned task-owned priority routes must preserve the same validation, company scope, permission, CSRF, idempotency, rate-limit, and audit semantics before replacing the dashboard compatibility route. STLoads remains the loadboard of record; task priority is Saber TMS operator workflow state and does not mutate STLoads board state.

Tasks due date rules:

```text
Browser route:       /tasks?due={due_filter}&sla={sla_filter}&sort={due_asc|due_desc|sla_asc|sla_desc}
Data route:          GET /api/dashboard/tasks?due={due_filter}&sla={sla_filter}&sort={sort_key}
Export route:        GET /api/dashboard/export?section=tasks&due={due_filter}&sla={sla_filter}&sort={sort_key}
Task due date route: PATCH /api/tasks/:task_id/due-date (planned)
Bulk due date route: PATCH /api/tasks/bulk/due-date (planned)
```

Task due filters are `overdue`, `due_soon`, `today`, `tomorrow`, `this_week`, and `no_due_date`; aliases such as `due-soon`, `due today`, and `none` normalize before SQL execution, and unknown values return `invalid_task_due_filter`. Due timestamps must be RFC3339 values with an explicit timezone offset; offset values are converted to UTC for storage/query comparison, while the `/tasks` table preserves non-UTC offsets in compact due labels. Boundary rules are deterministic: closed tasks report `closed`, missing due dates report `no_due_date`, due timestamps before `now()` are `overdue`, due timestamps from exactly `now()` through `now() + 24 hours` are `due_soon`, and later timestamps are `open`. `today`, `tomorrow`, and `this_week` windows are evaluated by the dashboard database clock until company SLA calendars are implemented. STLoads remains the loadboard of record; due dates are Saber TMS task workflow state and do not mutate STLoads board state.

Tasks unassigned queue workflow:

```text
Browser route:       /tasks?view=unassigned&queue={queue}&priority={priority}
Data route:          GET /api/dashboard/tasks?view=unassigned&queue={queue}&priority={priority}
Alias data route:    GET /api/dashboard/tasks?view=unassigned_queue&queue={queue}
Export route:        GET /api/dashboard/export?section=tasks&view=unassigned&queue={queue}&priority={priority}
Assign action route: POST /api/dashboard/actions/assign
Assignment route:    PATCH /api/tasks/:task_id/assignment (planned)
Assignments route:   GET /api/tasks/:task_id/assignments (planned)
```

The unassigned queue workflow uses the existing company-scoped dashboard task list as the source of record for `/tasks`: `view=unassigned` and the alias `view=unassigned_queue` both filter to tasks where `assigned_user_id is null`, and optional `queue`, `priority`, `source`, `type`, `due`, `sla`, and related-entity filters stay on the same route. The `/tasks` table surfaces an unassigned count and high-priority unassigned count in the live queue header, marks unassigned rows with a restrained dense-table class, and keeps high or critical unassigned work visibly distinct without changing column shape. The assignment inspector records queue ownership as `Unassigned` until an authorized assignment occurs. Assignment from the queue remains permission-gated through the existing dashboard assign action route and the planned task-owned assignment route; both must remain company-scoped, CSRF-protected, idempotent where retryable, rate-limited, and audited. STLoads remains the loadboard of record; STLoads-origin unassigned tasks may be assigned inside Saber TMS, but assignment does not mutate STLoads board state.

Tasks stale detection:

```text
Browser route:       /tasks?sla=stale&sort={sla_desc|sla_asc|updated_asc|updated_desc}
Data route:          GET /api/dashboard/tasks?sla=stale&sort={sort_key}
Refresh route:       GET /api/dashboard/tasks?selected_id={task_id}
Export route:        GET /api/dashboard/export?section=tasks&sla=stale&sort={sort_key}
SLA route:           GET /api/tasks/:task_id/sla (planned)
Escalation route:    POST /api/tasks/:task_id/escalations (planned)
```

Stale task detection is computed by the existing dashboard task list route for unresolved tasks after due-state precedence: closed tasks are `closed`, past due tasks are `overdue`, tasks due within 24 hours are `due_soon`, and then stale thresholds apply before `no_due_date` or `open`. Thresholds are 4 hours for `critical` or `high` priority tasks, 6 hours for `stloads_sync_issue` and `tracking_check`, 72 hours for `low` priority tasks, and 24 hours for other tasks. The `/tasks` table marks stale rows with a restrained stale class, the SLA inspector exposes the current stale state from backend data, and stale rows provide a selected-row refresh route plus the planned escalation command when permitted. STLoads remains the loadboard of record; stale detection is Saber TMS operator workflow state and does not mutate STLoads board state.

Tasks blocking indicators:

```text
Browser route:       /tasks?sla=blocked&type={task_type}&related_type={related_type}&related={related}
Data route:          GET /api/dashboard/tasks?sla=blocked&type={task_type}&related_type={related_type}&related={related}
Export route:        GET /api/dashboard/export?section=tasks&sla=blocked&type={task_type}&related_type={related_type}&related={related}
Load readiness:      GET /loads/{load_id}
Document readiness:  GET /documents/{document_id}
Billing readiness:   GET /accounting/invoices/{invoice_id}
STLoads readiness:   GET /load-boards/stloads/{load_id}
SLA route:           GET /api/tasks/:task_id/sla (planned)
Escalation route:    POST /api/tasks/:task_id/escalations (planned)
```

Blocking task indicators use the existing dashboard task list and export routes with `sla=blocked`. The backend marks unresolved `status=blocked` work as blocked when it maps to load close, billing, documents, tracking, or STLoads sync categories by task type, source, related entity, queue, or title. The `/tasks` table keeps the dense column contract and shows the blocker reason in the existing SLA cell, while the inspector SLA section adds compact `Block` and `Ready` rows. Readiness links point to the related entity route that owns the workflow state: load close and tracking route to Loads, document blockers route to Documents, billing blockers route to Accounting invoices, and STLoads sync blockers route to the STLoads loadboard view. STLoads remains the loadboard of record; blocked task indicators and readiness links are Saber TMS operator workflow state and must not mutate STLoads board state.

Tasks alert states:

```text
Browser route:              /tasks?sla={overdue|due_soon|stale|blocked}&selected_id={task_id}&inspector=open
Escalated browser route:    /tasks?escalation=escalated&selected_id={task_id}&inspector=open
Unassigned browser route:   /tasks?view=unassigned&priority={critical|high}&selected_id={task_id}&inspector=open
Data route:                 GET /api/dashboard/tasks?sla={overdue|due_soon|stale|blocked}&priority={priority}&escalation={escalation}
Export route:               GET /api/dashboard/export?section=tasks&sla={sla}&priority={priority}&escalation={escalation}
SLA route:                  GET /api/tasks/:task_id/sla (planned)
Escalation route:           POST /api/tasks/:task_id/escalations (planned)
Readiness route:            GET /{related-workflow-route}
```

Task alert states are derived from the selected backend task row already returned by `GET /api/dashboard/tasks`; no demo alert rows are created. Alert categories are overdue, due soon, high or critical unassigned, stale, escalated, and blocked critical workflow. The `/tasks` table keeps the dense table contract by adding only a restrained row alert state and a compact live alert summary; the inspector Summary section adds one terse `Alert` row with the actionable filter route for the selected task. Blocked alert actions reuse the blocking readiness routes, including `/load-boards/stloads/{load_id}` for STLoads sync blockers. STLoads remains the loadboard of record; task alerts are Saber TMS operator workflow signals and must not mutate STLoads board state.

Tasks stable sorting:

```text
Browser route: /tasks?sort={sort_key}
Data route:    GET /api/dashboard/tasks?sort={sort_key}
Export route:  GET /api/dashboard/export?section=tasks&sort={sort_key}
Storage key:   sabertms.tasks.sort.{user-or-workspace}
```

Task sorting supports priority, due date, status, owner, queue, related entity, source, updated time, and SLA state. `GET /api/dashboard/tasks` and the task export path normalize sort tokens against the whitelist before SQL execution. The query order always ends with `tasks.due_at asc nulls last`, `tasks.updated_at desc`, and `tasks.id asc` as deterministic tie breakers. The `/tasks` browser route stores the selected sort in user-scoped local storage and carries it through task list and CSV export URLs.

Tasks pagination:

```text
Browser route: /tasks?limit={25|50|100}&cursor={offset}
Data route:    GET /api/dashboard/tasks?limit={1-100}&cursor={0-5000}
```

The `/tasks` browser route keeps the task table paged with compact Previous and Next controls and a page-size selector. `limit` defaults to 50 and the visible page-size choices are 25, 50, and 100. Filter, search, and sort changes reset `cursor` so operators do not land on stale pages. `GET /api/dashboard/tasks` already returns `next_cursor` from the dashboard.v1 envelope by fetching one extra row; the frontend now reads that value and preserves current rows while the next page request is in flight. The pagination footer has a stable height so refreshes and page changes do not shift the dense Tasks table layout. This adds no new backend route.

Tasks selection:

```text
Browser route: /tasks?selected_id={task_id}
Data route:    GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
Task route:    /tasks/:task_id
```

The `/tasks` browser route stores the selected visible task id in `selected_id` so row selection survives refresh, pagination, and filter-preserving navigation when the selected task remains in the returned page. Selection is frontend-owned browser state and does not add a backend mutation route or send `selected_id` to `GET /api/dashboard/tasks`; the list route remains the company-scoped read source. After each task list response, the frontend preserves the selected row only when the returned `tasks[]` still contains that id and clears stale selection when the task disappears from the current result set. The dense table supports mouse selection plus ArrowUp and ArrowDown movement through visible rows, marks the selected row with `aria-selected`, and keeps focus/selected styling within the existing compact operator table contract. STLoads remains represented through task source/source-record data and the `stloads_issues` saved view.

Tasks keyboard navigation:

```text
Browser route: /tasks?selected_id={task_id}&inspector=open
Data route:    GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
Task route:    /tasks/:task_id
```

The `/tasks` browser route handles keyboard operations when focus is not inside an editable control: ArrowUp and ArrowDown move the selected visible task, and Enter opens the inspector state for the selected row with `inspector=open`. Escape closes the inspector by removing only the `inspector` query parameter while preserving the selected task, filters, pagination, and saved-view context. Escape remains available from editable controls so an open inspector can be dismissed without taking over text entry. Keyboard state is frontend browser-route state and does not add a backend mutation route or send `selected_id`/`inspector` to `GET /api/dashboard/tasks` or task CSV export. `/tasks/:task_id` remains the stable task detail route for full-page task records. STLoads continues to be surfaced through task source/source-record fields and the `stloads_issues` saved view.

Tasks inspector drawer:

```text
Browser route: /tasks?selected_id={task_id}&inspector=open
Data route:    GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
Task route:    /tasks/:task_id
```

The `/tasks` browser route renders a right-side task inspector drawer from the selected row already returned by `GET /api/dashboard/tasks`. The drawer is frontend-owned route state; it does not add a detail fetch, does not send `selected_id` or `inspector` to the task list route, and does not add a backend mutation route. It shows selected task summary fields, related entity snapshot fields, comments state, activity state, linked document/message state, assignment state, SLA/escalation state, and open-task actions from the selected backend row only. Empty comments, activity, links, and assignment history render as true empty states until dedicated task routes exist; no demo task records or placeholder comments/documents/messages are rendered. If the selected row disappears from the current result page, `/tasks` clears stale selection and the drawer returns to its no-selection state. The drawer is scroll-contained on desktop and stacks responsively on tablet and mobile. STLoads remains the loadboard of record through task `source`, source-record fields, the `stloads_issues` saved view, and related task routes such as `/tasks/:task_id`; no new STLoads route is introduced by the drawer.

Tasks summary inspector section:

```text
Browser route: /tasks?selected_id={task_id}&inspector=open
Data route:    GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
Task route:    /tasks/:task_id
```

The `/tasks` inspector Summary section is hydrated from the selected task row in the current `GET /api/dashboard/tasks` response. It displays terse labels for task id, title, status, priority, owner, queue, due date, related type, source, related entity, and last update. The creator field is shown only when the operator has `search.admin`, matching the table column permission. Missing row values render as `Missing` rather than placeholder records. This adds no backend route and does not call `/api/tasks/:task_id`; `/tasks/:task_id` remains the full task detail browser/API target for later task-detail work. STLoads stays represented through the backend task `source`, source-record fields, related entity value, and `stloads_issues` saved view.

Tasks related entity snapshot:

```text
Browser route: /tasks?selected_id={task_id}&inspector=open
Data route:    GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
Related routes:
  /loads/:load_id
  /customers/:customer_id
  /carriers/:carrier_id
  /documents/:document_id
  /accounting/invoices/:invoice_id
  /load-boards/stloads/:record_id
```

The `/tasks` inspector Related section is a compact read-only snapshot built from the selected row returned by `GET /api/dashboard/tasks`, specifically the backend source-record kind, source-record id, task source, and existing related display label. It does not hydrate or mutate the related entity and does not create placeholder load, customer, carrier, document, invoice, or STLoads issue records. Permitted links are derived from the related kind: load and STLoads records require `search.loads`, documents require `search.documents`, invoices/accounting require `search.accounting`, and customer/carrier records require `search.read`; `search.admin` can see all related routes. Missing related kind or id renders `Missing`, and denied links render `Not permitted`. STLoads remains the loadboard of record; the Tasks UI only links to the broker operator route `/load-boards/stloads/:record_id` for STLoads issue follow-up and does not introduce a new STLoads API call.

Tasks comments:

```text
Browser route: /tasks?selected_id={task_id}&inspector=open
Data route:    GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
List route:    GET /api/tasks/:task_id/comments
Create route:  POST /api/tasks/:task_id/comments
Delete route:  DELETE /api/tasks/:task_id/comments/:comment_id (planned)
```

The `/tasks` inspector Comments section is route-owned by the selected task row already returned by `GET /api/dashboard/tasks`. The list/create routes are mounted in the backend, company-scoped, auth-gated, and backed by `task_comments` from migration `0034_task_comments.sql`; the list route returns durable `comments[]` rows ordered by backend time and stable id, while the create route validates the task/body and returns the inserted comment record. It does not render demo comments, seeded placeholder comments, or STLoads stand-in records. Comment rows show author, timestamp, redacted body, and a permissioned delete route. Comment create is permission-gated to readable task operators with `tasks.comment`, `tasks.admin`, `search.admin`, or legacy `search.read`; comment delete is admin-only until a narrower task-comment permission exists. Create mutations write audit records with actor, company, route, task id, comment id, correlation id, and redacted body values. Sensitive bodies, credentials, bearer tokens, session values, cookies, and secrets are redacted before display or audit. STLoads remains the loadboard of record; task comments are Saber TMS operator notes tied to the Saber task record and must not mutate STLoads board state.

Tasks activity timeline:

```text
Browser route:  /tasks?selected_id={task_id}&inspector=open
Data route:     GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
Activity route: GET /api/tasks/:task_id/activity
Dashboard feed: GET /api/dashboard/activity
```

The `/tasks` inspector Activity section is route-owned by the selected task row already returned by `GET /api/dashboard/tasks`. The task activity route is mounted in the backend, company-scoped, and auth-gated; until durable task activity storage is implemented, it returns a true empty `activity[]` collection and does not render demo activity, placeholder timeline rows, or STLoads stand-in events. Future activity rows are displayed from backend timestamps newest first and normalize event kinds for task creation, assignment, status change, priority change, due date change, comment activity, escalation, related entity linking, and completion. Rows show event, timestamp, actor, source, and redacted detail when supplied by the backend. Sensitive details, credentials, bearer tokens, session values, cookies, and secrets are redacted before display. The timeline is a recorded-facts surface, not a command source; task mutations, comment changes, assignment changes, status changes, and completion flows must write audit/activity records server-side with actor, company, route, task id, related entity, correlation id, source, backend timestamp, and redacted before/after values. STLoads remains the loadboard of record; STLoads-origin task activity may be referenced as source metadata but must not be invented locally or used to mutate STLoads board state.

Tasks linked documents and messages:

```text
Browser route:       /tasks?selected_id={task_id}&inspector=open
Data route:          GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
Documents route:     GET /api/tasks/:task_id/documents (planned)
Messages route:      GET /api/tasks/:task_id/messages (planned)
Link mutation route: POST /api/tasks/:task_id/links (planned)
Activity route:      GET /api/tasks/:task_id/activity (planned)
Document route:      /documents/:document_id
Message route:       /messages/:message_id
```

The `/tasks` inspector Links section is route-owned by the selected task row already returned by `GET /api/dashboard/tasks`. Until dedicated task document/message routes are implemented, it renders a true `No documents or messages` state plus the planned documents, messages, and link mutation routes; it does not render demo documents, placeholder messages, seeded attachments, or STLoads stand-in records. Future linked rows may show document and message kind, title, permissioned route, redacted body/preview, and the task activity route that must record link changes. Document and message visibility is permission-gated through document/message visibility (`search.documents` or admin until narrower task-link permissions exist). Restricted documents, message bodies, credentials, bearer tokens, session values, cookies, and secrets are redacted before display. Link mutations must be company-scoped, permission-gated, idempotent where retryable, and must write task activity/audit records with actor, company, route, task id, linked record kind/id, correlation id, backend timestamp, and redacted before/after values. STLoads remains the loadboard of record; task links can reference Saber documents/messages related to STLoads workflows but must not mutate STLoads board state.

Tasks assignment history:

```text
Browser route:      /tasks?selected_id={task_id}&inspector=open
Data route:         GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
History route:      GET /api/tasks/:task_id/assignments (planned)
Reassignment route: PATCH /api/tasks/:task_id/assignment (planned)
Activity route:     GET /api/tasks/:task_id/activity (planned)
Dashboard assign:   POST /api/dashboard/actions/assign
```

The `/tasks` inspector Assignment section is route-owned by the selected task row already returned by `GET /api/dashboard/tasks`. It always shows the current owner and queue from the selected backend row. Until the dedicated assignment history route is implemented, it renders a true `No history` state plus the planned history and reassignment routes; it does not render demo assignment rows or inferred placeholder history. Future history rows show owner and queue changes, actor, backend timestamp, redacted reason, and the task activity route that records assignment changes. Reassignment is admin-gated until a narrower task assignment permission exists, must be company-scoped, must validate target user/queue visibility inside the same company, and must write task activity/audit records with actor, company, route, task id, old owner/queue, new owner/queue, reason, correlation id, backend timestamp, and redacted values. `POST /api/dashboard/actions/assign` remains the existing dashboard-wide assignment action route; the planned task-owned reassignment route should align with its permission, audit, CSRF, and idempotency behavior. STLoads remains the loadboard of record; task assignment changes are Saber TMS operator workflow state and must not mutate STLoads board ownership.

Tasks SLA and escalation:

```text
Browser route:     /tasks?selected_id={task_id}&inspector=open
Data route:        GET /api/dashboard/tasks?limit={limit}&cursor={cursor}&view={view}
SLA route:         GET /api/tasks/:task_id/sla (planned)
Escalation route:  POST /api/tasks/:task_id/escalations (planned)
Activity route:    GET /api/tasks/:task_id/activity (planned)
Dashboard filters: GET /api/dashboard/tasks?sla={overdue|due_soon|stale|blocked|open}&escalation={escalated|normal}
```

The `/tasks` inspector SLA section is route-owned by the selected task row already returned by `GET /api/dashboard/tasks`. It shows normalized SLA states for due soon, overdue, stale, escalated, blocked, and open from backend task data, and it does not invent escalation records when none are returned. Until the dedicated SLA route is implemented, it renders the current SLA state, missing escalation owner/time, the planned SLA read route, and a permission-gated escalation mutation route. Future escalation data may show escalation owner, escalation timestamp, and redacted reason. Escalation creation is admin-gated until a narrower task escalation permission exists, must be company-scoped, must validate the task is still open/escalatable, and must write task activity/audit records with actor, company, route, task id, previous SLA/escalation state, escalation owner, reason, correlation id, backend timestamp, and redacted values. STLoads remains the loadboard of record; task SLA and escalation are Saber TMS operator workflow state and must not mutate STLoads board state.

Tasks search behavior:

The `/tasks` browser route debounces text search navigation before writing `q` into the URL. Broad one-character searches are suppressed unless another filter is present, so operators cannot accidentally issue broad task searches from an empty command bar. `GET /api/dashboard/tasks` applies the same company-scoped search contract to task id, title, assigned owner, source, source record reference, related load number, related customer, related carrier, related document file name, and related invoice number. STLoads remains queryable through task source/source-record fields and the `stloads_issues` saved view.

Missing backend routes required to make the Loads UI enterprise-complete:

```text
GET   /api/loadboard/loads/preferences
PUT   /api/loadboard/loads/preferences
GET   /api/loadboard/loads/:id/stloads
GET   /api/loadboard/loads/:id/stops
POST  /api/loadboard/loads/:id/stops
PATCH /api/loadboard/loads/:id/stops/:stop_id
GET   /api/loadboard/loads/:id/messages
GET   /api/loadboard/loads/:id/tasks
POST  /api/loadboard/loads/:id/tasks
GET   /api/loadboard/loads/:id/accounting
PATCH /api/loadboard/loads/:id/accounting
GET   /api/loadboard/loads/:id/tracking
PATCH /api/loadboard/loads/:id/carrier-assignment
POST  /api/loadboard/loads/:id/carrier-compliance/override
GET   /api/loadboard/loads/:id/stloads/reconciliation
POST  /api/loadboard/loads/bulk
POST  /api/loadboard/stloads/withdraw?load_id={load_id}
POST  /api/loadboard/stloads/close?load_id={load_id}
POST  /api/loadboard/stloads/requeue?load_id={load_id}
POST  /api/loadboard/stloads/republish?load_id={load_id}
GET   /api/loadboard/stloads/errors?load_id={load_id}
POST  /api/loadboard/stloads/errors/:id/retry
POST  /api/loadboard/stloads/errors/:id/resolve
POST  /api/loadboard/stloads/errors/:id/dismiss
POST  /api/loadboard/stloads/webhooks/status
GET   /api/loadboard/stloads/events
```

The Loads tab currently uses the loadboard route family for load-owned reads/writes, the dashboard action route family for shared operator actions already implemented there, and browser routes for workflow destinations that do not yet have a dedicated Loads backend API. Backend work should keep `GET /api/loadboard/loads` as the list/read model, move load-owned mutations into `/api/loadboard/loads/*` as they are implemented, keep STLoads handoff calls under `/api/loadboard/stloads/*`, and document every new route here before production deployment. STLoads sync-error actions use `:id` as the source `load_events.id` for the failed STLoads event, not the load id. Retry, resolve, and dismiss require authentication, company scope, `loads.stloads` or legacy `search.loads`, `x-sabertms-csrf: loads.v1`, `idempotency-key`, STLoads rate limits, audit logging, and append-only load events. Retry records `stloads_sync_error_retry_requested` and queues a `stloads_push_queued` fact only when the source error is retryable; validation, missing-data, rejected, invalid, permission, or credential failures return `stloads_sync_error_not_retryable` and require operator correction first. Resolve and dismiss record `stloads_sync_error_resolved` or `stloads_sync_error_dismissed`. Responses use plain operator messages and do not expose raw provider payloads.

Load Boards canonical route inventory:

Browser routes:

```text
/load-boards
/load-boards/publish-queue
/load-boards/stloads
/load-boards/stloads/:load_id
/load-boards/sync-errors
/load-boards/webhooks
```

Backend read routes:

```text
GET /api/auth/session
GET /api/loadboard/loads
GET /api/loadboard/loads/:id
GET /api/loadboard/loads/:id/events?category=stloads
GET /api/loadboard/stloads/events
GET /api/loadboard/stloads/errors
GET /api/loadboard/stloads/health
GET /api/loadboard/stloads/handoffs
GET /api/loadboard/stloads/handoffs/:id
GET /api/loadboard/loads/export
```

Backend mutation routes:

```text
POST /api/loadboard/stloads/push?load_id={load_id}
POST /api/loadboard/stloads/queue?load_id={load_id}
POST /api/loadboard/stloads/withdraw?load_id={load_id}
POST /api/loadboard/stloads/close?load_id={load_id}
POST /api/loadboard/stloads/requeue?load_id={load_id}
POST /api/loadboard/stloads/errors/:id/retry
POST /api/loadboard/stloads/errors/:id/resolve
POST /api/loadboard/stloads/errors/:id/dismiss
POST /api/loadboard/loads/bulk
POST /api/loadboard/stloads/webhooks/status
```

All Load Boards routes are authenticated unless explicitly marked webhook ingress, company scoped where a company-owned row is read or mutated, and must preserve the boundary that STLoads remains the load board of record. Saber TMS records local handoff intent, audit facts, retries, resolution, dismissal, and operator workflow state; it must not directly mutate STLoads database tables or expose raw provider payloads.

Load Boards STLoads source-of-record boundary:

STLoads remains the load board of record for marketplace posting, booked/posted/withdrawn/closed provider state, and remote load board identity. Saber TMS must not directly mutate STLoads database tables. Saber-owned Load Boards routes record local operator intent, audit facts, retry requests, resolution/dismissal decisions, and webhook-derived read state in Saber tables such as `load_events` and `search_audit_log`.

Outbound routes `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, and `POST /api/loadboard/stloads/errors/:id/dismiss` append local handoff or exception events before external processing. Those local facts include `loadboard_source_id=stloads`, queued status, operation, route, company, actor, and correlation id. They must not write directly to STLoads tables and must not expose raw provider payloads, credentials, tokens, cookies, authorization headers, SQL errors, or stack traces.

Inbound route `POST /api/loadboard/stloads/webhooks/status` records provider status updates as local webhook and audit facts, deduplicates or stale-checks where applicable, and updates Saber-owned read state without making Saber the source of truth for STLoads marketplace records.

Load Boards inbound STLoads webhook propagation:

`POST /api/loadboard/stloads/webhooks/status` updates Saber-owned load board state after an accepted STLoads event. Applied webhooks set the load `stloads_state`, last webhook timestamp, remote STLoads id when supplied, and last webhook event id. Covered, dispatched, in-transit, delivered, and closed statuses also update the local carrier assignment state to assigned when applicable. Failed and rate-limited statuses keep linked `stloads_sync_issue` tasks open; posted, covered, dispatched, in-transit, delivered, closed, and withdrawn statuses complete linked STLoads issue tasks when they are tied to the same load. Webhook event data includes notification readiness so `GET /api/loadboard/loads/notifications` can surface STLoads failures and status updates, and every applied, stale, or duplicate webhook remains visible in the audit trail through `GET /api/loadboard/stloads/events`, `GET /api/loadboard/loads/:id/events?category=stloads`, and task views such as `GET /api/tasks?source=stloads`.

Load Boards STLoads handoff lifecycle:

Outbound STLoads work is append-only from Saber. `POST /api/loadboard/stloads/push?load_id={load_id}` and `POST /api/loadboard/stloads/queue?load_id={load_id}` write `stloads_push_queued`; `POST /api/loadboard/stloads/withdraw?load_id={load_id}` writes `stloads_withdraw_queued`; `POST /api/loadboard/stloads/close?load_id={load_id}` writes `stloads_close_queued`; `POST /api/loadboard/stloads/requeue?load_id={load_id}` writes `stloads_requeue_requested`; and `POST /api/loadboard/stloads/errors/:id/retry` writes `stloads_sync_error_retry_requested` plus a new `stloads_push_queued` fact when the source error is retryable. These local handoff facts are written before external STLoads processing and before the route returns accepted work, so retries and support review start from a durable Saber record.

STLoads response handling is recorded after STLoads responds through `POST /api/loadboard/stloads/webhooks/status` and the sync-error route family. A successful or completed provider state is recorded as a completion event through `stloads_webhook_status_received` with normalized statuses such as `posted`, `covered`, `delivered`, or `closed`. A rejected, failed, rate-limited, stale, duplicate, or retryable provider result is recorded as a failure event or held response fact through `stloads_webhook_status_received`, `stloads_webhook_duplicate`, `stloads_webhook_stale`, `stloads_sync_error_resolved`, or `stloads_sync_error_dismissed` as applicable. Operators review those response facts through `GET /api/loadboard/stloads/events` and `GET /api/loadboard/stloads/errors`.

Implemented STLoads sync-error action routes: `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, and `POST /api/loadboard/stloads/errors/:id/dismiss`.

Implemented STLoads webhook event feed route: `GET /api/loadboard/stloads/events`. Supported query parameters are `load_id`, `q`, `status`, `result`, `remote_record_id`, `sort`, `limit={1..200}`, and `cursor={0..5000}`. Supported sort values are `received_desc`, `received_asc`, `status_asc`, `status_desc`, `result_asc`, `result_desc`, `load_asc`, and `load_desc`. The route is company scoped through the authenticated user's company, uses `loads.stloads` or legacy `search.loads` permission, returns `next_cursor` for cursor pagination, and writes sanitized read audit filters. Response fields include `id`, `load_id`, `load_number`, `event_type`, plain-English `status`, processing `result`, operator-safe `message`, `remote_record_id`, `actor_email`, and `received_at`. The Load Boards browser tab uses this route for the Webhook Events view and does not display raw webhook payloads, provider response bodies, SQL errors, tokens, credentials, or stack traces.

Implemented Load Boards selected-record inspector hydration over `GET /api/loadboard/loads/:id/events?category=stloads`. The inspector combines the selected `GET /api/loadboard/loads` row with STLoads event records to show Saber load summary, STLoads state, last request, last response, event timeline, retry history, audit trail, internal load link, related task link `/tasks?source=stloads&related_type=load&related={load_id}`, STLoads portal link, readiness, and next action. The default inspector only renders operator-safe labels derived from event type, status, push status, normalized status, actor, and backend timestamp; it does not show raw payloads, provider response bodies, technical identifiers, SQL errors, credentials, tokens, cookies, or stack traces.

Implemented support/admin-only Load Boards technical detail panel using `GET /api/auth/session` for permissions and `GET /api/loadboard/loads/:id/events?category=stloads` for redacted metadata. The panel is visible only to `loads.admin`, `search.admin`, `support.admin`, or `support.loadboards` and may show route, correlation id, provider id, request id, and response code metadata after local redaction. It remains hidden from ordinary read, STLoads action, export, and financial users. It must not show full raw payloads, provider response bodies, authorization headers, cookies, bearer tokens, passwords, secrets, SQL errors, or stack traces.

Implemented Load Boards push/queue action from the selected inspector using `POST /api/loadboard/stloads/push?load_id={load_id}` with a backend queue alias at `POST /api/loadboard/stloads/queue?load_id={load_id}`. The frontend enables the action only when the operator has `loads.stloads`, `loads.admin`, legacy `search.loads`, or `search.admin`, the selected load has no publish-readiness blockers, and the load is not already queued, posted, booked, withdrawn, closed, or in failed-sync retry state. Requests send `x-sabertms-csrf: loads.v1` and `idempotency-key`; successful responses refresh `GET /api/loadboard/loads` and `GET /api/loadboard/loads/:id/events?category=stloads`. The backend route records the publish as a queued STLoads handoff event rather than directly mutating the marketplace record in the browser.

Implemented Load Boards bulk queue for publish in `/load-boards` over the existing per-record `POST /api/loadboard/stloads/push?load_id={load_id}` route. The browser validates selected rows with the same readiness, board-state, and permission rules as the single Push to STLoads action, skips loads that are not ready or no longer visible in the current result set, sends `x-sabertms-csrf: loads.v1` and a unique `idempotency-key` for each queued load, and reports queued, failed, and skipped counts after processing. The backend also exposes `POST /api/loadboard/stloads/queue?load_id={load_id}` as a queue-named alias for integrations that need queue wording. Audit logging stays on the accepted route and writes the STLoads handoff audit event for each accepted load.

Implemented STLoads lifecycle queue routes: `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, and `POST /api/loadboard/stloads/requeue?load_id={load_id}`. These routes require authentication, company scope, `loads.stloads` or legacy `search.loads`, `x-sabertms-csrf: loads.v1`, `idempotency-key`, and the STLoads rate-limit bucket. They verify the Saber load belongs to the operator company, append an auditable `stloads_withdraw_queued`, `stloads_close_queued`, or `stloads_requeue_requested` event, and return operator-safe queued messages. Browser UI should call these routes only for eligible load board states.

Implemented Load Boards bulk withdraw in `/load-boards` over the existing per-record `POST /api/loadboard/stloads/withdraw?load_id={load_id}` route. The browser validates selected rows with the same permission and board-state rules as the single Withdraw action, requires operator confirmation before any request is sent, skips ineligible or missing selected records, sends `x-sabertms-csrf: loads.v1` and a unique `idempotency-key` for each withdraw request, and reports withdrawn, failed, and skipped counts after processing. This adds no new backend route; audit logging stays on the existing withdraw route, which writes the STLoads handoff audit event for each accepted load.

Implemented Load Boards bulk export in `/load-boards` over the existing `GET /api/loadboard/loads/export` route. The browser builds an export URL for the current filtered handoff rows using `selected_ids={visible_load_ids}`, `archive_scope=all`, current search/customer/owner/status context, and a bounded selected-id list capped at 100 rows. Export controls require `loads.export`, `loads.admin`, `search.export`, or `search.admin`; denied users see the disabled export state. This adds no new backend route; permission enforcement, export rate limiting, row caps, CSV allowlist, profitability redaction, and audit logging remain on `GET /api/loadboard/loads/export`.

Implemented Load Boards backend export controls on `GET /api/loadboard/loads/export`. The route requires authenticated company scope and `loads.export`, `loads.admin`, `search.export`, or `search.admin`, applies the Loads export rate-limit bucket, caps results at `LOADS_EXPORT_MAX_ROWS`, filters by `q`, `status`, `date_range`, `customer`, `carrier`, `owner`, `origin`, `destination`, `pickup_from`, `pickup_to`, `delivery_from`, `delivery_to`, `document_state`, `tracking_state`, `accounting_state`, `stloads_state`, `reference`, `archive_scope`, and `selected_ids`, and returns allowlisted CSV columns only. Profitability columns are omitted unless the operator has financial/accounting permission, restricted ids/internal notes/tokens/secrets are excluded, and search audit metadata records the route, operation, company, query, row count, max rows, selected count, archive scope, and applied non-query filters. This is a read/export route only and does not create, publish, withdraw, close, requeue, retry, or mutate STLoads board records.

Implemented Load Boards permission gates in `/load-boards` using `GET /api/auth/session` before loading board data. Board reads require `loads.read`, `loads.stloads`, `loads.write`, `loads.push`, `loads.withdraw`, `loads.close`, `loads.retry`, `loads.requeue`, `loads.export`, `loads.admin`, `search.read`, `search.loads`, or `search.admin` before the browser calls `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` and `GET /api/loadboard/stloads/events?limit=75`. Push, withdraw, close, and requeue use action-specific gates over `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, and `POST /api/loadboard/stloads/requeue?load_id={load_id}`. Failed-sync retry and bulk retry require retry/STLoads permission before `POST /api/loadboard/stloads/errors/:id/retry`. Export remains gated by `loads.export`, `loads.admin`, `search.export`, or `search.admin` on `GET /api/loadboard/loads/export`. Rate and margin labels render as `Restricted` unless the session has `loads.financials`, `loads.rate`, `loads.admin`, `search.accounting`, or `search.admin`; webhook/operator messages that contain rate, margin, revenue, cost, invoice, or dollar values render as `Financial detail restricted` for those same non-financial users. This adds no new backend route and does not create, publish, withdraw, close, requeue, retry, export, or mutate STLoads records without an explicit permitted route action.

Implemented Load Boards defensive company-scope filtering in `/load-boards` over `GET /api/auth/session`, `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`, `GET /api/loadboard/loads/:id/events?category=stloads`, `GET /api/loadboard/stloads/events?limit=75`, and `GET /api/loadboard/loads/export`. Backend company scope remains authoritative through `required_company_scope(&user)` and `loads.company_name = $1` route queries. The browser now also reads the authenticated session company and drops any load row, selected-record event, or webhook event whose returned `company_name` is present and does not match that session company before filters, saved views, search, table rows, inspector state, bulk queue, bulk withdraw, bulk retry, or export URL construction run. Older backend rows without a `company_name` field remain accepted only as compatibility rows from the already company-scoped backend response. This adds no new backend route and does not expose another company's STLoads records through row rendering, actions, filters, or export selected ids.

Implemented Load Boards operator-facing status copy on the existing `/load-boards` browser route. Normal operator surfaces use `Ready to post`, `Posted`, `Waiting for STLoads`, `Needs rate`, `Missing equipment`, `Push failed`, `Retry available`, `Booked on STLoads`, `Withdrawn`, and `Closed` across status chips, readiness blockers, next action labels, filters, saved views, row results, and inspector labels. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, export, or mutate STLoads records.

Implemented Load Boards normal-user visible row copy coverage on the existing `/load-boards` browser route. Handoff rows, status labels, action state, sync-error reason, webhook event status/result, and webhook message text are covered by regression tests so normal operator mode does not expose raw codes such as `stloads_webhook_*`, `validation_failed`, `sync_error_id`, `provider_response_body`, or `raw_payload`. Provider metadata remains restricted to admin/support technical detail surfaces. This adds no backend route.

Implemented Load Boards Operational Health indicators in `/load-boards` using the existing `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` read model and `GET /api/loadboard/stloads/events?limit=75` webhook feed. The health strip shows STLoads API reachability, last successful push/handoff timestamp, last webhook timestamp, failed event count, queue depth, push latency metric state, credentials validity, and database sync health without demo values. Provider and database failures come from the existing load and webhook error states; credential warnings come from STLoads credential failure states; latency remains `Pending metric` until backend latency data is sourced. This does not create, publish, withdraw, close, requeue, retry, export, or mutate STLoads records.

`GET /api/loadboard/stloads/health` returns backend-owned Load Boards operational health with company scoped STLoads reachability, queue depth, webhook freshness, credential state, database sync state, last_successful_sync_at, last_handoff_at, last_webhook_at, oldest_queued_handoff_at, and failed_event_count. The route requires authentication, `loads.stloads` or legacy `search.loads`, Loads read-bucket rate limiting, company scope through the authenticated user's company, and sanitized read audit logging. It reads Saber-owned loads and local STLoads event records only, does not query STLoads database tables directly, and does not create, publish, withdraw, close, requeue, retry, export, or mutate STLoads records.

Implemented Load Boards failed-sync retry action for retryable handoff and webhook failures using `POST /api/loadboard/stloads/errors/:id/retry`. The Webhook Events view enables Retry only when the event result is operator-reviewable, held, or explicitly retryable, sends `x-sabertms-csrf: loads.v1` and `idempotency-key`, and refreshes the STLoads webhook event feed after success. The backend route requires authentication, company scope, `loads.stloads` or legacy `search.loads`, CSRF, idempotency, STLoads rate limiting, append-only audit events, and retryability validation before queueing `stloads_sync_error_retry_requested` and `stloads_push_queued`. Non-retryable webhook events show `Not needed` in the browser; direct route calls for non-retryable validation, missing-data, rejected, invalid, permission, or credential failures return `stloads_sync_error_not_retryable` without queueing another STLoads handoff.

Implemented Load Boards bulk retry in `/load-boards` Webhook Events over the existing per-record `POST /api/loadboard/stloads/errors/:id/retry` route. The browser validates selected rows with the same retryability rules as single retry, skips non-retryable or missing records, sends `x-sabertms-csrf: loads.v1` and a unique `idempotency-key` for each record, and reports queued, failed, and skipped counts after the batch finishes. This adds no new backend route and does not mutate STLoads directly from the browser beyond the existing retry handoff route.

Implemented Load Boards STLoads record links. The selected inspector and Webhook Events table derive remote record links from redacted event metadata keys `remote_record_id`, `remote_load_id`, `loadboard_post_id`, or `stloads_id` and open `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/?record_id={remote_id}` when present. Without a remote id, the inspector falls back to the STLoads portal root. The internal Saber load link remains `/loads/{load_id}`.

Implemented Load Boards follow-up task creation using the existing dashboard task action route `POST /api/dashboard/actions/create-task`. The selected load inspector and STLoads webhook event rows create company-scoped load follow-up tasks for load board failures, carrier responses, missing data, and unresolved sync events. Requests send `x-sabertms-csrf: dashboard.v1` and `idempotency-key` with payload `{ title, source_record_kind: "load", source_record_id }`; the Load Boards UI only enables the action for operators with task/search create permission and never creates, publishes, withdraws, closes, requeues, or mutates STLoads records through this route. STLoads remains the loadboard of record.

Implemented Load Boards reconciliation follow-up task classification on the existing `/load-boards` browser route and `POST /api/dashboard/actions/create-task` compatibility route. Reconciliation signals from selected load events and STLoads webhook rows create plain-English Saber task titles for missing STLoads records, missing Saber loads, Saber/STLoads status drift, duplicate STLoads records, and failed close or withdraw state. Requests continue to send `x-sabertms-csrf: dashboard.v1`, an `idempotency-key`, and payload `{ title, source_record_kind: "load", source_record_id }`; no new backend route is added. These tasks are local Saber operator work and do not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads marketplace records.

Implemented the Load Boards Reconciliation saved view on the existing `/load-boards` browser route over `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`. The view filters already company-scoped load-board rows for reconciliation review states such as missing STLoads records, missing Saber loads, Saber/STLoads status drift, duplicate STLoads records, and failed close or withdraw state. This adds no backend route and creates no side effects; reconciliation tasks still use `POST /api/dashboard/actions/create-task` only when an operator explicitly creates a local Saber follow-up task.

Implemented plain-English Load Boards reconciliation actions in the selected-record inspector. `Accept STLoads State` uses `POST /api/loadboard/stloads/errors/:id/dismiss` with `x-sabertms-csrf: loads.v1` and an idempotency key when the operator accepts STLoads as the current board state. `Resend Saber State` uses `POST /api/loadboard/stloads/requeue?load_id={load_id}` to queue Saber state back through the STLoads handoff path. `Mark Resolved` uses `POST /api/loadboard/stloads/errors/:id/resolve` when the reconciliation issue has already been reviewed. `Create Task` remains on `POST /api/dashboard/actions/create-task` for local Saber follow-up work. The browser disables these actions without permission, without a reconciliation issue, or without a reconciliation event id where one is required. STLoads remains the load board of record.

Implemented responsive Load Boards layout on the existing `/load-boards` browser route. Desktop keeps a dense table and right-side inspector. Tablet widths stack the inspector below the operational table, wrap saved views, filters, bulk controls, and command bars without changing the route contract. Mobile widths preserve the handoff and webhook records as wide horizontally scrollable tables instead of converting rows to cards, while filters, bulk controls, and inspector actions stack for touch use. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented natural Load Boards vertical scrolling on the existing `/load-boards` browser route. The Load Boards inspector is no longer sticky or fixed-height; the page owns vertical scrolling while handoff and webhook tables keep horizontal-only scrolling for wide operational columns. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards keyboard navigation on the existing `/load-boards` browser route. Handoff rows are focusable; Enter selects the focused row for the inspector, ArrowUp and ArrowDown move selection through the visible rows, Escape clears the selected row, and Space toggles eligible rows for bulk queue or withdraw. Webhook Events rows are focusable; Space toggles retryable rows for bulk retry while non-retryable rows remain disabled. Saved views, filters, inspector actions, retry buttons, and bulk controls remain native buttons, inputs, and selects so normal keyboard operation is preserved. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records without an explicit existing action route.

Implemented Load Boards accessibility labels and announcements on the existing `/load-boards` browser route. The handoff and webhook tables now expose screen-reader captions, column scopes, selected-row state, focus-visible row and command styling, saved-view/tab pressed state, a polite status live region for selected view/count/action updates, and an assertive error live region for board, webhook, and inspector failures. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records without an explicit existing action route.

Implemented Load Boards dark-theme professional contrast on the existing `/load-boards` browser route. Borders, table dividers, saved-view tabs, view tabs, status chips, filters, bulk controls, inspector actions, and focus states use higher-contrast dark surfaces with square enterprise styling and restrained blue/silver focus accents. This is a frontend styling contract only; it adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards compact action icons on the existing `/load-boards` browser route. Refresh, new load, export, retry, task creation, STLoads action, open-link, filter-clear, and inspector controls now render compact inline icons while retaining text labels, native button/link semantics, and the existing action routes. Column-control icon coverage is reserved for the column preference task. This is a frontend visual/interaction contract only; it adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records without an explicit existing action route.

Implemented Load Boards column visibility preferences on the existing `/load-boards` browser route. The handoff table, Sync Errors view, and Webhook Events table expose compact column menus with required columns locked on and optional columns toggleable in the current browser session. Handoff and Sync Errors columns cover select, load, status, customer, lane, schedule, equipment, carrier, rate, board action, triggered by, result, and last sync. Webhook columns cover select, received, event, result, load, STLoads record, task, retry, and message. This is frontend view state only; it adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards table density preference on the existing `/load-boards` browser route. Compact and Standard density modes apply to the handoff, Sync Errors, and Webhook Events tables in the current browser session, adjusting row height, cell padding, table text, and status chip sizing while preserving table columns, native controls, keyboard selection, and action routes. This is frontend view state only; it adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards per-user preference persistence on the existing `/load-boards` browser route. The page restores and persists selected saved view, filters, sort, density, visible handoff/webhook columns, inspector width, and inspector open state in browser storage keyed by authenticated session email with a company fallback. The inspector can be hidden or restored and set to Narrow, Standard, or Wide without changing the read model. This uses existing `GET /api/auth/session` only; it adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards reset-to-default preference control on the existing `/load-boards` browser route. Reset restores the production default saved view, empty filters, default sort, Standard density, default visible columns, Standard inspector width, and visible inspector state, then persists those defaults through the existing browser preference storage keyed from `GET /api/auth/session`. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented route-safe URL state on the existing `/load-boards` browser route. The page reads and writes query parameters for saved view, selected record, search, filters, sort, handoff cursor, webhook cursor, and inspector open/closed state using browser history replacement so sharing or refreshing the route preserves operator context without adding duplicate history entries. Preference storage still owns non-route presentation state such as density, visible columns, and inspector width. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards clear filter chips on the existing `/load-boards` browser route. Active search, status, customer, lane, equipment, posted-by, failure, date, sort, and flag filters render as removable chips; each chip clears only that filter, and Clear All resets filters without resetting the selected saved view. This is frontend route state only; it adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards confirmation flows on the existing `/load-boards` browser route. Single Withdraw and Close actions, Bulk Withdraw, Bulk Close, Accept STLoads State, Resend Saber State, and Mark Resolved require an operator confirmation before calling existing STLoads mutation routes. Bulk Close uses the existing `POST /api/loadboard/stloads/close?load_id={load_id}` route for each eligible selected load with `x-sabertms-csrf: loads.v1` and an idempotency key. Accept STLoads State confirms before `POST /api/loadboard/stloads/errors/:id/dismiss`; Mark Resolved confirms before `POST /api/loadboard/stloads/errors/:id/resolve`; Resend Saber State confirms before `POST /api/loadboard/stloads/requeue?load_id={load_id}`. This adds no backend route and does not mutate STLoads records without explicit operator confirmation and an existing permitted route action.

Implemented Load Boards disabled-action reason text on the existing `/load-boards` browser route. Disabled inspector actions and retry controls now surface operator-facing reasons for missing permission, missing load data, already posted, already withdrawn, already closed, not retryable, refresh required, and STLoads unavailable. Reasons are derived from existing session permissions, load read-model state, webhook retry state, and freshness checks before any existing mutation route is called. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, export, or mutate STLoads records.

Implemented Load Boards safe optimistic UI on the existing `/load-boards` browser route for selected inspector actions that can restore the exact prior load row. Push, withdraw, close, and requeue preview only the local selected row state while the existing `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, or `POST /api/loadboard/stloads/requeue?load_id={load_id}` request is in flight. Backend rejection, permission failure, validation failure, conflict, rate limit, request build failure, or network failure rolls the row and inspector back from the cloned pre-action snapshot; successful responses still refresh `GET /api/loadboard/loads` and `GET /api/loadboard/loads/:id/events?category=stloads`. This adds no backend route and does not directly mutate STLoads outside the explicit handoff routes.

Implemented Load Boards optimistic rollback policy on the same `/load-boards` browser route and existing STLoads handoff routes. Non-2xx responses, including `400`, `401`, `403`, `409`, `422`, `429`, `500`, and `503`, plus request creation and transport failures, discard the optimistic preview and restore the cloned prior row before showing the operator failure message. Successful 2xx responses keep the temporary preview only until the normal route refresh replaces it with backend state. This adds no backend route.

Implemented Load Boards operator filters on the existing list read route `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`. The `/load-boards` browser route filters the returned company-scoped rows client-side by board status, customer, lane, equipment, posted by/owner, failure type, updated date range, needs action, booked, not synced, rate missing, and documents missing. This adds no new backend route and creates no side effects; filtered rows remain restricted to the already-authenticated company-scoped read model. STLoads remains the loadboard of record.

Implemented Load Boards built-in saved views on the existing `/load-boards` browser route and `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` read model. Built-in views are All Handoffs, Needs Action, Failed Sync, Queued, Posted, Booked, Withdrawn, Closed, and Webhook Issues. Each view applies an existing Load Boards view/filter combination locally against the already company-scoped rows; Webhook Issues uses the existing `GET /api/loadboard/stloads/events?limit=75` feed. This adds no new backend route, stores no demo data, and creates no STLoads side effects. STLoads remains the loadboard of record.

Implemented Load Boards search on the existing `/load-boards` browser route over `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` and the webhook feed `GET /api/loadboard/stloads/events?limit=75`. The search matches load id, load number, customer, origin, destination, equipment, operator/owner email, carrier, board status, and operator-facing failure reason for handoff rows. Webhook Issues search also matches STLoads remote record id, event id, load id, load number, actor email, status, result, and message text. This adds no new backend route, uses the already company-scoped read models, stores no demo data, and creates no STLoads side effects. STLoads remains the loadboard of record.

Implemented Load Boards sort controls on the existing `/load-boards` browser route over `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`. Sort choices are updated newest, updated oldest, posted newest, status A-Z, customer A-Z, origin A-Z, destination A-Z, equipment A-Z, most failures, and most retries. The browser sorts only the already loaded, authenticated, company-scoped rows after saved-view, search, and filter rules are applied. No new backend route is added; no STLoads publish, withdraw, close, retry, queue, or webhook side effect is triggered. STLoads remains the loadboard of record.

Implemented Load Boards cursor loading for both operator tables. The handoff table uses `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc&cursor={cursor}` and appends the next company-scoped page when `next_cursor` is returned. The Webhook Events table uses `GET /api/loadboard/stloads/events?limit=75&cursor={cursor}` and the backend now returns `next_cursor` from the same bounded read route. Both Load More controls deduplicate by record id, keep current filters/search/sort on the already loaded rows, and do not publish, withdraw, close, retry, queue, or mutate STLoads records. STLoads remains the loadboard of record.

Implemented Load Boards degraded-state handling on the existing `/load-boards` browser route using `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`, `GET /api/loadboard/stloads/events?limit=75`, and `GET /api/loadboard/loads/:id/events?category=stloads`. When STLoads webhook/event reads fail after usable handoff rows already exist, the table, filters, selected row, and inspector remain visible, the table is marked stale, and the operator sees `STLoads unavailable` with `Showing last Saber TMS board state.` Refresh failures on the primary load-board read preserve existing rows and show `Refresh failed` with `Showing last loaded board state.` Initial hard failures with no rows still show the existing unavailable state. This adds no backend route and creates no STLoads side effects.

Implemented Load Boards credential-health handling on the existing `/load-boards` browser route using the current `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` read model and selected-row inspector state. STLoads credential signals are mapped to operator-safe states: `Missing`, `Invalid`, `Expired`, `Permission denied`, `Valid`, and `Unknown`. The health strip surfaces the highest-risk credential state, selected-row inspector shows a Credentials line, sync errors use plain English such as `STLoads credentials expired` or `STLoads access denied`, and retry state remains `Fix required first` until credentials are corrected. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, export, or mutate STLoads records.

Implemented Load Boards queue-depth warnings on the existing `/load-boards` browser route using the current `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` read model. The health strip counts queued outbound STLoads handoffs, displays `{count} queued`, marks `Queue building` at 10 or more queued handoffs, and marks `Queue critical` at 25 or more queued handoffs. The warning is read-only operator state and adds no backend route, queue mutation, STLoads publish, withdraw, close, requeue, retry, export, or provider-side side effect.

Implemented Load Boards latency warnings on the existing `/load-boards` browser route using `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` and `GET /api/loadboard/stloads/events?limit=75`. The health strip compares the oldest queued STLoads handoff timestamp from the Saber read model with the latest received STLoads webhook timestamp, displays latency in minutes, marks `Latency warning` at 30 minutes or more, and marks `Latency critical` at 60 minutes or more. When queued handoffs exist but no webhook signal is available, the UI shows `Pending metric` without inventing demo values. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, export, or mutate STLoads records.

Implemented Load Boards stale-data indicators on the existing `/load-boards` browser route using `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`. Board freshness is derived from backend `updated_at` timestamps already returned with the load-board rows. The overview and health strip show `Fresh`, `{minutes}m stale`, or `Refresh required`; stale begins at 60 minutes and critical refresh-required state begins at 120 minutes. The selected-row inspector shows `Fresh`, `Stale {minutes}m`, or `Refresh required {minutes}m` without hiding the current board state. This adds no backend route and does not create, publish, withdraw, close, requeue, retry, export, or mutate STLoads records.

Loads reference numbers:

`GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, and `GET /api/loadboard/loads/export` return the `references` read-model field for operator-visible reference numbers. The route family supports `reference={reference}` as a filter and includes references in the broad `q` search. Supported reference types include PO, BOL, PRO, customer reference, pickup number, delivery number, and custom references, read from `load_events.event_data` reference keys such as `po_number`, `bol_number`, `pro_number`, `customer_reference`, `pickup_number`, `delivery_number`, and `custom_reference`. The `/loads` browser route shows references in the table `Refs` column, the Reference command filter, the load detail summary, and the inspector. This adds no new backend route.

Loads command and event boundaries:

Load mutation routes treat incoming requests as commands and persisted load event rows as recorded facts. Covered routes include `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and load-owned mutations under `/api/loadboard/loads/:id/*`. Mutation event payloads include `command.kind=mutation_request`, `event.kind=recorded_fact`, `event.source_of_truth=backend`, redacted `before` and `after` facts, company, route, operation, and correlation id. UI-only route state such as selected row, inspector state, saved view, density, column state, drawer state, active tab, and scroll position is stripped before persistence so Leptos view state cannot become the load source of truth. PostgreSQL load records and `load_events` remain the Saber broker workflow source of truth; STLoads remains the source of truth for published marketplace state. Boundary details are documented in `docs/loads-command-event-boundaries.md`.

Loads reconciliation jobs:

```
POST /api/loadboard/loads/reconciliation/run
GET  /api/loadboard/loads/reconciliation/failures?load_id={load_id}&scope={stloads|accounting|documents}&limit={limit}
```

`POST /api/loadboard/loads/reconciliation/run` runs company-scoped reconciliation for Saber load workflow state against STLoads handoff/webhook state, accounting readiness against invoice state, and document readiness against received load documents. The request accepts optional `load_id`, `scopes`, and `retry_failed`; omitted or invalid scopes default to `stloads`, `accounting`, and `documents`. The run writes `load_reconciliation_failed` events for mismatches and `load_reconciliation_retry_scheduled` events when `retry_failed=true` and the failure is retryable. `GET /api/loadboard/loads/reconciliation/failures` returns recent reconciliation failure records from `load_events`. Both routes require authentication and `loads.admin` or compatible admin permission; the run route requires `x-sabertms-csrf: loads.v1`, uses the Loads bulk rate-limit bucket, and records retry behavior without mutating STLoads directly. Details are documented in `docs/loads-reconciliation-jobs.md`.

Load Boards STLoads state mismatch reconciliation:

The `stloads` reconciliation scope compares Saber load board state stored on `loads.stloads_state` with the latest STLoads state recorded from handoff and webhook events. It normalizes equivalent states before comparison, including published/accepted to `posted`, carrier booked/booked/assigned to `covered`, picked up to `in_transit`, completed to `closed`, removed to `withdrawn`, and sync-failed/error/rejected to `failed`. When Saber load board state and the latest STLoads state differ, `POST /api/loadboard/loads/reconciliation/run` writes a `load_reconciliation_failed` event with code `stloads_state_mismatch`, message `Saber load board state differs from the latest STLoads state`, and route target `/load-boards/stloads/{load_id}`. Operators read those mismatches through `GET /api/loadboard/loads/reconciliation/failures`.

Loads archive and closed handling:

```
GET /api/loadboard/loads?archive_scope={active|archived|all}
GET /api/loadboard/loads/archived
GET /api/loadboard/loads/export?archive_scope={active|archived|all}
```

`GET /api/loadboard/loads` defaults to `archive_scope=active`, excluding `closed`, `cancelled`, and `archived` records from the default dispatcher workflow. Closed loads remain searchable: `status=closed` or a two-character `q` search uses `archive_scope=all` unless the caller explicitly supplies `active` or `archived`. `GET /api/loadboard/loads/archived` forces the archived path for terminal records so active load scans stay separate from archived load scans. `GET /api/loadboard/loads/export` applies the same archive-scope rules. Load detail, events, documents, accounting, tracking, and STLoads history remain available through existing company-scoped routes for closed and archived loads, preserving audit and retention evidence in `load_events`. Details are documented in `docs/loads-archive-closed-handling.md`.

Loads legal hold and litigation hold:

```
GET /api/loadboard/loads/:id/legal-hold
PUT /api/loadboard/loads/:id/legal-hold
```

`GET /api/loadboard/loads/:id/legal-hold` returns the latest company-scoped legal hold state from `load_events`. `PUT /api/loadboard/loads/:id/legal-hold` records `legal_hold_updated` with `legal_hold`, `litigation_hold`, reason, actor, company, route correlation id, and the affected record family: loads, load events, documents, notes, exports, and search audit rows. Both routes require `loads.admin` or compatible admin permission; `PUT` requires `x-sabertms-csrf: loads.v1` and current-update conflict protection. While either hold flag is active, `DELETE /api/loadboard/loads/:id/documents/:document_id` and `DELETE /api/loadboard/loads/:id/attachments/:attachment_id` return `load_under_legal_hold`. Export/audit evidence remains retained, and retention cleanup must skip held loads until a release event is recorded and normal retention review allows cleanup. Details are documented in `docs/loads-legal-hold.md`.

Loads sensitive data classification:

```text
GET /api/loadboard/loads
GET /api/loadboard/loads/:id
GET /api/loadboard/loads/:id/events
GET /api/loadboard/loads/:id/notes
GET /api/loadboard/loads/:id/documents
GET /api/loadboard/loads/:id/claims
GET /api/loadboard/loads/export
```

No new HTTP route is added. The backend `LoadSensitiveClassification` policy classifies load fields as operational, contact, driver, note, document, financial, claim, export, or secret data. The classification drives redaction, permission checks, and export controls across load list/detail reads, event payload filtering, notes, documents, claims, load CSV export, route audit filters, and load mutation audit payloads. Secrets are always redacted; driver and private note data are redacted from event and audit payloads; financial and claim data require accounting or admin permission; document route data requires document route permission where the document endpoint is used; export metadata requires export permission and is retained as audit metadata only. Details are documented in `docs/loads-sensitive-data-classification.md`.

Loads accessorial workflow:

```text
GET /api/loadboard/loads/:id/accessorials
POST /api/loadboard/loads/:id/accessorials
PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id
```

The accessorial workflow supports detention, layover, TONU, lumper, extra stop, fuel, and miscellaneous charges. Accessorial state values are requested, approved, rejected, and billed. `GET /api/loadboard/loads/:id/accessorials` returns company-scoped accessorial records from `load_events` with kind, label, status, amount, billing state, margin impact, note, and route target. `POST /api/loadboard/loads/:id/accessorials` creates a requested accessorial event and audits `load_accessorial_requested`. `PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id` records a status-change event and audits `load_accessorial_status_changed`. Both write routes require `x-sabertms-csrf: loads.v1`, `loads.accounting` or legacy `search.accounting`, the Loads write rate-limit bucket, and a company-scoped parent load. The Loads list/detail read model includes `accessorials` and `accessorial_state`; `/loads` reflects open accessorials in accounting readiness, margin review, and the accessorial inspector.

Loads customer tender intake workflow:

```text
GET /api/loadboard/loads/tenders
POST /api/loadboard/loads/tenders
POST /api/loadboard/loads/tenders/:tender_id/accept
POST /api/loadboard/loads/tenders/:tender_id/reject
```

`GET /api/loadboard/loads/tenders` lists company-scoped customer tenders from `customer_tenders`. `POST /api/loadboard/loads/tenders` supports manual tender intake and preserves source, customer, origin, destination, pickup, delivery, rate, references, and notes; source values are `manual`, `email`, `api`, and `edi` so future email/API/EDI ingestion can reuse the same table and decision routes. `POST /api/loadboard/loads/tenders/:tender_id/accept` converts an accepted tender into a new company-scoped load, rejects duplicate load numbers, writes `customer_tender_acceptance_load_created` on the load timeline, marks the tender accepted, and audits `customer_tender_accepted`. `POST /api/loadboard/loads/tenders/:tender_id/reject` marks the tender rejected and audits `customer_tender_rejected`. All write routes require `x-sabertms-csrf: loads.v1`, `loads.create` or legacy `search.loads`, the Loads write rate-limit bucket, and non-empty company scope. Migration `0029_customer_tenders.sql` creates the persistence table; rollback is documented in `docs/migration-rollbacks/0029_customer_tenders.sql`. The `/loads` inspector exposes Customer Tender state, source, customer, lane, pickup, delivery, rate, references, and create/accept/reject routes without placeholder records.

EDI tender table shell:

```text
Browser route: /edi?q={query}&status={status}&customer={customer}&partner={partner}&owner={owner}&date_range={date_range}&deadline={deadline}&pickup_window={pickup_window}&delivery_window={delivery_window}&lane={lane}&mode={mode}&equipment={equipment}&commodity={commodity}&pricing_state={pricing_state}&capacity_state={capacity_state}&duplicate_state={duplicate_state}&validation_state={validation_state}&edi_api_state={edi_api_state}&exception={exception}&sort={sort_key}&limit={limit}&cursor={cursor}
Session route: GET /api/auth/session
Data route:    GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}
Export route:  GET /api/loadboard/loads/tenders/export?q={query}&status={status}&customer={customer}&partner={partner}&owner={owner}&date_range={date_range}&deadline={deadline}&pickup_window={pickup_window}&delivery_window={delivery_window}&lane={lane}&mode={mode}&equipment={equipment}&commodity={commodity}&pricing_state={pricing_state}&capacity_state={capacity_state}&duplicate_state={duplicate_state}&validation_state={validation_state}&edi_api_state={edi_api_state}&exception={exception}&sort={sort_key}
```

The `/edi` browser route renders a production EDI / Tenders table shell from backend-returned `customer_tenders` records only. It uses `GET /api/auth/session` to hide permission-restricted financial columns and scope browser-saved EDI views, and it uses `GET /api/loadboard/loads/tenders` as the read source. Unauthorized users redirect through the normal login flow, and loading, empty, and error states remain separate from tender rows. The shell presents a dense full-width sticky-header table with horizontal scrolling for tender id, customer, trading partner, status, response deadline, time remaining, origin, destination, pickup window, delivery window, mode, equipment, weight, commodity, rate, margin estimate, capacity state, pricing state, duplicate or conflict state, EDI/API state, owner, source, and last update. Rate and margin are hidden unless the operator has `loads.accounting`, legacy `search.accounting`, `loads.admin`, or legacy `search.admin`; missing backend tender fields render as absent values, not demo data.

EDI saved views are client-side filters over the backend tender rows until dedicated EDI query parameters are introduced. Built-in compact views are New, Pending Review, Auto Accept, Needs Pricing, Needs Capacity, Rejected, Accepted, Expiring Soon, Failed Responses, and Duplicate / Conflict. Custom saved views persist per user in browser local storage under `sabertms.edi.saved-views.{email}` and the selected view persists under `sabertms.edi.selected-view.{email}`, falling back to `.workspace` before session hydration. This adds no backend route and does not publish, accept, reject, or mutate STLoads state; STLoads remains the loadboard of record, and tender actions remain on the documented load-owned tender decision routes.

The `/edi` command bar keeps compact operator controls for search, status, customer, partner, date range, response deadline, lane, mode, exception, refresh, export, and create task. Filter state is preserved in the browser URL with `q`, `status`, `customer`, `partner`, `date_range`, `deadline`, `lane`, `mode`, and `exception`; until a dedicated EDI list API exists, those filters are applied client-side to the rows returned by `GET /api/loadboard/loads/tenders`. Refresh re-reads the same tender data route. Export is disabled unless the operator has `loads.export`, legacy `search.export`, admin, or equivalent permission and at least one visible tender row. The export action uses `GET /api/loadboard/loads/tenders/export` with the current filtered and sorted tender query, omits pagination cursor/limit so the backend exports the matching result set, requires export audit logging on every attempt, and emits only permission-allowed table columns. Raw payload, restricted partner contact values, pricing detail, rate detail, margin detail, and other financial fields are excluded or redacted unless the backend explicitly allows the exported column for the operator. Create task is disabled unless the operator has `tasks.create`, `tasks.admin`, legacy `search.admin`, or equivalent permission. EDI export is read-only and does not publish, accept, reject, withdraw, close, or mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender search behavior stays on the same `/edi?q={query}` browser route and does not introduce a mutation route. The search box debounces URL replacement before updating `q`, omits empty `q` from the route, and prevents broad empty searches unless at least one command filter is present. Search terms match backend tender id, customer, trading partner, origin, destination, combined lane, commodity, reference numbers, EDI control numbers carried in tender references, related load id, and owner. Search is applied only to rows returned by `GET /api/loadboard/loads/tenders`; STLoads remains the loadboard of record and this behavior does not publish, accept, reject, or otherwise mutate STLoads board state.

EDI advanced tender filters extend the same `/edi` browser route with `owner`, `pickup_window`, `delivery_window`, `equipment`, `commodity`, `pricing_state`, `capacity_state`, `duplicate_state`, `validation_state`, and `edi_api_state`. Active filters render as compact removable chips and each chip clears only its own query key; `Clear All` returns to `/edi`. Pricing-state filtering and its chip are permission-aware and require `loads.accounting`, legacy `search.accounting`, admin, or equivalent permission. The filters remain client-side over `GET /api/loadboard/loads/tenders` until a dedicated EDI list API is introduced. No STLoads publish, accept, reject, withdraw, or board mutation route is introduced; STLoads remains the loadboard of record.

EDI tender sorting persists `sort={sort_key}` in the `/edi` browser route and stores the operator preference under `sabertms.edi.sort.{user-or-workspace}`. Supported frontend sort keys cover tender id, customer, trading partner, status, response deadline, time remaining, pickup window, delivery window, rate, margin, pricing state, capacity state, EDI/API state, owner, and last update, with stable tender id tie breakers so equal values do not shuffle. Rate and margin sort options are permission-aware and hidden without accounting/admin permission. The existing data route accepts `GET /api/loadboard/loads/tenders?sort={sort_key}` and rejects unknown sort tokens with `invalid_customer_tender_sort`; current backend ordering is limited to persisted customer tender fields until dedicated EDI tender columns are added. Sorting is read-only and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender pagination keeps the same `/edi` browser route and the same load-owned tender data route. The browser carries `limit` and `cursor` alongside filters and sort, and the data route accepts `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The backend caps `limit` to 1-100, caps numeric cursor to 0-5000, fetches one extra row, returns `next_cursor`, and uses the active stable sort plus id tie breakers so page boundaries remain deterministic. The frontend exposes compact Previous, Next, and page-size controls in a fixed-height footer, preserves current rows while a page request is in flight with the terse `Loading page` state, and resets cursor when page size changes. This is a read-only Saber TMS queue operation; STLoads remains the loadboard of record and no STLoads board state is mutated.

EDI tender row severity styling is frontend-only and uses the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. Rows receive restrained dense-table classes for expired, expiring soon, validation failed, duplicate conflict, pricing required, capacity required, response failed, partner rejected response, and canceled states. Severity is derived from backend-returned tender status, response deadline/time remaining, validation, conflict, pricing, capacity, and EDI/API state fields; missing fields do not synthesize demo severity. This adds no backend route and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender row selection is frontend-only and uses the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. Operators can select one visible tender row by click or keyboard movement; the selection is marked with `aria-selected`, a restrained dense-table selected row state, and a compact selected-tender summary sourced only from the selected backend tender row. Refresh preserves selection when the tender remains in the returned row set and clears it when the tender disappears. Arrow navigation moves only through the currently visible filtered/sorted tender rows and does not create an inspector payload, backend route, STLoads publish, accept, reject, withdraw, or other board mutation.

EDI tender keyboard navigation remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. ArrowUp and ArrowDown move selection through the currently visible filtered/sorted tender rows, Enter opens a compact selected-tender inspector shell only when a backend tender row is selected, and Escape closes that shell. Keyboard shortcuts are ignored when focus is inside inputs, selects, textareas, or contenteditable controls so command-bar and filter editing keeps normal browser behavior. The inspector shell is populated only from the selected returned tender row and introduces no backend inspector route, tender decision route, STLoads publish, accept, reject, withdraw, or board mutation.

EDI tender right-side inspector remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The inspector opens from the selected backend-returned tender row and renders summary, customer/partner, route/stops, shipment requirements, pricing/revenue, capacity, duplicate/conflict, payload, validation, related load, response history, audit trail, and action-context sections from fields already present in the tender row. Financial rows are hidden behind the same accounting/admin permission model as the table. The inspector has a no-selection state, scrolls independently, collapses below the table on narrow viewports, and does not introduce a backend inspector route, payload fetch route, tender decision mutation, STLoads publish, accept, reject, withdraw, or board mutation.

EDI tender summary inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Summary section is derived from the selected backend tender row and shows tender id, status, customer, trading partner, response deadline, time remaining, owner, source, created timestamp, updated timestamp, and related load state with short labels. Required missing values render as `Missing`; optional empty values render as `-`; related load state is hidden as `Restricted` unless the operator has load read/admin access. This adds no backend route and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender customer and trading partner inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Customer / Partner section is derived from the selected backend tender row and supports customer name, trading partner identity, partner account, partner contact, communication channel, integration state, and optional backend-provided partner configuration route. Partner identity, account, contact, channel, and integration state render as `Restricted` unless the operator has load/search read access; the configuration link renders only for load/search admin users and only when the backend row supplies a route. Missing partner records render as `Missing`, not placeholder data. This adds no backend route, does not hydrate partner records from a separate API, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender trading partner status and health is backend-owned and rendered in the existing Customer / Partner inspector only when the tender row supplies health evidence. Rows returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` may include `partner_connection_state`, `partner_last_inbound_at`, `partner_last_outbound_at`, `partner_failed_message_count`, `partner_ack_delay`, `partner_retry_backlog_count`, `partner_health_route`, `partner_affected_tenders_route`, `partner_health_alert_state`, and `partner_health_alert_threshold`. Health reads use `GET /api/loadboard/loads/tenders/partners/health?customer={customer}&partner={partner}&status={status}&limit={limit}&cursor={cursor}` for the filtered partner-health queue and `GET /api/loadboard/loads/tenders/partners/:partner_id/health` for a specific trading partner detail view. Affected tender links remain browser routes such as `/edi?customer={customer}&partner={partner}&exception=partner_health` over the existing tender list route, while deeper health rows must remain company-scoped and partner-scoped. Alert evaluation is backend-owned and should set `partner_health_alert_state` when failed messages, acknowledgment delays, retry backlog, missing inbound flow, or missing outbound flow exceed configured thresholds. Health read responses must not expose credentials, partner secrets, raw unrestricted payloads, or cross-company partner metadata. This adds read-only health routes and does not accept, reject, publish, withdraw, close, requeue, or mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender trading partner isolation enforcement is backend-owned on the load-owned tender routes. `GET /api/loadboard/loads/tenders?partner={trading_partner}&sort={sort_key}&limit={limit}&cursor={cursor}` scopes returned tenders by authenticated company, non-null `trading_partner`, and any `edi.partner:{trading_partner}` permission assigned to the operator; unrestricted load admins and unpartnered load readers retain company-scoped visibility. `POST /api/loadboard/loads/tenders` requires `trading_partner` in the intake body so new tenders cannot enter with a null-partner bypass. `POST /api/loadboard/loads/tenders/:tender_id/accept` and `POST /api/loadboard/loads/tenders/:tender_id/reject` load the tender by company and reject unauthorized partner decisions with `customer_tender_partner_forbidden`; blank partner filters or blank partner permission scopes return `customer_tender_partner_scope_required`. The route set remains `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject`; this adds no direct STLoads mutation route and does not publish, withdraw, close, requeue, accept, reject, or otherwise mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender tenant isolation enforcement is backend-owned on the same load-owned tender routes. `GET /api/loadboard/loads/tenders` requires a non-empty authenticated company scope and queries only `customer_tenders.company_name = $1`; missing tenant scope returns `missing_company_scope`. `POST /api/loadboard/loads/tenders` binds `company_name` from the authenticated user only, rejects any intake payload that attempts to supply `company`, `company_name`, `tenant`, or `tenant_id` with `customer_tender_company_override_forbidden`, and cannot create null-company tenders because `customer_tenders.company_name` is `not null`. `POST /api/loadboard/loads/tenders/:tender_id/accept` and `POST /api/loadboard/loads/tenders/:tender_id/reject` load by `id` and authenticated company before deciding, so cross-company tender ids return `customer_tender_not_found` rather than leaking tender state. The route set remains `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject`; no STLoads publish, withdraw, close, requeue, or board mutation route is introduced. STLoads remains the loadboard of record.

EDI tender backend routes are mounted under the load-owned tender API and are backend-scoped by authenticated company plus trading partner visibility. Read routes are `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/tenders/partners/health`, `GET /api/loadboard/loads/tenders/partners/:partner_id/health`, and `GET /api/loadboard/loads/tenders/dashboard`. Write routes are `POST /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. Reads require Loads read/export/raw-payload permission as appropriate; writes require `x-sabertms-csrf: loads.v1`, Loads create or update permission, write rate limits, tenant scope, partner scope, and sanitized audit evidence. Raw payload returns no synthesized payload when no persisted raw payload exists; parsed payload is derived only from persisted tender fields. Export emits only persisted tender columns and audits every attempt. Partner health and dashboard aggregates are read-only over `customer_tenders`. These routes do not publish, withdraw, close, requeue, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender API route catalog is documented in `docs/edi-tender-api-routes.md`. It records the `/edi` browser route, implemented read routes, implemented mutation routes, and planned/scaffolded routes for list, detail, events, accept, reject, hold, assign, pricing review, capacity review, duplicate resolution, validation resolution, response retry, raw payload, parsed payload, exports, partner health, aggregates/dashboard, rules, replay, dead-letter handling, payload retention, legal hold, notes, parse, link-load, and load rollback. The catalog includes request methods, authentication requirements, permissions, query parameters, response shapes, middleware requirements, stable error names, and implementation status. Planned/scaffolded routes are marked `planned`; implemented routes are marked `implemented`. STLoads remains the loadboard of record.

EDI tender API integration tests are documented in `docs/edi-tender-api-integration-tests.md`. The integration test contract covers authenticated access, unauthenticated access, tenant isolation, trading partner isolation, permissions, invalid inputs, rate limits, idempotency, and conflict responses for list, detail, events, raw payload, parsed payload, export, partner health, dashboard aggregates, create, accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation resolution, response retry, load creation, rule, and replay routes. It also records stable middleware failures such as `loads_csrf_required`, `loads_idempotency_required`, `loads_idempotency_conflict`, `loads_idempotency_in_progress`, `rate_limited`, `customer_tender_concurrency_required`, and `customer_tender_updated_by_another_user`. STLoads remains the loadboard of record.

EDI tender frontend interaction tests are documented in `docs/edi-tender-frontend-interaction-tests.md`. The `/edi` interaction test contract covers saved views, filters, sorting, selection, inspector workflows, accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation correction, response retry, load creation, export, raw payload permissions, empty state, loading state, error state, partial failure, permission-restricted states, keyboard navigation, and responsive layout. It verifies that the frontend preserves backend route names for `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/export`, EDI tender mutation routes, and `POST /api/dashboard/actions/create-task`, while preserving filters, selected tender, pagination, idempotency, CSRF, and `expected_updated_at` behavior. STLoads remains the loadboard of record.

EDI tender smoke tests are documented in `docs/edi-tender-smoke-tests.md`. Smoke coverage verifies that an authenticated user can open `/edi`, hydrate session state through `GET /api/auth/session`, load company scoped and partner scoped rows through `GET /api/loadboard/loads/tenders`, and exercise permitted `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response` route checks with `x-sabertms-csrf: loads.v1`, `idempotency-key`, and `expected_updated_at` where applicable. Unauthenticated requests to the same protected routes must be rejected without tender payload, raw payload, CSV export, company data, partner data, stack traces, or mutation results. STLoads remains the loadboard of record.

EDI tender operator acceptance script is documented in `docs/edi-tender-operator-acceptance-script.md`. The acceptance walk-through covers new tender review, validation exception, pricing review, capacity review, accept, reject, response retry, load creation, duplicate resolution, export, and audit verification using operator workflow, supervisor workflow, pricing workflow, capacity workflow, and admin workflow roles. Each step records expected result, actual result, route evidence, company, partner scope, role, tester, date, and pass/fail status. Business acceptance before production release requires operator, supervisor, pricing, capacity, admin, engineering, and business owner signoff. This adds no runtime route. STLoads remains the loadboard of record.

EDI tender negative test script is documented in `docs/edi-tender-negative-test-script.md`. It verifies that cross-company access fails, unauthorized payload, pricing, margin, accept, reject, retry, export, rule, and partner admin actions fail, stale writes fail, duplicate inbound and outbound messages are handled idempotently, and exports and payload views redact restricted fields. Covered routes include `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/tenders/partners/health`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `POST /api/loadboard/loads/tenders/auto-reject-rules`, and `POST /api/loadboard/loads/tenders/:tender_id/replay`. This adds no runtime route. STLoads remains the loadboard of record.

EDI tender migration rollback plan is documented in `docs/edi-tender-migration-rollback-plan.md` and adds no backend route. It covers tender tables, events, indexes, payload storage, response records, partner mappings, rules, dead-letter records, and load creation links for migrations `0029_customer_tenders.sql`, `0054_customer_tender_partner_isolation.sql`, and `0055_customer_tender_query_indexes.sql`. The plan keeps rollback compatible with production data safety, identifies irreversible migration steps, and requires migration verification before deployment. Verification route coverage includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. It does not create, publish, withdraw, close, requeue, book, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender dependency map is documented in `docs/edi-tender-dependency-map.md` and adds no backend route. It records dependencies on Loads, Tasks, Documents, Loadboards, auth, notifications, pricing, capacity, partner integrations, payload storage, database migrations, and exports. It identifies each v1 release blocker, requires dependency labels visible in the implementation tracker, and requires dependency review when route contracts or workflow ownership changes. Route impact includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `POST /api/dashboard/actions/create-task`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. STLoads remains the loadboard of record.

EDI tender v1 cut line is documented in `docs/edi-tender-v1-cut-line.md` and adds no backend route. It separates required production scope from later enterprise hardening, marks EDI / Tenders work as `scope: v1`, `scope: v1 blocker`, `scope: hardening`, or `scope: later`, requires explicit approval before moving a blocker out of v1, and keeps the cut line visible during implementation and release planning. Approval requires business owner approval, engineering owner approval, and release owner approval tied to route contract, workflow ownership, accepted risk, and compensating controls. Route impact includes `/edi`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/tenders/partners/health`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. STLoads remains the loadboard of record.

EDI tender role matrix is documented in `docs/edi-tender-role-matrix.md` and adds no backend route. The matrix covers dispatcher, supervisor, pricing, capacity, accounting, integration_admin, read_only, and admin roles. It documents which roles can view, view raw payload, view pricing, view margin, accept, reject, hold, assign, request pricing, request capacity, resolve validation, resolve duplicate, retry responses, create loads, manage rules, manage partners, export, replay, and manage dead-letter records. UI controls align with backend permission enforcement, and permission test coverage for every role/action pair is required before production signoff. Route impact includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/tenders/partners/health`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `POST /api/loadboard/loads/tenders/:tender_id/create-load`, `POST /api/loadboard/loads/tenders/auto-reject-rules`, and `POST /api/loadboard/loads/tenders/:tender_id/replay`. This is production documentation. STLoads remains the loadboard of record.

EDI tender performance targets are documented in `docs/edi-tender-performance-targets.md` and add no backend route. The targets define maximum acceptable list load time, filter response time, sort response time, mutation latency, inspector hydration time, raw payload load time, partner health load time, response retry time, and export generation time, with p95 and p99 requirements. The tested volume scope covers maximum tender volume, payload size, event history size, and dead-letter backlog. Required load tests for common tender views and high-volume payload histories are required before production signoff, and Block production readiness when performance targets are not met. Route impact includes `/edi`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/partners/health`, `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. STLoads remains the loadboard of record.

EDI tender post-deploy monitoring checklist is documented in `docs/edi-tender-post-deploy-monitoring-checklist.md` and adds no backend route. It monitors tender route error rates, query latency, mutation failures, inbound failures, outbound response failures, deadline misses, validation failures, duplicate spikes, dead-letter backlog, partner acknowledgment delays, replay failures, and export failures after release. It defines first-hour review window and first-day review window checks, assigns owners for monitoring response, and requires post-deploy findings in release documentation with owner, severity, mitigation, follow-up, due date, and final status. Owners include backend owner, database owner, integration owner, operations owner, compliance owner, and release owner. Route impact includes `/edi`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. STLoads remains the loadboard of record.

EDI tender deletion policy is documented in `docs/edi-tender-deletion-policy.md` and adds no normal operator delete route. It defines whether tenders, payloads, responses, events, notes, and dead-letter records can ever be hard-deleted, requires normal operational removal to prefer correction, cancel, suppress, archive, or retention workflows, restricts hard deletion to authorized administrative or compliance workflows if supported, and requires Audit every delete, correction, suppression, and archive action. Legal hold and audit hold checks must block destructive cleanup with stable denials such as `customer_tender_payload_hold_active` and `customer_tender_payload_delete_forbidden`. Route impact includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/payload-retention/cleanup`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/raw`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/parsed`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/acknowledgments`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/responses`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/parser-logs`, and `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/hard-delete`. STLoads remains the loadboard of record.

EDI tender disaster recovery validation is documented in `docs/edi-tender-disaster-recovery-validation.md` and adds no backend route. It verifies that tenders, raw payloads, parsed payloads, responses, acknowledgments, events, partner mappings, rules, dead-letter records, load creation links, notes, and audit logs restore correctly from backups. It defines recovery time target and recovery point target, requires restore validation before production readiness signoff, and records disaster recovery procedure and evidence with Database backup identifier, restore point, route evidence, and recovery gaps. Route impact includes `/edi`, `GET /api/auth/session`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/tenders/partners/health`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, and `POST /api/loadboard/stloads/push?load_id={load_id}` for explicit post-create handoff separation only. STLoads remains the loadboard of record.

EDI tender production readiness review is documented in `docs/edi-tender-production-readiness-review.md` and adds no backend route. It verifies no demo tenders, fake payloads, placeholder rates, or placeholder partner records appear, verifies all routes are documented, verifies tests, smoke checks, tenant isolation, trading partner isolation, permissions, observability, and rollback are complete, and requires Require signoff before the EDI / Tenders tab is considered production ready. Required signoffs include engineering signoff, operations signoff, dispatcher signoff, and business signoff. Route impact includes `/edi`, `GET /api/auth/session`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/tenders/partners/health`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, and `POST /api/loadboard/loads/tenders/:tender_id/create-load`. STLoads remains the loadboard of record.

EDI message type separation is documented in `docs/edi-message-type-separation.md` and adds no backend route. It explicitly distinguishes inbound 204 tenders, outbound 990 responses, 214 shipment status updates, 997 acknowledgments, and 999 acknowledgments, routes each message type through the correct parser, validator, workflow, and audit path, prevents tender actions from using the wrong message type contract, and documents message ownership. Route ownership includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `POST /api/loadboard/loads/:id/tracking/events`, `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`, and `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`. STLoads remains the loadboard of record.

EDI partner-specific EDI contract profiles are documented in `docs/edi-tender-partner-contract-profiles.md` and add no backend route. They define partner-specific EDI contract profiles with required segments, optional segments, code mappings, validation overrides, response rules, and acknowledgment requirements per trading partner; version partner profiles; validate incoming and outgoing messages against the active partner profile; and audit profile creation, update, activation, and rollback. Audit events cover profile creation, profile update, profile activation, and profile rollback. Profiles cover inbound 204 tenders, outbound 990 responses, 214 shipment status updates, 997 acknowledgments, and 999 acknowledgments. Existing route impact includes `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `GET /api/loadboard/loads/tenders/partners/health`, and `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`. STLoads remains the loadboard of record.

EDI control number reconciliation is documented in `docs/edi-control-number-reconciliation.md` and adds no backend route. It tracks ISA, GS, ST, BGN, and partner-specific control numbers where applicable; detects duplicate control numbers, missing control numbers, out-of-sequence control numbers, and mismatched control numbers; links acknowledgments and responses back to the correct inbound or outbound message; and requires duplicate and missing control number handling tests. It applies to inbound 204 tenders, outbound 990 responses, 997 acknowledgments, and 999 acknowledgments. Existing route impact includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`, and `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`. STLoads remains the loadboard of record.

EDI functional acknowledgment tracking is documented in `docs/edi-functional-acknowledgment-tracking.md` and adds no backend route. It tracks 997 acknowledgments and 999 acknowledgments for inbound EDI documents and outbound EDI documents, records accepted, accepted-with-errors, rejected, missing, and late acknowledgment states, surfaces acknowledgment issues in saved views and partner health, and requires Audit acknowledgment processing and retries. Audit coverage includes acknowledgment processing and acknowledgment retries. Existing route impact includes `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`, `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`, `GET /api/loadboard/loads/tenders/partners/health`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id/events`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. STLoads remains the loadboard of record.

EDI tender expiration auto-action rules are documented in `docs/edi-tender-expiration-auto-action-rules.md` and add no backend route. They define whether expired tenders auto-reject, move to exception, require manual close, or remain visible by partner/customer rule; Prevent unsafe auto-action when validation, pricing, capacity, or integration state is unresolved; audit every expiration auto-action and skipped auto-action; and require tests for deadline and business-calendar behavior. Existing route impact includes `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, `GET /api/loadboard/loads/tenders/:tender_id/events`, and `GET /api/loadboard/loads/tenders/partners/health`. STLoads remains the loadboard of record.

EDI sandbox and certification mode is documented in `docs/edi-sandbox-certification-mode.md` and adds no backend route. It supports partner certification workflows separate from production traffic, marks sandbox tenders and sandbox messages clearly, requires Prevent sandbox messages from creating production loads and production customer updates, and tracks certification test cases, expected results, and partner signoff. Certification mode route impact includes `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/create-load`, `GET /api/loadboard/loads/tenders/:tender_id/events`, and `GET /api/loadboard/loads/tenders/partners/health`. STLoads remains the loadboard of record.

EDI mapping version history is documented in `docs/edi-mapping-version-history.md` and adds no backend route. It tracks map version, parser version, validator version, and partner profile version for which contract processed each tender and response, preserves mapping version metadata in tender history, supports comparison of parsed output across mapping versions during testing or replay, and requires Audit mapping activation, rollback, and replay usage. It applies to inbound 204 tenders and outbound 990 responses. Existing route impact includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. STLoads remains the loadboard of record.

EDI 824 application advice handling is documented in `docs/edi-824-application-advice-handling.md` and adds no backend route. It processes partner 824 application advice messages when supported, distinguishes syntax acknowledgments from business-level warnings and rejections, links 824 results to the related tender, response, or outbound message, and surfaces 824 warnings and rejections in saved views, partner health, and audit history. It is distinct from 997 acknowledgments and 999 acknowledgments and may relate to inbound 204 tenders or outbound 990 responses. Existing route impact includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`, `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`, and `GET /api/loadboard/loads/tenders/partners/health`. STLoads remains the loadboard of record.

EDI ownership boundary documentation is documented in `docs/edi-ownership-boundary.md` and adds no backend route. It defines whether 210 invoice messages belong to Accounting, EDI / Tenders, Documents, or a shared integration layer; defines whether 214 shipment status messages belong to Tracking, EDI / Tenders, or a shared integration layer; documents ownership for parsing, display, retry, audit, monitoring, and route documentation; and records cross-tab route dependencies in apiroutes.md. Route dependency coverage includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `GET /api/loadboard/loads/:id/tracking`, `POST /api/loadboard/loads/:id/tracking/events`, `GET /api/loadboard/loads/:id/accounting`, and `GET /api/loadboard/loads/:id/documents`. STLoads remains the loadboard of record.

EDI VAN, SFTP, and API transport monitoring is documented in `docs/edi-transport-monitoring.md` and adds no backend route. It monitors VAN mailbox, SFTP, AS2, API, webhook, and other configured EDI transport channels separately from business message processing; tracks connection failures, authentication failures, mailbox backlog, file pickup delays, API failures, and transport retry queues; links transport failures to affected partners and tenders; and alerts when transport health exceeds failure thresholds. Existing route impact includes `GET /api/loadboard/loads/tenders/partners/health`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id/events`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. STLoads remains the loadboard of record.

EDI partner cutover plan is documented in `docs/edi-partner-cutover-plan.md` and adds no backend route. It defines steps for moving each trading partner from sandbox or certification to production, includes credential validation, profile activation, test case signoff, monitoring window, rollback plan, and owner approval, requires Prevent production traffic until required cutover checks pass, and records cutover evidence and partner signoff. Existing route impact includes `GET /api/loadboard/loads/tenders/partners/health`, `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, and `GET /api/loadboard/loads/tenders/:tender_id/events`. STLoads remains the loadboard of record.

EDI production message reprocessing approval flow is documented in `docs/edi-production-message-reprocessing-approval-flow.md` and adds no backend route. It requires supervisor or admin approval before replaying or backfilling production EDI messages, shows affected partner, message count, date range, message types, and risk before approval, requires Audit approval, execution, skipped messages, conflicts, and failures, and requires Prevent unauthorized production reprocessing. Existing route impact includes `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, and `GET /api/loadboard/loads/tenders/partners/health`. STLoads remains the loadboard of record.

EDI sanitized EDI test fixture library is documented in `docs/edi-sanitized-test-fixture-library.md` and adds no backend route. It stores sanitized partner payload samples for 204, 990, 997, 999, 824, and other supported message types; includes accepted, rejected, malformed, duplicate, partner-specific, and edge-case fixtures; requires Prevent real credentials, customer secrets, driver data, financial secrets, and restricted payloads from entering fixtures; and uses fixtures in parser, validator, replay, and contract tests. Existing route impact includes `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. STLoads remains the loadboard of record.

EDI parser fuzz and negative testing is documented in `docs/edi-parser-fuzz-negative-testing.md` and adds no backend route. It tests malformed segments, missing loops, bad date formats, invalid codes, duplicate control numbers, oversized payloads, unsupported message types, and partner-specific invalid combinations; verifies parser failures are safe, logged, and routed to validation or dead-letter workflows; verifies malformed payloads cannot bypass tenant, partner, or permission checks; and requires regression coverage for every critical parser failure mode. Existing route impact includes `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `GET /api/loadboard/loads/tenders/:tender_id/events`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. STLoads remains the loadboard of record.

EDI tender route pagination and filters are backend-owned on `GET /api/loadboard/loads/tenders?limit={1-100}&cursor={0-5000}&q={query}&status={status}&customer={customer}&partner={partner}&owner={owner}&deadline={deadline}&date_range={date_range}&lane={lane}&mode={mode}&equipment={equipment}&commodity={commodity}&pricing_state={state}&capacity_state={state}&duplicate_state={state}&validation_state={state}&edi_api_state={state}&sort={sort_key}` and the matching `GET /api/loadboard/loads/tenders/export?...` export route. The list route fetches one extra row for `next_cursor`, caps `limit` and `cursor`, and keeps stable id tie breakers. Search covers tender id, customer, trading partner, origin, destination, rate, notes, and reference numbers. Persisted filters apply to status, customer, trading partner, owner user evidence, deadline, date range, and lane. Mode, equipment, commodity, pricing state, capacity state, duplicate state, validation state, and EDI/API state are accepted only as validated backend filters over persisted tender notes/reference/source evidence until dedicated columns are introduced; they do not synthesize rows or demo state. Supported deadline values are `expired`, `due_soon`, `today`, `tomorrow`, and `this_week`; date ranges are `today`, `tomorrow`, `this_week`, and `next_week`. Stable validation errors include `invalid_customer_tender_sort`, `invalid_customer_tender_status`, `invalid_customer_tender_deadline`, `invalid_customer_tender_date_range`, `invalid_customer_tender_filter`, and `invalid_customer_tender_state_filter`. Export uses the same filters and sorting, omits pagination, and audits filter values. These read/export filters never publish, accept, reject, withdraw, close, requeue, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender event contract is backend-owned on `GET /api/loadboard/loads/tenders/:tender_id/events`. The response preserves `contract_version`, `tender_id`, `events[]`, and `route`, and each event row includes stable fields for `id`, `event_type`, `event_source`, `actor_user_id`, `actor_email`, `trading_partner`, `control_number`, `related_load_id`, `related_task_id`, `payload_reference`, `route`, `event_data`, and `backend_timestamp`. Stable event types include `manual_customer_tender_received`, `customer_tender_accepted`, `customer_tender_rejected`, `customer_tender_hold_requested`, `customer_tender_owner_assigned`, `customer_tender_pricing_review_requested`, `customer_tender_capacity_review_requested`, `customer_tender_duplicate_resolved`, `customer_tender_validation_resolved`, `customer_tender_response_retry_requested`, and `customer_tender_acceptance_load_created`. Actor metadata is sourced from the backend user record when available, and actor metadata fields remain nullable for system events; partner metadata uses the scoped tender trading partner; control numbers and payload references come only from persisted event data. The event route remains company-scoped and partner-scoped, returns `customer_tender_events_query_failed` for storage failures, and does not create, publish, accept, reject, withdraw, close, requeue, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender idempotency is backend-owned for retryable tender mutations. `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response` require the `idempotency-key` header after authentication, CSRF, permission, rate-limit, tenant, and partner checks but before route side effects. Keys are scoped by user, route, request hash, and company in `dashboard_idempotency_keys`; exact duplicate retries replay the stored JSON response with `x-sabertms-idempotency-replay: true`; conflicting retries return `loads_idempotency_conflict`; repeated in-flight retries return `loads_idempotency_in_progress`; missing or malformed keys return `loads_idempotency_required`; storage failure returns `loads_idempotency_store_failed`. Accept is the tender load-creation command, so duplicate accept retries replay the original `load_id` instead of creating a second local load. Tender task creation continues through `POST /api/dashboard/actions/create-task` and uses the dashboard idempotency contract. Idempotency guards Saber TMS tender workflow mutations only and does not publish, withdraw, close, requeue, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender concurrency control is backend-owned for tender mutations. `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response` require request body field `expected_updated_at` from the tender row the operator last reviewed. Missing or malformed guards return `customer_tender_concurrency_required`; stale guards return HTTP 409 `customer_tender_updated_by_another_user` with conflict state `superseded_by_update`, the current tender timestamp, and the tender refresh route. Accept and reject validate the guard before local load-creation or tender decision side effects, and state-changing tender commands keep the updated-at predicate in the database update. Concurrency control guards Saber TMS tender workflow state only and does not create, publish, withdraw, close, requeue, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender CSRF protection uses the existing Loads CSRF token for browser-origin tender writes. `POST /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response` require `x-sabertms-csrf: loads.v1` after authentication and before idempotency reservation, concurrency checks, audit writes, local load creation, or tender state changes. Missing, malformed, or mismatched CSRF headers return HTTP 403 `loads_csrf_required`. EDI tender safe reads are CSRF-exempt: `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, raw payload reads, parsed payload reads, exports, partner health, and dashboard reads require authentication, permission, company scope, partner scope where applicable, and rate limits, but do not require CSRF. CSRF protects Saber TMS tender workflow mutations only and does not create, publish, withdraw, close, requeue, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender rate limits are route-family specific and run after authentication, permission, CSRF on unsafe writes, company scope where available, and partner scope where applicable, but before idempotency reservation, audit writes, local load creation, response retry side effects, or tender state changes. Tender list, detail, events, partner health, and dashboard reads use `TenderRead`; tender intake, accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, and validation resolution use `TenderWrite`; raw and parsed payload reads use `TenderPayload`; `GET /api/loadboard/loads/tenders/export` uses `TenderExport`; `POST /api/loadboard/loads/tenders/:tender_id/retry-response` uses `TenderRetry`; planned rule changes such as `POST /api/loadboard/loads/tenders/auto-reject-rules`, `PATCH /api/loadboard/loads/tenders/auto-reject-rules/:rule_id`, and `DELETE /api/loadboard/loads/tenders/auto-reject-rules/:rule_id` must use `TenderRules`; planned replay actions such as `POST /api/loadboard/loads/tenders/:tender_id/replay` and dead-letter replay routes must use `TenderReplay`. Limited requests return HTTP 429 `rate_limited` with `retryable: true`, `retry_after_seconds`, and correlation id when supplied. Denials write sanitized `loads_rate_limit` audit evidence with bucket labels such as tender_read, tender_write, tender_payload, tender_export, tender_retry, tender_rules, and tender_replay. Rate limits protect Saber TMS tender workflow routes only and do not create, publish, withdraw, close, requeue, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender export controls are backend-owned on `GET /api/loadboard/loads/tenders/export`. The route requires authenticated company scope and `loads.tenders.export`, `loads.tenders.admin`, `loads.admin`, legacy `search.export`, or legacy `search.admin`, applies the `TenderExport` rate-limit bucket before database work, enforces `CUSTOMER_TENDER_EXPORT_MAX_ROWS`, and returns only allowlisted CSV columns from `CUSTOMER_TENDER_EXPORT_COLUMNS`: `tender_id`, `source`, `customer`, `trading_partner`, `state`, `origin`, `destination`, `pickup_at`, `delivery_at`, `load_id`, and `updated_at`. Restricted fields are excluded from the CSV and audit payload with `restricted_fields_excluded=true`, including raw or parsed payload bodies, partner contact data, notes, pricing, rate, margin, revenue, cost, accessorial, and financial fields. Every successful export writes `search_audit_log` metadata with route `GET /api/loadboard/loads/tenders/export`, operation `customer_tender_export`, row count, max rows, selected columns, restricted-field exclusions, partner filter, sanitized filter values, actor, company, duration, and correlation id; audit write failure returns `customer_tender_export_audit_failed` so exports cannot bypass evidence. Query failures return `customer_tender_export_failed`. The route reads Saber TMS EDI tender workflow rows only and does not publish, accept, reject, withdraw, close, requeue, retry, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender CSV export:
CSV export route:  GET /api/loadboard/loads/tenders/export?q={query}&status={status}&customer={customer}&partner={partner}&owner={owner}&deadline={deadline}&date_range={date_range}&lane={lane}&mode={mode}&equipment={equipment}&commodity={commodity}&pricing_state={state}&capacity_state={state}&duplicate_state={state}&validation_state={state}&edi_api_state={state}&sort={sort_key}
Stream behavior:   one stable header chunk plus one CSV row chunk per exported tender

EDI tender CSV export sends the current filtered and sorted tender result set through the existing `GET /api/loadboard/loads/tenders/export` route. The backend normalizes the same tender filters and sort keys used by `GET /api/loadboard/loads/tenders`, omits pagination cursor and limit for export, caps output with `CUSTOMER_TENDER_EXPORT_MAX_ROWS`, emits stable allowlisted CSV columns from `CUSTOMER_TENDER_EXPORT_COLUMNS`, excludes restricted payload, contact, pricing, margin, notes, and financial fields, and streams response chunks through `Body::from_stream` so large exports do not require building one full CSV body before download starts. The attachment filename is `saber-edi-tenders.csv`, the content type is `text/csv; charset=utf-8`, and every export remains audited by the export-control contract above. This export reads Saber TMS EDI tender workflow rows only and does not publish, accept, reject, withdraw, close, requeue, retry, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender sensitive data redaction:
Policy doc:  docs/edi-tender-redaction-policy.md
Covered routes:  GET /api/loadboard/loads/tenders, GET /api/loadboard/loads/tenders/:tender_id, GET /api/loadboard/loads/tenders/:tender_id/raw-payload, GET /api/loadboard/loads/tenders/:tender_id/parsed-payload, GET /api/loadboard/loads/tenders/export, and tender mutation audit routes

EDI tender sensitive data redaction is backend-owned for tender responses, audit filters, structured route logs, and exports. `GET /api/loadboard/loads/tenders` and `GET /api/loadboard/loads/tenders/:tender_id` run tender rows through `redact_customer_tender_record_for_user`; operators without `loads.tenders.pricing`, `loads.tenders.margin`, accounting, or admin permission do not receive tender rate values, and notes containing credentials, raw payload secrets, restricted instructions, contact data, pricing, margin, or financial fields are returned as `[redacted]`. `GET /api/loadboard/loads/tenders/export` remains allowlist-based and excludes restricted fields entirely. Tender audit metadata runs through `redact_customer_tender_audit_value` before persistence so sensitive query/filter values such as credentials, tokens, raw payload fragments, contact values, rates, margins, and financial values are not written to `search_audit_log` or structured route logs. Raw payload reads remain restricted to `loads.tenders.raw_payload`, parsed payload reads return only operational persisted fields, and unauthorized payload responses stay terse. This adds no backend route and does not publish, accept, reject, withdraw, close, requeue, retry, or mutate STLoads board records. STLoads remains the loadboard of record.

EDI tender permissions policy is route-family specific and keeps legacy Loads permissions only as compatibility fallbacks. `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, and `GET /api/loadboard/loads/tenders/dashboard` require `loads.tenders.read`. `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` requires `loads.tenders.raw_payload`; `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` requires `loads.tenders.payload`; financial display and UI controls use `loads.tenders.pricing` for rate/revenue values and `loads.tenders.margin` for margin values. `POST /api/loadboard/loads/tenders` requires `loads.tenders.create`; `POST /api/loadboard/loads/tenders/:tender_id/accept` requires `loads.tenders.accept`; `POST /api/loadboard/loads/tenders/:tender_id/reject` requires `loads.tenders.reject`; `POST /api/loadboard/loads/tenders/:tender_id/hold` requires `loads.tenders.hold`; `POST /api/loadboard/loads/tenders/:tender_id/owner` requires `loads.tenders.assign`; `POST /api/loadboard/loads/tenders/:tender_id/pricing-review` requires `loads.tenders.pricing_review`; `POST /api/loadboard/loads/tenders/:tender_id/capacity-review` requires `loads.tenders.capacity_review`; `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution` requires `loads.tenders.duplicate_resolution`; `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution` requires `loads.tenders.validation_correction`; `POST /api/loadboard/loads/tenders/:tender_id/retry-response` requires `loads.tenders.retry`; planned `POST /api/loadboard/loads/tenders/:tender_id/create-load` requires `loads.tenders.load_creation`; planned rule routes including `POST /api/loadboard/loads/tenders/auto-reject-rules` require `loads.tenders.rules`; `GET /api/loadboard/loads/tenders/partners/health` and `GET /api/loadboard/loads/tenders/partners/:partner_id/health` require `loads.tenders.partner_admin`; `GET /api/loadboard/loads/tenders/export` requires `loads.tenders.export`; planned replay/admin recovery routes such as `POST /api/loadboard/loads/tenders/:tender_id/replay` require `loads.tenders.admin`. `loads.tenders.admin`, `loads.admin`, and `search.admin` administer the tender surface; partner scope permissions such as `edi.partner:{partner}` still restrict which partner tenders a permitted user can access. The policy gates Saber TMS EDI tender workflow, payload, pricing, margin, export, partner administration, rule, replay, and local load-creation intent only. STLoads remains the loadboard of record.

EDI tender database indexes are provided by migration `0055_customer_tender_query_indexes.sql` for `GET /api/loadboard/loads/tenders` and `GET /api/loadboard/loads/tenders/export`. The migration is idempotent and adds nullable query metadata columns for response deadline, owner, pickup window, delivery window, lane, mode, equipment, validation state, pricing state, capacity state, duplicate state, and EDI/API state before creating indexes. General query indexes cover company/customer, company/trading partner, company/status/response deadline through `customer_tenders_company_status_deadline_idx`, owner, pickup window, delivery window, lane/mode/equipment, validation state, pricing state, capacity state, duplicate state, EDI/API state, and updated timestamp. Hot queue partial indexes cover new tenders through `customer_tenders_new_idx`, expiring tenders through `customer_tenders_expiring_soon_idx`, failed responses through `customer_tenders_failed_response_idx`, validation failures, duplicate conflicts, pricing required, and capacity required. The query plan expectation is that list and export routes begin with company scope, then use the most selective partner, status/deadline, state, owner, lane/equipment, or updated index before applying residual text search and pagination; partial indexes are expected for saved views and exception queues so high-volume EDI tender review does not scan the full tenant table. This adds no route and does not read or mutate STLoads board tables. STLoads remains the loadboard of record.

EDI tender permission-aware UI remains frontend-owned on the existing `/edi` browser route and existing backend routes. The UI gates table columns, inspector rows, and actions from the session permission list returned by `GET /api/auth/session`, while tender data still comes from `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Restricted data renders as `Restricted`, not placeholder values: raw payload requires `loads.raw_payload`, `edi.raw_payload`, admin, or legacy search admin; pricing, rate, margin, and financial values require accounting/admin permission; partner config links require partner admin/admin permission; related load links require load read/search read; and rule links require tender-rule/admin permission. Restricted actions render disabled/guarded states rather than hidden unsafe mutation controls: export uses `GET /api/loadboard/loads/tenders/export`, accept uses `POST /api/loadboard/loads/tenders/:tender_id/accept`, reject uses `POST /api/loadboard/loads/tenders/:tender_id/reject`, hold uses backend-provided `POST /api/loadboard/loads/tenders/:tender_id/hold`, owner assignment uses backend-provided `POST /api/loadboard/loads/tenders/:tender_id/owner`, pricing review uses backend-provided `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, capacity review uses backend-provided `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, duplicate resolution uses backend-provided `POST /api/loadboard/loads/tenders/:tender_id/duplicates`, validation correction uses backend-provided correction routes, response retry uses backend-provided `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, load creation uses backend-provided `POST /api/loadboard/loads/tenders/:tender_id/create-load`, task creation uses `POST /api/dashboard/actions/create-task`, notes use backend-provided `POST /api/loadboard/loads/tenders/:tender_id/notes`, replay/dead-letter/retention routes use their documented backend-provided routes, and partner admin/rule controls stay restricted without the matching permission. Pricing and capacity review links are action controls and require update/create/admin-level permission even when the operator can view accounting or capacity data. This adds no new backend route and does not publish, withdraw, close, requeue, accept, reject, or otherwise mutate STLoads board records outside the documented guarded routes; STLoads remains the loadboard of record.

EDI tender route and stop inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Route / Stops section is derived from the selected backend tender row and supports origin, destination, pickup window, delivery window, route timezone, ordered stop sequence, facility details, and appointment requirements when those fields are present on the tender response. Multi-stop tenders render one compact row per backend stop in sequence order; missing stop data renders as `Missing`; out-of-order or zero-sequence stop data renders order state `Review`. This adds no backend route, does not hydrate facilities or appointments from separate APIs, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender shipment requirements inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Shipment Requirements section is derived from the selected backend tender row and supports mode, equipment, weight, commodity, dimensions, temperature requirements, hazmat state, accessorials, references, special instructions, and auto-accept blockers when those fields are present on the tender response. Restricted instructions render as `Restricted` unless the operator has load/search read access; missing required mode, equipment, weight, and commodity render as `Missing`; optional empty requirement fields render as `-`. Auto-accept blockers are displayed as explicit blocker text and are read-only in this UI. This adds no backend route, does not hydrate requirements from a separate API, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender pricing and revenue inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Pricing / Revenue section is derived from the selected backend tender row and supports tendered rate, expected revenue, fuel surcharge, accessorial total, margin estimate, pricing status, pricing notes, and an optional backend-provided pricing review route when those fields are present on the tender response. Rate, revenue, fuel, accessorial, margin, and pricing note values render as `Restricted` unless the operator has `loads.accounting`, legacy `search.accounting`, `loads.admin`, or legacy `search.admin`; pricing status remains visible as an operational accept-eligibility signal. Missing sourced financial values render as `-`, and the review row renders `Missing` unless the backend row provides a route. This adds no backend route, does not estimate or synthesize financial values, does not hydrate pricing from a separate API, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender capacity check inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Capacity Check section is derived from the selected backend tender row and supports capacity review state, lane capacity, carrier availability, equipment availability, internal constraints, capacity source, optional capacity review route, and optional blocker task route when those fields are present on the tender response. Missing capacity data renders as `Unavailable`, review routes render `Missing` unless sourced by the backend row, and blocker task links render only for operators with load/search read or load create access. This adds no backend route, does not hydrate capacity from a separate API, does not synthesize capacity availability, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender duplicate and conflict inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Duplicate / Conflict section is derived from the selected backend tender row and optional backend-sourced duplicate candidate rows. It compares customer, trading partner, overlapping references, lane, pickup window, delivery window, and payload identifier to classify visible duplicate signals, shows likely duplicate or conflicting tender candidates as sourced links when candidate routes are present, and exposes a duplicate resolution link only when the backend row supplies one and the operator has load update/admin access. Missing candidate data renders as `None` or `Review`, clear states render `Clear`, and unauthorized resolution renders `Restricted`. This adds no backend route, does not hydrate duplicates from a separate API, does not synthesize candidate records, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender parsed payload inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Payload section supports backend-provided `parser_version`, `control_numbers`, and `parsed_payload_fields[]` fields from the selected tender row. Parsed payload fields render only for operators with `loads.read`, legacy `search.read`, `loads.admin`, or legacy `search.admin`; unauthorized operators see `Restricted` and no parsed field values or source segments. Each parsed field preserves the backend field name, parsed value, source segment mapping, and validation error text when present, with validation errors rendered inline as operator-visible error state for the affected field. Missing parser, control, or parsed field data renders as `-` or `Missing`, never sample payload data. This adds no backend payload hydration route, does not mutate tender state, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender raw payload inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Payload section is derived from the selected backend tender row and supports backend-provided `raw_payload` and `raw_payload_audit_route` fields. Raw payload text renders only for operators with `loads.raw_payload`, `edi.raw_payload`, `loads.admin`, or legacy `search.admin`; unauthorized operators see `Restricted` for both raw payload and audit state. The browser redacts ISA authorization/security information and PER contact values for TE, EM, FX, and CP qualifiers, preserves EDI segment readability by splitting wrapped display lines on `~`, and renders missing raw payloads as `Missing`. The audit row renders a backend-sourced `Recorded` link only when `raw_payload_audit_route` is present, otherwise `Missing`; every raw view must be backed by that audit route from the tender read response. This adds no backend payload hydration route, does not mutate tender state, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender raw payload retention policy is backend-owned and rendered on the existing `/edi` browser route from fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `raw_payload_retention_window`, `parsed_payload_retention_window`, `acknowledgment_retention_window`, `response_payload_retention_window`, `parser_log_retention_window`, `payload_retention_hold_state`, `payload_retention_hold_reason`, `payload_cleanup_route`, `payload_hard_delete_route`, `payload_hard_delete_state`, and `payload_retention_audit_state`. Cleanup behavior is exposed through `GET /api/loadboard/loads/tenders/:tender_id/payload-retention` and `POST /api/loadboard/loads/tenders/:tender_id/payload-retention/cleanup`; destructive retention execution routes are `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/raw`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/parsed`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/acknowledgments`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/responses`, `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/parser-logs`, and `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/hard-delete`. Cleanup reads require load/search read access; destructive routes require compliance or admin permission, `x-sabertms-csrf: loads.v1`, idempotency keys, company scope, and sanitized audit evidence. Legal, audit, claim, dispute, billing, litigation, and regulatory holds must block hard deletion with stable machine responses such as `customer_tender_payload_hold_active` or `customer_tender_payload_delete_forbidden`; unauthorized operators see restricted hard-delete state in the inspector. Audit operations include `customer_tender_payload_cleanup_evaluated`, `customer_tender_payload_cleanup_executed`, `customer_tender_payload_delete_denied`, `customer_tender_payload_hold_applied`, and `customer_tender_payload_hold_released`. Retention cleanup may purge or anonymize local Saber TMS tender payload evidence according to policy, but it must not publish, accept, reject, create, withdraw, close, or mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender legal and audit hold is documented in `docs/edi-tender-legal-audit-hold.md`. Prevent deletion, archive cleanup, retention purge, or destructive correction for tenders tied to claims, disputes, audits, billing issues, litigation, regulatory review, or settlement review. Show hold state only to authorized users with `loads.tenders.admin`, `loads.admin`, `loads.compliance`, `edi.compliance`, or compatible admin permission; read-only operators see restricted hold detail. Routes are `GET /api/loadboard/loads/tenders/:tender_id/legal-hold` and `PUT /api/loadboard/loads/tenders/:tender_id/legal-hold`. Both are company-scoped and partner-scoped where applicable; `PUT` requires `x-sabertms-csrf: loads.v1`, idempotency key, current tender `expected_updated_at`, hold reason, hold owner, hold source, and release reason when releasing. Active legal, audit, claim, dispute, billing, litigation, regulatory, or retention holds block hard delete, payload delete, payload cleanup, archive cleanup, retention cleanup, retention purge, and destructive correction with stable machine responses such as `customer_tender_legal_hold_active`, `customer_tender_payload_hold_active`, or `customer_tender_destructive_action_blocked`. Audit events include `customer_tender_legal_hold_created`, `customer_tender_legal_hold_updated`, `customer_tender_legal_hold_released`, `customer_tender_legal_hold_blocked_action`, and `customer_tender_payload_delete_denied`. STLoads remains the loadboard of record.

EDI tender validation errors inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Validation section supports backend-provided `validation_errors[]` rows with `code`, `field`, `message`, `segment`, `blocking`, and optional `correction_route` fields from the selected tender row. Error codes cover missing required fields, invalid dates, invalid locations, invalid equipment, invalid partner mapping, invalid rate fields, duplicate references, and payload parsing issues without requiring a separate validation hydration route. The section renders the overall validation state, a response state of `Blocked` when any issue blocks response or the backend validation state is failed/invalid/error, and one compact operator-safe row per issue that preserves field, source segment, and sanitized message. Correction links render only when the backend supplies `correction_route` and the operator has `loads.update`, `loads.admin`, or legacy `search.admin`; otherwise correction actions render as `Restricted`. Error text must not expose SQL, stack traces, credentials, raw provider payloads, tokens, or STLoads internals. This adds no backend mutation route, does not correct tender data by itself, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender related load inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Related Load section supports backend-provided `load_id`, `related_load_route`, `load_creation_state`, and `load_rollback_state` fields from the selected tender row. Accepted or linked tenders display the related load id and link to `related_load_route` only when the operator has `loads.read`, legacy `search.read`, `loads.admin`, or legacy `search.admin`; unauthorized operators see `Restricted` so cross-company load URLs are not exposed. Unlinked tenders render `None` and never synthesize a load route from the tender route. Load creation and rollback states render as compact title-cased lifecycle values when present and `-` when absent. This adds no backend load hydration route, does not create, link, unlink, or roll back loads by itself, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender response history inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Response History section supports backend-provided `response_history[]` rows with `kind`, `actor`, `source`, `timestamp`, `channel`, `control_number`, `result`, and optional `detail` fields from the selected tender row. Supported event kinds include accept, reject, hold, counter or request change, retry, partner acknowledgment, partner rejection, cancellation, and update response events. Rows are sorted by backend timestamp descending and render compact metadata for actor, source, channel, control number, and result. Restricted payload detail renders as `Restricted` unless the operator has `loads.raw_payload`, `edi.raw_payload`, `loads.admin`, or legacy `search.admin`; permitted payload detail still uses the same local sensitive-field redaction as the raw payload inspector. Missing backend event history falls back to the existing latest EDI/API state and update timestamp. This adds no backend response hydration route, does not send or retry responses by itself, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender audit trail inspector section remains frontend-only on the existing `/edi` browser route and `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` read route. The Audit Trail section supports backend-provided `audit_trail[]` rows with `event`, `actor`, `route`, `operation`, `timestamp`, `correlation_id`, `source`, and optional redacted `detail` fields from the selected tender row. Event names cover tender mutations, parsing events, validation events, pricing actions, capacity actions, response actions, retry actions, duplicate resolution, and load creation. Rows are sorted by backend timestamp descending and render compact metadata for actor, route, operation, timestamp, correlation id, and source; missing backend audit events fall back to source and last update. Detail text is locally redacted for raw EDI segments, tokens, credentials, authorization markers, and unsafe sensitive values before display. This adds no backend audit hydration route, does not mutate tender state, and does not publish, accept, reject, withdraw, or mutate STLoads board state.

EDI tender accept action remains on the existing `/edi` browser route and the existing load-owned decision route `POST /api/loadboard/loads/tenders/:tender_id/accept`. The selected tender inspector derives the Accept action from the tender row returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` and enables it only for operators with `loads.create`, legacy `search.loads`, admin, or equivalent permission when deadline, status, duplicate state, validation state, pricing state, capacity state, and related-load state are eligible. The action contract uses `x-sabertms-csrf: loads.v1`, `idempotency-key`, the route-specific idempotency value `edi-tender:{tender_id}:accept:{deadline-token}`, and audit labels `customer_tender_accept_attempt`, `customer_tender_accepted`, and `customer_tender_accept_failed` so every attempt and result can be reconciled with the backend audit trail. Blocked and restricted actions render compact guard reasons instead of placeholder actions. This adds no EDI-specific mutation route, does not publish to STLoads, and does not mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender auto-accept rules remain backend-owned on the existing `/edi` browser route and the existing load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `auto_accept_rule_route`, `auto_accept_execution_route`, `auto_accept_execution_state`, `auto_accept_audit_state`, `auto_accept_blockers[]`, and `auto_accept_rules[]`; rules cover customer, trading partner, lane, mode, equipment, margin, capacity, validation, duplicate state, response deadline, and partner-specific safety checks, with category, state, blocking flag, and operator-safe detail. Auto-accept rule management uses `GET /api/loadboard/loads/tenders/auto-accept-rules`, `POST /api/loadboard/loads/tenders/auto-accept-rules`, `PATCH /api/loadboard/loads/tenders/auto-accept-rules/:rule_id`, and `DELETE /api/loadboard/loads/tenders/auto-accept-rules/:rule_id`; writes require `loads.auto_accept_rules`, `loads.admin`, or compatible admin permission, Loads CSRF, idempotency keys, company scope, validation for conflicting rules, and audit events `customer_tender_auto_accept_rule_created`, `customer_tender_auto_accept_rule_updated`, and `customer_tender_auto_accept_rule_deleted`. Execution remains load-owned under `POST /api/loadboard/loads/tenders/:tender_id/auto-accept` and must reject any current blocker before delegating to `POST /api/loadboard/loads/tenders/:tender_id/accept`; execution audits include `customer_tender_auto_accept_evaluated`, `customer_tender_auto_accept_skipped`, and `customer_tender_auto_accept_executed`. The `/edi` Auto Accept saved view excludes tenders with auto-accept blockers or blocking rule evidence. No rule configuration or execution publishes, withdraws, closes, or mutates STLoads board records directly; STLoads remains the loadboard of record.

EDI tender auto-reject rules remain backend-owned on the existing `/edi` browser route and the existing load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `auto_reject_rule_route`, `auto_reject_execution_route`, `auto_reject_execution_state`, `auto_reject_audit_state`, `auto_reject_reason_code`, and `auto_reject_rules[]`; rules cover customer, trading partner, lane, mode, equipment, margin, capacity, validation failure, blackout dates, unsupported requirements, and partner-specific rejection safety checks, with category, state, blocking flag, and operator-safe detail. Auto-reject rule management uses `GET /api/loadboard/loads/tenders/auto-reject-rules`, `POST /api/loadboard/loads/tenders/auto-reject-rules`, `PATCH /api/loadboard/loads/tenders/auto-reject-rules/:rule_id`, and `DELETE /api/loadboard/loads/tenders/auto-reject-rules/:rule_id`; writes require `loads.auto_reject_rules`, `loads.admin`, or compatible admin permission, `x-sabertms-csrf: loads.v1`, idempotency keys, company scope, validation for conflicting rules, and audit events `customer_tender_auto_reject_rule_created`, `customer_tender_auto_reject_rule_updated`, and `customer_tender_auto_reject_rule_deleted`. Execution remains load-owned under `POST /api/loadboard/loads/tenders/:tender_id/auto-reject`, must require a safe machine rejection reason code, and must reject invalid reason codes before delegating to `POST /api/loadboard/loads/tenders/:tender_id/reject`; execution audits include `customer_tender_auto_reject_evaluated`, `customer_tender_auto_reject_skipped`, and `customer_tender_auto_reject_executed`. The `/edi` inspector renders missing, restricted, eligible, blocked, and audit states from backend evidence only, and auto-reject remains a tender decision workflow, not a board publication workflow. No rule configuration or execution publishes, withdraws, closes, or mutates STLoads board records directly; STLoads remains the loadboard of record.

EDI tender lane and customer handling rules remain backend-owned on the existing `/edi` browser route and the existing load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `handling_rule_route`, `handling_rule_conflict_route`, `handling_rule_conflict_state`, `handling_rule_audit_state`, and `handling_rules[]`; each rule carries `scope`, `category`, `state`, `action`, `blocking`, and operator-safe `detail` so the inspector can show customer-specific and lane-specific deadline, pricing, capacity, response channel, and load creation policy evidence without inventing decisions in the browser. Rule management uses `GET /api/loadboard/loads/tenders/handling-rules`, `POST /api/loadboard/loads/tenders/handling-rules`, `PATCH /api/loadboard/loads/tenders/handling-rules/:rule_id`, and `DELETE /api/loadboard/loads/tenders/handling-rules/:rule_id`; writes require `loads.tender_rules`, `loads.admin`, or compatible admin permission, `x-sabertms-csrf: loads.v1`, idempotency keys, company scope, customer/lane scope validation, and audit events `customer_tender_handling_rule_created`, `customer_tender_handling_rule_updated`, and `customer_tender_handling_rule_deleted`. Conflict validation uses `POST /api/loadboard/loads/tenders/handling-rules/conflicts` for proposed writes and may also be exposed as the backend-provided `handling_rule_conflict_route` on tender rows; it must reject conflicting deadline, pricing, capacity, response channel, load creation, customer override, and lane override combinations with stable machine codes before any rule write is persisted. Rule evaluation audits include `customer_tender_handling_rule_evaluated`, `customer_tender_handling_rule_conflict_detected`, and `customer_tender_handling_rule_applied`. Handling rules may gate existing tender accept, reject, pricing review, capacity review, response, or load-creation workflows, but they do not publish, withdraw, close, or mutate STLoads board records directly; STLoads remains the loadboard of record.

EDI tender response SLA remains backend-evidenced on the existing `/edi` browser route and the existing load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `response_deadline_at`, `response_sla_state`, `response_sla_alert_route`, `response_sla_priority`, `response_sla_customer_critical`, `response_sla_audit_state`, and `response_sla_alerts[]`; alert rows carry `kind`, `state`, `priority`, operator-safe `detail`, and optional backend route. The browser calculates deterministic display labels for missing, open, expiring-soon, and expired deadlines only when backend SLA state is absent, keeps high-priority and customer-critical alert evidence visible in a compact Response SLA inspector section, and uses the same state for deadline filters, saved views, severity styling, and task creation condition `expiring_soon`. Alert read/detail evidence uses backend-provided routes such as `GET /api/loadboard/loads/tenders/:tender_id/response-sla/alerts` and `GET /api/loadboard/loads/tenders/:tender_id/response-sla/alerts/:alert_id`; alert generation or acknowledgment, when enabled by the backend, must stay load-owned under `POST /api/loadboard/loads/tenders/:tender_id/response-sla/alerts` with `x-sabertms-csrf: loads.v1`, idempotency keys, company scope, and load/search read or admin permission as appropriate. SLA audit events include `customer_tender_response_sla_evaluated`, `customer_tender_response_sla_expiring_soon`, `customer_tender_response_sla_expired`, and `customer_tender_response_sla_alert_created`; high-priority or customer-critical expiring tenders must produce alert evidence or an explicit skipped audit reason. This SLA workflow does not accept, reject, publish, withdraw, close, or mutate STLoads board records directly; STLoads remains the loadboard of record.

EDI tender business-hours deadline logic remains backend-owned on the existing `/edi` browser route and the load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `response_deadline_source`, `response_deadline_timezone`, `response_deadline_business_window`, `response_deadline_after_hours_rule`, `response_deadline_calendar_state`, and `response_deadline_holiday_name` alongside `response_deadline_at` and the response SLA fields. Deadline calculation must prefer partner, customer, then company business calendars according to backend policy; calendars must support weekends, holidays, explicit timezone labels or offsets, business-hour windows, after-hours rules such as `next_business_open`, and stable calendar-state evidence for review. Calendar management and lookup are exposed through load-owned configuration routes such as `GET /api/loadboard/loads/tenders/response-calendars`, `POST /api/loadboard/loads/tenders/response-calendars`, `PATCH /api/loadboard/loads/tenders/response-calendars/:calendar_id`, `DELETE /api/loadboard/loads/tenders/response-calendars/:calendar_id`, and `POST /api/loadboard/loads/tenders/response-calendars/evaluate`; writes require `loads.tender_rules`, `loads.admin`, or compatible admin permission, `x-sabertms-csrf: loads.v1`, idempotency keys, company scope, conflict validation, and audit events `customer_tender_response_calendar_created`, `customer_tender_response_calendar_updated`, `customer_tender_response_calendar_deleted`, and `customer_tender_response_calendar_evaluated`. The `/edi` Response SLA inspector shows deadline source, timezone, business window, after-hours rule, calendar state, and holiday evidence without creating fallback calendar records in the browser. Business-hours calculations classify local tender response pressure only; they do not accept, reject, publish, withdraw, close, or mutate STLoads board records directly, and STLoads remains the loadboard of record.

EDI tender update versioning remains backend-evidenced on the existing `/edi` browser route and the load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `tender_version`, `current_tender_version`, `previous_tender_version`, `superseded_by_tender_id`, `tender_update_state`, `tender_revision_route`, `tender_revision_audit_state`, and `tender_revision_changes[]`; change rows carry `field`, `previous`, `current`, `source`, and `changed_at` so the inspector can show preserved previous values and customer or partner revision evidence without inventing browser-side history. Revision reads use `GET /api/loadboard/loads/tenders/:tender_id/revisions` and `GET /api/loadboard/loads/tenders/:tender_id/revisions/:version`; backend update intake, when exposed to EDI/API integrations, uses `POST /api/loadboard/loads/tenders/:tender_id/updates` with company scope, trading-partner scope, idempotency, parser/profile version evidence, and audit events `customer_tender_revision_recorded` and `customer_tender_revision_superseded`. Existing decision routes `POST /api/loadboard/loads/tenders/:tender_id/accept` and `POST /api/loadboard/loads/tenders/:tender_id/reject` must require an expected tender version or equivalent current-version guard; stale decisions against superseded tenders return HTTP 409 with machine code `customer_tender_version_conflict`, the current version, and a refresh/revision route, and audit `customer_tender_version_conflict`. The `/edi` Tender Versions inspector renders version numbers, superseded-by id, revision audit state, restricted revision links, and changed fields in compact rows, and the action guard blocks stale accept or reject actions before submission. Versioning never publishes, withdraws, closes, or mutates STLoads board records directly; STLoads remains the loadboard of record.

EDI tender cancellation handling remains backend-evidenced on the existing `/edi` browser route and the load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `cancellation_state`, `cancellation_received_at`, `cancellation_reason_code`, `cancellation_source`, `cancellation_route`, `cancellation_audit_state`, `cancellation_notification_state`, and `cancellation_related_load_state`; the `/edi` Cancellation inspector renders those fields as compact operational evidence and shows related-load attention when an accepted, dispatched, active, or review-required load is affected. Cancellation reads use `GET /api/loadboard/loads/tenders/:tender_id/cancellation` and inbound cancellation processing uses `POST /api/loadboard/loads/tenders/:tender_id/cancellation` with `x-sabertms-csrf: loads.v1` for browser-origin processing, idempotency keys for partner/API retries, company scope, trading-partner scope, expected tender version, and stable reason codes such as `customer_canceled`, `duplicate_cancel`, `shipment_withdrawn`, and `partner_voided`. Processing must safely mark the tender canceled, preserve prior tender/load values, update any related load only through Loads-owned lifecycle rules, create or update owner/queue notification evidence when cancellation affects accepted or active load state, and audit `customer_tender_cancellation_received`, `customer_tender_cancellation_processed`, `customer_tender_cancellation_related_load_review_required`, and `customer_tender_cancellation_failed`. The browser does not invent cancellation routes, does not hard-delete tenders or loads, and does not publish, withdraw, close, or mutate STLoads board records directly; STLoads remains the loadboard of record.

EDI tender partner acknowledgment tracking remains backend-evidenced on the existing `/edi` browser route and the load-owned tender read route `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `partner_ack_state`, `partner_ack_control_number`, `partner_ack_payload_route`, `partner_ack_received_at`, `partner_ack_deadline_at`, `partner_ack_timeout_state`, `partner_ack_rejection_reason`, `partner_ack_audit_state`, and `partner_ack_route`; the `/edi` Partner Ack inspector renders outbound response sent, partner acknowledged, partner rejected response, missing acknowledgment, and acknowledgment timeout evidence as compact rows linked to control numbers and response payloads. Acknowledgment reads use `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`, `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments/:ack_id`, and restricted raw/detail payload reads use `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments/:ack_id/payload` gated by raw-payload permission. Inbound partner acknowledgment processing uses `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments` for EDI/API/VAN callbacks with company scope, trading-partner scope, idempotency, control-number reconciliation, response payload linkage, and audit events `customer_tender_ack_received`, `customer_tender_ack_accepted`, `customer_tender_ack_rejected`, `customer_tender_ack_missing`, and `customer_tender_ack_timeout`. The `/edi` Ack Issues saved view filters backend rows with missing, rejected, failed, late, or timed-out acknowledgments so operations can resolve response delivery gaps without demo rows or browser-invented state. Acknowledgment tracking does not accept, reject, cancel, publish, withdraw, close, or mutate STLoads board records directly; STLoads remains the loadboard of record.

EDI tender reject action remains on the existing `/edi` browser route and the existing load-owned decision route `POST /api/loadboard/loads/tenders/:tender_id/reject`. The selected tender inspector derives the Reject action from the tender row returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` and enables it only for operators with `loads.create`, legacy `search.loads`, admin, or equivalent permission when the tender deadline, current status, and related-load state are eligible. Reject requires an operator-supplied reason code before request submission, normalizes it to a safe machine token, accepts optional safe notes, redacts tokens and credential markers, and sends the reason through the existing tender decision request `notes` payload because the backend decision route is the route of record. The action contract uses `x-sabertms-csrf: loads.v1`, `idempotency-key`, the route-specific idempotency value `edi-tender:{tender_id}:reject:{reason-code}:{deadline-token}`, and audit labels `customer_tender_reject_attempt`, `customer_tender_rejected`, and `customer_tender_reject_failed` so every attempt and result can be reconciled with the backend audit trail. Blocked and restricted actions render compact guard reasons instead of placeholder actions. This adds no EDI-specific mutation route, does not publish to STLoads, and does not mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender counter or request-change action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `request_change_supported`, `request_change_route`, `request_change_fields[]`, and `request_change_ack_state`; without partner support, a route, an eligible deadline/status, permission, and requested fields contained in `request_change_fields[]`, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to the backend-provided `request_change_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, normalized requested fields, and redacted optional notes. The route is intentionally backend-provided because partner capability and payload shape are integration-owned; the frontend does not invent a fallback EDI mutation route. The idempotency value is `edi-tender:{tender_id}:request-change:{field-token}:{deadline-token}`, and audit labels are `customer_tender_request_change_attempt`, `customer_tender_request_change_requested`, and `customer_tender_request_change_failed`; partner acknowledgment or rejection is surfaced through `request_change_ack_state` and response history rows. This adds no STLoads publication route and does not mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender hold action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `hold_route`, `hold_release_route`, and `hold_state`; without a backend-provided hold route, permitted operator, legal tender status, hold reason, and owner, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `hold_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, normalized hold reason, and owner. The inspector always renders the selected tender deadline/time-remaining risk beside the hold action so placing a tender on hold does not hide expiring response risk. Release is represented by backend-provided `hold_release_route` and audit label `customer_tender_hold_released`; hold attempts use `customer_tender_hold_attempt`, successful holds use `customer_tender_held`, and failures use `customer_tender_hold_failed`. The idempotency value is `edi-tender:{tender_id}:hold:{reason}:{owner}:{deadline-token}`. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender owner assignment action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `assign_owner_route`, `owner_assignment_actor`, `owner_assignment_at`, `owner_assignment_reason`, and `owner_notification_state`; without a backend-provided assignment route, permitted operator, and target owner, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `assign_owner_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, normalized owner, and optional normalized reason. The inspector renders the current owner, target owner placeholder, last assignment actor, last assignment timestamp, last or submitted reason, notification state, and audit labels so assignment history stays visible to operators. Owner assignment attempts use `customer_tender_owner_assign_attempt`, successful assignments use `customer_tender_owner_assigned`, and failures use `customer_tender_owner_assign_failed`. The idempotency value is `edi-tender:{tender_id}:assign-owner:{owner}:{reason}`. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender pricing-required workflow remains backend-owned on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `pricing_state`, `pricing_review_route`, `pricing_review_queue`, `pricing_review_outcome`, `pricing_notification_state`, `pricing_audit_state`, and `pricing_rules[]`; pricing rules cover customer, lane, tendered rate, contract, margin threshold, accessorial, missing-rate, and partner-specific pricing checks, with category, state, blocking flag, and operator-safe detail. The conventional review route is `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`; if a separate backend decision route is introduced, it must remain load-owned under `POST /api/loadboard/loads/tenders/:tender_id/pricing-decision` and carry the same Loads CSRF, idempotency, permission, audit, and company-scope requirements. Without a backend-provided pricing review route, permitted operator, and pricing state that still needs validation or review, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `pricing_review_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, and an optional normalized pricing review reason. The inspector renders the pricing queue, current review outcome, notification state, audit state, rule evidence, and accept eligibility so pricing-required tenders remain blocked from accept and auto-accept until pricing rules pass. Pricing-required tenders route to the `needs_pricing` saved view and the existing task workflow through `POST /api/dashboard/actions/create-task` with `source_condition=pricing_required`. Pricing review attempts use `customer_tender_pricing_review_attempt`, successful requests use `customer_tender_pricing_review_requested`, and completed outcomes use `customer_tender_pricing_review_resolved`; backend decisions should also record `customer_tender_pricing_required`, `customer_tender_pricing_passed`, or `customer_tender_pricing_failed` as applicable. The idempotency value is `edi-tender:{tender_id}:pricing-review:{pricing-state}:{queue}:{reason}` for the inspector action model, with browser-prompt submissions retaining the same tender, pricing-state, and reason lineage. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender capacity-required workflow remains backend-owned on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `capacity_state`, `lane_capacity`, `carrier_availability`, `equipment_availability`, `internal_constraints[]`, `capacity_source`, `capacity_review_route`, `capacity_review_queue`, `capacity_review_outcome`, `capacity_notification_state`, `capacity_blocker_task_route`, `capacity_audit_state`, and `capacity_rules[]`; capacity rules cover lane, equipment, pickup date, delivery date, carrier coverage, market condition, and internal capacity constraints, with category, state, blocking flag, and operator-safe detail. The conventional review route is `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`; if a separate backend decision route is introduced, it must remain load-owned under `POST /api/loadboard/loads/tenders/:tender_id/capacity-decision` and carry the same Loads CSRF, idempotency, permission, audit, and company-scope requirements. Without a backend-provided capacity review route, permitted operator, and capacity state that still needs coverage validation or review, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `capacity_review_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, and an optional normalized capacity review reason. The inspector renders the capacity queue, current review outcome, notification state, related blocker task route, audit state, rule evidence, and accept eligibility so capacity-required tenders remain blocked from accept and auto-accept until capacity rules pass. Capacity-required tenders route to the `needs_capacity` saved view and the existing task workflow through `POST /api/dashboard/actions/create-task` with `source_condition=capacity_required`. Capacity review attempts use `customer_tender_capacity_review_attempt`, successful requests use `customer_tender_capacity_review_requested`, and completed outcomes use `customer_tender_capacity_review_resolved`; backend decisions should also record `customer_tender_capacity_required`, `customer_tender_capacity_passed`, or `customer_tender_capacity_failed` as applicable. The idempotency value is `edi-tender:{tender_id}:capacity-review:{capacity-state}:{queue}:{reason}` for the inspector action model, with browser-prompt submissions retaining the same tender, capacity-state, and reason lineage. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender create-load action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `load_creation_route`, `load_creation_state`, `load_creation_mapping_state`, `load_creation_audit_state`, `load_rollback_state`, `related_load`, and `related_load_route`; without a backend-provided create route, accepted tender state, permitted operator, and no existing related load, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `load_creation_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, `source: "edi_tender"`, and the tender id; the backend remains responsible for creating the load from normalized tender stops, requirements, references, customer, partner, rate, and instructions. The inspector renders the mapping state and summary, load creation lifecycle state, rollback state, audit state, and related load link when available so operators can reconcile partial or completed creation attempts. Load creation attempts use `customer_tender_load_create_attempt`, successful creations use `customer_tender_load_created`, and failures use `customer_tender_load_create_failed`. The idempotency value is `edi-tender:{tender_id}:create-load:{status}:{origin}:{destination}:{references}`. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not publish or mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender load creation rollback is backend-owned and rendered on the existing `/edi` browser route from fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `load_rollback_route`, `load_rollback_reason`, `load_rollback_outcome`, `load_rollback_audit_state`, `load_rollback_orphan_guard`, `load_rollback_duplicate_guard`, and `load_rollback_acceptance_guard` alongside existing load creation and related-load state. Rollback route coverage is `GET /api/loadboard/loads/tenders/:tender_id/load-rollback` for rollback plan/evidence and `POST /api/loadboard/loads/tenders/:tender_id/load-rollback` for an authorized rollback request after partial tender-to-load creation failure. The mutation requires `x-sabertms-csrf: loads.v1`, an `idempotency-key`, company scope, `loads.update`, `edi.load_rollback`, admin, or equivalent permission, and route-scoped idempotency replay semantics. Backend rollback must prevent orphaned loads, duplicate loads, and accepted tenders without related load state by validating related load id, tender status/version, load creation state, existing load references, rollback guard fields, and current company before changing local Saber TMS records. Responses must return stable states for rollback queued, rollback completed, rollback not required, duplicate load blocked, orphan load blocked, accepted tender load missing, stale tender conflict, and audit failure. Audit operations include `customer_tender_load_rollback_attempt`, `customer_tender_load_rollback_queued`, `customer_tender_load_rollback_completed`, `customer_tender_load_rollback_blocked`, and `customer_tender_load_rollback_failed`. Rollback may cancel or detach local Saber TMS tender-load relationships according to backend policy, but it must not publish, withdraw, close, requeue, or mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender link-existing-load action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `link_existing_load_route`, `link_existing_load_candidate`, `link_existing_load_state`, `link_existing_load_audit_state`, `related_load`, and `related_load_route`; without a backend-provided link route, accepted tender state, permitted operator, compatible candidate load state, and no existing related load, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `link_existing_load_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, `source: "edi_tender"`, the tender id, and the candidate `load_id`. The backend remains responsible for company, customer, lane, reference, status, duplicate-link, and unsafe-link validation before writing any tender-load relationship. Link attempts use `customer_tender_load_link_attempt`, successful links use `customer_tender_load_linked`, and unlink audit evidence uses `customer_tender_load_unlinked`. The idempotency value is `edi-tender:{tender_id}:link-load:{candidate_load}:{status}:{origin}:{destination}:{references}`. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not publish or mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender mark-duplicate action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row uses `duplicate_resolution_route`, `duplicate_candidates`, `conflict_state`, references, lane, payload identity, and existing duplicate conflict signals; without a backend-provided duplicate route, duplicate/conflict state, permitted operator, and either a duplicate target or explicit reason, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `duplicate_resolution_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, `source: "edi_tender"`, the tender id, optional `duplicate_tender_id`, and duplicate `reason`. The backend remains responsible for preserving the original tender history, validating duplicate target or reason, company/customer/lane/reference/status compatibility, and preventing unsafe duplicate decisions before writing any duplicate marker. Mark attempts use `customer_tender_duplicate_mark_attempt`, successful decisions use `customer_tender_marked_duplicate`, and failures use `customer_tender_duplicate_mark_failed`. The idempotency value is `edi-tender:{tender_id}:mark-duplicate:{target_or_reason}:{conflict_state}`. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not publish or mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender validation-resolution action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row uses validation issue `correction_route`, `code`, `field`, `segment`, blocking state, validation state, and parsed/raw payload evidence; without a backend-provided correction route, validation exception state, permitted operator, and operator reason, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to the issue `correction_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, `source: "edi_tender"`, the tender id, `issue_code`, `field`, `reason`, and `preserve_original_payload: true`. The backend remains responsible for preserving original payload values, applying the correction or resolution, recalculating accept eligibility, and auditing every correction before any tender state changes. Resolution attempts use `customer_tender_validation_resolve_attempt`, successful resolutions use `customer_tender_validation_resolved`, and failures use `customer_tender_validation_resolve_failed`. The idempotency value is `edi-tender:{tender_id}:resolve-validation:{issue_code}:{field}:{reason}`. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not publish or mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender failed-response retry action remains on the existing `/edi` browser route and is enabled only from backend-sourced tender row fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The selected tender row may provide `response_retry_route`, `response_retry_state`, `response_retry_rate_limit_state`, `response_retry_last_failure`, `edi_api_state`, and response history events; without a backend-provided retry route, failed/error/rejected response state, permitted operator, and available retry rate-limit state, the inspector renders compact guard reasons and does not submit. When enabled, the browser posts to `response_retry_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, `source: "edi_tender"`, and the tender id. The backend remains responsible for retry eligibility, rate-limit enforcement, partner/API retry side effects, and retry audit before queueing any outbound EDI/API response. Retry attempts use `customer_tender_response_retry_attempt`, queued retries use `customer_tender_response_retry_queued`, and failures use `customer_tender_response_retry_failed`. The idempotency value is `edi-tender:{tender_id}:retry-response:{edi_api_state}:{response_retry_state}`. This adds no frontend-invented EDI mutation route, adds no STLoads publication route, and does not publish or mutate STLoads board state; STLoads remains the loadboard of record.

EDI tender task creation action remains on the existing `/edi` browser route and uses the existing dashboard task compatibility route `POST /api/dashboard/actions/create-task`. The selected tender inspector derives the unresolved task condition from backend-sourced tender row state returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`: `pricing_required`, `capacity_required`, `expiring_soon`, `validation_failed`, `duplicate_conflict`, `failed_response`, `partner_rejection`, or `cancellation_review`. The action is enabled only for operators with `tasks.create`, `tasks.admin`, legacy `search.admin`, or equivalent permission, and it posts `x-sabertms-csrf: dashboard.v1`, `idempotency-key`, and payload `{ title, source_record_kind: "edi_tender", source_record_id: tender_id, source_condition }`. Backend-provided `active_task_route` and `active_task_condition` block duplicate active tasks for the same unresolved tender condition; duplicates render state `Duplicate` and audit label `edi_tender_task_duplicate_prevented` instead of creating another task. Task creation attempts use `edi_tender_task_create_attempt`, successful tasks use `edi_tender_task_created`, and created tasks must link back to the tender through `source_record_kind=edi_tender` plus `source_record_id`. This is local Saber TMS workflow task creation only; it does not create, publish, accept, reject, withdraw, close, or mutate STLoads board records, and STLoads remains the loadboard of record.

EDI tender internal notes remain on the existing `/edi` browser route and are sourced from the selected tender row returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. The tender row may include `internal_notes[]`, `internal_note_create_route`, and `internal_note_audit_state`; note rows include note id, author, created timestamp, redacted body, visibility, restricted flag, and optional backend-provided delete route. Operators with `loads.notes`, `edi.notes`, `loads.update`, admin, or equivalent permission can view non-restricted internal notes and create notes. Restricted notes are hidden unless the operator has `loads.admin`, legacy `search.admin`, or `edi.notes.admin`. Note creation posts to `POST /api/loadboard/loads/tenders/:tender_id/notes` or the backend-provided `internal_note_create_route` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, payload `{ source: "edi_tender", tender_id, body, visibility: "internal" }`, and redacted note text. Backend-provided note delete routes are surfaced as route text only until a delete action contract is supported; deletion, when supported by the backend, must audit `edi_tender_note_deleted`. Create attempts use `edi_tender_note_create_attempt`, successful creates use `edi_tender_note_created`, and note bodies must redact credentials, tokens, contact values, raw provider payloads, pricing details, and restricted financial values before display or audit. This adds no frontend-invented STLoads route and does not create, publish, accept, reject, withdraw, close, or mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender lifecycle state machine remains on the existing `/edi` browser route and the load-owned tender routes. The frontend recognizes backend tender states `received`, `parsed`, `validation_failed`, `pending_review`, `pricing_required`, `capacity_required`, `auto_accept_eligible`, `accepted`, `rejected`, `response_sent`, `response_failed`, `acknowledged`, `canceled`, `updated`, `duplicate`, and `closed` from rows returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Legal next actions are derived from the lifecycle contract before operator actions render: accept and reject controls only remain actionable when the current backend state can transition to `accepted` or `rejected`; unknown backend states and illegal transitions are blocked with lifecycle guard text. Existing mutation routes remain `POST /api/loadboard/loads/tenders/:tender_id/accept` and `POST /api/loadboard/loads/tenders/:tender_id/reject` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, Loads write permissions, and existing audit events. Backend implementations must reject invalid current-state transitions before writing tender state. No new HTTP route is introduced, no frontend-only transition mutates STLoads, and STLoads remains the loadboard of record.

EDI inbound tender receipt workflow uses `POST /api/loadboard/loads/tenders/inbound` for authenticated EDI/API intake and the existing `/edi` browser route for operator review. The inbound route records source, trading partner, control number, payload hash, received timestamp, correlation id, malformed-message state, malformed reason, raw-payload retention policy, and raw-payload stored state before parsing or accept/reject decisions. Rows returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` may include `inbound_receipt` with those fields, and the Payload inspector displays that metadata with malformed reasons redacted. Raw payload text remains restricted to `loads.raw_payload`, `edi.raw_payload`, `loads.admin`, or legacy `search.admin`; other operators see `Raw` and audit state as restricted while still seeing safe receipt metadata. Receipt audit evidence is exposed through the backend-provided `inbound_receipt.audit_route`, conventionally `GET /api/loadboard/loads/tenders/:tender_id/inbound-receipt/audit`, and raw payload audit evidence remains on `raw_payload_audit_route`. The backend must reject malformed inbound payloads into validation or dead-letter workflow without accepting, rejecting, creating, publishing, withdrawing, closing, or otherwise mutating STLoads board records; STLoads remains the loadboard of record.

EDI tender parsing workflow uses backend parsing routes and renders parser evidence on the existing `/edi` browser route. Rows returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` may include `parser_version`, `parse_result`, `parse_route`, `parse_failure_route`, `parse_failure_destination`, `parse_audit_state`, `control_numbers[]`, and `parsed_payload_fields[]`; parsed field rows include normalized field name, normalized value, source segment, optional raw payload path, and field-level parse or validation errors. The Payload inspector displays parser version/result, a backend-provided `POST /api/loadboard/loads/tenders/:tender_id/parse` parse route when present, failure destination, parse audit state, control numbers, references, and raw-to-parsed mapping evidence for operators with load/search read access. Operators without read access see field mappings as restricted, and raw payload remains behind `loads.raw_payload`, `edi.raw_payload`, `loads.admin`, or legacy `search.admin`. Parse failures must route to validation workflow or dead-letter handling through the backend-provided `parse_failure_route`, conventionally `POST /api/loadboard/loads/tenders/:tender_id/dead-letter`, before any accept/reject action is allowed. Parsing does not publish, accept, reject, create, withdraw, close, or otherwise mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender payload replay and backfill workflow is backend-owned and rendered on the existing `/edi` browser route from fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `payload_replay_state`, `payload_replay_scope`, `payload_replay_route`, `payload_replay_idempotency_key`, `payload_backfill_state`, `payload_backfill_route`, `payload_backfill_idempotency_key`, `payload_replay_success_count`, `payload_replay_skipped_count`, `payload_replay_conflict_count`, `payload_replay_failure_count`, and `payload_replay_audit_state`. Replay route coverage is `GET /api/loadboard/loads/tenders/:tender_id/payload-replay` for the latest replay plan/evidence, `POST /api/loadboard/loads/tenders/:tender_id/payload-replay` to reprocess one tender's inbound and outbound payload lineage after parser changes, provider outage recovery, webhook failure, or migration correction, `GET /api/loadboard/loads/tenders/payload-backfill` for authorized backfill run search, `POST /api/loadboard/loads/tenders/payload-backfill` to queue a bounded replay/backfill run, and `GET /api/loadboard/loads/tenders/payload-replay-runs/:run_id` to inspect run totals and item-level operator-safe results. Replay and backfill mutations require `x-sabertms-csrf: loads.v1`, an `idempotency-key`, company scope, `loads.update`, `edi.replay`, admin, or equivalent permission, and stable route-scoped idempotency replay semantics with `x-sabertms-idempotency-replay: true` for exact duplicate submissions. Request bodies must declare source reason such as `parser_change`, `provider_outage`, `webhook_failure`, or `migration`, bounded tenant/customer/trading-partner scope for backfill, and whether inbound, outbound, acknowledgment, or response payloads are eligible. Responses report `success_count`, `skipped_count`, `conflict_count`, `failure_count`, run id, route, and redacted failure summaries; conflicts must not be retried blindly under the same run. Audit operations include `customer_tender_payload_replay_planned`, `customer_tender_payload_replay_queued`, `customer_tender_payload_replay_completed`, `customer_tender_payload_replay_skipped`, `customer_tender_payload_replay_conflict`, `customer_tender_payload_replay_failed`, and `customer_tender_payload_backfill_queued`. Replay/backfill may reparse local Saber TMS tender payload evidence and enqueue local partner response work according to backend policy, but it must not publish, create, withdraw, close, requeue, or mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender dead-letter queue workflow is backend-owned and rendered on the existing `/edi` browser route from fields returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}`. Tender rows may include `dead_letter_state`, `dead_letter_direction`, `dead_letter_reason`, `dead_letter_retry_eligible`, `dead_letter_retry_count`, `dead_letter_next_retry_at`, `dead_letter_retry_route`, `dead_letter_suppress_route`, `dead_letter_correction_route`, and `dead_letter_audit_state`. Queue route coverage is `GET /api/loadboard/loads/tenders/dead-letter?status={status}&direction={direction}&partner={partner}&limit={limit}&cursor={cursor}` for the operator queue, `GET /api/loadboard/loads/tenders/:tender_id/dead-letter` for a tender-scoped failure record, `POST /api/loadboard/loads/tenders/:tender_id/dead-letter/retry` for authorized retry, `POST /api/loadboard/loads/tenders/:tender_id/dead-letter/suppress` for authorized suppression, and `POST /api/loadboard/loads/tenders/:tender_id/dead-letter/correct` for authorized correction before reprocessing. Dead-letter records store failed inbound and outbound message references, direction, trading partner, control numbers, operator-safe failure reason, retry eligibility, retry count, next retry timestamp, and raw/parsed payload references without exposing unrestricted raw payload text. Retry, suppress, and correction mutations require `x-sabertms-csrf: loads.v1`, an `idempotency-key`, company scope, `loads.update`, `edi.dead_letter`, admin, or equivalent permission, and route-scoped idempotency replay semantics. Responses must return stable machine states for retry queued, suppression recorded, correction accepted, not retryable, stale dead-letter state, and validation conflict. Audit operations include `customer_tender_dead_letter_created`, `customer_tender_dead_letter_retry_attempt`, `customer_tender_dead_letter_retry_queued`, `customer_tender_dead_letter_suppressed`, `customer_tender_dead_letter_corrected`, and `customer_tender_dead_letter_failed`. Dead-letter retry/correction may reparse or requeue local Saber TMS tender payload handling, but it must not publish, accept, reject, create, withdraw, close, requeue, or mutate STLoads board records; STLoads remains the loadboard of record.

EDI tender validation workflow is backend-owned and renders validation evidence on the existing `/edi` browser route. Rows returned by `GET /api/loadboard/loads/tenders?sort={sort_key}&limit={limit}&cursor={cursor}` may include `validation_state`, `validation_route`, `validation_audit_state`, `validation_checks[]`, and `validation_errors[]`. Validation checks cover required fields, customer mapping, partner mapping, locations, dates, timezones, equipment, mode, references, rate fields, duplicate conditions, and any partner-specific safety rules; each check carries category, state, and operator-safe detail. Field-level validation errors carry code, field, segment, blocking flag, correction route, and sanitized message. The inspector exposes the backend-provided validation route, conventionally `POST /api/loadboard/loads/tenders/:tender_id/validate`, and correction routes only to operators with load update/admin permission. Blocking validation errors prevent unsafe accept and response retry actions in the browser, and backend write routes must reject the same invalid current validation state before accepting, rejecting, retrying, or creating related load records. Validation audit state records `customer_tender_validation_attempt`, `customer_tender_validation_failed`, `customer_tender_validation_passed`, and correction outcomes such as `customer_tender_validation_resolved`. Validation does not publish, accept, reject, create, withdraw, close, or otherwise mutate STLoads board records by itself; STLoads remains the loadboard of record.

Loads template and recurring load workflow:

```text
GET /api/loadboard/loads/templates
POST /api/loadboard/loads/templates
POST /api/loadboard/loads/templates/:template_id/create-load
POST /api/loadboard/loads/templates/:template_id/recurrences
```

`GET /api/loadboard/loads/templates` lists company-scoped reusable load templates from `load_templates`, including customer, lane, equipment, reference patterns, stop patterns, recurrence state, and route targets. `POST /api/loadboard/loads/templates` creates audited reusable templates for repeat lanes and customer patterns. `POST /api/loadboard/loads/templates/:template_id/create-load` creates a company-scoped load from the selected template, rejects duplicate load numbers, writes `load_created_from_template`, and preserves template lane, equipment, references, and stops in the event audit payload. `POST /api/loadboard/loads/templates/:template_id/recurrences` upserts a company-scoped recurrence record in `load_template_recurrences`, supports daily, weekly, biweekly, and monthly frequency values, and audits `load_template_recurrence_configured`. All write routes require `x-sabertms-csrf: loads.v1`, `loads.create` or legacy `search.loads`, the Loads write rate-limit bucket, and non-empty company scope. Migration `0030_load_templates.sql` creates `load_templates` and `load_template_recurrences`; rollback is documented in `docs/migration-rollbacks/0030_load_templates.sql`. The `/loads` inspector exposes Templates state, customer, lane, equipment, references, recurrence, and create-load/recurrence routes without placeholder records.

Loads equipment requirements:

`POST /api/loadboard/loads` accepts optional equipment requirement fields `equipment_type`, `hazmat_required`, `team_required`, `reefer_required`, `temperature_set_point`, `temperature_min`, `temperature_max`, `temperature_unit`, `length_ft`, `weight_lbs`, and `special_requirements`; the values are stored in the load creation event payload rather than demo state. The `/loads/new` browser route captures the same route-compatible fields from the Equipment section, preserves them in the authenticated session draft, and shows review blockers for incomplete equipment, invalid temperature controls, or hazmat compliance before create. Temperature values are integer set point, min, and max values; `temperature_unit` must be `F` or `C` when any temperature field or reefer requirement is present; `reefer_required=true` requires `temperature_set_point`; and set point must fall inside the min/max window when both bounds are supplied. Invalid submissions return route-safe machine codes such as `temperature_unit_required`, `temperature_unit_invalid`, `temperature_set_point_required`, `temperature_set_point_out_of_range`, `temperature_invalid`, or `temperature_range_invalid`. `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, and `GET /api/loadboard/loads/export` expose `equipment_requirements`, `carrier_eligible`, and `carrier_eligibility_reason` from load events. The `/loads` table has an Equip column, the Summary inspector shows the requirement string including reefer set point and temperature range, and dispatch is blocked when an assigned carrier does not satisfy the required equipment. Carrier equipment is read from load event fields `carrier_equipment`, `assigned_equipment`, or `trailer_equipment`; missing carrier equipment with a requirement is treated as ineligible. No new backend route is added.

Loads hazmat compliance:

```text
POST /api/loadboard/loads/:id/carrier-compliance/override
```

`POST /api/loadboard/loads` accepts optional hazmat fields `hazmat_required`, `hazmat_un_number`, `hazmat_class`, `hazmat_packing_group`, `hazmat_quantity`, and `hazmat_emergency_contact` in the local load creation payload. The `/loads/new` Equipment section captures the same fields and keeps them in the authenticated browser draft until create or discard. When `hazmat_required=true`, create validation requires a `UN####` number, valid hazard class, packing group `I`, `II`, or `III`, quantity, and emergency contact; missing or invalid values return route-safe machine codes such as `hazmat_un_number_required`, `hazmat_class_invalid`, `hazmat_packing_group_required`, `hazmat_quantity_required`, or `hazmat_emergency_contact_required`. When `hazmat_required=false` or omitted, hazmat details are optional and do not block create. Hazmat loads require compliant hazmat data and a received `hazmat_certification` document before dispatch unless an authorized override exists. `POST /api/loadboard/loads/:id/carrier-compliance/override` records the override as `hazmat_compliance_override`, requires authentication, `x-sabertms-csrf: loads.v1`, `loads.override` or admin permission, the Loads write rate-limit bucket, a company-scoped parent load, a non-empty safe reason, and current-update conflict protection. The override is written to the load event stream and search audit log. `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, and `GET /api/loadboard/loads/export` expose hazmat compliance state for operator readiness checks without making STLoads the local source of truth. Hazmat create fields are recorded in Saber TMS load events only; STLoads publication remains a separate operator action through `POST /api/loadboard/stloads/push?load_id={load_id}` and does not receive hazmat data from `/loads/new` unless that external handoff explicitly supports it.

New Load financial entry:

`/loads/new` shows customer rate, carrier cost, fuel, detention, layover, lumper, tolls, other expected accessorials, accessorial notes, currency, and non-posted margin preview only to users with `loads.accounting`, legacy `search.accounting`, or admin permission. Users without accounting permission see a denied financial section and the browser sends no restricted financial draft fields. `POST /api/loadboard/loads` accepts optional `customer_rate`, `carrier_cost`, `fuel_surcharge`, `detention_expectation`, `layover_expectation`, `lumper_expectation`, `tolls_expectation`, `other_accessorial_expectation`, `accessorial_expectations`, and `currency` only from accounting-permitted users; non-permitted financial payloads return `403 load_financial_permission_forbidden`. Amount fields must be non-negative decimal values without thousands separators, currency must be a three-letter code, and invalid values return `customer_rate_invalid`, `carrier_cost_invalid`, `fuel_surcharge_invalid`, `detention_expectation_invalid`, `layover_expectation_invalid`, `lumper_expectation_invalid`, `tolls_expectation_invalid`, `other_accessorial_expectation_invalid`, or `currency_invalid`. When any financial field is submitted, both `customer_rate` and `carrier_cost` are required for route-safe data quality and missing values return `customer_rate_required` or `carrier_cost_required`. Margin preview is calculated only when explicit customer rate and carrier cost are present, subtracts explicit fuel when supplied, is labeled non-posted in the review rail, is recorded as `margin_preview` with `margin_preview_state=not_posted` in local creation event data, and does not fabricate missing financial values. Expected accessorial amounts are preserved in the local `load_created` event for later accounting review; they are not posted accessorial records and do not publish to STLoads. Post-create accessorial records remain on `GET /api/loadboard/loads/:id/accessorials`, `POST /api/loadboard/loads/:id/accessorials`, and `PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id`. No new HTTP route is added; this hardens the existing `POST /api/loadboard/loads` create contract and keeps STLoads publication separate.

New Load carrier assignment preparation:

`/loads/new` allows a load to be created with `carrier_assignment_state=unassigned` when dispatch has not covered it. The Carrier section captures optional `carrier`, `driver_contact`, `carrier_contact`, `carrier_equipment`, and `carrier_compliance_state` for local Saber TMS creation. `POST /api/loadboard/loads` accepts those same optional fields plus `carrier_assignment_state` and records them on the local `load_created` event; it does not publish to STLoads or add any `stloads_*` create payload. Setting `carrier_assignment_state=dispatch_ready` is blocked unless a carrier is present, carrier equipment satisfies the New Load equipment requirement, and carrier compliance is `eligible`. Unsafe dispatch-ready submissions return route-safe errors such as `carrier_required`, `carrier_equipment_mismatch`, `carrier_compliance_failed`, or `carrier_compliance_missing`. Unassigned creation remains valid and is recorded with `carrier_eligible=false` and `carrier_eligibility_reason=Carrier unassigned`. Later carrier assignment changes continue to use `PATCH /api/loadboard/loads/:id/carrier-assignment`; STLoads publication remains separate through `POST /api/loadboard/stloads/push?load_id={load_id}`.

New Load document readiness setup:

`/loads/new` loads company document requirement configuration from `GET /api/loadboard/loads/requirements` and combines configured required documents with safe customer/operator-entered document additions. The checklist normalizes BOL, POD, rate confirmation, lumper receipt, hazmat certification, and company-specific safe document tokens; when no company configuration or draft entry is available, Saber TMS defaults to BOL, POD, and rate confirmation, and hazmat loads automatically add hazmat certification. The browser checklist marks configured and entered documents as required, known non-required document types such as invoice as optional, and unsafe document tokens as blocked. `POST /api/loadboard/loads` accepts optional `required_documents` and `document_upload_required`; `required_documents` is recorded in the local `load_created` event and is read by `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads`, and `GET /api/loadboard/loads/export` through the existing document readiness contract. Normal entered loads do not require upload at create time. If company configuration explicitly requires upload before create and `document_upload_required=true`, create validation returns `required_document_upload_required`; unsafe document tokens return `invalid_required_document_type`. Later document work remains on `GET /api/loadboard/loads/:id/documents`, `POST /api/loadboard/loads/:id/documents`, `PATCH /api/loadboard/loads/:id/documents/:document_id`, and `DELETE /api/loadboard/loads/:id/documents/:document_id`.

New Load tender and template intake modes:

`/loads/new` supports intake modes `blank`, `customer_tender`, `template`, and `recurring_template`. Blank intake creates locally through `POST /api/loadboard/loads`. Customer tender intake routes source actions through `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject`; template intake routes through `GET /api/loadboard/loads/templates` and `POST /api/loadboard/loads/templates/:template_id/create-load`; recurring template setup routes through `POST /api/loadboard/loads/templates/:template_id/recurrences`. Direct local create may also carry optional `source_mode`, `source_id`, and `source_label` for audited source preservation in the `load_created` event without triggering STLoads publication. Non-blank intake requires `source_id` and returns `source_record_required` when missing. Customer tender intake rejects known already-created tender sources with `duplicate_tender_source`; unsafe source labels return `invalid_source_label`. Source routes are recorded as local Saber TMS metadata only, and STLoads publication remains separate through `POST /api/loadboard/stloads/push?load_id={load_id}`.

New Load validation and review before submit:

`/loads/new` builds a browser-side validation review before create using stable machine-code issue values. It adds no new backend route. The review separates hard blockers from warnings, maps blockers to field ids such as `load_number`, `customer`, `customer_contact`, `origin`, `destination`, `pickup_window`, `delivery_window`, `additional_stops`, `equipment_type`, `customer_rate`, `carrier_cost`, `carrier_equipment`, and `document_upload_required`, and disables Create only when blocker codes are present. The Review panel also renders a compact draft-tied diff of entered Identity, Customer, Lane, Stops, Equipment, Financials, Carrier, and Documents values, omits blank draft fields, hides financial rows without accounting permission, and hides document rows without document permission. Data quality blockers include `customer_required`, `origin_required`, `destination_required`, `pickup_at_required`, `delivery_at_required`, `delivery_before_pickup`, `reference_required`, `contact_required`, `stop_type_invalid`, `stop_location_required`, `stop_window_invalid`, `equipment_type_required`, `customer_rate_required`, and `carrier_cost_required`. Warning codes such as `carrier_unassigned` and `default_document_set` do not block submit. The final create route remains `POST /api/loadboard/loads`; server validation remains authoritative for CSRF, idempotency, permission, company scope, duplicate load number, source metadata, equipment, financial, carrier, document readiness, and unsafe required-field gaps.

New Load unsaved navigation protection:

`/loads/new` adds browser-owned unsaved-navigation protection without adding a backend route. Dirty local drafts are protected by a `beforeunload` guard and the New Load leave action requires explicit discard confirmation before navigating away to `/loads` or other non-New-Load routes. Internal navigation that stays inside `/loads/new` or an in-page `#anchor` does not require discard. Successful `POST /api/loadboard/loads` creation clears the local draft and removes the protection before routing to `/loads/:load_id`; explicit discard also removes the local session draft and clears the protection. Failed create attempts keep the draft and keep the navigation protection active. No draft is written to `GET /api/loadboard/loads`, and no STLoads route is triggered by this protection.

New Load enterprise UI structure:

`/loads/new` uses compact collapsible sections for Intake, Identity, Customer, Lane, Stops, Equipment, Financials, Carrier, Documents, Notes, Review, and Submit. This adds no backend route. Each section header stays visible when collapsed and shows its current ready/blocker state so active blockers are not hidden. Repeated data uses dense table-style controls: Identity exposes a reference summary table, Stops uses primary-stop and additional-stop row structures with add, remove, move up, and move down controls that preserve stable stop ids while editing, Documents uses a document readiness table, and Review uses compact route/state rows. Section blocker summaries are derived from the same browser validation codes that gate `POST /api/loadboard/loads`; the API route remains the authoritative create contract. No demo rows, placeholder business entities, or marketing copy are introduced.

New Load keyboard and accessibility behavior:

`/loads/new` adds no backend route for keyboard and accessibility behavior. Required New Load fields follow a stable focus order before submission: source record, load number, customer, customer contact, references, origin, destination, pickup window, delivery window, equipment type, customer rate, carrier cost, additional stops, and document upload requirement. When browser validation blocks create, the page focuses the first invalid field before the request reaches `POST /api/loadboard/loads`. Required fields expose stable DOM ids, `aria-invalid`, and field-specific error ids through `aria-describedby`; errors remain visible as text and are not conveyed by color alone. Stop add, remove, move up, and move down controls are compact keyboard-reachable buttons with explicit accessible labels. The backend create route remains authoritative for validation, permission, CSRF, idempotency, and company scope.

New Load responsive behavior:

`/loads/new` adds no backend route for responsive layout behavior. The browser route keeps the primary New Load form and review panel inside scrollable page-owned surfaces, uses a sticky review rail only on desktop, collapses the form and review areas into a single tablet column, and keeps the submit/discard action bar reachable without fixed rails or panels trapping the workflow. On narrow screens, the action buttons wrap instead of covering form fields, field grids collapse to one column, and review summary rows stack for readable labels and values. Final creation, validation, template creation, and tender intake continue to use the existing New Load routes documented above; no STLoads publication route is triggered by responsive layout changes.

New Load backend test coverage:

`backend/src/api/loadboard.rs` includes backend tests for the New Load create and intake route contract. `POST /api/loadboard/loads` coverage verifies authenticated create flow requirements, company scope, `loads.create` permission, `x-sabertms-csrf: loads.v1`, `idempotency-key`, required data-quality validation, malformed timestamp handling such as `pickup_at_invalid`, duplicate load number rejection through `duplicate_load_number`, load insertion, create events, audit, and idempotency replay storage. Failure-path coverage includes `missing_company_scope`, `loads_permission_forbidden`, `loads_csrf_required`, `loads_idempotency_required`, and route-safe malformed payload errors. Intake-path coverage verifies customer tender validation and conversion through `POST /api/loadboard/loads/tenders/:tender_id/accept`, plus template validation and creation through `POST /api/loadboard/loads/templates/:template_id/create-load`. These tests do not add a new route; they pin the existing New Load backend contract and keep STLoads publication separate from local load creation.

New Load frontend test coverage:

`frontend/src/pages/loads.rs` includes frontend tests for the `/loads/new` browser route without adding a backend route. Coverage pins required field validation before `POST /api/loadboard/loads`, permission-filtered accounting and document controls, local draft preservation and discard behavior, successful create response handling through `/loads/:load_id`, and failed create value preservation with route-safe error messages. The frontend tests verify `x-sabertms-csrf: loads.v1`, `idempotency-key`, sanitized payload fields, hidden restricted fields, non-rendered local drafts, and no implicit STLoads publication. STLoads publication remains separate through `POST /api/loadboard/stloads/push?load_id={load_id}`.

New Load data quality gate:

`POST /api/loadboard/loads` rejects unsafe create submissions before idempotency reservation or database insertion when required production facts are missing. Required create facts are customer identity (`customer_id` or `customer`), origin (`origin_location_id` or `origin`), destination (`destination_location_id` or `destination`), pickup timestamp, delivery timestamp, at least one reference, at least one operational contact, and equipment type. Pickup and delivery timestamps accept route-compatible RFC3339 values and browser `datetime-local` values; invalid timestamps return `pickup_at_invalid` or `delivery_at_invalid`, and delivery earlier than pickup returns `delivery_before_pickup`. When financial fields are submitted, both customer rate and carrier cost are required. The route returns HTTP 400 with one route-safe machine code at a time, including `customer_required`, `origin_required`, `destination_required`, `pickup_at_required`, `delivery_at_required`, `reference_required`, `contact_required`, `equipment_type_required`, `customer_rate_required`, or `carrier_cost_required`. This adds no new HTTP route; it hardens the existing browser route `/loads/new` and API route `POST /api/loadboard/loads`.

New Load create submission behavior:

`/loads/new` submits sanitized browser draft data to `POST /api/loadboard/loads` with `x-sabertms-csrf: loads.v1` and `idempotency-key`. The route requires authentication, non-empty company scope, and `loads.create` or compatible legacy load permission. The browser sends only route-supported create fields: `load_number`, `status`, customer/lane display fields, pickup and delivery timestamps, references, equipment, hazmat, financial fields when accounting permission is present, carrier assignment fields, document readiness fields, and source metadata. Browser-only notes and STLoads publication fields are not sent. Successful create responses with `id` or `load_id` route to `/loads/:load_id`; failed responses preserve the draft and surface route-safe error text such as `409 duplicate_load_number`. STLoads publication remains a separate operator action through `POST /api/loadboard/stloads/push?load_id={load_id}`.

New Load create success routing:

`POST /api/loadboard/loads` success responses must include `id` or `load_id`; `load_number` is preserved in the frontend success state when returned and otherwise falls back to the submitted draft load number. The browser records `Created {load_number}` in local submit state, stores `/loads/:load_id` as the success route target, clears the session draft only after the successful response is parsed, removes the scoped draft storage key, clears the idempotency key, and navigates to `/loads/:load_id`. Success routing adds no new backend route and does not publish to STLoads; STLoads publication remains separate through `POST /api/loadboard/stloads/push?load_id={load_id}`. A successful HTTP response that omits `id` and `load_id` is treated as route-unsafe and leaves the operator on `/loads/new` with `201 load_id_missing`.

New Load create failure handling:

`/loads/new` preserves every entered draft value after failed `POST /api/loadboard/loads` attempts and keeps the operator on the New Load route. Validation, permission, conflict, rate limit, backend, malformed success, and network failures surface route-safe messages such as `400 customer_required`, `403 loads_permission_forbidden`, `409 duplicate_load_number`, `429 rate_limited`, `500 load_create_failed`, `201 load_id_missing`, or `request_failed`; raw server details, SQL, stack traces, provider payloads, and secrets are not shown. Failed create attempts clear only the in-flight submit flag and idempotency in-flight lock so retry remains available. Retryable failures are rate limit, transport failure, timeout, and 5xx backend failure; validation, permission, and conflict failures are not marked retryable until the operator changes data. No new backend route is added, and failed create handling does not publish to STLoads.

New Load idempotency and duplicate-submit protection:

`/loads/new` owns one `idempotency-key` per unsent browser draft and sends that same key on `POST /api/loadboard/loads` until the draft is created or discarded. The browser disables repeat Create clicks only while the same idempotency key is in flight, preserving retry after route failure without minting a duplicate create attempt. Successful backend replay responses from the existing loads idempotency route are treated as the same created load when the JSON body includes `id` or `load_id`, and the browser routes to `/loads/:load_id`. Create success clears the local draft and idempotency key; discard removes both without creating a backend row. Backend enforcement remains on `POST /api/loadboard/loads` with `x-sabertms-csrf: loads.v1`, `idempotency-key`, company scope, permission checks, duplicate-load validation, and replay headers. STLoads publication remains separate through `POST /api/loadboard/stloads/push?load_id={load_id}`.

New Load CSRF enforcement:

`/loads/new` sends `x-sabertms-csrf: loads.v1` on `POST /api/loadboard/loads` and `POST /api/loadboard/loads/import/validate`. The backend rejects missing or mismatched Loads CSRF headers with `403 loads_csrf_required` before company-scoped create or validation work continues. The import validation route remains validation-only and creates no load rows; the create route still also requires `idempotency-key` for duplicate-submit protection. Template-create, tender-accept, load update, document, attachment, accessorial, tracking, alert, and STLoads push mutation routes use the same Loads CSRF token. Safe reads and STLoads webhooks do not require the header.

New Load company-scope enforcement:

`/loads/new` derives tenant scope only from `GET /api/auth/session` and the authenticated backend user. `POST /api/loadboard/loads` rejects payload tenant override keys such as `company_name`, `company_id`, `company`, `tenant_id`, or `tenant` with `400 company_scope_override_forbidden`; the route inserts `loads.company_name` only from the session user's non-empty `company_name`, and missing session scope returns `403 missing_company_scope`. Customer and location ids submitted on create are checked inside the same company through `customers.id + company_name` and `locations.id + company_name`; cross-company or missing ids return `customer_not_found`, `origin_location_not_found`, or `destination_location_not_found` before load insert. Carrier lookup uses `GET /api/carriers?q={query}&limit=8` and `GET /api/carriers/:id`, both scoped by authenticated company; selected carrier ids remain local New Load assignment context until a persisted carrier-id create field is introduced. New Load template and tender creation remain company-scoped through `GET /api/loadboard/loads/templates`, `POST /api/loadboard/loads/templates/:template_id/create-load`, `GET /api/loadboard/loads/tenders`, and `POST /api/loadboard/loads/tenders/:tender_id/accept`, all using the authenticated company in backend lookup predicates. STLoads publication remains separate through `POST /api/loadboard/stloads/push?load_id={load_id}`.

New Load customer lookup:

`/loads/new` uses `GET /api/customers?q={query}&limit=8` for customer search from the Customer field and stores the selected customer id separately from the display name in the local draft. The lookup route returns real company-scoped customer records only, requires authentication, `search.network` permission, non-empty session `company_name`, and a two-character minimum query; short queries return an empty customer list without database work. `GET /api/customers/:id` is also company-scoped by authenticated session company for customer detail reads. Selecting a customer writes `customer_id`, customer name, and an available customer email as contact without creating a load. Final create sends the selected `customer_id` on `POST /api/loadboard/loads`; the backend verifies the id belongs to the authenticated company before inserting the load. Empty lookup results render `No customers`, permission failures render `Not permitted`, and network/backend failures render `Unavailable`; none of those states create placeholder customers or fake customer rows.

New Load location lookup:

`/loads/new` uses `GET /api/locations?q={query}&limit=8` for origin, destination, and additional stop location search. The lookup route returns real company-scoped location records only, requires authentication, `search.network` permission, non-empty session `company_name`, and a two-character minimum query; short queries return an empty location list without database work. `GET /api/locations/:id` is also company-scoped by authenticated session company for location detail reads. Selecting an origin or destination writes `origin_location_id` or `destination_location_id` separately from the display label and final create sends those ids on `POST /api/loadboard/loads`; the backend verifies both ids belong to the authenticated company before inserting the load. Additional stop rows preserve selected `location_id` in draft state for later stop persistence while still rendering the selected label. Empty lookup results render `No locations`, permission failures render `Not permitted`, and network/backend failures render `Unavailable`; none of those states create placeholder locations or fake stop rows.

New Load carrier lookup:

`/loads/new` uses `GET /api/carriers?q={query}&limit=8` for Carrier section search. The lookup route returns real company-scoped carrier records only, requires authentication, `search.network` permission, non-empty session `company_name`, and a two-character minimum query; short queries return an empty carrier list without database work. `GET /api/carriers/:id` is also company-scoped by authenticated session company for carrier detail reads. Lookup responses expose persisted carrier identity fields plus route-derived `insurance_state`, `authority_state`, `safety_state`, and `compliance_state` values so the New Load page can block unsafe dispatch-ready creation without placeholder compliance records. Selecting a carrier writes `carrier_id` in local draft context, fills carrier name/contact, preserves unassigned creation, and maps failed compliance to `carrier_compliance_failed` before `POST /api/loadboard/loads`. The current create route records supported carrier text, contact, equipment, assignment state, and compliance state; selected carrier id persistence remains reserved for the later carrier-assignment route contract. Empty lookup results render `No carriers`, permission failures render `Not permitted`, and network/backend failures render `Unavailable`; none of those states create placeholder carriers or fake carrier rows.

New Load local draft handling:

`/loads/new` stores unsent drafts only in authenticated browser session storage under `sabertms-new-load-draft-{user-or-workspace}` and adds no backend draft route. On authenticated session hydration, valid non-empty saved draft JSON recovers into the local New Load form; invalid draft JSON and empty default drafts are ignored. The draft state is labeled as `Unsent local draft` until `POST /api/loadboard/loads` returns a created load, then the local draft is cleared and the operator routes to `/loads/:load_id`. Explicit discard removes the scoped session draft key, resets the form to an empty local draft, clears the idempotency key, sets `Discarded` state, and does not call `POST /api/loadboard/loads` or create any backend row. Local drafts have no backend load id, are never rendered in `GET /api/loadboard/loads`, and must not appear as rows in the production Loads table. A future persisted draft workflow would require a separate company-scoped draft route; this task intentionally creates none.

New Load permission and role behavior:

`/loads/new` requires the authenticated operator to have `loads.create`, `loads.admin`, compatible legacy `search.loads`, or compatible legacy `search.admin` before the workspace is shown. Operators without create permission receive a safe `Not permitted` state on the browser route, the Loads command bar hides the New Load entry, and browser submit planning returns `loads_permission_forbidden` before calling `POST /api/loadboard/loads`. The backend remains authoritative and still enforces `loads.create` or compatible legacy permission on `POST /api/loadboard/loads`.

Restricted New Load controls follow `docs/loads-role-management.md`. Financial fields and margin preview require `loads.accounting`, `loads.admin`, legacy `search.accounting`, or legacy `search.admin`. Document checklist and upload-before-create controls require `loads.documents`, `loads.admin`, legacy `search.documents`, or legacy `search.admin`. STLoads preparation controls require `loads.stloads`, `loads.admin`, legacy `search.loads`, or legacy `search.admin`. Admin-only controls require `loads.admin` or legacy `search.admin`. Browser create payloads omit financial fields without accounting permission and omit document checklist/upload fields without document permission. No new HTTP route is added; this hardens the existing browser route `/loads/new` and API route `POST /api/loadboard/loads`.

Loads contact selection:

```text
PATCH /api/loadboard/loads/:id/contacts
```

`PATCH /api/loadboard/loads/:id/contacts` records load-specific `customer_contact`, `carrier_contact`, optional `driver_contact`, and `after_hours_contact` values as a `load_contacts_updated` event. The route requires authentication, `x-sabertms-csrf: loads.v1`, `loads.update` or legacy `search.loads`, the Loads write rate-limit bucket, company scope, safe contact text, and optimistic concurrency through `expected_updated_at`. The event may include `customer_contact_id` and `carrier_contact_id` when the operator selected existing contacts, and `contact_history_note` for the inspector history line. `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, and `GET /api/loadboard/loads/export` expose `customer_contact`, `carrier_contact`, `after_hours_contact`, and `contact_history`; list search also matches selected customer, carrier, and after-hours contact text. The `/loads` inspector includes a Contacts section with Customer, Carrier, After hours, History, and the `/loads/:load_id/contacts` action target.

Loads notes visibility:

```text
GET /api/loadboard/loads/:id/notes
POST /api/loadboard/loads/:id/notes
PATCH /api/loadboard/loads/:id/notes/:note_id/visibility
```

`GET /api/loadboard/loads/:id/notes` returns company-scoped load notes recorded in `load_events` as `load_note_created`, ordered newest first, with current visibility derived from the latest `load_note_visibility_changed` event for each note. Supported visibility values are `internal`, `customer`, and `carrier`. Internal note bodies are redacted for users without internal-note visibility while customer and carrier note bodies remain visible to permitted load readers. `POST /api/loadboard/loads/:id/notes` creates a note with safe body text, visibility, `expected_updated_at`, `x-sabertms-csrf: loads.v1`, `loads.update` or legacy `search.loads`, the Loads write rate-limit bucket, company scope, and audit event `load_note_created`. `PATCH /api/loadboard/loads/:id/notes/:note_id/visibility` changes only the visibility of an existing company-scoped note, records the optional reason, enforces the same write controls, and audits `load_note_visibility_changed`. The `/loads` inspector exposes Notes with internal/customer/carrier counts, latest external-facing note, create route `/loads/:load_id/notes`, and visibility route `/loads/:load_id/notes/:note_id/visibility` without leaking internal note bodies in the table summary.

Loads exception management workflow:

```text
GET /api/loadboard/loads/:id/exceptions
POST /api/loadboard/loads/:id/exceptions
POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve
POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate
```

`GET /api/loadboard/loads/:id/exceptions` lists company-scoped exception records from `load_exceptions` for the selected load. `POST /api/loadboard/loads/:id/exceptions` opens a load exception with late pickup, late delivery, missing document, billing hold, carrier issue, and custom reason codes, and tracks owner, severity, due time, and resolution note workflow state. `POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve` marks an exception resolved with a required resolution note. `POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate` updates owner, severity, due time, and note while marking the exception escalated. Write routes require `x-sabertms-csrf: loads.v1`, `loads.update` or legacy `search.loads`, the Loads write rate-limit bucket, and company-scoped load plus exception records. Mutations write `load_exception_opened`, `load_exception_resolved`, or `load_exception_escalated` timeline events and `search_audit_log` entries. Migration `0031_load_exceptions.sql` creates `load_exceptions`; rollback is documented in `docs/migration-rollbacks/0031_load_exceptions.sql`. The `/loads` table exposes exception state and severity, and the inspector exposes Exceptions reason, owner, severity, due time, resolution, open/escalate/resolve actions, and timeline links without placeholder records.

Loads appointment scheduling workflow:

```text
GET /api/loadboard/loads/:id/appointments
POST /api/loadboard/loads/:id/appointments
POST /api/loadboard/loads/:id/appointments/:appointment_id/confirm
```

`GET /api/loadboard/loads/:id/appointments` lists company-scoped appointment records from `load_appointments` for the selected load. `POST /api/loadboard/loads/:id/appointments` records requested and confirmed appointment windows for pickup or delivery stops, stores the facility timezone, and marks the appointment state as missing, requested, confirmed, or changed. `POST /api/loadboard/loads/:id/appointments/:appointment_id/confirm` records the confirmed window and facility timezone for an existing appointment. Write routes require `x-sabertms-csrf: loads.v1`, `loads.update` or legacy `search.loads`, the Loads write rate-limit bucket, and company-scoped load plus appointment records. Mutations write `appointment_requested` or `appointment_confirmed` timeline events and `search_audit_log` entries. Migration `0032_load_appointments.sql` creates `load_appointments`; rollback is documented in `docs/migration-rollbacks/0032_load_appointments.sql`. The `/loads` table exposes appointment state and facility timezone, and the inspector exposes Appointments stop type, requested window, confirmed window, timezone, missing or changed appointments, and request/confirm actions without placeholder records.

Loads timezone handling:

`GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, and `GET /api/loadboard/loads/export` keep pickup, delivery, appointment, event, and update timestamps stored as UTC database timestamps or UTC-normalized RFC3339 values. The `/loads` browser route displays pickup and delivery in the facility timezone when appointment data provides a pickup or delivery facility timezone, including daylight-saving boundary conversion. When no facility timezone is known, the UI can fall back to the operator user display timezone stored in Loads preferences. Invalid, blank, or unsupported timezone values fall back to the compact UTC timestamp rather than changing source data. This adds no new backend route; it uses the existing load list/detail fields, existing appointment timezone fields, and the existing Loads preferences route.

Loads rate confirmation workflow:

```text
GET /api/loadboard/loads/:id/rate-confirmation
POST /api/loadboard/loads/:id/rate-confirmation
POST /api/loadboard/loads/:id/rate-confirmation/send
POST /api/loadboard/loads/:id/rate-confirmation/acceptance
```

`GET /api/loadboard/loads/:id/rate-confirmation` returns the company-scoped rate confirmation state for a load, including carrier, rate, sent target, accepted-by value, stored document route, and dispatch block state. `POST /api/loadboard/loads/:id/rate-confirmation` generates the rate confirmation from load carrier/rate data and records `rate_confirmation_generated`. `POST /api/loadboard/loads/:id/rate-confirmation/send` sends or marks the rate confirmation sent and records `rate_confirmation_sent`. `POST /api/loadboard/loads/:id/rate-confirmation/acceptance` records carrier acceptance, stores an accepted `rate_confirmation` document when a signed file name is provided, and records `rate_confirmation_accepted`. Write routes require `x-sabertms-csrf: loads.v1`, `loads.documents` or legacy `search.documents`, the Loads write rate-limit bucket, and a company-scoped parent load. Dispatch is blocked with `missing_rate_confirmation_acceptance` when the generated confirmation has `require_acceptance_before_dispatch=true` and no accepted or signed rate confirmation exists. The `/loads` inspector exposes Rate Confirmation state, carrier, rate, sent target, acceptance, document route, dispatch state, and generate/send/accept action routes.

Loads print and PDF outputs:

```text
GET  /api/loadboard/loads/:id/print-outputs
POST /api/loadboard/loads/:id/print-outputs
Browser route: /loads/:load_id/print-outputs
```

`GET /api/loadboard/loads/:id/print-outputs` returns available `load_sheet`, `rate_confirmation`, `bol_packet`, and `pod_packet` output options for the company-scoped load. Each option includes label, state, source document id or route when required, generate route, and required permission. `load_sheet` is generated from the load row; `rate_confirmation`, `bol_packet`, and `pod_packet` require an accepted or received source document when supported. `POST /api/loadboard/loads/:id/print-outputs` generates one output by `output_type`, requires `x-sabertms-csrf: loads.v1`, `loads.documents` or legacy `search.documents`, the Loads write rate-limit bucket, company scope, and `expected_updated_at`; stale requests return `409 load_updated_by_another_user`. Successful generation records `load_print_output_generated` in `load_events`, writes route audit, and returns the generated output route target. Permission-gated `/loads` document controls expose Load sheet, Rate confirmation, BOL packet, and POD packet actions without demo output rows.

Load event timeline filters:

```text
GET /api/loadboard/loads/:id/events?category={category}
```

Supported `category` values are `all`, `status`, `assignment`, `document`, `tracking`, `accounting`, `stloads`, and `user_action`. Invalid or omitted values return the full permitted event set. The route remains company scoped through the parent load, sorted newest first by backend timestamp, and permission-filters sensitive accounting event data.

Load tracking event ingestion:

```text
POST /api/loadboard/loads/:id/tracking/events
```

`POST /api/loadboard/loads/:id/tracking/events` stores a company-scoped load tracking event in `load_events` for manual check calls and external tracking updates. The route requires authentication, `search.loads`, and a valid company-scoped parent load. Request fields are `source`, `status`, `location`, `occurred_at`, `next_expected_at`, `latitude`, `longitude`, and `notes`; at least one of status, location, or notes is required. Supported source values normalize to `manual`, `check_call`, or `external`; manual and check-call events write `event_type=manual_check_call`, while provider/API/ELD/telematics events write `event_type=external_tracking_update`. Timestamps must be RFC3339, coordinates must be valid latitude/longitude ranges, and sensitive credential-bearing text is rejected. Successful ingestion returns `201` with `{ load_id, event_id, event_type, tracking_state, route }`, writes a route-level search audit event, and is visible through `GET /api/loadboard/loads/:id/events?category=tracking` plus the Loads tracking read model.

Stale tracking policy:

`GET /api/loadboard/loads` and `GET /api/loadboard/loads/export` mark active loads with missing or stale tracking in the `tracking` read-model field. Active loads with a pickup timestamp and no tracking event return `missing`. In-transit or dispatched loads are stale when the latest tracking event is older than four hours. Other non-terminal active loads are stale when the latest tracking event is older than six hours. Any tracking event with `next_expected_at` or `next_tracking_update` earlier than request time is stale. These states are filterable through `tracking_state={missing|stale}` and add no new route.

ETA and late-risk policy:

The Loads UI calculates pickup and delivery risk from the existing `GET /api/loadboard/loads` fields `status`, `pickup_at`, and `delivery_at`. Non-terminal loads are marked `Late pickup` or `Late delivery` when the relevant appointment is past due and the stop is not complete. Stops within two hours are marked `Pickup risk` or `Delivery risk`. The Summary inspector surfaces the terse reason and action route, using `/loads/:load_id/stops/pickup`, `/loads/:load_id/stops/delivery`, or `/loads/:load_id` when schedule data is missing or complete. This adds no backend route; it depends on the list/detail load schedule fields and existing stop browser routes.

Loads accounting readiness:

The Loads Accounting inspector is permission-gated by `search.accounting`. Without that permission the inspector returns only `State = Not permitted` and does not expose rate, cost, margin, accessorial, invoice, hold, or billing-route values. With permission, the inspector reads accounting fields from load accounting records when present, falling back to the list read-model rate and margin returned by `GET /api/loadboard/loads`. Billing is blocked until rate, cost, margin, and invoice readiness are present and no explicit billing hold is active. Accessorials are shown when present and otherwise render `None`. Ready billing action links to `/loads/:load_id/accounting`; blocked billing returns terse blocker text. Invoice records route to `/accounting/invoices/:invoice_id` when available. This adds no new backend route; it depends on the planned load-owned accounting route `GET /api/loadboard/loads/:id/accounting`, the existing load list read model, and the existing invoice route family.

Load document checklist:

```text
GET /api/loadboard/loads/:id/documents
```

Returns the per-load required document checklist with `required`, `received`, `approved`, `rejected`, `expired`, `missing`, `groups`, `readiness`, `close_blocked`, and `billing_blocked`. Default required documents are BOL, POD, and rate confirmation. When load events carry `required_documents` or `document_requirements`, those configured requirements become the checklist source. Each checklist item includes `kind`, `label`, `group`, `state`, `document_id`, `file_name`, `route_target`, `blocks_close`, and `blocks_billing`. Requirement groups are returned as load, customer, carrier, billing, and compliance buckets so the UI can show required, missing, received, rejected, expired, and approved documents per operational area. Company-scoped document rows with approved or active status satisfy the approved bucket; received, ready, complete, and completed statuses satisfy the received bucket; rejected and expired statuses remain visible blockers; removed, deleted, void, and voided documents are ignored for checklist satisfaction. Missing, rejected, and expired required documents block load close, and billing-group requirements such as POD, BOL, invoice, rate confirmation, and lumper receipt also block billing readiness.

Load document upload and attachment workflow:

```text
POST   /api/loadboard/loads/:id/documents
PATCH  /api/loadboard/loads/:id/documents/:document_id
DELETE /api/loadboard/loads/:id/documents/:document_id
```

`POST` attaches a load document metadata record with `document_type`, `file_name`, and optional `status`. `PATCH` replaces the existing load document metadata while keeping the document id. `DELETE` marks the document `removed` instead of deleting the row. `POST` and `PATCH` statuses update the checklist state used by `GET /api/loadboard/loads/:id/documents`: approved and active become approved, received/ready/complete/completed become received, pending/missing/needed become pending, and rejected or expired remain blocker states until corrected. All three routes require authentication, `search.documents`, non-empty company scope, and a company-scoped parent load. Supported document types are BOL, POD, rate confirmation, invoice, lumper receipt, tender, carrier packet, claim, photo, and other. Invalid types return `invalid_load_document_type`; unsafe or secret-bearing filenames return `invalid_load_document_file_name`. Attach, replace, and remove write load-local audit events `document_attached`, `document_replaced`, and `document_removed`.

Loads attachment workflow:

```text
GET    /api/loadboard/loads/:id/attachments
POST   /api/loadboard/loads/:id/attachments
PATCH  /api/loadboard/loads/:id/attachments/:attachment_id
DELETE /api/loadboard/loads/:id/attachments/:attachment_id
```

`GET /api/loadboard/loads/:id/attachments` returns company-scoped load attachment metadata from the load event stream, separate from required document readiness. Supported categories are `photo`, `pod_image`, `receipt`, `claim_file`, and `other`, covering photos, POD images, receipts, claim files, and uncategorized operational attachments. `POST /api/loadboard/loads/:id/attachments` records `load_attachment_attached`; `PATCH /api/loadboard/loads/:id/attachments/:attachment_id` records `load_attachment_updated`; `DELETE /api/loadboard/loads/:id/attachments/:attachment_id` records `load_attachment_removed`. Write routes require authentication, `x-sabertms-csrf: loads.v1`, `loads.documents` or legacy `search.documents`, the Loads write rate-limit bucket, non-empty company scope, a company-scoped parent load, safe file name, allowed content type, file size from 1 byte through 25 MB, and current-update conflict protection. Sensitive attachments such as claim files are permission-gated and redacted for users without document/admin visibility. Attachment records link back to `/loads/:load_id/events?category=document` so evidence changes remain visible in the load timeline.

Loads claims and OS&D workflow:

```text
GET   /api/loadboard/loads/:id/claims
POST  /api/loadboard/loads/:id/claims
PATCH /api/loadboard/loads/:id/claims/:claim_id
```

`GET /api/loadboard/loads/:id/claims` returns company-scoped claim and OS&D records from the load event stream. Supported claim kinds are `shortage`, `overage`, `damage`, and `refusal`; supported states are `opened`, `investigating`, `resolved`, and `closed`. `POST /api/loadboard/loads/:id/claims` records `load_claim_opened` with description, document ids, photo attachment ids, accounting hold state, customer contact, and carrier contact. `PATCH /api/loadboard/loads/:id/claims/:claim_id` records `load_claim_updated` for an existing claim on the same company-scoped load. Write routes require authentication, `x-sabertms-csrf: loads.v1`, `loads.update` or legacy `search.loads`, the Loads write rate-limit bucket, current-update conflict protection, and safe operator text. Claims link evidence through `/loads/:load_id/documents`, `/loads/:load_id/attachments`, `/loads/:load_id/accounting`, and `/loads/:load_id/events?category=document` without making STLoads the local source of truth.

Loads notifications:

```text
GET /api/loadboard/loads/notifications
GET /api/loadboard/loads/notifications/preferences
PUT /api/loadboard/loads/notifications/preferences
```

`GET /api/loadboard/loads/notifications` returns company-scoped in-app notification rows for `assigned_load_changed`, `exception_open`, `stale_tracking`, `missing_documents`, and `stloads_failure`. The feed supports `unread_only` and bounded `limit` query parameters and returns route targets back to the affected load workflow. `GET /api/loadboard/loads/notifications/preferences` returns notification preferences for in-app, email, and SMS channels plus enabled kinds, timezone, and quiet hours. `PUT /api/loadboard/loads/notifications/preferences` validates quiet hours as `HH:MM`, validates notification kinds, and returns the normalized `notification_channel_ready` list. Email and SMS are extension-ready channel flags only; no outbound email or SMS provider is called by this task. Preference writes require authentication, `x-sabertms-csrf: loads.v1`, `loads.update` or legacy `search.loads`, and the Loads write rate-limit bucket. Reads require `loads.read` or legacy `search.loads` and the Loads read bucket. The `/loads` inspector Notifications section derives visible notification rows from the selected load state, exposes the notification feed route and preferences route, respects permission-gated alert inputs, and renders no demo notification rows.

Loads service level tracking:

```text
GET /api/loadboard/loads/service-level
```

`GET /api/loadboard/loads/service-level` returns company-scoped service-level analytics for the Loads workspace. The response includes `total_loads`, `completed_loads`, `on_time_pickup_rate`, `on_time_delivery_rate`, `exception_rate`, and `customer_service_state`. Pickup and delivery rates are calculated from scheduled pickup/delivery rows and tracking text that marks late or missed service. Exception rate is calculated from active non-resolved exception state. `customer_service_state` returns `On track`, `Delivery watch`, `Service risk`, or `No loads` based on delivery performance and active exception rate. The route requires authentication, `loads.read` or legacy `search.loads`, a non-empty company scope, and the Loads read rate-limit bucket. The `/loads` inspector Service section surfaces selected-load pickup state, delivery state, exception state, customer service state, and the aggregate analytics route without demo or placeholder metrics.

Loads frontend contract tests:

```text
Browser routes: /loads, /loads/:load_id, /loads/new, /loads/:load_id/documents, /loads/:load_id/accounting, /tracking?load_id={load_id}
Data routes:   GET   /api/loadboard/loads
               GET   /api/loadboard/loads/export
               GET   /api/loadboard/loads/:id
Action routes: POST  /api/dashboard/actions/create-task
               POST  /api/dashboard/actions/assign
               POST  /api/dashboard/actions/status
               POST  /api/loadboard/stloads/push?load_id={load_id}
Session route: GET   /api/auth/session
```

The Loads frontend contract tests in `frontend/src/pages/loads.rs` cover table columns, filters, sorting, selection, inspector sections, empty states, loading states, error states, permissions, responsive classes, and accessibility hooks with backend-shaped load records. These tests do not add a new backend route. They pin the current UI contract to the existing Loads route inventory so future implementation work updates `apiroutes.md` whenever a frontend route dependency changes.

Loads backend route contract tests:

```text
Implemented contract routes:
GET   /api/loadboard/loads
GET   /api/loadboard/loads/:id
GET   /api/loadboard/loads/:id/events?category={all|status|assignment|document|tracking|accounting|stloads|user_action}
POST  /api/loadboard/loads/:id/tracking/events
GET   /api/loadboard/loads/:id/documents
POST  /api/loadboard/loads/:id/documents
PATCH /api/loadboard/loads/:id/documents/:document_id
DELETE /api/loadboard/loads/:id/documents/:document_id
GET   /api/loadboard/loads/tenders
POST  /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET   /api/loadboard/loads/export
POST  /api/loadboard/stloads/push?load_id={load_id}

Planned route contracts covered by tests and route docs:
GET   /api/loadboard/loads/:id/accounting
GET   /api/loadboard/loads/:id/tracking
GET   /api/loadboard/loads/:id/stloads
```

Backend contract tests in `backend/src/api/loadboard.rs` cover the Loads list, detail, create, status update, export, and STLoads handoff route contracts; document, accounting, tracking, and STLoads read-model fields exposed through list/export SQL; authentication and permission failure checks; safe machine-readable error codes; and current tenant/company scoping predicates for list/export related data. These tests add no backend route. They pin both implemented routes and planned load-owned detail section routes so route documentation must move with future backend work.

Loads API contract versioning:

```text
Contract doc: docs/loads-api-contract-versioning.md
Contract version: loads.v1
Versioned read routes:
GET   /api/loadboard/loads
GET   /api/loadboard/loads/:id
GET   /api/loadboard/loads/:id/events?category={category}
GET   /api/loadboard/loads/:id/documents
GET   /api/loadboard/loads/:id/rate-confirmation
Versioned mutation routes:
POST  /api/loadboard/loads/:id/tracking/events
POST  /api/loadboard/stloads/push?load_id={load_id}
POST  /api/loadboard/stloads/webhooks/status
```

`loads.v1` is the current Loads API contract version. `GET /api/loadboard/loads` returns `contract_version` and a `contract` metadata block; `GET /api/loadboard/loads/:id` returns `contract_version` on the detail record; events, documents, tracking event, rate-confirmation/accounting, STLoads push, and STLoads webhook responses include `contract_version`. Older supported clients may omit optional contract fields and remain compatible. Breaking changes require a new contract version and route documentation before deployment. This adds no backend route.

Loads idempotency:

```text
Policy doc: docs/loads-idempotency.md
Required header: idempotency-key
Replay header:   x-sabertms-idempotency-replay
Enforced routes:
POST  /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
POST  /api/loadboard/loads/bulk
POST  /api/loadboard/loads/:id/accessorials
PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id
POST  /api/loadboard/loads/:id/tracking/events
POST  /api/loadboard/stloads/push?load_id={load_id}
```

Loads idempotency uses the `idempotency-key` request header and the existing `dashboard_idempotency_keys` persistence table. The key is scoped by user, route, and request hash, with company name stored for operations review. Missing or malformed keys return `loads_idempotency_required`; same-key different payloads return `loads_idempotency_conflict`; in-flight duplicate attempts return `loads_idempotency_in_progress`; exact completed retries replay the stored JSON response with `x-sabertms-idempotency-replay: true`. The same header and replay behavior is required for all production load-owned mutation routes as they move from scaffold to active mutation behavior, including assign carrier, document upload/update/remove, notes, claims, appointments, exceptions, contacts, rate confirmations, attachments, compliance overrides, and STLoads actions. This adds no HTTP route.

Loads production readiness checklist:

```text
Checklist doc: docs/loads-production-readiness-checklist.md
Browser smoke paths: /, /login, /loads
Health smoke path:   GET /api/health
Session smoke path:  GET /api/auth/session
Loads smoke paths:   GET /api/loadboard/loads
                     GET /api/loadboard/loads/:id
                     POST /api/loadboard/loads
                     PATCH /api/loadboard/loads/:id/status
                     GET /api/loadboard/loads/export
STLoads smoke path:  POST /api/loadboard/stloads/push?load_id={load_id}
```

The Loads production readiness checklist blocks release on placeholder or demo records, broken authentication, missing permission gates, route documentation drift, missing migration rollback notes, Code Engine smoke failures, failed tests, and unresolved tenant isolation risk. This adds no backend route. It documents the minimum release checks for the existing Loads route family and the STLoads handoff path before production deployment.

Loads post-deploy smoke testing:

```text
Smoke doc:      docs/loads-post-deploy-smoke-test.md
Smoke runner:   scripts/loads-post-deploy-smoke.ps1
Browser paths:  /, /login, /loads, /loads?selected_id={load_id}&inspector=open
Session route:  GET /api/auth/session
Loads routes:   GET /api/loadboard/loads
                GET /api/loadboard/loads/:id
                POST /api/loadboard/loads
                PATCH /api/loadboard/loads/:id/status
                GET /api/loadboard/loads/export
STLoads route:  POST /api/loadboard/stloads/push?load_id={load_id}
```

Loads post-deploy smoke testing is documented in `docs/loads-post-deploy-smoke-test.md` and adds no backend route. The smoke test verifies Code Engine page availability, authenticated responses, unauthenticated responses, Loads list, load detail, filters, create route, status update route, inspector hydration, export route, STLoads push route, absence of demo records, route audit expectations, and rollback trigger conditions. Smoke checks run after Code Engine deployment with credentials supplied only through environment variables or secret manager values.

Loads tenant isolation enforcement:

```text
GET   /api/loadboard/loads
GET   /api/loadboard/loads/:id
POST  /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET   /api/loadboard/loads/export
POST  /api/loadboard/stloads/push?load_id={load_id}
```

Every Loads route requires an authenticated user with a non-empty company scope. List and export queries use `loads.company_name = $1` without null-company fallback. Detail reads, status updates, and STLoads push checks require both load id and company name. Load creation writes `company_name` from the signed-in user. Missing company scope returns `missing_company_scope`; cross-company or null-company load access resolves as `load_not_found`. This adds no new route.

Loads lifecycle state machine:

```text
POST  /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
Browser route: /loads
```

Load statuses normalize to `entered`, `tendered`, `covered`, `dispatched`, `in_transit`, `delivered`, `closed`, `cancelled`, and `on_hold`. New loads default to `entered`; invalid create or status payloads return `invalid_load_status`. Status updates lock the company-scoped load row, read the current status, and reject illegal transitions with `invalid_load_status_transition`. Allowed transitions are `entered -> tendered|covered|on_hold|cancelled`, `tendered -> covered|on_hold|cancelled`, `covered -> dispatched|on_hold|cancelled`, `dispatched -> in_transit|on_hold|cancelled`, `in_transit -> delivered|on_hold`, `delivered -> closed`, and `on_hold -> entered|tendered|covered|dispatched|in_transit|cancelled`; same-status updates are idempotent. Closed and cancelled loads have no next transition. The `/loads` UI derives legal next actions from the same lifecycle and disables illegal Hold, Cancel, and Close controls. This adds no new route.

Loads lifecycle required-field rules:

```text
PATCH /api/loadboard/loads/:id/status
Browser route: /loads
```

The status update route validates required stage fields after the lifecycle transition check and before mutation. Tender and cover transitions require customer, origin, destination, pickup, delivery, and valid pickup-before-delivery timing. Dispatch, in-transit, delivery, and close transitions also require an assigned carrier. Close requires at least one received, ready, complete, completed, or approved company-scoped load document, which is the current billing-readiness gate until a dedicated billing lifecycle route exists. Missing stage fields return `missing_required_load_fields`; invalid pickup/delivery timing is treated as a required-field failure. The `/loads` UI uses the same rules for disabled lifecycle actions and shows terse blocker reasons such as `Missing docs`. This adds no new route.

Loads bulk operations:

```text
POST /api/loadboard/loads/bulk
GET  /api/loadboard/loads/export?selected_ids={comma-separated-load-ids}
Browser route: /loads
```

`POST /api/loadboard/loads/bulk` accepts `{ operation, load_ids, status, owner_email }` for `status`, `assign_owner`, `export`, `stloads_push`, and `stloads_withdraw`. The route requires authentication, `search.loads`, non-empty company scope, valid load UUIDs, and a maximum of 100 selected loads. Duplicate ids are skipped. Status bulk updates reuse the single-load lifecycle transition and required-field rules before mutation. Owner assignment validates that the assignee belongs to the same company. STLoads bulk push and withdraw write company-scoped load events under the STLoads source. Export returns an `export_url` pointing at `GET /api/loadboard/loads/export?selected_ids=...`; the export route filters selected ids inside the same company scope. The response includes `requested`, `changed`, `failed`, `skipped`, and `partial_failures` with per-load machine-readable failure codes. The `/loads` UI exposes bulk status, assign, export, and STLoads actions only when selected loads and permissions allow them. This adds the bulk route and extends the existing export route with `selected_ids`.
`POST /api/loadboard/loads/import/validate` validates bulk intake rows before load creation and creates no load records. The route requires authentication, non-empty company scope, `loads.create` or compatible legacy load permission, `x-sabertms-csrf: loads.v1`, and the Loads write rate-limit bucket. Request contract is `{ rows: [{ row_number, load_number, customer, origin, destination, pickup_at, delivery_at, rate, references }] }`. It validates load number, customer, stops, dates, rates, and required references. Response contract is `{ valid, accepted_count, rejected_count, errors }`, where each error has row number, field, and machine code. Invalid rows are rejected with row-level errors; the route is validation only and avoids partial loads by returning `created_count: 0` in audit filters. Every attempt writes `search_audit_log` with route `POST /api/loadboard/loads/import/validate`, operation `load_import_validate`, row count, accepted count, rejected count, error count, and validation-only state. Audit failure returns `load_import_audit_failed`. Production rules are documented in `docs/loads-import-validation.md`.

Loads concurrency control:

```text
PATCH /api/loadboard/loads/:id/status
POST  /api/loadboard/loads/bulk
Browser route: /loads
```

Loads multi-tab and multi-user behavior is documented in `docs/loads-multi-user-conflict-behavior.md`. `PATCH /api/loadboard/loads/:id/status` accepts `expected_updated_at` with the requested status update. The route locks the company-scoped load row, compares the supplied timestamp to the current `loads.updated_at`, and returns `409 load_updated_by_another_user` when the operator is acting on a stale row. Bulk mutating operations accept `expected_updated_at_by_id`, keyed by load id, and return per-load `load_updated_by_another_user` failures while allowing current selected loads to continue. Bulk export is read-only and does not require a concurrency guard. The `/loads` UI attaches each row action's expected timestamp as `data-expected-updated-at`, restores the last backend-authoritative row when a conflict occurs, shows `Updated by another user. Refresh.`, and preserves the selected load, filters, pagination, and inspector context so same user editing a load in two tabs and two users editing the same load both fail safely before retry. This adds no new route; it hardens existing Loads mutation routes.

Loads before-and-after audit logging:

```text
POST  /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
POST  /api/loadboard/loads/bulk
GET   /api/loadboard/loads/export
POST  /api/loadboard/stloads/push?load_id={load_id}
Browser route: /loads
```

Loads mutations write route-level audit rows through `search_audit_log` and load-local audit entries through `load_events`. Create, status update, bulk status, bulk owner assignment, bulk STLoads push or withdraw, and direct STLoads push include actor, company, route, operation, correlation id when supplied, before state, and after state. Sensitive keys and values containing password, credential, secret, token, session, cookie, authorization, bearer, or API key material are redacted before persistence. Export remains read-only and writes a sanitized `GET /api/loadboard/loads/export` audit row with filters, row count, duration, company, route, operation, and correlation id. Audit failures on create, status update, and bulk mutation return machine errors (`load_create_audit_failed`, `load_status_audit_failed`, `load_bulk_audit_failed`) so production mutations cannot silently bypass the audit contract. This adds no new HTTP route; it hardens existing Loads mutation and export routes.

Loads export audit and controls:

```text
GET /api/loadboard/loads/export
Browser route: /loads
```

`GET /api/loadboard/loads/export` requires `search.export` or `search.admin`, enforces authenticated non-empty company scope, and uses the export rate-limit bucket before database work. Rate-limited requests return `429 load_export_rate_limited`; missing permission returns `403 load_export_forbidden`. The backend caps exports at `LOADS_EXPORT_MAX_ROWS` rows, applies the same company-scoped filters and selected-id restrictions as the Loads table, and emits only the allowlisted CSV headers: Load, Status, Customer, Origin, Destination, Pickup, Delivery, Carrier, Driver, Rate, Margin, Docs, Track, Board, Updated, and Owner. Internal ids, location ids, assigned user ids, internal notes, and secret-bearing fields are not exported. Every successful export writes `search_audit_log` with route `GET /api/loadboard/loads/export`, operation `export`, company, actor, correlation id, filters, sort, selected count when present, `max_rows`, result count, and duration. Audit write failure returns `500 load_export_audit_failed` so exports cannot silently bypass audit. This hardens the existing export route and adds no new route.
Loads CSV export production rules are documented in `docs/loads-csv-export.md` and add no new route. The document binds `GET /api/loadboard/loads/export` to the current filtered load list, `selected_ids`, `LOADS_EXPORT_MAX_ROWS`, safe filenames, CSV escaping, allowlisted CSV headers, permission-gated fields, company scope, and `search_audit_log` evidence. `POST /api/loadboard/loads/bulk` export continues to return an `export_url` for the same route.
Loads browser support is documented in `docs/loads-browser-support.md` and adds no backend route. The browser matrix covers supported desktop browsers Chrome, Edge, Firefox, and Safari, plus supported tablet browsers iPadOS Safari, Android Chrome, and Edge on Windows tablet. Manual QA must verify table scrolling, inspector drawer behavior, filters, keyboard navigation, empty/error states, and safe unsupported browser behavior. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads/bulk`, `POST /api/loadboard/loads/import/validate`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. Any failed Loads browser workflow is a release blocker until fixed or explicitly cut from scope.
Loads WCAG target is documented in `docs/loads-wcag-target.md` and adds no backend route. Loads targets WCAG 2.2 AA and requires verification for contrast, focus order, keyboard navigation, table semantics, screen-reader labels, and reduced motion on the dark theme. Accessibility exceptions must record owner, affected workflow, route or frontend surface, severity, remediation task, verification step, and release blocker status. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads/bulk`, `POST /api/loadboard/loads/import/validate`, and `POST /api/loadboard/stloads/push?load_id={load_id}`.

Loads rollback procedure is documented in `docs/loads-rollback-procedure.md` and adds no backend route. The rollback procedure covers frontend regression rollback, backend route regression rollback, migration failure rollback, and STLoads sync failure rollback. Release records must identify the last known good image, last known good Code Engine revision, database restore constraints, rollback owner, and post-rollback smoke tests. Route coverage includes `GET /api/auth/session`, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `POST /api/loadboard/loads/import/validate`, tracking, alert acknowledgement, and document mutation routes, `GET /api/loadboard/search`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and `POST /api/loadboard/stloads/webhooks/status`. Production release is blocked when the rollback path, database restore constraints, STLoads recovery path, or smoke test evidence is missing.

Loads acceptance criteria are documented in `docs/loads-acceptance-criteria.md` and add no backend route. The criteria define required v1 production workflows for load list, load detail, create load, status update, bulk action, CSV export, import validation, tracking event, document workflow, and STLoads push. Required UI states are loading, empty, loaded, error, permission-denied, and stale. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `POST /api/loadboard/loads/import/validate`, tracking, alert acknowledgement, and document mutation routes, `GET /api/loadboard/search`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and `POST /api/loadboard/stloads/webhooks/status`. Production release is blocked when acceptance evidence is missing for required workflows, backend routes and tests, UI states, business signoff, dispatcher signoff, or route ledger entries.

Loads duplicate detection is implemented for `POST /api/loadboard/loads` and `POST /api/loadboard/loads/import/validate`. `POST /api/loadboard/loads` checks `company_name` plus case-insensitive `load_number` before insert and returns HTTP 409 with `{ "error": "duplicate_load_number" }` when the same company already owns that load number. Migration `0028_load_duplicate_detection.sql` replaces the legacy global `loads.load_number` uniqueness rule with `loads_company_load_number_unique_idx` on company plus normalized load number; rollback is documented in `docs/migration-rollbacks/0028_load_duplicate_detection.sql`. `POST /api/loadboard/loads/import/validate` rejects duplicate load numbers within the submitted import batch with `duplicate_load_number` and returns `warnings` entries with `likely_duplicate_tender` when customer, lane, pickup window, delivery window, and reference numbers indicate a likely duplicate tender before creation. The import route remains validation-only and creates no loads.

Loads retention policy:

```text
GET   /api/loadboard/loads
GET   /api/loadboard/loads/:id
POST  /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
POST  /api/loadboard/loads/bulk
GET   /api/loadboard/loads/export
POST  /api/loadboard/stloads/push?load_id={load_id}
Browser route: /loads
Policy doc: docs/loads-retention-policy.md
```

Loads retention policy is documented in `docs/loads-retention-policy.md`. Retention classes cover load records in `loads`, load events in `load_events`, exports and route audit rows in `search_audit_log`, load-scoped `documents`, and tracking data stored through load events and tracking workflows. Core load records, lifecycle audit rows, billing evidence, load documents, and STLoads handoff history retain for long-term freight, billing, tax, insurance, customer, carrier, and claim review; export audit metadata retains separately for data-access review. Cleanup is owned by a scheduled cleanup task outside request handling and must honor company and regulatory requirements, legal hold, regulatory retention hold, open claims, billing disputes, open invoices, carrier settlement, customer disputes, insurance review, and STLoads reconciliation. This adds no backend route; it records retention expectations and route impact for the existing Loads route family.

Loads tab production shell:

```text
Browser route: /loads
Data route:    GET /api/loadboard/loads
```

The `/loads` browser route renders the production loads table shell from backend load records only. It does not render demo load rows, fake rates, or placeholder records. The current shell depends on `GET /api/loadboard/loads` for load number, status, customer/customer id, origin/origin location id, destination/destination location id, pickup, delivery, carrier, driver/contact, rate, margin, document state, tracking state, STLoads state, last update, and owner. Rate and margin columns are permission-gated in the frontend with `search.accounting`.

Loads column visibility:

```text
Browser route: /loads
Session route: GET /api/auth/session
Storage key:   sabertms-loads-columns-{user-or-workspace}
```

The `/loads` browser route uses `GET /api/auth/session` to scope column visibility preferences per signed-in user and to hide permission-restricted columns. Load and Status remain required identity columns. Optional column choices are included in the unified Loads preference payload and fall back to user-scoped local storage if the backend preference route is unavailable.

Loads table density:

```text
Browser route: /loads
Session route: GET /api/auth/session
Storage key:   sabertms-loads-density-{user-or-workspace}
```

The `/loads` browser route supports compact, standard, and expanded table density. Density is stored client-side per user and changes table row/header sizing only. This task adds no new backend route.

Loads row severity styling:

```text
Browser route: /loads
Data route:    GET /api/loadboard/loads
```

The `/loads` browser route derives restrained row severity classes from the existing `GET /api/loadboard/loads` response. Severity coverage includes late loads, at-risk status text, missing carrier on non-terminal loads, missing document indicators, tracking gaps, billing holds, and STLoads sync failures. This task adds no new backend route; it depends on the load list fields already returned for status, carrier, documents, tracking, rate, margin, and STLoads state.

Loads top command bar:

```text
Browser route: /loads
Session route: GET /api/auth/session
Data route:    GET /api/loadboard/loads
Export route:  GET /api/loadboard/loads/export?q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}
Create route:  /loads/new
```

The `/loads` browser route renders a compact command bar for load search text, status, date range, customer, carrier, refresh, export, and New Load. Filter and refresh controls require `search.loads`; export requires `search.export` or `search.admin`; New Load requires `search.loads`. `GET /api/loadboard/loads/export` returns a CSV attachment using the same production load fields as the list response, applies company scoping and supported command-bar filters, caps output at 1000 rows, and writes a sanitized search audit event with route `GET /api/loadboard/loads/export` and operation `export`.

New Load route contract:

```text
Browser route:         /loads/new
Session route:         GET /api/auth/session
Final create route:    POST /api/loadboard/loads
Validation route:      POST /api/loadboard/loads/import/validate
Template list route:   GET /api/loadboard/loads/templates
Template create route: POST /api/loadboard/loads/templates/:template_id/create-load
Tender list route:     GET /api/loadboard/loads/tenders
Tender accept route:   POST /api/loadboard/loads/tenders/:tender_id/accept
Tender reject route:   POST /api/loadboard/loads/tenders/:tender_id/reject
CSRF header:           x-sabertms-csrf: loads.v1
Idempotency header:    idempotency-key
Draft storage:         sabertms-new-load-draft-{user-or-workspace}
```

The `/loads/new` browser route mounts a full-page production load-entry workspace from the Loads workflow. It is not modal-only, remains scrollable on desktop and tablet, and preserves unsent operator input in authenticated browser session storage scoped by `GET /api/auth/session`. The mounted sections are Identity, Customer, Lane, Stops, Equipment, Financials, Carrier, Documents, Notes, Review, and Submit. Final local load creation uses `POST /api/loadboard/loads`. Validation-only intake checks use `POST /api/loadboard/loads/import/validate` and create no load records. Template-driven creation uses `GET /api/loadboard/loads/templates` and `POST /api/loadboard/loads/templates/:template_id/create-load`. Tender-driven creation uses `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject`. Browser-origin mutation routes require `x-sabertms-csrf: loads.v1`; final creation must also send an `idempotency-key`. STLoads publication remains separate from local creation and is not triggered by `/loads/new`.

The `/loads/new` Validate action posts sanitized intake rows to `POST /api/loadboard/loads/import/validate` with `x-sabertms-csrf: loads.v1`. Request body is `{ "rows": [{ "row_number": 1, "load_number", "customer", "origin", "destination", "pickup_at", "delivery_at", "equipment_type", "references", "rate", "required_documents" }] }`, omitting blank fields and permission-gating financial and document fields. The validation-only action never sends an `idempotency-key`, never calls `POST /api/loadboard/loads`, preserves the current draft, keeps route target empty, and treats backend `errors` and `warnings` as machine-readable codes for the submit state. Backend validation remains authoritative and creates no load records.

The `/loads/new` Template intake selector loads available company templates from `GET /api/loadboard/loads/templates` after authenticated session hydration when the operator has `loads.create` or compatible legacy create permission. Selecting a template sets `intake_mode=template`, preserves `source_record_id` as the template id, preserves `source_record_label` as the template name, and copies template customer, origin, destination, and equipment values into the local draft without creating a load. The `Create from template` action posts to `POST /api/loadboard/loads/templates/:template_id/create-load` with `x-sabertms-csrf: loads.v1` and body `{ "load_number": "..." }` when a load number is present. It does not send STLoads fields and does not call generic `POST /api/loadboard/loads`. Unauthorized template list or create attempts surface `loads_permission_forbidden`; missing selected template id surfaces `source_record_required`. Successful template creation routes to `/loads/:load_id` from the backend response and clears the local draft only after the response includes `load_id` or `id`.

The `/loads/new` Customer tender intake selector loads available company tenders from `GET /api/loadboard/loads/tenders` after authenticated session hydration when the operator has `loads.create` or compatible legacy create permission. Selecting a tender sets `intake_mode=customer_tender`, preserves `source_record_id` as the tender id, preserves `source_record_label` as `{source} {tender_id}`, and copies tender customer, origin, destination, pickup, delivery, rate, and references into the local draft without creating a load. `Accept tender` posts to `POST /api/loadboard/loads/tenders/:tender_id/accept` with `x-sabertms-csrf: loads.v1` and body `{ "load_number": "..." }` when a load number is present; accepted responses must include `load_id` or `id` before the browser clears the draft and routes to `/loads/:load_id`. `Reject tender` posts to `POST /api/loadboard/loads/tenders/:tender_id/reject` with the same CSRF header and an empty body, creates no load row, and marks the local source as decided. Already accepted, rejected, cancelled, or closed tenders are blocked locally with `duplicate_tender_source`; backend `customer_tender_already_decided` remains authoritative. Tender actions do not call generic `POST /api/loadboard/loads`, do not send STLoads fields, and do not publish to STLoads.

New Load observability uses sanitized browser events and existing backend audit routes. The `/loads/new` browser emits client-only events `new_load.open`, `new_load.validation`, `new_load.create_attempt`, `new_load.create_success`, `new_load.create_failure`, `new_load.discard`, and `new_load.recover_draft` with correlation id, route, source mode, outcome, backend-row intent, field count, blocker count, warning count, and source-present flag only. Client events must not include load number, customer name, contact details, references, notes, financial values, tokens, credentials, cookies, or STLoads payloads. Backend mutation audit remains route-owned: `POST /api/loadboard/loads` writes `load_created` or source-specific create audit such as `load_created_from_template` and `customer_tender_load_created`; validation-only intake writes `load_import_validate`; template intake writes `load_created_from_template`; tender intake writes `customer_tender_accepted`, `customer_tender_rejected`, and `customer_tender_acceptance_load_created` when a load is created. Each backend audit row carries the request correlation id from `x-correlation-id` when supplied and is redacted before writing to `search_audit_log`.

New Load rate-limit behavior uses existing Loads write-bucket enforcement. `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads/templates/:template_id/create-load`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject` return HTTP 429 with safe JSON `{ "error": "rate_limited", "message": "Try again shortly", "retryable": true, "retry_after_seconds": 60 }` plus `correlation_id` when supplied. The `/loads/new` browser maps 429 create and validation responses to `rate_limited`, preserves the full local draft, keeps retry available, shows route-safe text such as `429 rate_limited retry_after=60s`, and does not clear idempotency-owned draft state until a confirmed create success. Rate-limit responses do not expose SQL, stack traces, provider payloads, tokens, credentials, customer data, load numbers, or STLoads payloads.

New Load offline and degraded states are frontend-owned and add no backend route. Lookup failures for `GET /api/customers`, `GET /api/locations`, `GET /api/carriers`, `GET /api/loadboard/loads/templates`, and `GET /api/loadboard/loads/tenders` render offline lookup states with zero synthetic records while preserving the current `/loads/new` draft. Network or browser transport failure during `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads/templates/:template_id/create-load`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject` maps to `offline`, preserves all entered values, keeps route target empty, marks retryable state, and creates no local fake load row. Create, template-create, and tender-decision actions are disabled while the current submit state is offline, submitting, validating, or rate limited because backend submission cannot be trusted in those states.

New Load security review checklist is documented in `docs/new-load-security-review-checklist.md` and adds no new backend route. The checklist covers `/loads/new`, `GET /api/auth/session`, `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads/templates/:template_id/create-load`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject`. Release is blocked by credential logging, unsafe client observability, missing server authorization, missing `x-sabertms-csrf: loads.v1`, missing `idempotency-key` on final create, unredacted `search_audit_log` filters, cross-company source access, unrestricted financial fields, unrestricted document fields, or unreviewed STLoads side effects. Security review completion is recorded in the checklist for the current New Load scaffold and must be repeated when New Load routes, payload fields, permissions, audit filters, observability events, or STLoads handoff behavior change.

New Load release runbook is documented in `docs/new-load-release-runbook.md` and adds no new backend route. The runbook covers Code Engine release alignment, environment variables, route dependencies, permissions, middleware, migrations, smoke checks, rollback criteria, post-deploy checks, and release evidence for `/loads/new`. Route coverage includes `GET /api/auth/session`, `GET /api/customers`, `GET /api/locations`, `GET /api/carriers`, `GET /api/loadboard/loads/requirements`, `GET /api/loadboard/loads/templates`, `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads/templates/:template_id/create-load`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, and `GET /api/loadboard/loads/:id/documents`. Release is blocked when Code Engine configuration, migration compatibility, auth, create, detail redirect, audit, permission gates, CSRF, idempotency, company scope, or STLoads separation fails. Local New Load create must not call `POST /api/loadboard/stloads/push?load_id={load_id}`; STLoads publication remains an explicit post-create operator action.

New Load smoke test policy is documented in `docs/new-load-smoke-test-policy.md` and adds no new backend route. The policy defines safe test-company payloads, forbids production dummy loads, placeholder customers, fake carriers, fake rates, production contact values, copied credentials, and restricted notes during smoke testing, and requires cleanup or archival for smoke-created loads. Route coverage includes `GET /api/auth/session`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/documents`, `POST /api/loadboard/loads/templates/:template_id/create-load`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/reject`. Smoke evidence records smoke route, tester role, environment, result, created load id when a create smoke check is approved, cleanup or archival status, and rollback decision without credentials. `search_audit_log` evidence must remain sanitized, and local New Load create must not call `POST /api/loadboard/stloads/push?load_id={load_id}`.

New Load route documentation completeness:

```text
Browser route: /loads/new
Session route: GET /api/auth/session
Create route: POST /api/loadboard/loads
Validation route: POST /api/loadboard/loads/import/validate
Template list route: GET /api/loadboard/loads/templates
Template route: POST /api/loadboard/loads/templates/:template_id/create-load
Tender list route: GET /api/loadboard/loads/tenders
Tender route: POST /api/loadboard/loads/tenders/:tender_id/accept
Tender reject route: POST /api/loadboard/loads/tenders/:tender_id/reject
Permission: loads.create
CSRF: x-sabertms-csrf: loads.v1
Idempotency: idempotency-key
Audit: load_created
Validation errors: route-safe machine codes
No-route UI behavior: layout, keyboard focus, accessibility labels, local draft state, review state, and responsive behavior
STLoads separation: no STLoads publication from local create
STLoads route: POST /api/loadboard/stloads/push?load_id={load_id}
```

The New Load route documentation covers the browser route, session dependency, API create route, validation-only route, template and tender intake routes, permission, CSRF, idempotency, audit, validation, frontend-only UI behavior, and STLoads separation. `/loads/new` may prepare local load data and source metadata, but it must not publish to STLoads, mutate STLoads board state, or call `POST /api/loadboard/stloads/push?load_id={load_id}` during local create. STLoads publication remains an explicit post-create operator action.

New Load production acceptance criteria:

```text
Minimum v1 workflow:
1. Authenticated operator opens /loads/new.
2. Browser hydrates operator, company, and permissions through GET /api/auth/session.
3. Operator enters identity, customer/contact, lane, references, equipment, optional financials, optional carrier preparation, documents, and source metadata.
4. Browser blocks unsafe required-field gaps before create and may run validation-only checks through POST /api/loadboard/loads/import/validate.
5. Final local create sends POST /api/loadboard/loads with x-sabertms-csrf: loads.v1 and idempotency-key.
6. Successful create records a database load and routes to /loads/:load_id.
7. Template intake uses GET /api/loadboard/loads/templates and POST /api/loadboard/loads/templates/:template_id/create-load.
8. Tender intake uses GET /api/loadboard/loads/tenders and POST /api/loadboard/loads/tenders/:tender_id/accept.
```

Release blockers: New Load cannot be considered production-ready until there is real backend creation through `POST /api/loadboard/loads`, company scoping from the authenticated session, a `load_created` audit event, validation with route-safe machine codes, permission checks for create/accounting/documents/STLoads-prep controls, CSRF enforcement, idempotency, duplicate-load protection, and tests covering successful create plus failure paths. No demo data: acceptance evidence must prove that `/loads/new` renders no fake customers, fake carriers, fake loads, placeholder business entities, sample rates, or local-only rows as production records. Accepted evidence: record passing backend tests, passing frontend tests, route documentation, manual QA evidence for required fields and create failure preservation, and business or dispatcher signoff before release. STLoads remains separate: local New Load creation must not call `POST /api/loadboard/stloads/push?load_id={load_id}`; STLoads publication remains an explicit post-create operator action.

New Load identity and references:

```text
Browser route:      /loads/new
Session route:      GET /api/auth/session
Create route:       POST /api/loadboard/loads
Validation route:   POST /api/loadboard/loads/import/validate
Read/filter route:  GET /api/loadboard/loads?reference={reference}
```

The `/loads/new` Identity and Customer sections capture load number, customer, customer contact, billing contact, PO, BOL, PRO, pickup number, delivery number, and newline-separated custom references without placeholder business entities. The browser workspace treats load number, customer, and at least one reference value as required identity readiness before final create. Final duplicate prevention remains enforced by `POST /api/loadboard/loads`, which rejects duplicate normalized load numbers inside the authenticated company with `duplicate_load_number`; validation-only import checks use `POST /api/loadboard/loads/import/validate` for the same required reference and duplicate semantics without creating load records. Existing list/search route behavior keeps references visible and filterable through `GET /api/loadboard/loads?reference={reference}`.

New Load reference rule configuration:

`/loads/new` uses `GET /api/loadboard/loads/requirements` to read company and customer-specific reference rule configuration. Company-level `required_reference_types` and matching `customer_reference_rules` are enforced again by `POST /api/loadboard/loads`, so browser validation cannot bypass route-owned rules. `PUT /api/loadboard/loads/requirements` is the admin configuration route for required reference types and customer reference rules and is not called by the New Load operator screen. Missing configured reference types return `missing_required_reference`; unsupported reference type tokens return `invalid_required_reference_type`; unsafe customer-specific rule rows return `invalid_customer_reference_rule`. Optional custom references remain accepted as `custom_reference` payload values and do not change the create payload shape.

New Load lane and stops:

```text
Browser route:       /loads/new
Create route:        POST /api/loadboard/loads
Validation route:    POST /api/loadboard/loads/import/validate
Post-create stops:   GET /api/loadboard/loads/:id/stops
Post-create add:     POST /api/loadboard/loads/:id/stops
Post-create update:  PATCH /api/loadboard/loads/:id/stops/:stop_id
Appointment routes:  GET /api/loadboard/loads/:id/appointments, POST /api/loadboard/loads/:id/appointments, POST /api/loadboard/loads/:id/appointments/:appointment_id/confirm
```

The `/loads/new` Lane and Stops sections capture origin, destination, pickup window, delivery window, facility timezone, appointment status, facility notes, and additional stop rows. Additional stops use stable draft ids such as `stop-1`, include stop type, location, window start/end, timezone, appointment state, and facility notes, and can be added or removed without changing the primary pickup/delivery workflow. Browser readiness validates required origin and destination, pickup-before-delivery order, valid IANA timezone names, allowed appointment states, and per-stop window order. Final create submits lane and stop data through `POST /api/loadboard/loads`; validation-only intake checks continue through `POST /api/loadboard/loads/import/validate`. Post-create stop and appointment maintenance remains on the existing stop and appointment route families listed above.

Loads search behavior:

```text
Browser route: /loads?q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}
Data route:    GET /api/loadboard/loads?q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}
Export route:  GET /api/loadboard/loads/export?q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}
```

The `/loads` browser route stores load search state in the URL and debounces command-bar changes before navigation. The list request is skipped for broad empty searches unless the operator provides a two-character search term or at least one filter. `GET /api/loadboard/loads` accepts the same filter query parameters and searches load number, status, customer, origin, destination, carrier, driver/contact, reference number, and STLoads state. Supported date ranges are `today`, `tomorrow`, `this_week`, and `next_week`; unsupported broad empty filters return an empty production-safe list instead of querying the whole load table.

Loads saved filters:

```text
Browser route: /loads?q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}
Session route: GET /api/auth/session
Storage keys:  sabertms-loads-saved-views-{user-or-workspace}, sabertms-loads-selected-view-{user-or-workspace}
```

The `/loads` browser route renders compact saved-filter chips for Active, Uncovered, Covered, In Transit, Delivered, Exceptions, Needs Docs, Needs Billing, and STLoads Posted. Applying a saved filter navigates through the existing `/loads` URL filter contract and reloads through `GET /api/loadboard/loads`. Custom Loads saved filters and selected-view state are included in the unified Loads preference payload and fall back to user-scoped local storage when the backend preference route is unavailable.

Loads user preferences:

```text
Browser route:       /loads
Session route:       GET /api/auth/session
Read route:          GET /api/loadboard/loads/preferences
Write route:         PUT /api/loadboard/loads/preferences
Storage key:         sabertms-loads-preferences-{user-or-workspace}
Fallback keys:       sabertms-loads-columns-{user-or-workspace}, sabertms-loads-density-{user-or-workspace}, sabertms-loads-sort-{user-or-workspace}, sabertms-loads-saved-views-{user-or-workspace}, sabertms-loads-selected-view-{user-or-workspace}
```

The `/loads` browser route now has one unified user preference payload for column visibility, density, selected saved view, sort, filters, custom saved views, and inspector width. On signed-in load it attempts `GET /api/loadboard/loads/preferences`, then falls back to `sabertms-loads-preferences-{user}` local storage, then legacy per-feature storage keys, then production defaults. Reset returns Loads to required columns, standard density, no custom saved view, default sort, empty filters, and the standard inspector width without rendering demo records. The backend mounts `GET /api/loadboard/loads/preferences` and `PUT /api/loadboard/loads/preferences` before `/api/loadboard/loads/:id` so the static preference route cannot be parsed as a load UUID. Until persisted load preferences are promoted to a database-backed table, these routes authenticate the operator, require `search.loads`, and return `204 No Content` so the browser uses local preferences without a route-boundary `400`.

Loads advanced filters:

```text
Browser route: /loads?q={query}&status={status}&date_range={date_range}&customer={customer}&carrier={carrier}&owner={owner}&origin={origin}&destination={destination}&pickup_from={yyyy-mm-dd}&pickup_to={yyyy-mm-dd}&delivery_from={yyyy-mm-dd}&delivery_to={yyyy-mm-dd}&document_state={state}&tracking_state={state}&accounting_state={state}&stloads_state={state}
Data route:    GET /api/loadboard/loads with the same query parameters
Export route:  GET /api/loadboard/loads/export with the same query parameters
Session route: GET /api/auth/session
```

The `/loads` browser route exposes an advanced filter panel for owner, origin, destination, pickup window, delivery window, document state, tracking state, accounting state, and STLoads state. Active filters render as removable chips and clear only their own URL parameter. Accounting state controls and chips require `search.accounting`; other load filters require the existing `search.loads` view permission. `GET /api/loadboard/loads` applies the advanced filters to the production load list query, including owner email, location text, pickup/delivery windows, document count/state text, tracking text, accounting rate/margin text, and STLoads state. The export route accepts the same advanced parameters for CSV output.

Loads stable sorting:

```text
Browser route: /loads?sort={sort_key}
Data route:    GET /api/loadboard/loads?sort={sort_key}
Export route:  GET /api/loadboard/loads/export?sort={sort_key}
Storage key:   sabertms-loads-sort-{user-or-workspace}
```

Supported Loads sort keys are `updated_desc`, `updated_asc`, `load_asc`, `load_desc`, `status_asc`, `status_desc`, `customer_asc`, `customer_desc`, `pickup_asc`, `pickup_desc`, `delivery_asc`, `delivery_desc`, `carrier_asc`, `carrier_desc`, `rate_asc`, `rate_desc`, `margin_asc`, `margin_desc`, `owner_asc`, `owner_desc`, `stloads_asc`, and `stloads_desc`. The `/loads` browser route persists the selected sort in the URL, saved filters, and the user-scoped Loads sort preference. `GET /api/loadboard/loads` and `GET /api/loadboard/loads/export` normalize the incoming sort token against the whitelist before building SQL and use `loads.id` as the deterministic tie breaker. Invalid or missing sort tokens fall back to `updated_desc`.

Loads pagination:

```text
Browser route: /loads?limit={1-100}&cursor={offset}
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
```

The `/loads` browser route keeps the Loads table paged with Previous and Next controls. `limit` defaults to 25 and is capped at 100; `cursor` is a bounded numeric offset capped at 5000. Filter, search, and sort changes reset `cursor` so operators do not land on stale pages. `GET /api/loadboard/loads` returns `{ loads, next_cursor, limit, cursor }`, fetches one extra row to determine whether a next page exists, and keeps the existing stable sort order with `loads.id` as the tie breaker so rows do not shuffle between pages. The backend uses the same bounded pagination window for filtered and sorted list queries, including search, status, date window, customer, carrier, owner, origin, destination, document, tracking, accounting, and STLoads filters. The frontend preserves current rows while a page refresh is in flight and reserves a stable pagination footer height to avoid layout jumps.

The `/loads` browser route virtualizes the rendered table body when a returned page is large enough to affect operator scroll performance. The virtual window is density-aware, uses fixed row heights for Compact, Standard, and Expanded modes, keeps the table header sticky, preserves horizontal table scrolling, and inserts non-interactive spacer rows so scroll position does not jump during refresh or selection changes. Keyboard selection continues to operate against the full returned page, not only the currently rendered DOM window. This adds no backend route and continues to use `GET /api/loadboard/loads` plus the existing browser pagination contract.

Loads selection:

```text
Browser route: /loads?selected_id={load_id}
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
```

The `/loads` browser route stores the selected visible load id in `selected_id` so row selection survives refresh, deep links, and filter-preserving navigation. Selection is frontend state backed by the browser route; it does not add a backend mutation route. After each `GET /api/loadboard/loads` response, the frontend preserves `selected_id` only when the returned page still contains that load and clears it when the load disappears from the current result set. The Loads table supports mouse selection and ArrowUp/ArrowDown movement through visible rows, marks the selected row with `aria-selected`, and uses focus-visible styling for keyboard operators.

Loads keyboard navigation:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Detail route:  /loads/:load_id
```

The `/loads` browser route handles keyboard operations when focus is not inside an editable control: ArrowUp and ArrowDown move the selected visible load, Enter opens the load inspector state for the selected row with `inspector=open`, and Escape closes the inspector by removing the `inspector` query parameter while preserving the selected row. Escape remains available from editable controls so an open inspector can be dismissed without leaving the current field. The keyboard state is frontend browser-route state and adds no backend mutation route. `GET /api/loadboard/loads` remains the list data source, and `/loads/:load_id` remains the stable load detail route for direct navigation.

Loads inspector drawer:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Detail route:  /loads/:load_id
```

The `/loads` route renders a right-side inspector drawer when `inspector=open` and the selected row exists in the current `GET /api/loadboard/loads` page. The drawer is frontend-owned and uses the selected list row for its first production shell: Summary, Alerts, Stops, Carrier, Tracking, Documents, Messages, Tasks, Accounting, STLoads, and Audit sections. Accounting is permission-gated by `search.accounting`. Missing related messages, tasks, documents, or alerts render terse empty states only; no demo or placeholder records are created. If the selected load is absent from the current list response, the drawer renders `No selection` and selection cleanup removes stale inspector state. The drawer is scroll-contained on desktop and stacks below the table at tablet/mobile widths. This adds no backend mutation route; later detail sections can hydrate from existing `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, and related document/task routes.

Loads summary inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Detail route:  /loads/:load_id
```

The Loads inspector Summary section is populated from the selected row in `GET /api/loadboard/loads` and shows terse fields for Load, Status, Cust, Orig, Dest, Pickup, Delivery, permitted Owner, and Updated. Required summary values render `Missing` when absent rather than using placeholder records or blank cells. Owner is hidden when the operator lacks `search.loads`. This remains frontend rendering over the existing list response and introduces no new backend route.

Loads operational alerts inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Alert routes:  /loads/:load_id/stops/pickup, /loads/:load_id/stops/delivery, /loads/:load_id/carrier, /loads/:load_id/documents, /loads/:load_id/tracking, /loads/:load_id/stloads/reconciliation, /loads/:load_id/accounting
Ack route:     POST  /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements
Detail route:  /loads/:load_id
```

The Loads inspector Alerts section derives operational alerts from the selected row without creating placeholder records. Alert categories are late pickup, late delivery, missing carrier, missing documents, stale tracking, failed STLoads push/sync, and billing hold. Alerts are terse and actionable: each alert shows a short label and routes back to the load-owned workflow that can resolve it. Billing hold alerts are hidden unless the operator has `search.accounting`; all other alerts use the existing `search.loads` load context. The section renders `Clear`, `No alerts`, and `No action` when no alert is present. Permitted users can acknowledge an alert through `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`; this writes a `load_alert_acknowledged` load event and search audit row, but it does not resolve or hide the underlying unresolved blocker. Acknowledgement history remains visible from the selected load audit records. The route accepts `late_pickup`, `late_delivery`, `missing_carrier`, `missing_documents`, `stale_tracking`, `failed_stloads`, and `billing_hold`.

Loads stops inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Stop route:    /loads/:load_id/stops/:stop_id
Detail route:  /loads/:load_id
```

The Loads inspector Stops section renders pickup and delivery rows from the selected list row origin/destination and pickup/delivery appointment fields. Optional additional stop rows are supported when the list response includes stop records. Stop rows expose terse labels, location, appointment window, state, and a stable route target under `/loads/:load_id/stops/:stop_id`. Missing appointments render `Missing appt`, late or missed statuses render `Late`, and completed/delivered states render `Done`; otherwise stops render `Scheduled`. This section is frontend-owned over the existing list response and introduces no new backend route.

Loads carrier assignment inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Action route:  /loads/:load_id/carrier-assignment
Override route: /loads/:load_id/carrier-compliance/override
Carrier route: /carriers/:carrier_id
Detail route:  /loads/:load_id
```

The Loads inspector Carrier section renders assigned carrier, driver/contact, equipment, accounting-permitted rate, tender state, compliance warning, insurance state, authority state, safety state, blocked-carrier reason, assignment state, assignment/update/reassign/accept/decline action route targets, override state, and assignment audit route from the selected list row or optional carrier assignment payload. Missing carrier on a non-terminal load renders `Needs carrier`; assigned loads render `Assigned` or the latest tender state such as `Tendered` or `Accepted`; terminal loads without a carrier render `Unassigned`. Assignment actions are available only to operators with `search.loads` and point to `/loads/:load_id/carrier-assignment?action={assign|reassign|accept|decline}`. The planned assignment API target is `PATCH /api/loadboard/loads/:id/carrier-assignment`, which must record assignment and reassignment audit events under `GET /api/loadboard/loads/:id/events?category=assignment`. Carrier compliance blocks dispatch/in-transit/delivered/closed lifecycle moves when insurance, authority, safety, or blocked-carrier data is unsafe and no override reason exists. The planned override API is `POST /api/loadboard/loads/:id/carrier-compliance/override`; it must require authentication, `search.loads`, a company-scoped parent load, a non-empty reason, and audit the override reason to `GET /api/loadboard/loads/:id/events?category=assignment`. Rate is hidden unless the operator has `search.accounting`.

Loads tracking inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Timeline route: /tracking?load_id={load_id}&event_id={event_id}&indicator={indicator}
Events route:  GET /api/loadboard/loads/:id/events
Detail route:  /loads/:load_id
```

The Loads inspector Tracking section renders latest event, next expected update, route progress, tracking state, and timeline route target. It reads the selected list row tracking state and optional tracking event payloads when present. Provider failure text renders the terse state `Tracking gap` and next update `Carrier update needed`; sensitive provider failure details are not shown. Missing active-load updates render `Tracking missing` with next update `Now`. Stale tracking renders `Tracking stale` with the next expected timestamp when available, otherwise `Carrier update needed`. Timeline links target `/tracking?load_id=:load_id`, include `event_id` when backed by an event, and include `indicator` for current state, `tracking_gap`, `tracking_missing`, or `tracking_stale`. This section introduces no new mutation route and can hydrate deeper timelines from the existing `GET /api/loadboard/loads/:id/events` route.

Loads documents inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Documents route: /loads/:load_id/documents
Attach route: /loads/:load_id/documents/attach
Document route: /documents/:document_id
Detail route:  /loads/:load_id
```

The Loads inspector Documents section renders required documents, received documents, missing documents, readiness, permitted attach/upload route, related document record routes, and dispatch/delivery/billing blockers. It reads optional document readiness payloads from the selected list row when present and falls back to the existing list-row document state without creating placeholder records. Operators without `search.documents` see `Not permitted` for attach actions. Missing POD, BOL, rate confirmation, tender, and invoice states map to terse blocker labels and route operators to `/loads/:load_id/documents` or specific `/documents/:document_id` records. This section introduces no backend mutation yet; the attach route is a browser workflow target for a later document upload API.

Loads messages and tasks inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Messages route: /loads/:load_id/messages
Message route: /messages/:message_id
Tasks route:   /loads/:load_id/tasks
Task route:    /tasks/:task_id
Create route:  /tasks?entity_type=load&entity_id={load_id}&title=Follow%20up
Detail route:  /loads/:load_id
```

The Loads inspector Messages and Tasks sections render recent message count, unread count, latest safe message state, message route, open task count, overdue task count, next task state, create-task route, and task record routes. Message rows read optional list-row message indicators when present, hide message body and subject text from the inspector, and require `search.documents` before exposing message routes. Task rows read optional list-row task payloads when present, link open tasks to `/tasks/:task_id`, and expose the create-task browser route only when the operator has `search.read`. Empty states remain terse (`No messages`, `No tasks`) and no placeholder records are created. This section adds no backend mutation route yet; task creation persistence remains behind the existing task workflow/API work.

Loads accounting inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Accounting route: /loads/:load_id/accounting
Invoice route: /accounting/invoices/:invoice_id
Task route:    /tasks/:task_id
Detail route:  /loads/:load_id
```

The Loads inspector Accounting section renders rate, cost, margin, billing state, invoice readiness, accounting holds, and accounting record routes. It is hidden unless the operator has `search.accounting`. When optional accounting payloads are present on the selected list row, invoice links target `/accounting/invoices/:invoice_id`; otherwise the section falls back to existing list-row rate and margin values and links operators to `/loads/:load_id/accounting`. Missing rate, cost, and margin render `Missing`; missing invoice prerequisites render `Not ready`; billing issues render terse hold/review labels. This section introduces no backend mutation route yet and does not expose financial data to users without accounting permission.

Loads profitability view:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
List route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Detail route:  GET /api/loadboard/loads/:id
Export route:  GET /api/loadboard/loads/export
Accounting route: /loads/:load_id/accounting
```

The Loads Profitability inspector section renders revenue, cost, margin, accessorials, projected profit, actual profit, margin risk, and the accounting route from company-scoped load financial events. Profitability fields are visible only to users with `search.accounting`, `loads.accounting`, or admin permissions. Users without profitability permission receive redacted financial fields from the load read model, and `GET /api/loadboard/loads/export` omits Revenue, Cost, Rate, Margin, Accessorials, Projected Profit, Actual Profit, and Margin Risk columns instead of exporting masked values. Margin risk values include clear, low margin, negative margin, missing rate, missing cost, hold, and review-style states derived from backend financial event data. This adds no mutation route and keeps STLoads separate from the local profitability source of truth.

Loads data quality:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
List route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Detail route:  GET /api/loadboard/loads/:id
Export route:  GET /api/loadboard/loads/export
Admin health:  GET /api/dashboard/health
```

The Loads Data Quality inspector section renders computed issue categories from backend load rows without creating placeholder records. `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, and `GET /api/loadboard/loads/export` expose `data_quality_state` and `data_quality_issues` for missing lane data, missing contact, invalid appointment, missing rate, stale carrier compliance, missing documents, and missing references. The UI translates those machine codes into terse operator labels and links back to the selected load workflow with `section=data-quality`. Admin health includes `data-quality-load-fields` through `GET /api/dashboard/health`; the check counts loads with missing lane, missing customer, missing rate, missing references, or invalid appointment state. This adds no mutation route.

Loads STLoads inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Push route:    POST /api/loadboard/stloads/push?load_id={load_id}
Withdraw route: POST /api/loadboard/stloads/withdraw?load_id={load_id}
Republish route: POST /api/loadboard/stloads/republish?load_id={load_id}
Error queue route: GET /api/loadboard/stloads/errors?load_id={load_id}
Retry error route: POST /api/loadboard/stloads/errors/retry?load_id={load_id}&error_id={error_id}
Resolve error route: POST /api/loadboard/stloads/errors/resolve?load_id={load_id}&error_id={error_id}
Webhook status route: POST /api/loadboard/stloads/webhooks/status
Portal route:  /load-boards/stloads
Handoff route: GET /api/loadboard/loads/:id/stloads
Reconcile route: GET /api/loadboard/loads/:id/stloads/reconciliation
Detail route:  /loads/:load_id
```

The Loads inspector STLoads section renders publish state, last push time, last response, sync state, remote STLoads record id, last successful sync, last failure, sync error queue count, sync error summaries, retry action, resolve action, portal link, reconciliation route, withdraw route, republish route, and push action state. It reads optional STLoads handoff and reconciliation payloads from the selected list row when present and falls back to the existing list-row `stloads_state`. Reconciliation normalizes remote/local states to `Pushed`, `Accepted`, `Posted`, `Failed`, `Withdrawn`, `Republished`, and `Synced`; rate-limited and partial-failure states stay explicit. STLoads webhook reconciliation receives remote status changes at `POST /api/loadboard/stloads/webhooks/status`, matches inbound events to local loads by Saber `load_id` first or remote STLoads id when no local id is provided, records inbound webhook audit in `load_events`, and marks duplicate or out-of-order events as non-mutating `stloads_webhook_duplicate` or `stloads_webhook_stale` records. Sync error rows are derived from failed, rejected, rate-limited, unavailable, or partial STLoads records and do not create placeholder rows when clear. Retryable rows cover timeout, rate-limit, partial, unavailable, and failed remote states; non-retryable rows cover validation, missing-data, and rejected states that require operator correction before resend. Remote links prefer the supplied remote route, then portal route, then `/load-boards/stloads`. Operators without `search.loads` see `Not permitted` for push, withdraw, republish, retry, and resolve actions. Terminal, closed, withdrawn, or cancelled loads render `Not eligible`; already posted/published/synced loads render `Already posted`; queued loads render `Queued`; rate-limited or unavailable states render `Retry later`; failed, rejected, partial, or internal eligible states route to `POST /api/loadboard/stloads/push?load_id=:load_id`. Withdraw is available for non-terminal posted, accepted, synced, or republished loads that have a remote STLoads record. Republish is available for eligible withdrawn, failed, partial-failure, or rate-limited loads after local changes are ready to resend. Withdraw and republish expose stable idempotency keys in the shape `{load_id}:stloads_{operation}` and audit operations as `loads.stloads_withdraw` and `loads.stloads_republish`. Retry and resolve expose stable idempotency keys in the shape `{load_id}:stloads_{operation}:{error_id}` and audit operations as `loads.stloads_retry` and `loads.stloads_resolve`. The planned reconciliation read route is `GET /api/loadboard/loads/:id/stloads/reconciliation`; it must be authenticated, require `search.loads`, remain company scoped through the parent load, return local load id, remote STLoads id/route, normalized state, last successful sync timestamp, last failure timestamp/reason, and latest push response, and avoid mutation side effects. The planned error queue read route is `GET /api/loadboard/stloads/errors?load_id={load_id}`; it must be authenticated, require `search.loads`, remain company scoped through the parent load, and return open STLoads sync errors with `error_id`, retryability, source state, failure timestamp, and terse operator-safe reason. The planned withdraw, republish, retry, and resolve mutation routes must be authenticated, require `search.loads`, remain company scoped through the parent load, write STLoads handoff audit records, persist outbound result metadata, and treat repeated idempotency keys as safe retries.

Loads audit timeline inspector section:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Audit route:   GET /api/loadboard/loads/:id/events
Detail route:  /loads/:load_id/audit
```

The Loads inspector Audit section renders selected load audit records from optional list-row or detail hydration payloads and falls back to the selected row `updated_at` timestamp when no audit records are available. Timeline rows are sorted by backend `occurred_at` timestamp newest first and cover status changes, assignment changes, document events, tracking events, accounting events, STLoads handoffs, and user actions. Rows include actor and source when available, route to the supplied audit/event target or `/loads/:load_id/audit`, and suppress sensitive values such as passwords, tokens, cookies, bearer material, credentials, API keys, and authorization strings. This adds no mutation route; deeper hydration can use the existing `GET /api/loadboard/loads/:id/events` route.

Loads inspector action buttons:

```text
Browser route:        /loads?selected_id={load_id}&inspector=open
Assign route:         POST /api/dashboard/actions/assign
Status route:         POST /api/dashboard/actions/status
Create task route:    POST /api/dashboard/actions/create-task
Upload docs route:    /loads/:load_id/documents/attach
STLoads push route:   POST /api/loadboard/stloads/push?load_id={load_id}
Audit route:          /loads/:load_id/audit
Required header:      idempotency-key for POST mutation actions
Required audit scope: loads.{operation}
```

The Loads inspector renders compact action buttons for assign carrier, update status, create task, upload documents, push to STLoads, cancel, hold, and close. Buttons are disabled with terse reasons when the operator lacks permission, the load is terminal or closed, documents are already complete, STLoads is already posted/queued/rate-limited/unavailable, or the load is not ready to close. Retryable mutation actions carry stable idempotency metadata derived from the selected load id and action operation, and each mutation maps to an audit operation under the `loads.*` namespace. Existing dashboard action routes provide CSRF, idempotency, permission, company scope, and audit enforcement for assign, status, close/cancel/hold, create-task, and STLoads push workflows.

Loads optimistic update handling:

```text
Browser route:      /loads?selected_id={load_id}&inspector=open
Status route:       POST /api/dashboard/actions/status
Assign route:       POST /api/dashboard/actions/assign
Create task route:  POST /api/dashboard/actions/create-task
Audit route:        /loads/:load_id/audit
Required header:    idempotency-key for retryable POST actions
```

The Loads frontend applies optimistic state only to safe status and create-task actions. Status actions temporarily update the selected row to a pending label such as `Hold pending`, `Cancel pending`, `Close pending`, `Assignment pending`, or `Update pending` while preserving row identity, selected load context, customer fields, and current table contents. Create-task actions insert a pending task row with an `optimistic:{load_id}:{operation}` id until the backend returns the real task. Successful backend responses replace the optimistic load or task with the returned record. Backend rejection rolls the affected selected load back to its previous snapshot and shows the terse failure state `Action failed` without clearing the table, filters, selection, or inspector context.

Loads refresh behavior:

```text
Browser route: /loads?selected_id={load_id}&inspector=open
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Detail route:  /loads/:load_id
Audit route:   /loads/:load_id/audit
```

The Loads refresh control reuses the current `/loads` URL state and `GET /api/loadboard/loads` query contract. Successful refresh reconciles pagination, selected row, and inspector state against the returned page and clears stale markers. If the selected row is missing after refresh, `selected_id` is cleared while filters and table context remain intact. Failed refresh keeps existing records visible, preserves the selected load and inspector context, marks the table stale, marks the inspector stale when open, and shows the terse state `Refresh failed`. Initial-load failures without existing records continue to show `Loads unavailable`. This adds no mutation route.

Loads empty and no-results states:

```text
Browser route: /loads
Filtered route: /loads?q={query}&status={status}&customer={customer}&carrier={carrier}
Data route:    GET /api/loadboard/loads?limit={1-100}&cursor={offset}
Clear route:   /loads
```

The Loads table renders no demo rows and no placeholder load records. Before an eligible backend request is made, the table shows `Ready` with `Search or filter loads`. When `GET /api/loadboard/loads` returns an empty page without active filters, the table shows the true empty state `No loads`. When active filters or search terms return no rows, the table shows `No results` and provides a `Clear filters` action to `/loads`. Clearing filters removes query, status, date, customer, carrier, advanced filters, selection, inspector state, pagination cursor, and saved ad hoc filter state from the browser route.

Loads loading states:

```text
Browser route:       /loads
Filtered route:      /loads?q={query}&status={status}&customer={customer}&carrier={carrier}
Pagination route:    /loads?cursor={offset}&limit={1-100}
Inspector route:     /loads?selected_id={load_id}&inspector=open
Data route:          GET /api/loadboard/loads?limit={1-100}&cursor={offset}
STLoads push route:  POST /api/loadboard/stloads/push?load_id={load_id}
```

The Loads UI distinguishes initial load, refresh, pagination, inspector hydration, and STLoads sync loading without introducing a new route. Initial and refresh states are derived from the active `/loads` request and existing row presence. Pagination loading is derived from the `cursor` route state. Inspector hydration is derived from `selected_id` plus `inspector=open` when the selected row is not yet available. STLoads sync loading is derived from loadboard fields such as `stloads_state`, `stloads_records.publish_state`, and `stloads_records.push_status` when those values indicate queued, pending, syncing, or in-progress work. Loading labels remain terse, use stable table cell dimensions, and include scoped accessibility labels.

Loads error states:

```text
Browser route:       /loads
Filtered route:      /loads?q={query}&status={status}&customer={customer}&carrier={carrier}
Pagination route:    /loads?cursor={offset}&limit={1-100}
Inspector route:     /loads?selected_id={load_id}&inspector=open
Data route:          GET /api/loadboard/loads?limit={1-100}&cursor={offset}
STLoads push route:  POST /api/loadboard/stloads/push?load_id={load_id}
Session route:       GET /api/auth/session
```

The Loads UI maps route failures into scoped operator-safe states: permission denied, offline, backend unavailable, partial failure, rate limited, and STLoads unavailable. Existing table rows and inspector context remain visible when a refresh, pagination, inspector hydration, or STLoads sync failure occurs after data is already loaded; affected sections are marked stale instead of replacing the screen with a full-page failure. Initial failures without usable rows render the same table shell with a terse error banner. Retry actions are scoped to the current `/loads` query state and reuse the existing `GET /api/loadboard/loads` contract; this task adds no new backend route.

Loads permission-aware UI:

```text
Browser route:              /loads
Session route:              GET /api/auth/session
Data route:                 GET /api/loadboard/loads
Export route:               GET /api/loadboard/loads/export
Create load route:          /loads/new
Assign carrier route:       POST /api/dashboard/actions/assign
Update status route:        POST /api/dashboard/actions/status
Create task route:          POST /api/dashboard/actions/create-task
Upload documents route:     /loads/{load_id}/documents/attach
Push to STLoads route:      POST /api/loadboard/stloads/push?load_id={load_id}
Accounting browser route:   /loads/{load_id}/accounting
```

The Loads UI reads `GET /api/auth/session` permissions before exposing operator controls. `search.loads` gates create load, refresh/filter controls, load updates, carrier assignment, and STLoads push. `search.export` or `search.admin` gates CSV export. `search.documents` gates document upload and message/document route exposure. `search.accounting` gates accounting columns, accounting filters, accounting inspector data, and invoice/accounting links. Disabled controls keep terse reasons such as `Not permitted`, `Closed load`, `Docs complete`, `Queued`, or `Retry later`, and restricted fields are hidden instead of rendered with masked demo values. Backend routes remain authoritative for authentication, permission checks, tenant scope, idempotency, and audit.

Loads responsive layout:

```text
Browser route:          /loads
Filtered route:         /loads?q={query}&status={status}&customer={customer}&carrier={carrier}
Inspector route:        /loads?selected_id={load_id}&inspector=open
Data route:             GET /api/loadboard/loads
Session route:          GET /api/auth/session
```

The Loads route keeps the desktop load table dense with horizontal scrolling for wide production columns. At tablet widths the command bar, saved views, pagination, and workspace grid stack while preserving table scroll instead of converting load rows to card layouts. At narrow widths the inspector uses the existing `inspector=open` route state to render as a fixed full-height sheet over the load workspace, with the inspector body owning vertical scroll. Command filters and action controls wrap into usable rows without changing the `/loads` query contract. This task adds no backend route.

Loads accessibility coverage:

```text
Browser route:       /loads
Selection route:     /loads?selected_id={load_id}&inspector=open
Data route:          GET /api/loadboard/loads
Session route:       GET /api/auth/session
Action routes:       POST /api/dashboard/actions/status, POST /api/dashboard/actions/assign, POST /api/dashboard/actions/create-task, POST /api/loadboard/stloads/push?load_id={load_id}
```

The Loads route exposes named command, table, pagination, inspector, saved filter, and action regions. The production load table keeps native table semantics with `scope=col` headers, a table label, keyboard-focusable rows, `aria-selected` on selected rows, and concise row labels built from load number, status, origin, and destination. Disabled action links include `aria-disabled` and specific labels such as `Push STLoads unavailable: Not permitted`. Dark-theme focus-visible styling is applied to the page root, command controls, filter chips, action buttons, pagination links, column controls, advanced filter summary, and inspector open links. This task adds no backend route.

Current database scaffold:

```text
users
user_sessions
loads
load_events
customers
carriers
locations
contacts
roles
user_roles
role_permissions
documents
messages
tasks
invoices
recent_searches
search_audit_log
search_quality_events
```

Current auth registration support:

```text
POST /api/auth/register
  body: { email, display_name, company_name, phone, password }
  -> creates a self-service trial user
  -> normalizes email to lowercase
  -> requires display name, company name, email, and a password of at least 8 characters
  -> assigns the search_admin trial role
  -> sets users.trial_expires_at to 7 days after signup
  -> creates sabertms_session on success
  -> returns 409 {"error":"account_exists"} when the email is already registered

users registration columns:
company_name
phone
trial_expires_at

Developer admin seed:
username/email admin exists for development administration, is assigned search_admin, and is seeded disabled. Setting DEV_ADMIN_PASSWORD at startup enables that account and updates its password without storing the password in source control.

GET /api/auth/session
  -> returns authenticated, user id, email, display_name, company_name, and permissions
  -> frontend left navigation displays user.company_name above the rail when present
  -> frontend /search uses user.email only to scope the local result-density preference key per signed-in operator
  -> frontend /search uses permissions to disable or hide scope tabs, export, saved view, alert, task, and loadboard actions before an operator can invoke routes the backend will reject
```

Current search database support:

```text
pg_trgm enabled for fuzzy lookup indexes
trigram indexes on load numbers, names, emails, MC/DOT numbers, location fields, document names, message text, task titles, and invoice numbers
btree indexes on status, updated timestamps, foreign keys, ownership keys, and due dates
```

Current search contract:

```text
GET /api/search
  -> response contract_version is search.v1
  -> response envelope contains meta, results, and next_cursor
  -> frontend accepts older search responses that omit contract_version and meta by defaulting to search.v1
  -> frontend renders unknown future result_type values as Record and unknown future source values as External instead of failing the page
```

Current search export contract:

```text
GET /api/search/export
  -> requires sabertms_session cookie
  -> uses the same q, scope, status, date_from, date_to, limit, cursor, and sort parameters as GET /api/search
  -> enforces the same search.read and scope permissions as GET /api/search
  -> ignores cursor for export generation and exports the first 1000 sorted matching rows at most
  -> returns text/csv with id, type, source, title, status, reference, updated, summary, and href columns
  -> returns Content-Disposition attachment filenames shaped as saber-search-{scope}[-status][-date-context].csv
  -> filename values are lowercased and restricted to ASCII letters, digits, dash, underscore, and dot
  -> activity is included in JSON search responses but not expanded into the CSV export
  -> writes search_audit_log with route=GET /api/search/export, scope export:{scope}, operation=export, result_count, duration_ms, correlation_id, company_name, and filters.operation=export plus filters.max_rows=1000
  -> returns 401, 403, 429, 400, 500, or 503 using the same machine-code error behavior as GET /api/search where applicable
```

Current search quality telemetry contract:

```text
GET /api/search/quality?hours={hours}
  -> requires sabertms_session cookie
  -> requires search.admin
  -> defaults to a 24 hour window when hours is omitted
  -> clamps hours to 1 through 720
  -> returns window_hours, slow_threshold_ms, total_searches, zero_result_searches, slow_searches, high_volume_scopes, provider_failures, remote_failures, and rate_limit_events
  -> high_volume_scopes are derived from search_audit_log grouped by scope
  -> slow searches are search_audit_log rows with duration_ms >= 1500
  -> zero-result searches are search_audit_log rows with result_count = 0
  -> provider_failures are derived from search_quality_events where event_type in provider_failed or provider_timeout
  -> remote_failures are derived from search_quality_events where event_type = remote_provider_failed
  -> rate_limit_events are derived from search_quality_events where event_type = rate_limited
  -> returns 401, 403, 500, or 503 with machine-code error responses

Frontend /search-quality:
  -> authenticated Admin navigation page labelled Search Quality
  -> calls GET /api/search/quality?hours={hours}
  -> supports 24h, 72h, 7d, and 30d windows
  -> shows total searches, zero-result rate, slow searches, slow threshold, high-volume scopes, provider failures, STLoads failures, and rate-limit events
  -> surfaces 403 as Admin permission required and 503 as Database unavailable

search_quality_events fields:
id
user_id optional
event_type
scope
provider
details sanitized JSONB
duration_ms
created_at

STLoads remote search failures are recorded with provider=stloads and event_type=remote_provider_failed.
Search/export/STLoads throttling writes event_type=rate_limited for admin review when the database is configured.
Local provider database failures write event_type=provider_failed and provider timeouts write event_type=provider_timeout.
Failure details are sanitized before storage and must not contain credentials, session cookies, bearer tokens, shared secrets, or raw password material.
```

Backend provider registry:

```text
LoadSearchProvider       -> loads table
EventSearchProvider      -> load_events joined to loads
CustomerSearchProvider   -> customers table
CarrierSearchProvider    -> carriers table
LocationSearchProvider   -> locations table
ContactSearchProvider    -> contacts table
DocumentSearchProvider   -> documents table
MessageSearchProvider    -> messages table
InvoiceSearchProvider    -> invoices table
TaskSearchProvider       -> tasks table
LoadboardSearchProvider  -> local loadboard read model
STLoads remote search    -> merged through LOADBOARD_BASE_URL when scope is all or loadboard
```

Provider verification coverage:

```text
backend::search::providers tests assert each registered provider name, scope, permission, scope inclusion, normalized query input, bounded pagination window, blank-query skip behavior, and minimal result mapping fixtures.
backend::loadboard::client tests assert STLoads search URL construction, remote result mapping, and empty remote payload handling.
Provider test failures include the provider name in assertion messages so regressions point at the provider contract that changed.
```

Production-volume search verification:

```text
backend/fixtures/search_volume_seed.sql is the repeatable local fixture path for large search datasets.
Run with psql $DATABASE_URL -f backend/fixtures/search_volume_seed.sql after migrations against a local/development database only.
The fixture is idempotent, scoped to company_name=Saber Volume Test, and covers loads, load_events, customers, carriers, locations, contacts, documents, messages, invoices, tasks, and local loadboard rows represented by loads with STLB-VOL load numbers.
docs/search-volume-verification.md documents the local server setup, expected GET /api/search checks, pagination checks, broad-query rejection check, cursor-bound check, normalized load number lookup check, and EXPLAIN (ANALYZE, BUFFERS) index diagnostics.
No new HTTP diagnostic route is introduced for production-volume verification.
```

Authentication:

```text
Requires sabertms_session cookie.
401 -> {"error":"authentication_required"} when no valid session exists.
403 -> {"error":"forbidden"} when an authenticated user lacks base search access.
429 -> {"error":"rate_limited"} when per-user or unauthenticated IP search limits are exceeded.
```

Permission model:

```text
search.read       -> required for every search request
search.read       -> saved views, recent searches, alert CRUD/test, tasks detail, export, create-task UI action, and base /search access
search.loads      -> loads and loadboard scopes, /api/loadboard/loads routes, remote STLoads merge, and POST /api/loadboard/stloads/push
search.network    -> customers, carriers, locations, contacts, and network scopes plus their detail routes
search.documents  -> documents and messages scopes plus their detail routes
search.accounting -> invoices scope plus invoice detail routes
search.admin      -> events/audit scope, GET /api/search/quality, and POST /api/search/alerts/run-due
```

Tenant and company isolation:

```text
Authenticated search requests carry the session user's company_name into the backend SearchQuerySpec.
GET /api/search and GET /api/search/export constrain local provider SQL by company_name for loads, load events, customers, carriers, locations, contacts, documents, messages, invoices, tasks, and local loadboard rows.
Remote STLoads results remain permission-gated by search.loads and are merged only for scope=all or scope=loadboard.
Search audit events and search quality events store company_name and admin quality queries filter telemetry by the requesting admin's company_name.
Saved views, recent searches, and alerts remain user-owned with user_id predicates on list/get/update/delete/test routes; admin-like permissions do not bypass those ownership checks.
Saved views, recent searches, and alert CRUD/test routes also require search.read before database access.
Search-linked detail routes require the same permission family as the provider that emitted the action: network for customer/carrier/location/contact, documents for document/message, accounting for invoice, loads for loadboard loads, and read for tasks.
Migration 0013_tenant_isolation.sql adds company_name columns and indexes for search tables, saved views, alerts, recent searches, search_audit_log, and search_quality_events.
```

Query parameters:

```text
q         -> search term, minimum 2 characters unless a filter is present
scope     -> all | loads | events | customers | carriers | locations | contacts | documents | messages | invoices | tasks | loadboard | network
status    -> optional status filter
date_from -> optional YYYY-MM-DD or RFC3339 lower bound
date_to   -> optional YYYY-MM-DD or RFC3339 upper bound
limit     -> optional page size, capped at 100
cursor    -> optional numeric offset cursor from the previous response, capped at 5000
sort      -> updated_desc | updated_asc | relevance | status
```

Search normalization:

```text
GET /api/search normalizes common logistics lookup terms before provider execution.
Load numbers are matched by raw text and compact alphanumeric text.
MC, DOT, and phone lookups are matched by raw text and digits-only text.
Email lookups are matched case-insensitively with surrounding whitespace ignored.
City/state searches accept pairs such as Dallas TX and Dallas, Texas.
Common logistics abbreviations such as reefer/rf, van/v, fb, tl, and ltl are normalized in the shared query parser.
Wildcard-only searches such as % _ * are rejected with {"error":"invalid_query"} before provider execution.
Filter-only searches with scope=all are rejected with {"error":"broad_query_requires_scope"}; operators must choose a narrower scope for broad filtered lookups.
```

Versioned result contract:

```text
contract_version -> search.v1
meta
  result_types[] -> load | event | customer | carrier | location | contact | document | message | invoice | task | loadboard_post
  sources[] -> saber_tms | stloads | merged
  action_methods[] -> GET | POST
  action_kinds[] -> primary | secondary
  error_codes[] -> authentication_required | forbidden | rate_limited | invalid_query | invalid_limit | invalid_cursor | invalid_date | broad_query_requires_scope | database_unconfigured | search_provider_failed | search_provider_timeout | loadboard_search_unavailable
results[]
  id
  title
  result_type -> load | event | customer | carrier | location | contact | document | message | invoice | task | loadboard_post
  status
  reference
  updated
  summary
  match_reason -> concise operator-facing reason, such as Matched Load Number: SBR-123 or Matched MC: 123456
  href
  source -> saber_tms | stloads | merged
  activity
    last_touched_at
    last_update_source -> saber_tms | stloads | merged
    counts[]
      label
      value
  score optional
  matched_fields optional
    label -> Load Number | Customer | Email | MC | City | Message Body | other field label
    value -> short escaped-safe snippet
  actions optional
    label
    href
    method -> GET | POST
    permission optional
    kind -> primary | secondary
next_cursor optional
warnings[] optional
  code -> stloads_unavailable | stloads_partial_results
  source -> stloads
  message -> operator-safe status text
```

Contract compatibility:

```text
search.v1 preserves results[] and next_cursor at the response root for existing consumers.
Clients should ignore unknown meta values and unknown result object fields.
Clients should treat new result_type values as generic records until first-class UI support is added.
Clients should treat new source values as external records until first-class UI support is added.
Search errors remain machine-code JSON errors, for example {"error":"forbidden"}, and stable codes are advertised in meta.error_codes.
```

Search result actions:

```text
Load       -> Open, Audit, Push to STLoads
Customer   -> Open, New Load, Contact
Carrier    -> Open, Assign, Compliance
Location   -> Open, Plan Stop
Contact    -> Open, Log Contact
Document   -> Open, Download
Invoice    -> Open, Mark Review
Message    -> Open
Task       -> Open
Loadboard  -> Open
```

Selected-result sticky action behavior:

```text
/search inspector keeps selected-result actions sticky while the inspector scrolls.
/search derives Open from the backend action payload or result href, adds local Copy ID, adds permission-aware type-aware Create Task links, adds Export using GET /api/search/export with the active filters when search.read is present, and appends backend-filtered actions such as Push to STLoads when their permission is present.
/search toolbar Export fetches GET /api/search/export, shows Exporting while the request is active, uses the backend Content-Disposition filename when available, and surfaces operator-facing errors for rate limits, database unavailable, and failed downloads.
Copy ID is a local browser clipboard action and does not call an API route.
Create Task links to /tasks?entity_type={type}&entity_id={id}&title={title}; task creation persistence remains a future task workflow.
POST /api/loadboard/stloads/push?load_id={load_id} queues a Saber-owned load for STLoads handoff, requires authentication and search.loads, returns 202 with { load_id, status, route }, writes search_audit_log with scope=loadboard_push, and records a load_events row with event_type=stloads_push_queued, push_status=queued, and loadboard_source_id=stloads for dashboard loadboard scope filters.
```

Search result source metadata:

```text
saber_tms -> local Saber TMS data and local Saber-owned loadboard read models
stloads   -> remote STLoads loadboard portal results merged into Saber search
merged    -> reserved for future records assembled from both Saber TMS and STLoads

Frontend /search shows source in the result table and selected-result inspector.
Frontend /search also shows activity context in the inspector: touched time, update source, and compact related counts.
```

Search highlighting contract:

```text
GET /api/search returns matched_fields on search results so operators can see why a row matched.
GET /api/search returns match_reason on each result for compact row and inspector display.
Providers include labeled snippets for primary lookup fields such as Load Number, Customer, Email, MC, City, and Message Body.
Long matched field values are shortened before response.
Frontend /search highlights the current query inside result titles, match reasons, matched snippets, and the inspector summary.
Frontend highlighting renders text as escaped text nodes and does not inject raw HTML from search input or database values.
```

Search audit side effect:

```text
GET /api/search writes search_audit_log when DATABASE_URL is configured.
GET /api/search/export writes search_audit_log with operation=export.
POST /api/search/open writes search_audit_log with operation=open_result for selected result navigation.
POST /api/search/views writes operation=saved_view_create.
PUT /api/search/views/:id writes operation=saved_view_update.
DELETE /api/search/views/:id writes operation=saved_view_delete.
POST /api/search/alerts writes operation=alert_create.
PUT /api/search/alerts/:id writes operation=alert_update.
DELETE /api/search/alerts/:id writes operation=alert_delete.
POST /api/search/alerts/:id/test writes operation=alert_test.
POST /api/search/recent writes operation=recent_search_reuse.
POST /api/loadboard/stloads/push writes operation=push_to_stloads.

search_audit_log fields:
id
user_id optional for unauthenticated rejected requests
company_name
route
operation
result_type optional
record_id optional
source -> saber_tms | stloads | merged
success
correlation_id from x-correlation-id; GET /api/search and GET /api/search/export generate one when the client omits it
query redacted when it contains credential, token, session, cookie, secret, authorization, or API key material
scope
filters redacted by sensitive key/value detection
result_count, with rejected searches stored as 0
duration_ms
created_at

No credentials, session cookies, bearer tokens, shared secrets, or raw password material should be stored in search_audit_log.
Migration 0014_standardized_search_audit.sql adds route, operation, result_type, record_id, source, success, and correlation_id columns plus lookup indexes.
```

Search rate limiting:

```text
Search operations are protected by an in-memory tiered burst limiter.

Authenticated requests are limited by user id and company_name.
Unauthenticated requests are limited by client IP from x-forwarded-for, then x-real-ip, then unknown.
Normal search tier:
  GET /api/search
  default limit 120 requests per 60 seconds
Export tier:
  GET /api/search/export
  default limit 12 requests per 60 seconds
Saved view mutation tier:
  POST /api/search/views
  PUT /api/search/views/:id
  DELETE /api/search/views/:id
  default limit 30 requests per 60 seconds
Alert test tier:
  POST /api/search/alerts/:id/test
  default limit 20 requests per 60 seconds
Remote STLoads tier:
  GET /api/loadboard/search
  POST /api/loadboard/stloads/push
  remote STLoads merge inside GET /api/search when scope is all or loadboard
  default limit 40 requests per 60 seconds
Hard-limited search routes return 429 {"error":"rate_limited","correlation_id":"<id>"} when a request correlation ID is available.
When only the remote STLoads merge inside GET /api/search is limited, Saber TMS still returns local results with warnings[] code stloads_rate_limited.
Frontend /search displays "Search temporarily limited" for 429 responses and "STLoads temporarily limited" for remote-only STLoads warnings.
```

Search observability:

```text
GET /api/search emits structured tracing spans for search.request, search.provider, search.database_query, and search.response_assembly.
GET /api/search accepts x-correlation-id from the frontend; if omitted, the backend creates a UUID correlation ID for search logs, audit rows, provider spans, and search-owned error responses.
Frontend /search sends x-correlation-id values shaped as sabertms-query-{request_token} on GET /api/search so stale-request handling and backend provider activity can be connected.
Provider logs include correlation_id, provider name, requested scope, provider duration in milliseconds, and provider result count.
Response logs include correlation_id, requested scope, active filter names, total returned result count, total duration, and response assembly duration.
Database failure logs include correlation_id, provider name, requested scope, active filter names, duration, and a structured error without raw query/filter values.
Remote STLoads search calls receive the same x-correlation-id header used by the Saber search request.
Search-owned JSON errors include correlation_id for support/debugging when the backend has one, for example {"error":"search_provider_timeout","correlation_id":"sabertms-query-12"}.
Local provider database calls are wrapped in a 2500ms timeout and return 504 {"error":"search_provider_timeout"} when a provider exceeds the guard.
Providers taking 1500ms or longer write search_quality_events with event_type=slow_provider, provider, scope, duration_ms, and details.guard=query_performance.
Provider timeouts write search_quality_events with event_type=provider_timeout using the same sanitized guard payload.
Migration 0015_normalized_search_indexes.sql adds trigram indexes for normalized load number and phone predicates used by provider lookup SQL.
Logged filters are names only: status, date_from, date_to, limit, cursor, sort.
Raw q values, session material, credentials, tokens, secrets, and cookie values are not logged by search observability.
HTTP request tracing is enabled at the Axum router layer.
```

Operational fallback contracts:

```text
GET /api/search and GET /api/search/export
  database_unconfigured -> frontend shows "Database unavailable"
  migration_failed -> frontend shows "Database migration unavailable"
  loadboard_search_unavailable -> frontend shows "STLoads unavailable"
  search_provider_timeout -> frontend shows "Search provider timed out" or "Export provider timed out"
  search_provider_failed -> frontend shows "Search provider unavailable" or "Export provider unavailable"
  rate_limited -> frontend shows "Search temporarily limited" or "Export temporarily limited"
  invalid_query / invalid_limit / invalid_cursor / invalid_date_from / invalid_date_to / invalid_sort -> frontend shows filter/query recovery copy
  broad_query_requires_scope -> frontend asks the operator to choose a narrower scope
  correlation_id -> frontend appends "Ref <correlation_id>" for support-visible search/export errors

GET /api/search/views, GET /api/search/recent, GET /api/search/alerts
  database_unconfigured -> the affected slide-in panel shows "Database unavailable" without blanking /search
  migration_failed -> the affected slide-in panel shows "Database migration unavailable" without blanking /search
  rate_limited -> the affected slide-in panel shows "Panel temporarily limited" without blanking /search
  correlation_id -> the affected panel appends "Ref <correlation_id>" when provided

GET /api/search warnings[]
  stloads_unavailable -> frontend shows a non-blocking "STLoads unavailable" banner when local Saber results are still available
  stloads_partial_results -> frontend shows a non-blocking "STLoads returned partial results" banner
  stloads_rate_limited -> frontend shows a non-blocking "STLoads temporarily limited" banner

Recoverability:
  main search failures render retry/clear or retry/scope-broaden actions in the empty state
  panel failures keep saved views, recent searches, and alerts isolated so one failed panel does not blank the search page
```

Migration discipline:

```text
Schema migrations live in backend/migrations and are applied by SQLx when RUN_MIGRATIONS=true.
Applied migrations must never be edited; production schema changes require a new numbered migration.
Checklist guidance lives in docs/migration-discipline.md and covers naming, idempotency, extension creation, DATABASE_SCHEMA/search_path behavior, tenant safety, and rollback notes.
Historical migration edit guard:
  powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1
  -> compares docs/migration-manifest.sha256 against backend/migrations/*.sql
  -> fails if a manifest-recorded migration was edited or removed
No HTTP route is introduced for migration discipline; this is a repository/deployment guardrail.
```

Current loadboard search integration:

```text
GET /api/loadboard/search?q={query}&limit={limit}
  -> authenticated Saber proxy for STLoads loadboard search
  -> calls {LOADBOARD_BASE_URL}/api/search?q={query}&limit={limit}
  -> returns Saber search.v1 SearchResponse with result_type=loadboard_post
  -> retries once after timeout or unavailable transport before returning failure
  -> skips malformed remote result rows when at least one valid STLoads result remains
  -> returns 401 when not authenticated
  -> returns 503 {"error":"loadboard_search_unavailable"} when STLoads is unavailable

POST /api/loadboard/stloads/push?load_id={load_id}
  -> authenticated Saber handoff queue endpoint for selected load search results
  -> requires search.loads
  -> verifies the Saber load exists
  -> returns 202 { load_id, status: "queued", route: "POST /api/loadboard/stloads/push" }
  -> returns 403 {"error":"missing_loadboard_push_permission"} without search.loads
  -> returns 404 {"error":"load_not_found"} for unknown loads
  -> writes load_events event_type=stloads_push_queued with push_status=queued and loadboard_source_id=stloads
  -> writes search_audit_log with operation=push_to_stloads and scope=loadboard_push

GET /api/search
  -> merges STLoads remote loadboard results when scope is all or loadboard and the authenticated user has search.loads
  -> remote failures are recorded in search_quality_events and local Saber search still returns available results
  -> returns warnings[] with stloads_unavailable when STLoads fails after retry
  -> returns warnings[] with stloads_partial_results when malformed STLoads rows are skipped
  -> frontend /search shows the warning as a non-blocking status banner while preserving local results

POST /api/search/open
  -> authenticated audit-only endpoint for selected result navigation
  -> body { result_type, record_id, source?, href? }
  -> reads x-correlation-id when present
  -> writes search_audit_log with operation=open_result, route=POST /api/search/open, result_type, record_id, source, success=true
  -> returns 200 { status: "recorded" }

LOADBOARD_BASE_URL default:
https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud
```

Current search frontend behavior:

```text
/search renders a sticky operator toolbar backed by GET /api/search
/search supports query, scope, status, date range, limit, sort, cursor, result count, and active filter count
/search renders active filters as removable chips for query, scope, STLoads/loadboard scope, status, date range, sort, and limit
/search filter chip removal navigates to the equivalent /search URL without cursor so query state, keyboard navigation, and history remain consistent
/search offers Dense and Comfortable result density controls, persists the selection per authenticated operator in local browser storage, and applies the same density to table rows, mobile result cards, and inspector rows
/search keeps Open, Copy ID, Create Task, Export, and permitted backend actions sticky in the selected-result inspector
/search uses subtle progress bars and skeleton rows for search loads, distinguishes initial search, refresh, pagination, STLoads remote lookups, saved view loads, recent search loads, alert loads, and alert tests, and ignores stale search responses when a newer query replaces them
/search uses tablet and narrow viewport breakpoints so the search form, result grid, inspector, saved views, recent searches, and alerts stack cleanly; slide panels fit within the viewport and mobile result rows render as labeled cards without horizontal table scrolling
/search supports keyboard controls: / focuses search, Up/Down move selection, Enter opens the selected result, Escape closes open panels or clears selection, and ? toggles compact keyboard help; typing in form fields does not trigger navigation shortcuts
/search result rows are keyboard-operable: focus follows the active row, Enter or Space selects the row, and the row title remains a normal button for pointer and keyboard users
/search uses a dense desktop table, compact mobile rows, and a right-collapsible inspector
/search renders compact operational empty states for initial search, no matching records, and failed/unavailable search responses
/search empty states provide direct actions to focus search, retry, clear filters, or broaden loadboard searches to All
/search isolates recoverable panel failures: search results, saved views, recent searches, alerts, and inspector state render independently; saved views/recent/alerts failures expose panel-local Retry and Close actions without blanking the search screen
/search form and global command search expose aria-labels, result counts announce through aria-live, active rows are keyboard-focusable, and hidden inspector/views/alerts panels report aria-expanded/aria-hidden state
/search uses visible focus outlines and higher-contrast muted text on dark backgrounds
/search search-console fields use stronger dark-background borders, grouped field shells, and a blue/silver focus ring for query, scope, status, date, limit, and sort controls
/search reads GET /api/auth/session permissions and disables scope tabs that require missing permissions: search.read for base search, search.loads for loads/loadboard/STLoads push, search.network for network/customer/carrier/location/contact scopes, search.documents for document/message scopes, search.accounting for invoices, and search.admin for events/audit
/search disables saved view, alert, export, create-task, and permission-tagged backend action controls when the session lacks the required permission; backend routes still enforce authentication and permissions on every request
/search returns focus to the launching toolbar control when Saved Views, Recent, Alerts, or keyboard help are closed with Escape, Hide, Apply, Run, or panel-local Close actions
/search gives filter chips, selected-result actions, and inspector actions explicit focus styling so keyboard focus remains visible on dark backgrounds
Top command search calls GET /api/search?q={query}&limit=9 after a 250ms debounce, shows the top 8 grouped by result type, and links View all to /search?q={query}
Top command search ignores stale request tokens, supports arrows, Enter, Shift+Enter, Escape, and closes on route changes
```

Search end-to-end verification:

```text
e2e/search.spec.ts defines the automated browser gate for the core search operator workflow.
Run locally with npm run test:e2e:search from C:\broker.
The Playwright config starts trunk serve for the Leptos frontend and uses mocked backend routes so the test is repeatable in local and CI environments.
The automated flow covers login, /search, query execution, scope filtering, row selection, detail navigation, saved view create/apply, export link generation, Alerts and Keys panel open/close behavior, and the STLoads warning path without live STLoads downtime.
The mocked browser routes are POST /api/auth/login, GET /api/auth/session, GET /api/search, GET /api/search/export, POST /api/search/open, GET /api/search/views, POST /api/search/views, PUT /api/search/views/:id, DELETE /api/search/views/:id, GET /api/search/alerts, POST /api/search/alerts, PUT /api/search/alerts/:id, DELETE /api/search/alerts/:id, POST /api/search/alerts/:id/test, GET /api/search/recent, POST /api/search/recent, DELETE /api/search/recent/:id, and POST /api/loadboard/stloads/push.
docs/search-verification.md defines the repeatable pre-push operator workflow for database-backed search.
It covers unauthenticated login redirect, authenticated load/customer/carrier/location/contact search, scope URL updates, saved views, alerts, top command search, keyboard navigation, and the automated browser command.
The frontend test suite includes a document coverage guard so required search verification cases cannot be removed silently.
```

Current saved search views contract:

```text
GET /api/search/views
  -> returns only views owned by the authenticated user

POST /api/search/views
  body: { name, query, scope, filters, sort, pinned, is_default }
  -> creates a user-owned saved view
  -> when is_default is true, clears the previous default view for that user

PUT /api/search/views/:id
  body: { name, query, scope, filters, sort, pinned, is_default }
  -> updates only when :id belongs to the authenticated user
  -> when is_default is true, clears the previous default view for that user
  -> returns 409 saved_view_name_exists when the requested name conflicts with another saved view owned by the user

POST /api/search/views/:id/apply
  -> updates last_used_at only when :id belongs to the authenticated user
  -> returns the updated saved view

DELETE /api/search/views/:id
  -> deletes only when :id belongs to the authenticated user

Frontend /search saved views panel slides in from the right, supports Save View, Apply View, Pin/Unpin, Default/Clear Default, Rename View, and Delete View, and applies a view by updating the /search URL.
Frontend /search applies the default saved view on a clean /search URL when no explicit q, scope, status, date_from, date_to, limit, cursor, or sort parameter is present.
Frontend /search tracks the active saved view after Apply View or default-view auto-apply, calls POST /api/search/views/:id/apply to refresh last_used_at, shows a subtle unsaved state when query, scope, filters, or sort differ from that view, and offers Save Changes, Save As New, and Discard without changing the saved-view mutation contract.
Frontend /search shows duplicate-name conflicts as "Saved view name already exists" and distinguishes Default, Pinned, Active, and Last Used states with compact badges.
Saved views are listed with default views first, then pinned views, then last_used_at desc, then name and updated time.
```

Current recent searches contract:

```text
GET /api/search/recent
  -> returns the 10 most recent searches owned by the authenticated user

GET /api/search/recent/:id
  -> returns one recent search only when :id belongs to the authenticated user

POST /api/search/recent
  body: { query, scope, filters, sort }
  -> upserts a user-owned recent search and updates last_used_at
  -> normalizes scope and sort to the current search contract
  -> stores filters as JSONB

DELETE /api/search/recent/:id
  -> deletes only when :id belongs to the authenticated user

Frontend /search records successful non-pagination searches, shows a Recent panel, supports one-action Run, and supports deleting individual recent searches.
```

Current search alerts contract:

```text
GET /api/search/alerts
  -> returns only alerts owned by the authenticated user
  -> includes last_checked_at, last_run_at, next_run_at, last_matched_count, and last_failure

POST /api/search/alerts
  body: { name, query, scope, filters, enabled }
  -> creates a user-owned, company-scoped search alert

PUT /api/search/alerts/:id
  body: { name, query, scope, filters, enabled }
  -> updates only when :id belongs to the authenticated user

DELETE /api/search/alerts/:id
  -> deletes only when :id belongs to the authenticated user

POST /api/search/alerts/:id/test
  -> ownership-checks the alert, evaluates it against the same PostgreSQL search providers used by GET /api/search, persists a search_alert_executions row, and updates last_checked_at, last_run_at, next_run_at, last_matched_count, and last_failure
  -> rate-limited by the alert-test tier
  -> response: { alert_id, matched_count, checked_at, alert }

POST /api/search/alerts/run-due
  -> scheduler/worker route for enabled, company-scoped alerts where next_run_at is null or due
  -> requires search.admin and the alert-test rate-limit tier
  -> evaluates up to 25 due alerts, writes execution history, updates alert run state, and returns checked_count, succeeded_count, failed_count, and per-alert results

Middleware behavior:
  -> all alert routes require an authenticated Saber TMS session
  -> alert list/create/update/delete/test routes require search.read
  -> test and run-due paths are rate-limited to protect providers
  -> run-due is company-scoped and admin-only so Code Engine scheduled jobs can invoke it without crossing tenants
  -> all alert mutations/tests/write paths write search audit rows with route and operation metadata

Frontend /search alerts panel slides in from the right, stays hidden until opened, supports Create, Apply, Rename, Enable, Disable, Test, and Delete, shows last run, next run, matched count, and failure state, and applies an alert by updating the /search URL.
```

Route-level search integration test harness:

```text
backend/src/api/mod.rs::route_integration_tests
  -> builds the full /api router with AppState.db = None and a bounded in-memory rate limiter
  -> verifies every search-family route and related detail route rejects unauthenticated access before provider/database work
  -> covers GET /api/search, GET /api/search/export, POST /api/search/open, saved views, recent searches, alerts, quality telemetry, GET /api/loadboard/search, POST /api/loadboard/stloads/push, and search-linked detail routes
  -> verifies malformed UUID/query parameters return 400 at the Axum route boundary
  -> verifies unauthenticated GET /api/search is rate-limited before provider work
  -> uses no persisted fixture rows; future authenticated/tenant tests should seed only minimal company-scoped records
```

Current detail contracts:

```text
GET /api/customers?q={query}&limit={limit}
  -> authenticated customer lookup for New Load and network search surfaces; requires search.network, rejects missing company scope, requires a two-character query before database work, scopes rows by customers.company_name = user.company_name, caps limit to 1-25, and returns customers[] with real customer id/name/status/external_ref/email/phone timestamps only

GET /api/customers/:id
  -> authenticated customer detail; requires search.network, rejects missing company scope, scopes lookup by customers.company_name = user.company_name, and returns customer id, name, status, external_ref, email, phone, created_at, updated_at

GET /api/locations?q={query}&limit={limit}
  -> authenticated location lookup for New Load and network search surfaces; requires search.network, rejects missing company scope, requires a two-character query before database work, scopes rows by locations.company_name = user.company_name, caps limit to 1-25, and returns locations[] with real location id/name/city/state/postal_code/country timestamps only

POST /api/locations
  -> authenticated location create; requires search.network, rejects missing company scope, requires facility_name, location_type, status, address, city, state, postal_code, country, and either timezone or geocode_lookup=true, checks duplicate name/city/state/postal_code/country inside the authenticated company scope, inserts a real locations row with id/name/city/state/postal_code/country timestamps, returns 201 with { location }, and writes search_audit_log evidence with route POST /api/locations, operation location_create, actor, company, location id, correlation id when supplied, and the submitted create profile fields. Stable errors are authentication_required, forbidden, missing_company_scope, database_unconfigured, missing_location_facility_name, missing_location_type, missing_location_status, missing_location_address, missing_location_city, missing_location_state, missing_location_postal_code, missing_location_country, missing_location_timezone_or_geocode, duplicate_location, location_duplicate_check_failed, location_create_failed, and location_create_audit_failed.

GET /api/carriers?q={query}&limit={limit}
  -> authenticated carrier lookup for New Load and network search surfaces; requires search.network, rejects missing company scope, requires a two-character query before database work, scopes rows by carriers.company_name = user.company_name, caps limit to 1-25, and returns carriers[] with real carrier id/name/status/mc_number/dot_number/email/phone plus route-derived insurance_state/authority_state/safety_state/compliance_state only

GET /api/carriers/:id
  -> authenticated carrier detail; requires search.network, rejects missing company scope, scopes lookup by carriers.company_name = user.company_name, and returns carrier id, name, status, mc_number, dot_number, email, phone, created_at, updated_at, insurance_state, authority_state, safety_state, and compliance_state

GET /api/locations/:id
  -> authenticated location detail; requires search.network, rejects missing company scope, scopes lookup by locations.company_name = user.company_name, and returns location id, name, city, state, postal_code, country, created_at, updated_at

GET /api/contacts/:id
  -> returns contact id, entity_type, entity_id, name, email, phone, role, created_at, updated_at

GET /api/documents/:id
  -> returns document id, entity_type, entity_id, file_name, document_type, status, created_at, updated_at

POST /api/documents/:id/download
  -> authenticated company-scoped audited download intent for the document detail panel; requires search.documents, blocks non-clean scans, legal hold, and retention-blocked statuses, writes audit evidence before success, and returns document_id, file_name, content_type, and download_state without fabricating file bytes

POST /api/documents/duplicates/validate
  -> authenticated company-scoped pre-upload duplicate check; requires search.documents, compares safe file hash plus linked record, document type, file name, and file size metadata, and returns duplicate candidates before upload completion

POST /api/documents/:id/duplicates/mark
  -> authenticated company-scoped duplicate marking action; requires search.documents, stores duplicate source, reason, actor, timestamp, updates status to duplicate, audits document_duplicate_marked, and returns the updated document

POST /api/documents/:id/links
  -> authenticated company-scoped document link creation; requires search.documents, accepts load, task, invoice, claim, or tracking_event targets only, verifies the target record belongs to the same company before creating an active document_links row, audits document_link_created, and returns link plus action

DELETE /api/documents/:id/links/:link_id
  -> authenticated company-scoped document unlink action; requires search.documents, soft-removes the active link only when it belongs to the supplied document and company, audits document_link_removed, and returns link plus action

GET /api/documents/:id/preview
  -> authenticated company-scoped preview metadata for the document detail panel; requires search.documents, returns document_id, file_name, content_type, preview_kind, available, and unavailable_reason, supports PDF and image preview states, and safely reports unsupported file types or non-clean scans as unavailable without fabricating file bytes

GET /api/documents/:id/versions
  -> authenticated company-scoped document version history; requires search.documents, returns persisted version metadata rows with actor, timestamp, reason, source, and current/prior state

POST /api/documents/:id/versions
  -> authenticated company-scoped corrected/replaced document version creation; requires search.documents, preserves the prior current metadata row when needed, inserts the new current version, updates the live document metadata, resets scan state to pending, audits document_version_created, and returns document plus version

GET /api/documents/:id/versions/:version_id
  -> authenticated company-scoped document version detail; requires search.documents and returns one persisted prior or current version metadata row for the supplied document

GET /api/documents/:id/text
  -> authenticated company-scoped extracted text read; requires search.documents and returns extraction status, failure reason, source, timestamps, and redacted extracted text only

POST /api/documents/:id/text/extract
  -> authenticated company-scoped OCR/text extraction upsert; requires search.documents, records pending/completed/failed extraction status, stores raw and redacted text, makes completed redacted text searchable, audits document_text_extracted, and returns the redacted extraction record

GET /api/messages/:id
  -> returns message id, entity_type, entity_id, subject, body, channel, status, created_at, updated_at

GET /api/tasks
  -> authenticated task list; requires `tasks.read` or legacy `search.read`, rejects missing or blank company scope, enforces the task read user/company rate-limit bucket before task database work, scopes rows by `company_name = user.company_name`, supports bounded `limit`, numeric `cursor`, q/search, status, priority, owner, queue, due, type, source, related_type, related, SLA, escalation, and sort filters, returns `tasks[]` plus nullable `next_cursor`, returns retryable `429 rate_limited` when limited, and does not synthesize placeholder rows

POST /api/tasks
  -> authenticated task create; requires `tasks.create` or task/search admin, rejects missing or blank company scope, requires `x-sabertms-csrf: tasks.v1`, enforces the task write user/company rate-limit bucket before idempotency reservation or task database work, requires `idempotency-key`, replays exact duplicate JSON responses with `x-sabertms-idempotency-replay`, rejects conflicting retries with `task_idempotency_conflict`, validates title, task type, priority, optional source record fields, assignee id, and due date JSON, inserts a company-scoped Saber TMS task row with source `tasks_api`, writes `task_create` audit metadata with route/task/related/after/correlation context, returns retryable `429 rate_limited` when limited, returns `task_create_audit_failed` if audit persistence fails, and does not mutate STLoads

GET /api/tasks/:id
  -> authenticated task detail; requires `tasks.read` or legacy `search.read`, rejects missing or blank company scope, enforces the task read user/company rate-limit bucket before task database work, scopes lookup by task id and `company_name = user.company_name`, returns not_found for cross-company task ids, includes company_name, entity_type, entity_id, title, status, task_type, assigned_user_id, due_at, created_at, and updated_at, returns retryable `429 rate_limited` when limited, and rejects restricted task types with task_type_forbidden

PATCH /api/tasks/:id
  -> authenticated task update; requires `tasks.update` or task/search admin, additionally requires `tasks.assign` when `assigned_user_id` is supplied, rejects missing or blank company scope, requires `x-sabertms-csrf: tasks.v1`, enforces the task write user/company rate-limit bucket before idempotency reservation or task database work, requires `idempotency-key`, requires `expected_updated_at` as the task updated-at concurrency token, replays exact duplicate JSON responses with `x-sabertms-idempotency-replay`, rejects conflicting retries with `task_idempotency_conflict`, rejects missing or stale task write guards with `task_concurrency_required` or `409 task_concurrency_conflict`, scopes update by task id and `company_name = user.company_name`, validates status, task type, priority, title, assignee id, queue, and due date JSON, captures before state, writes `task_update` audit metadata with route/task/related/before/after/correlation context, returns retryable `429 rate_limited` when limited, returns `task_update_audit_failed` if audit persistence fails, returns the updated task row, and returns not_found for cross-company task ids

GET /api/tasks/:id/comments
  -> authenticated task comments read; requires `tasks.read` or legacy `search.read`, enforces the task read user/company rate-limit bucket before task database work, verifies the task id belongs to the current company, returns durable route-owned `comments[]` from `task_comments` ordered by `created_at asc, id asc`, includes author user id/email when available, returns retryable `429 rate_limited` when limited, and never emits demo comments

POST /api/tasks/:id/comments
  -> authenticated task comment create; requires `tasks.comment` or task/search admin, requires `x-sabertms-csrf: tasks.v1`, enforces the task comment user/company rate-limit bucket before idempotency reservation or task database work, requires `idempotency-key`, requires `expected_task_updated_at` as the parent task updated-at concurrency token, replays exact duplicate JSON responses with `x-sabertms-idempotency-replay`, rejects conflicting retries with `task_idempotency_conflict`, rejects missing or stale task write guards with `task_concurrency_required` or `409 task_concurrency_conflict`, validates a non-empty body, verifies the task id belongs to the current company, inserts a durable comment, writes redacted audit metadata with route/task/comment/correlation context, and returns stable errors such as retryable `429 rate_limited`, `invalid_task_comment`, `not_found`, `task_comment_create_failed`, `task_comment_audit_failed`, or `task_idempotency_store_failed`

GET /api/tasks/:id/activity
  -> authenticated task activity read; requires `tasks.read` or legacy `search.read`, enforces the task read user/company rate-limit bucket before task database work, verifies the task id belongs to the current company, returns an empty `activity[]` route-owned collection until durable task activity is implemented, returns retryable `429 rate_limited` when limited, and never emits placeholder timeline rows

GET /api/accounting/invoices/:id
  -> returns invoice id, invoice_number, load_id, customer_id, status, total_amount, created_at, updated_at

GET /api/loadboard/loads/:id
  -> returns local loadboard load id, load_number, status, customer_id, origin_location_id, destination_location_id, created_at, updated_at

All detail routes require sabertms_session.
Missing network/document/message/task/invoice records return 404 {"error":"not_found"}.
Missing loadboard load records return 404 {"error":"load_not_found"}.
Frontend detail pages for /customers/:id, /carriers/:id, /locations/:id, /contact-log/:id, /documents/:id, /messages/:id, /tasks/:id, /accounting/invoices/:id, and /load-boards/:id load these APIs and show compact loading, unavailable, and not-found states.
```

### Document Template Routes

```text
GET /api/document-templates?sort={document_type_asc|status_asc|owner_asc|updated_desc|usage_desc}
Permissions: document_templates.view or legacy search.documents
Request fields: optional sort, default updated_desc.
Response: { templates: [{ id, template_name, category, document_type, status, version, owner, updated_at, usage_count }] }
Stable errors: authentication_required, document_template_permission_forbidden, invalid_document_template_sort
Audit requirements: read-only library listing does not write audit; future create/update/publish/generate routes must audit state-changing operations with actor, route, operation, template id, version, timestamp, and correlation id.

GET /api/document-templates/categories
Permissions: document_templates.view or legacy search.documents
Request fields: none.
Response: { categories: [{ value, label }] } where value is one of bol, rate_confirmation, invoice, pod_request, carrier_packet, customer_quote, load_tender, accessorial_notice, detention_notice, claims_notice, or custom.
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only category catalog listing does not write audit; future template save routes must validate category before persistence and return document_template_category_required or invalid_document_template_category for unsafe values.

GET /api/document-templates/merge-fields
Permissions: document_templates.view or legacy search.documents
Request fields: none.
Response: { fields: [{ group, value, label }] } where group is one of load, stop, customer, carrier, driver, equipment, pricing, accessorial, document, or company.
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only merge field catalog listing does not write audit; editor saves must reject manual merge fields outside the catalog with invalid_document_template_merge_field.

GET /api/document-templates/permissions
Permissions: document_templates.view or legacy search.documents
Request fields: none.
Response: { permissions: [{ action, permission }] } where actions are view, create, edit, approve, publish, archive, and generate.
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only permission catalog listing does not write audit; protected mutation routes must enforce the action-specific permission while accepting legacy search.documents during transition.

GET /api/document-templates/assignments
Permissions: document_templates.view or legacy search.documents
Request fields: none.
Response: { assignments: [{ assignment_id, template_id, criteria: { customer_id, carrier_id, load_type, mode, equipment, branch, document_type }, active }] }
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only assignment listing does not write audit. Persisted implementation must scope defaults by company and redact any criteria the operator is not permitted to inspect.

PUT /api/document-templates/assignments
Permissions: document_templates.edit or legacy search.documents
Request fields: template_id, criteria containing optional customer_id, carrier_id, load_type, mode, equipment, branch, required document_type, and optional reason.
Response: { assignment: { assignment_id, template_id, criteria, active }, audit_event: { operation, assignment_id, template_id, actor, reason, correlation_id } }
Stable errors: authentication_required, document_template_permission_forbidden, document_template_assignment_template_required, document_template_assignment_document_type_required
Audit requirements: default assignment changes must write actor, route, operation `document_template_assignment_updated`, assignment id, template id, criteria changes, reason, timestamp, and correlation id before the changed default can be used for generation.

POST /api/document-templates/assignments/resolve
Permissions: document_templates.view or legacy search.documents
Request fields: criteria containing customer_id, carrier_id, load_type, mode, equipment, branch, and document_type plus the applicable active assignments.
Response: { assignment_id, template_id, matched_specificity }
Stable errors: authentication_required, document_template_permission_forbidden, document_template_assignment_not_found
Audit requirements: assignment resolution is read-only and does not write audit. Persisted generation workflows must record the resolved assignment id and template id in generated document metadata and generation audit.

GET /api/document-templates/required-documents
Permissions: document_templates.view or legacy search.documents
Request fields: none.
Response: { mappings: [{ mapping_id, workflow_id, workflow_name, template_id, load_status, customer_rule, document_type, required, active }] }
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only required document mapping listing does not write audit. Persisted implementation must scope mappings by company and return only workflows the operator can inspect.

PUT /api/document-templates/required-documents
Permissions: document_templates.edit or legacy search.documents
Request fields: workflow_id, workflow_name, template_id, load_status, optional customer_rule, document_type, required, active, and optional reason.
Response: { mapping: { mapping_id, workflow_id, workflow_name, template_id, load_status, customer_rule, document_type, required, active }, audit_event: { operation, mapping_id, workflow_id, template_id, actor, reason, correlation_id } }
Stable errors: authentication_required, document_template_permission_forbidden, document_template_required_document_workflow_required, document_template_required_document_template_required, document_template_required_document_load_status_required, document_template_required_document_type_required
Audit requirements: mapping changes must write actor, route, operation `document_template_required_document_mapping_updated`, mapping id, workflow id, template id, load status, customer rule, document type, required flag, active flag, reason, timestamp, and correlation id before the workflow can require the template.

GET /api/document-templates/:template_id/editor
Permissions: document_templates.view or legacy search.documents
Request fields: template_id path parameter.
Response: { template_id, draft: { template_body, header, footer, logo_url, signature_blocks, page_settings, terms }, sections }
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only editor draft fetch does not write audit; future persisted editor fetch should redact restricted template data and include correlation id in access logs.

POST /api/document-templates/:template_id/merge-fields/validate
Permissions: document_templates.edit or legacy search.documents
Request fields: template_type, draft containing template_body, header, footer, logo_url, signature_blocks, page_settings, and terms.
Response: { template_id, valid, issues: [{ code, message, field }] }
Stable issue codes: required_merge_field_missing, invalid_document_template_merge_field, duplicate_merge_field, merge_field_unavailable_for_template_type
Audit requirements: validation-only route does not write audit or save drafts; future persisted validation events should include actor, route, template id, template type, issue count, and correlation id without field values.

POST /api/document-templates/:template_id/preview
Permissions: document_templates.view or legacy search.documents
Request fields: template_id path parameter, load_id, template_type, and draft containing template_body, header, footer, logo_url, signature_blocks, page_settings, and terms.
Response: { template_id, load_id, rendered_body, rendered_header, rendered_footer, rendered_terms, missing_fields: [{ label, message }] }
Stable errors: authentication_required, forbidden, document_template_preview_load_required, invalid_document_template_preview_load_id, document_template_preview_company_required, document_template_preview_data_unavailable, document_template_preview_load_not_found, document_template_body_required, invalid_document_template_page_size, invalid_document_template_orientation, invalid_document_template_signature_block, required_merge_field_missing, invalid_document_template_merge_field, duplicate_merge_field, merge_field_unavailable_for_template_type
Audit requirements: preview does not save generated documents or draft changes; future persisted preview audit should include actor, route, template id, load id, template type, missing field labels, timestamp, and correlation id without rendered document contents.

POST /api/document-templates/:template_id/generate/pdf
Permissions: document_templates.generate or legacy search.documents
Request fields: template_id path parameter, load_id, template_type, optional template_status, optional allow_inactive_generation, and draft containing template_body, header, footer, logo_url, signature_blocks, page_settings, and terms.
Response: { template_id, load_id, document: { id, template_id, load_id, file_name, document_type, content_type, source, status, template_version, layout_preserved, branding_preserved, signature_blocks_preserved }, output: { content_type, disposition, metadata_recorded } }
Stable errors: authentication_required, forbidden, invalid_document_template_status, document_template_generation_blocked_by_status, document_template_pdf_load_required, invalid_document_template_pdf_load_id, document_template_pdf_company_required, document_template_pdf_data_unavailable, document_template_pdf_load_not_found, document_template_pdf_missing_data, document_template_pdf_metadata_record_failed, document_template_body_required, invalid_document_template_page_size, invalid_document_template_orientation, invalid_document_template_signature_block, required_merge_field_missing, invalid_document_template_merge_field, duplicate_merge_field, merge_field_unavailable_for_template_type
Audit requirements: PDF generation creates a generated document metadata row for the selected load using source generated_template, content type application/pdf, and pending scan state; future binary storage and audit expansion must include actor, route, operation, template id, load id, generated document id, file name, template version, timestamp, and correlation id without storing rendered document contents in audit payloads.

POST /api/document-templates/:template_id/export/docx
Permissions: document_templates.generate or legacy search.documents
Request fields: template_id path parameter, load_id, template_type, optional template_status, optional allow_inactive_generation, and draft containing template_body, header, footer, logo_url, signature_blocks, page_settings, and terms.
Response: { template_id, load_id, file_name, content_type, disposition, headers_preserved, footers_preserved, tables_preserved, merge_fields_preserved, legal_sections_preserved }
Stable errors: authentication_required, forbidden, invalid_document_template_status, document_template_generation_blocked_by_status, document_template_docx_load_required, invalid_document_template_docx_load_id, document_template_docx_company_required, document_template_docx_data_unavailable, document_template_docx_load_not_found, document_template_docx_export_not_permitted, document_template_body_required, invalid_document_template_page_size, invalid_document_template_orientation, invalid_document_template_signature_block, required_merge_field_missing, invalid_document_template_merge_field, duplicate_merge_field, merge_field_unavailable_for_template_type
Audit requirements: DOCX export is gated by search.documents and template type eligibility, preserves editable headers, footers, table markers, merge fields, and legal sections, and does not create generated document metadata. Future persisted export audit should include actor, route, operation, template id, load id, template type, export format, timestamp, and correlation id without rendered document contents.

GET /api/document-templates/:template_id/versions
Permissions: document_templates.view or legacy search.documents
Request fields: template_id path parameter.
Response: { template_id, versions: [{ template_id, version, previous_version, created_at, actor, change_summary, draft }] }
Stable errors: authentication_required, forbidden
Audit requirements: read-only version history listing does not write audit; persisted implementation must preserve prior versions and redact restricted fields before returning draft snapshots.

POST /api/document-templates/:template_id/versions/compare
Permissions: document_templates.view or legacy search.documents
Request fields: template_id path parameter, from_version, to_version.
Response: { from_version, to_version, changed_sections }
Stable errors: authentication_required, forbidden, document_template_version_required
Audit requirements: comparison does not mutate templates; future persisted comparison audit should include actor, route, template id, from version, to version, changed section count, timestamp, and correlation id without rendered draft contents.

POST /api/document-templates/:template_id/clone
Permissions: document_templates.create or legacy search.documents
Request fields: template_id path parameter for the source template, new_template_name, source_draft containing template_type, template_body, header, footer, logo_url, signature_blocks, page_settings, and terms, optional branding, and optional reason.
Response: { source_template_id, template: { id, template_name, category, document_type, status, version, owner, updated_at, usage_count }, version, branding, audit_event: { operation, source_template_id, new_template_id, actor, reason, correlation_id } }
Stable errors: authentication_required, document_template_permission_forbidden, document_template_clone_source_required, document_template_clone_name_required, document_template_body_required, invalid_document_template_page_size, invalid_document_template_orientation, invalid_document_template_signature_block, required_merge_field_missing, invalid_document_template_merge_field, duplicate_merge_field, merge_field_unavailable_for_template_type
Audit requirements: clone creates a new draft version from the source draft, preserves body, controlled merge fields, branding, terms, signature blocks, and page settings, assigns a new template id and v1 draft version, and must audit actor, route, operation `document_template_cloned_to_draft`, source template id, new template id, reason, timestamp, and correlation id before the clone appears in the library.

GET /api/document-templates/:template_id/required-documents
Permissions: document_templates.view or legacy search.documents
Request fields: template_id path parameter.
Response: { template_id, workflows: [{ mapping_id, workflow_id, workflow_name, template_id, load_status, customer_rule, document_type, required, active }] }
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only workflow usage lookup does not write audit. Persisted implementation must show every required document workflow currently using the template so operators can understand dependencies before edits or archive.

POST /api/document-templates/:template_id/archive-check
Permissions: document_templates.archive or legacy search.documents
Request fields: template_id path parameter and mappings containing active required document workflow dependencies for the template.
Response: { template_id, blocked, blocking_workflows: [{ mapping_id, workflow_id, workflow_name, template_id, load_status, customer_rule, document_type, required, active }] }
Stable errors: authentication_required, document_template_permission_forbidden, document_template_archive_blocked_by_required_document_workflow
Audit requirements: dependency check is read-only and does not write audit. Archive and retire mutations must run the same dependency check and block any template used by an active required document workflow.

GET /api/document-templates/:template_id/usage
Permissions: document_templates.view or legacy search.documents
Request fields: template_id path parameter.
Response: { template_id, usage: [{ usage_id, template_id, template_version, generated_document_id, load_id, document_type, actor, generated_at }] }
Stable errors: authentication_required, document_template_permission_forbidden
Audit requirements: read-only usage history listing does not write audit. Persisted implementation must scope usage rows by company and expose the usage history in the template inspector without rendered document contents.

POST /api/document-templates/:template_id/usage
Permissions: document_templates.generate or legacy search.documents
Request fields: template_id path parameter, load_id, generated_document_id, template_version, and document_type.
Response: { usage: { usage_id, template_id, template_version, generated_document_id, load_id, document_type, actor, generated_at }, audit_event: { operation, template_id, template_version, generated_document_id, load_id, actor, correlation_id } }
Stable errors: authentication_required, document_template_permission_forbidden, document_template_usage_template_required, document_template_usage_load_required, document_template_usage_generated_document_required, document_template_usage_version_required, document_template_usage_document_type_required
Audit requirements: generation workflows must record template usage when a generated document is created, including template id, template version, generated document id, load id, document type, actor, timestamp, route, operation `document_template_usage_recorded`, and correlation id.

GET /api/document-templates/:template_id/branding
Permissions: document_templates.view or legacy search.documents
Request fields: template_id path parameter.
Response: { template_id, branding: { logo_url, legal_name, address, phone, email, mc_number, dot_number, remittance_name, remittance_email, remittance_address, identity_status }, required_fields, valid, issues: [{ code, field, message }] }
Stable errors: authentication_required, forbidden
Audit requirements: read-only company branding fetch does not write audit. Persisted implementation must return the current company identity snapshot used by the template and must never silently substitute stale legal, carrier authority, contact, logo, or remittance data.

PUT /api/document-templates/:template_id/branding
Permissions: document_templates.edit or legacy search.documents
Request fields: template_id path parameter, logo_url, legal_name, address, phone, email, mc_number, dot_number, remittance_name, remittance_email, remittance_address, and identity_status=current.
Response: { template_id, branding: { logo_url, legal_name, address, phone, email, mc_number, dot_number, remittance_name, remittance_email, remittance_address, identity_status }, required_fields, valid, issues: [{ code, field, message }] }
Stable errors: authentication_required, forbidden, document_template_branding_required, invalid_document_template_branding_email, document_template_branding_stale
Audit requirements: branding saves must audit actor, route, operation, template id, changed branding fields, timestamp, and correlation id without storing sensitive remittance payloads beyond approved company identity fields.

POST /api/document-templates/:template_id/state
Permissions: document_templates.publish for target active, document_templates.archive for archived or retired, document_templates.edit for other transitions, or legacy search.documents
Request fields: template_id path parameter, current_status, target_status, optional template_type, optional approval_status, optional branding, optional required_document_mappings, optional reason. Supported statuses are draft, active, archived, and retired. Publishing to active requires branding with logo_url, legal_name, address, phone, email, mc_number, dot_number, remittance_name, remittance_email, remittance_address, and identity_status=current. Archiving or retiring must reject active required document mappings that depend on the template.
Response: { template_id, previous_status, status, generation_allowed, audit_event: { operation, template_id, from_status, to_status, reason, actor, correlation_id } }
Stable errors: authentication_required, forbidden, invalid_document_template_status, document_template_retired_state_final, document_template_approval_required, document_template_branding_required, invalid_document_template_branding_email, document_template_branding_stale, document_template_archive_blocked_by_required_document_workflow
Audit requirements: every state transition returns sanitized audit evidence with actor, operation, template id, from status, to status, optional reason, and correlation id; persisted implementation must write the same audit event before exposing generation from the new state. Publishing to active must reject customer-facing, carrier-facing, billing, legal, and compliance templates when approval is required but missing, and must reject missing, incomplete, invalid, or stale company branding. Archive and retire must reject active required document workflow dependencies before writing state changes.

POST /api/document-templates/:template_id/approval
Permissions: document_templates.approve or legacy search.documents
Request fields: template_id path parameter, template_type, optional note.
Response: { template_id, approval: { template_id, template_type, status, approver, approved_at, note } }
Stable errors: authentication_required, forbidden, invalid_document_template_category, document_template_approval_not_required
Audit requirements: approval records must preserve approver, approval time, approval note, template id, template type, approval status, actor, route, and correlation id. Approval notes must be sanitized before persistence and audit output.

PUT /api/document-templates/:template_id/editor
Permissions: document_templates.edit or legacy search.documents
Request fields: template_body, header, footer, logo_url, signature_blocks, page_settings, terms.
Response: { template_id, draft_saved: true, version }
Stable errors: authentication_required, forbidden, document_template_body_required, invalid_document_template_page_size, invalid_document_template_orientation, invalid_document_template_signature_block, required_merge_field_missing, invalid_document_template_merge_field, duplicate_merge_field, merge_field_unavailable_for_template_type
Audit requirements: editor saves create a new version record in the contract response; future persisted editor saves must write sanitized audit evidence with actor, route, operation, template id, changed editor sections, draft version, timestamp, and correlation id while preserving prior versions.
```

The `/document-templates` browser route renders the Template Library table from `GET /api/document-templates`. The table shows template name, category, status, version, owner, last updated time, and usage count; keeps rows compact for operator scanning; and supports server-owned sort tokens for document type, status, owner, updated time, and usage. Category labels are shared between the UI and API catalog and cover BOL, rate confirmation, invoice, POD request, carrier packet, customer quote, load tender, accessorial notice, detention notice, claims notice, and custom templates. The editor supports compact controls for template body, header, footer, logo, signature blocks, page settings, and terms. Merge fields are inserted only through the controlled merge-field menu and cover load, stop, customer, carrier, driver, equipment, pricing, accessorial, document, and company groups. Merge-field validation blocks save when required fields are missing, when manual fields are outside the approved catalog, when singleton fields are duplicated, or when a field group is unavailable for the selected template type. Preview renders the draft against the selected real load id, never fabricates demo data, and reports missing data with approved labels instead of internal fields. PDF generation uses the same real load data, blocks missing merge data, preserves layout/branding/signature metadata in the response contract, and records generated document metadata before returning. Usage tracking records every generated document with template id, template version, generated document id, load id, actor, and timestamp, and exposes that history in the inspector. DOCX export is permission-gated, limited to eligible template types, and preserves editable headers, footers, table markers, merge fields, and legal sections for downstream editing. Versioning creates a new version contract for each editor save, preserves prior version records in history, and exposes a comparison route that returns changed editor sections. Template cloning creates a new draft from a source template, preserves body, controlled fields, branding, terms, signature blocks, and page settings, assigns a new template id with v1, and returns clone audit evidence. Required document mapping connects templates to required document workflows by load status and customer rule, shows which workflows use each template, and blocks archive or retire when an active required workflow depends on the template. Company branding applies the current logo, legal name, address, phone, email, MC number, DOT number, and remittance details, validates required branding fields, and blocks publish when identity data is missing or stale. Default assignment supports customer, carrier, load type, mode, equipment, branch, and document type criteria, resolves the most specific active default, and returns audit evidence when assignment defaults change. The publish/draft workflow supports draft, active, archived, and retired states, blocks generation from non-active templates unless explicitly permitted, and returns audit evidence for every state transition. Approval is required for customer-facing, carrier-facing, billing, legal, and compliance templates, records approver, approval time, and note, and blocks publish when required approval is missing. Template actions are separated into document_templates.view, document_templates.create, document_templates.edit, document_templates.approve, document_templates.publish, document_templates.archive, and document_templates.generate permissions with legacy search.documents accepted during transition. Validation and preview messages are plain operator-facing text and do not expose internal field values beyond approved field labels. Unsaved browser drafts are scoped by template id in session storage and do not create records until saved. Create, update outside the editor draft contract, audit, import, export, rollback, and admin routes remain future document-template tasks and must be documented here when implemented.

### Frontend Routes

Implemented page routes:

```text
/login
/signup
/
/dashboard
/search
/loads
/loads/:load_id
/tasks
/tasks/:task_id
/load-boards
/load-boards/:post_id
/tracking
/ltl-orders
/ltl-orders/new
/edi
/customers
/customers/:customer_id
/shippers
/assets
/carriers
/carriers/:carrier_id
/locations
/locations/:location_id
/rates
/documents
/documents/:document_id
/document-templates
/reporting
/accounting
/accounting/invoices/:invoice_id
/factoring
/carrier-payments
/ifta
/fuel
/settings
/integrations
/compliance
/audit
/search-quality
/help
/messages
/messages/:message_id
/contact-log
/contact-log/:contact_id
```

### Load Boards Frontend State

```text
Browser route: /load-boards
Detail route:  /load-boards/:post_id
Data route:    GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc
Load route:    /loads/:load_id
STLoads route: https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/
```

`/load-boards` renders the Saber operator control center for STLoads using backend-returned load data only. It does not create demo load board rows and does not duplicate the public STLoads board UI. The page derives Board Overview counts, the handoff table, operator views, and the inspector from `GET /api/loadboard/loads` fields including `load_number`, customer, lane, pickup, delivery, carrier, rate presence, owner, `updated_at`, and `stloads_state`. Visible status copy is plain English: `Ready to post`, `Needs review`, `Waiting for STLoads`, `Posted`, `Booked on STLoads`, `Push failed`, `Withdrawn`, and `Closed`. Raw provider codes such as `stloads_push_queued`, `loadboard_source_id`, `sync_error_id`, and `webhook_event_type` must stay out of the normal operator surface. Future dedicated Load Boards routes may replace this read path, but STLoads remains the load board of record and Saber continues to use explicit handoff routes for mutation.

### LTL Orders Frontend State

```text
Browser route: /ltl-orders?sort={status_asc|status_desc|customer_asc|customer_desc|pickup_asc|pickup_desc|delivery_eta_asc|delivery_eta_desc|carrier_asc|carrier_desc|margin_asc|margin_desc|exception_asc|exception_desc}
Data route:    planned GET /api/ltl/orders?sort={sort}
Intake route:  /ltl-orders/new
Create route:  planned POST /api/ltl/orders
Rating route:  planned POST /api/ltl/orders/rates
Carrier route: planned POST /api/ltl/orders/:order_id/carrier-selection
Tender route:  planned POST /api/ltl/orders/:order_id/tenders
Retry route:   planned POST /api/ltl/orders/:order_id/tenders/:tender_id/retry
Docs route:    planned POST /api/ltl/orders/:order_id/documents/generate
Regen route:   planned POST /api/ltl/orders/:order_id/documents/:document_id/regenerate
Pickup route: planned POST /api/ltl/orders/:order_id/pickup-schedule
Consolidation candidates route: planned GET /api/ltl/orders/:order_id/consolidation-candidates
Consolidation decisions route:  planned POST /api/ltl/orders/:order_id/consolidation-decisions
Routing guide route: planned GET /api/ltl/orders/:order_id/routing-guide
ETA route: planned GET /api/ltl/orders/:order_id/eta
Tracking events route: planned GET /api/ltl/orders/:order_id/tracking-events
Tracking event create route: planned POST /api/ltl/orders/:order_id/tracking-events
Exceptions route: planned GET /api/ltl/orders/:order_id/exceptions
Exception create route: planned POST /api/ltl/orders/:order_id/exceptions
Exception escalation route: planned POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations
Exception resolution route: planned POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution
```

The `/ltl-orders` browser route renders the first production LTL order table shell. It does not render demo or placeholder order rows. The table reserves compact operator columns for order number, status, customer, shipper, consignee, pickup date, delivery ETA, carrier, PRO number, pieces, weight, class, revenue, cost, margin, and exception state. Sortable column headers currently preserve ascending and descending sort intent in the browser route for status, pickup date, delivery ETA, customer, carrier, margin, and exception state until the dedicated LTL order read API is implemented. This task adds no backend endpoint, mutation route, migration, rating route, tender route, document route, pickup route, tracking route, exception route, billing route, claim route, saved-view route, bulk-action route, or audit route.

The `/ltl-orders/new` browser route renders the first LTL order intake shell. The draft includes customer, shipper, consignee, pickup date/window, delivery date/window, freight summary fields, repeatable freight line items, selected accessorial codes, accessorial notes, references, billing terms, commodity, and special instructions. Required frontend validation covers customer, shipper, consignee, pickup date, delivery date, pieces, weight, freight class, and billing terms before the draft is considered ready for the future create route. Local draft recovery uses session storage key `sabertms.ltl-orders.intake-draft.{user}` and falls back to `.workspace` before authenticated user scoping is wired; an empty draft removes the stored draft, and invalid saved JSON is ignored rather than creating an order row. This task adds no backend endpoint or migration.

Freight line items on `/ltl-orders/new` support multiple handling units inside the local intake draft. Each line captures pieces, package type, weight, dimensions as length/width/height, NMFC, freight class, commodity, stackable flag, hazardous flag, and temperature flag. The browser validates each line independently and reports line-specific missing-field errors for pieces, package type, weight, dimensions, NMFC, class, and commodity. Add and remove line actions only mutate the unsent local draft and do not create backend freight records until the planned create route exists.

Class, NMFC, and density validation on `/ltl-orders/new` is frontend-owned until `POST /api/ltl/orders` exists. Supported freight classes are `50`, `55`, `60`, `65`, `70`, `77.5`, `85`, `92.5`, `100`, `110`, `125`, `150`, `175`, `200`, `250`, `300`, `400`, and `500`. Supported package types are bag, box, bundle, carton, crate, drum, pallet, roll, skid, and tote. NMFC values must be 4 through 6 digits. Density is calculated as pounds per cubic foot from positive weight and positive length/width/height, rounded to one decimal. The browser suggests density classes using the standard density breakpoints: at least 50 pcf -> class 50, 35 -> 55, 30 -> 60, 22.5 -> 65, 15 -> 70, 13.5 -> 77.5, 12 -> 85, 10 -> 92.5, 8 -> 100, 7 -> 110, 6 -> 125, 5 -> 150, 4 -> 175, 3 -> 200, 2 -> 250, 1 -> 400, below 1 -> 500. When the entered class differs from the density suggestion, the browser reports `class_density_mismatch` for operator review without creating backend rows.

Accessorial selection on `/ltl-orders/new` uses stable draft codes for liftgate, residential, inside pickup, inside delivery, limited access, appointment, notify before delivery, hazardous, sort and segregation, freeze protection, and detention. Browser labels are display-only; the planned create payload must send `accessorials[]` as stable codes. Selected accessorials feed the future LTL rating and billing contracts through the same code list so rating, invoice, and audit evidence agree. Accessorial changes are represented as route-owned audit deltas such as `accessorial_added:{code}` and `accessorial_removed:{code}` before backend persistence exists. This adds no new HTTP route beyond the existing browser route and planned create route.

LTL rating workflow on `/ltl-orders/new` prepares a local rating request for the planned route `POST /api/ltl/orders/rates`. Rating sources are contracted carriers, carrier APIs, tariffs, and internal rate tables. The draft stores the request state, per-source response state, quote id, rate id, expiration timestamp, and failure code so unavailable provider responses remain distinct from failed rating attempts. Supported source states are `pending`, `available`, `unavailable`, and `failed`; request states are `blocked`, `requested`, `partial`, `rated`, and `unavailable`. The browser does not call carrier APIs directly and does not create an order row while preparing rates.

Planned rating route: `POST /api/ltl/orders/rates`. Required permission: `ltl.orders.rate` or `ltl.orders.admin`. Request fields mirror the intake draft and include customer, shipper, consignee, pickup and delivery dates/windows, freight summary, `freight_lines[]`, selected `accessorials[]`, billing terms, and optional references. Required headers: authenticated Saber session, `x-sabertms-csrf: ltl-orders.v1`, and `idempotency-key`. The backend must request rates from contracted carriers, carrier APIs, tariffs, and internal rate tables when configured for the company, then return `{ request_id, state, source_responses[], quote_id, rate_id, expires_at }`. Stable errors should include `ltl_rating_not_permitted`, `ltl_rating_input_required`, `ltl_rating_source_unavailable`, `ltl_rating_provider_failed`, `ltl_rating_no_rates_available`, `ltl_rating_idempotency_required`, `ltl_rating_idempotency_conflict`, `ltl_rating_csrf_required`, `ltl_rating_rate_limited`, `ltl_rating_cross_company_forbidden`, and `ltl_rating_audit_failed`. Audit requirements: successful and failed rating attempts must write sanitized route-owned evidence with actor, route, operation, request id, source list, source outcomes, quote id, rate id, expiration, idempotency key, and correlation id; provider credentials, raw provider payloads, and restricted pricing rules must be redacted.

LTL rate comparison is rendered on `/ltl-orders/new` from the planned `POST /api/ltl/orders/rates` response and adds no separate comparison route. Each returned rate option must include carrier, service level, transit days, base cost, fuel, accessorial amount, liability limit, reliability score, quote id, rate id, expiration timestamp, and validity state. The browser compares total cost as base cost plus fuel plus accessorials, keeps transit days, liability, and reliability visible for operator review, highlights expired rates, and blocks selection for expired or invalid rates. Backend rating responses should mark expired or invalid rates with stable selection states so later carrier-selection work cannot select invalid rates. Future carrier selection remains a separate workflow and must use the selected quote id and rate id from a selectable comparison row.

LTL carrier selection is prepared on `/ltl-orders/new` from selectable rate comparison rows and is owned by the planned mutation route `POST /api/ltl/orders/:order_id/carrier-selection` once an LTL order exists. Selection fields are carrier, reason, quote id, rate id, service level, expiration timestamp, override state, and optional override reason. The browser blocks expired or invalid rate rows before selection. Selecting a non-lowest-cost carrier or bypassing a routing-guide carrier requires `ltl.orders.override` or `ltl.orders.admin` and a non-empty override reason. Planned route requirements: authenticated Saber session, company-scoped order id, `ltl.orders.select_carrier` or `ltl.orders.admin`, `x-sabertms-csrf: ltl-orders.v1`, and `idempotency-key`. Stable errors should include `ltl_carrier_selection_not_permitted`, `ltl_carrier_selection_rate_required`, `ltl_carrier_selection_rate_not_found`, `ltl_carrier_selection_rate_invalid`, `ltl_carrier_selection_quote_mismatch`, `ltl_carrier_selection_rate_expired`, `ltl_carrier_selection_override_permission_required`, `ltl_carrier_selection_override_reason_required`, `ltl_carrier_selection_idempotency_required`, `ltl_carrier_selection_idempotency_conflict`, `ltl_carrier_selection_csrf_required`, `ltl_carrier_selection_cross_company_forbidden`, and `ltl_carrier_selection_audit_failed`. Audit requirements: successful selections must write sanitized route-owned evidence with actor, route, operation, order id, carrier, reason, quote id, rate id, service level, expiration, override state, override reason when present, idempotency key, and correlation id.

LTL tender workflow is prepared on `/ltl-orders/new` after carrier selection and is owned by planned mutation routes `POST /api/ltl/orders/:order_id/tenders` and `POST /api/ltl/orders/:order_id/tenders/:tender_id/retry`. Tender fields are tender id, carrier, status, confirmation, sent timestamp, actor, provider response, quote id, rate id, service level, and retry parent tender id when applicable. Supported tender statuses are `sent`, `accepted`, `rejected`, `failed`, and `retry_pending`. The create route tenders the accepted LTL order to the selected carrier or provider and stores carrier/provider response data without creating a second order row. The retry route is only enabled for failed tenders and requires retry permission. Planned route requirements: authenticated Saber session, company-scoped order id, `ltl.orders.tender` or `ltl.orders.admin` for tender create, `ltl.orders.tender_retry` or `ltl.orders.admin` for retry, `x-sabertms-csrf: ltl-orders.v1`, and `idempotency-key`. Stable errors should include `ltl_tender_not_permitted`, `ltl_tender_carrier_selection_required`, `ltl_tender_provider_required`, `ltl_tender_send_failed`, `ltl_tender_retry_not_permitted`, `ltl_tender_retry_requires_failed_status`, `ltl_tender_idempotency_required`, `ltl_tender_idempotency_conflict`, `ltl_tender_csrf_required`, `ltl_tender_cross_company_forbidden`, and `ltl_tender_audit_failed`. Audit requirements: successful sends, provider responses, failures, and retries must write sanitized route-owned evidence with actor, route, operation, order id, tender id, carrier, quote id, rate id, service level, status, confirmation when present, sent timestamp, provider response summary, retry parent tender id when present, idempotency key, and correlation id; raw provider payloads and credentials must be redacted.

LTL PRO and document generation is prepared on `/ltl-orders/new` after an accepted tender and is owned by planned mutation routes `POST /api/ltl/orders/:order_id/documents/generate` and `POST /api/ltl/orders/:order_id/documents/:document_id/regenerate`. Generation creates a PRO number, BOL, shipping labels, pallet labels, and reference data linked to the order. Generated document fields are document id, document type, label, order id, PRO number, references, generated timestamp, actor, generation count, and regenerated-from id when applicable. The generation route requires an accepted tender or equivalent carrier confirmation and must link generated document metadata to the LTL order rather than creating standalone orphan document rows. The regeneration route increments generation count, preserves the original document id as `regenerated_from`, and records a new generated document id. Planned route requirements: authenticated Saber session, company-scoped order id, `ltl.orders.documents` or `ltl.orders.admin`, `x-sabertms-csrf: ltl-orders.v1`, and `idempotency-key`. Stable errors should include `ltl_document_generation_not_permitted`, `ltl_document_generation_order_required`, `ltl_document_generation_requires_accepted_tender`, `ltl_document_generation_template_missing`, `ltl_document_generation_failed`, `ltl_document_regeneration_document_not_found`, `ltl_document_regeneration_failed`, `ltl_document_generation_idempotency_required`, `ltl_document_generation_idempotency_conflict`, `ltl_document_generation_csrf_required`, `ltl_document_generation_cross_company_forbidden`, and `ltl_document_generation_audit_failed`. Audit requirements: generation and regeneration must write sanitized route-owned evidence with actor, route, operation, order id, PRO number, generated document ids, document types, reference count, generation count, regenerated-from id when present, idempotency key, and correlation id; rendered document contents, labels, and raw carrier/provider payloads must not be stored in audit logs.

LTL pickup scheduling is prepared on `/ltl-orders/new` after carrier selection and is owned by planned mutation route `POST /api/ltl/orders/:order_id/pickup-schedule`. Scheduling fields are carrier, pickup date, pickup window, contact, instructions, confirmation number, actor, scheduled timestamp, and schedule history. Pickup windows use `HH:MM-HH:MM` with the start before the end. Carrier requirements may require contact and confirmation before a pickup can be saved. Rescheduling updates the current pickup date/window/instructions and appends a history entry rather than replacing prior schedule evidence. Planned route requirements: authenticated Saber session, company-scoped order id, `ltl.orders.pickup_schedule` or `ltl.orders.admin`, `x-sabertms-csrf: ltl-orders.v1`, and `idempotency-key`. Stable errors should include `ltl_pickup_schedule_not_permitted`, `ltl_pickup_order_required`, `ltl_pickup_carrier_required`, `ltl_pickup_date_required`, `ltl_pickup_window_invalid`, `ltl_pickup_contact_required`, `ltl_pickup_confirmation_required`, `ltl_pickup_schedule_failed`, `ltl_pickup_idempotency_required`, `ltl_pickup_idempotency_conflict`, `ltl_pickup_csrf_required`, `ltl_pickup_cross_company_forbidden`, and `ltl_pickup_schedule_audit_failed`. Audit requirements: schedule and reschedule attempts must write sanitized route-owned evidence with actor, route, operation, order id, carrier, pickup date, pickup window, contact presence, confirmation presence, schedule history count, idempotency key, and correlation id; contact details and free-form instructions must be redacted when required by permission policy.

LTL consolidation planning is prepared on `/ltl-orders/new` and owned by planned routes `GET /api/ltl/orders/:order_id/consolidation-candidates` and `POST /api/ltl/orders/:order_id/consolidation-decisions`. Candidate matching compares origin, destination, pickup date, customer, carrier, and pool point, and candidate rows are advisory only: the browser must not automatically combine orders. Candidate fields are order id, candidate order id, matched fields, state `candidate`, and `auto_combined=false`. Decision fields are action, reason, actor, decided timestamp, order id, and candidate order id. Planned route requirements: authenticated Saber session, company-scoped order id, `ltl.orders.consolidation` or `ltl.orders.admin`, `x-sabertms-csrf: ltl-orders.v1` for decisions, and `idempotency-key` for decisions. Stable errors should include `ltl_consolidation_not_permitted`, `ltl_consolidation_candidate_not_found`, `ltl_consolidation_decision_required`, `ltl_consolidation_reason_required`, `ltl_consolidation_candidate_mismatch`, `ltl_consolidation_idempotency_required`, `ltl_consolidation_idempotency_conflict`, `ltl_consolidation_csrf_required`, `ltl_consolidation_cross_company_forbidden`, and `ltl_consolidation_audit_failed`. Audit requirements: decisions must write sanitized route-owned evidence with actor, route, operation, order id, candidate order id, matched fields, decision action, reason, idempotency key, and correlation id; no consolidation mutation may occur without an explicit later combine workflow.

LTL routing guide is prepared on `/ltl-orders/new` and owned by planned read route `GET /api/ltl/orders/:order_id/routing-guide`. Routing guide rules match customer, origin, destination, carrier, service level, active state, and priority. The route returns the selected rule id, carrier, service level, and plain-English explanation of why the result matched. Carrier selection must treat the routing-guide result as the expected carrier/service level; bypassing it requires override permission and a non-empty override reason before a carrier selection can be submitted. Planned route requirements: authenticated Saber session, company-scoped order id, and `ltl.orders.routing_guide` or `ltl.orders.admin`. Stable errors should include `ltl_routing_guide_not_permitted`, `ltl_routing_guide_not_found`, `ltl_routing_guide_rule_inactive`, `ltl_routing_guide_override_reason_required`, `ltl_routing_guide_cross_company_forbidden`, and `ltl_routing_guide_audit_failed`. Audit requirements: route-owned evidence should record actor, route, operation, order id, rule id, selected carrier, selected service level, explanation code or summary, override state when later selected, override reason when present, and correlation id.

LTL transit and ETA calculation is prepared on `/ltl-orders/new` and owned by planned read route `GET /api/ltl/orders/:order_id/eta`. ETA calculation must use pickup date, service days, holidays, terminal closed weekdays or schedules, carrier data, and timezone to return the calculated ETA date, source, confidence, timezone, carrier, and skipped closed dates. Carrier-backed ETA data should produce high confidence; terminal-schedule-only estimates should produce medium confidence; incomplete or fallback estimates should remain low confidence. Planned route requirements: authenticated Saber session, company-scoped order id, and `ltl.orders.eta` or `ltl.orders.admin`. Stable errors should include `ltl_eta_not_permitted`, `ltl_eta_invalid_pickup_date`, `ltl_eta_service_days_required`, `ltl_eta_terminal_schedule_unavailable`, `ltl_eta_carrier_data_unavailable`, `ltl_eta_cross_company_forbidden`, and `ltl_eta_audit_failed`. Audit requirements: route-owned evidence should record actor, route, operation, order id, carrier, pickup date, service days, calculated ETA date, source, confidence, timezone, skipped dates count, and correlation id.

LTL tracking events are prepared on `/ltl-orders/new` and owned by planned routes `GET /api/ltl/orders/:order_id/tracking-events` and `POST /api/ltl/orders/:order_id/tracking-events`. Supported event statuses are `pickup`, `in_transit`, `terminal_arrival`, `terminal_departure`, `out_for_delivery`, `delivered`, `exception`, and `refused`. Event rows must preserve carrier event ids and provider event ids, source, carrier, location, occurred timestamp, and note, and must render history in chronological occurred-at order. Planned route requirements: authenticated Saber session, company-scoped order id, `ltl.orders.tracking` or `ltl.orders.admin`, `x-sabertms-csrf: ltl-orders.v1` for event creation, and `idempotency-key` for event creation. Stable errors should include `ltl_tracking_event_not_permitted`, `ltl_tracking_event_status_invalid`, `ltl_tracking_event_occurred_at_required`, `ltl_tracking_event_carrier_required`, `ltl_tracking_event_source_required`, `ltl_tracking_event_idempotency_required`, `ltl_tracking_event_idempotency_conflict`, `ltl_tracking_event_csrf_required`, `ltl_tracking_event_cross_company_forbidden`, and `ltl_tracking_event_audit_failed`. Audit requirements: route-owned evidence should record actor, route, operation, order id, status, occurred timestamp, carrier, source, carrier event id, provider event id, idempotency key, and correlation id; free-form notes and raw provider payloads must be redacted where policy requires.

LTL exception management is prepared on `/ltl-orders/new` and owned by planned routes `GET /api/ltl/orders/:order_id/exceptions`, `POST /api/ltl/orders/:order_id/exceptions`, `POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations`, and `POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution`. Supported exception types are `missed_pickup`, `osd`, `reweigh`, `reclass`, `damage`, `shortage`, `refusal`, `appointment_issue`, and `carrier_delay`. Exception creation requires an owner and reason, stores severity, carrier, source tracking event id when present, created timestamp, and open state, and preserves route-owned lifecycle evidence for creation, escalation, and resolution. Escalation requires an escalation owner, reason, and timestamp; resolution requires resolution text, resolver, and timestamp. Planned route requirements: authenticated Saber session, company-scoped order id, `ltl.orders.exceptions` or `ltl.orders.admin`, `x-sabertms-csrf: ltl-orders.v1` for mutations, and `idempotency-key` for mutations. Stable errors should include `ltl_exception_not_permitted`, `ltl_exception_type_invalid`, `ltl_exception_owner_required`, `ltl_exception_reason_required`, `ltl_exception_created_at_required`, `ltl_exception_not_found`, `ltl_exception_escalation_owner_required`, `ltl_exception_escalation_reason_required`, `ltl_exception_escalated_at_required`, `ltl_exception_resolution_required`, `ltl_exception_resolved_by_required`, `ltl_exception_resolved_at_required`, `ltl_exception_idempotency_required`, `ltl_exception_idempotency_conflict`, `ltl_exception_csrf_required`, `ltl_exception_cross_company_forbidden`, and `ltl_exception_audit_failed`. Audit requirements: route-owned evidence should record actor, route, operation, order id, exception id, exception type, owner, reason category or redacted summary, severity, carrier, source tracking event id, lifecycle state, idempotency key, and correlation id; raw carrier/provider payloads and restricted claim notes must be redacted.

Planned create route: `POST /api/ltl/orders`. Required permission: `ltl.orders.create` or `ltl.orders.admin`. Request fields: `customer`, `shipper`, `consignee`, `pickup_date`, optional `pickup_window`, `delivery_date`, optional `delivery_window`, `freight_details` containing summary pieces, weight, class, and commodity, `freight_lines[]` with pieces, package type, weight, length, width, height, NMFC, freight class, commodity, stackable, hazardous, and temperature flags, `accessorials[]` with stable accessorial codes, optional `accessorial_notes`, `references`, `billing_terms`, and `special_instructions`. Required headers: authenticated Saber session, `x-sabertms-csrf: ltl-orders.v1`, and `idempotency-key`. Stable errors should include `ltl_order_create_not_permitted`, `ltl_customer_required`, `ltl_shipper_required`, `ltl_consignee_required`, `ltl_pickup_date_required`, `ltl_delivery_date_required`, `ltl_freight_required`, `ltl_freight_line_required`, `ltl_freight_line_pieces_required`, `ltl_freight_line_package_type_required`, `ltl_invalid_package_type`, `ltl_freight_line_weight_required`, `ltl_invalid_weight`, `ltl_freight_line_dimensions_required`, `ltl_invalid_dimensions`, `ltl_freight_line_nmfc_required`, `ltl_invalid_nmfc`, `ltl_freight_line_class_required`, `ltl_invalid_freight_class`, `ltl_freight_line_commodity_required`, `ltl_class_density_mismatch`, `ltl_billing_terms_required`, `ltl_invalid_accessorial`, `ltl_accessorial_audit_failed`, `ltl_invalid_reference`, `ltl_idempotency_required`, `ltl_idempotency_conflict`, `ltl_csrf_required`, `ltl_cross_company_forbidden`, and `ltl_order_create_audit_failed`. Audit requirements: successful backend creates must write sanitized route-owned audit evidence with actor, route, operation, order id, customer id/name, pickup date, delivery date, freight line count, freight summary, selected accessorial codes, billing terms, idempotency key, and correlation id; sensitive billing account values and restricted party details must be redacted.

Load Boards visible webhook, timeline, search, and inspector copy maps backend/provider machine codes to operator labels before rendering. `stloads_push_queued` renders as `Waiting for STLoads`, `loadboard_source_id` as `Board record`, `sync_error_id` as `Sync issue`, `webhook_event_type` as `Webhook event`, and `validation_failed` as `Validation failed`. This is frontend copy normalization only and introduces no new HTTP route.

Load Boards empty states render plain operator messages for no handoffs, no queued posts, no sync errors, no webhook events, and no records matching the current filters or search. These states are derived from the existing `/load-boards` browser route, `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`, and `GET /api/loadboard/stloads/events?limit=75`; they introduce no new HTTP route and never render demo or placeholder rows.

Load Boards loading states cover initial page load, refresh with existing rows, cursor pagination, selected-record inspector event history, bulk queue, bulk withdraw, bulk retry, inline retry, and export preparation. These states are derived from the existing `/load-boards` browser route, `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`, `GET /api/loadboard/loads/:id/events?category=stloads`, `GET /api/loadboard/stloads/events?limit=75`, and `GET /api/loadboard/loads/export`; they introduce no new HTTP route.

Load Boards error states render plain operator labels for not permitted, STLoads unavailable, backend unavailable, stale data, rate limited, validation failed, conflict, and partial failure. These states are derived from HTTP status codes and existing Load Boards route responses on `/load-boards`, `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`, `GET /api/loadboard/loads/:id/events?category=stloads`, `GET /api/loadboard/stloads/events?limit=75`, mutation routes under `POST /api/loadboard/stloads/*`, retry routes under `POST /api/loadboard/stloads/errors/:id/retry`, and `GET /api/loadboard/loads/export`; they introduce no new HTTP route.

Load Boards refresh-failure handling preserves the last usable handoff rows, selected load id, selected inspector event history, pagination context, and visible table context when `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` fails after rows are already loaded. The page marks the board as `Stale data`, keeps the inspector usable for the selected record, and avoids replacing rows with empty or placeholder data. This behavior uses the existing `/load-boards` browser route and introduces no new HTTP route.

Load Boards conflict handling sends `expected_updated_at` with single-record STLoads actions from `/load-boards` so backend mutation routes can reject stale operator actions with HTTP 409. A 409 response renders `Conflict; refresh before retrying {action}` and refreshes the board before the operator retries. This uses existing routes `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, and `POST /api/loadboard/stloads/requeue?load_id={load_id}`; it introduces no new HTTP route.

Load Boards idempotency is enforced on STLoads and bulk mutation routes with required `idempotency-key` headers. Covered routes are `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, and `POST /api/loadboard/loads/bulk`. Missing or invalid keys return `loads_idempotency_required`; conflicting reuse returns `loads_idempotency_conflict`; in-progress reuse returns `loads_idempotency_in_progress`; completed replay responses include `x-sabertms-idempotency-replay: true`. This adds no route beyond the documented Load Boards action surface.

Load Boards CSRF protection requires `x-sabertms-csrf: loads.v1` on every browser-origin mutation route used by the Load Boards tab. Covered routes are `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, and `POST /api/loadboard/loads/bulk`. Missing, malformed, or mismatched CSRF tokens return `loads_csrf_required` before idempotency reservation, audit writes, or Load Boards side effects. This adds no route beyond the documented Load Boards action surface.

Load Boards rate limits protect read, mutation, retry, bulk, and export work from the `/load-boards` browser route. `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id/events?category=stloads`, and `GET /api/loadboard/stloads/events` use the Loads read bucket. `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/stloads/errors/:id/retry` use the Loads STLoads bucket. `POST /api/loadboard/loads/bulk` uses the Loads bulk bucket. `GET /api/loadboard/loads/export` uses the Loads export bucket. Rate-limited responses return HTTP 429 with `rate_limited`, `retryable`, `retry_after_seconds`, and correlation-safe payloads, and backend rejections emit `loads_rate_limit` audit events. This adds no route beyond the documented Load Boards action surface.

Load Boards audit logging writes route-owned `search_audit_log` rows for the operator read, export, STLoads mutation, retry, resolution, dismissal, and bulk surfaces used by `/load-boards`. `GET /api/loadboard/loads` and `GET /api/loadboard/stloads/events` write `loads_read` audit rows with route, operation, company, actor, correlation id, result count, success state, and redacted filter values. `GET /api/loadboard/loads/export` writes `loads_export` audit rows. `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, and `POST /api/loadboard/loads/bulk` write `loads_mutation` audit rows for push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk actions. Audit values are redacted through the Loads audit redaction policy and introduce no new HTTP route.

Load Boards structured observability emits `loads.route` events for `/load-boards` backend work with route, operation, company, actor user id, load id, STLoads record id when present, correlation id, result, retryable state, duration_ms, result count, and redacted filters. Covered routes include `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, and `POST /api/loadboard/loads/bulk`. The emitted field names are `route`, `operation`, `company`, `actor_user_id`, `load_id`, `stloads_record_id`, `correlation_id`, `result`, `retryable`, `duration_ms`, `result_count`, and `filters`. This adds no route beyond the documented Load Boards action surface.

Load Boards metrics emit STLoads handoff health samples from existing `/load-boards` backend routes without adding a new HTTP route. Metric names are `loadboards_handoff_latency_ms`, `loadboards_mutation_failures_total`, `loadboards_webhook_processing_failures_total`, `loadboards_queued_handoffs_total`, `loadboards_retries_total`, `loadboards_stale_handoffs_total`, and `loadboards_stloads_availability`. Route samples are emitted for `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, `POST /api/loadboard/stloads/webhooks/status`, and `POST /api/loadboard/loads/bulk`. Visible-row queue and stale counts are emitted from `GET /api/loadboard/loads`; retry counts are emitted from retry routes; webhook processing failures are emitted from webhook routes; STLoads availability emits 1 for successful STLoads route outcomes and 0 for failed outcomes. Metric tags include route, operation, company, result, retryable state, correlation id, remote STLoads record id when present, and redacted filters.

Load Boards alerts are owned production monitoring policies for STLoads unavailable, webhook failures, push failures, queue backlog, stale handoffs, credential failures, and repeated retry failures. Signals are `loadboards_stloads_unavailable`, `loadboards_webhook_failures`, `loadboards_push_failures`, `loadboards_queue_backlog`, `loadboards_stale_handoffs`, `loadboards_credential_failures`, and `loadboards_repeated_retry_failures`. Covered routes are `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/events`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/webhooks/status`, and `POST /api/loadboard/loads/bulk`. Alert response must check STLoads portal health, webhook processing, local handoff audit rows, queue depth, stale handoff review, credential source health, and retry safety before operators resend handoffs. This adds no route beyond the documented Load Boards action surface.

Load Boards STLoads handoff read model is backend-owned as `StloadsHandoffReadModel` and is derived from Saber-owned load rows plus local STLoads event records, not raw provider payloads. The model normalizes `GET /api/loadboard/loads` and `GET /api/loadboard/stloads/events` data into load id, load number, customer, lane, local status, handoff state, queue state, remote STLoads record id, last event label, last event timestamp, retryable state, and `/load-boards/stloads/{load_id}` route target. It does not expose `event_data`, `raw_payload`, provider response bodies, credentials, tokens, cookies, SQL errors, stack traces, or unrestricted STLoads internals. This introduces no new HTTP route; later list/detail routes can return this read model directly.

`GET /api/loadboard/stloads/handoffs` lists backend-owned `StloadsHandoffReadModel` rows for the Load Boards tab with company scope, `loads.stloads` or legacy `search.loads` permission, Loads read-bucket rate limiting, sanitized read audit, and cursor pagination. Supported query parameters are `limit` from 1 to 200, `cursor` from 0 to 5000, `q` for load number, customer, or STLoads state search, `status` for handoff-state filtering, and `sort` values `updated_desc`, `updated_asc`, `state_asc`, `state_desc`, `load_asc`, and `load_desc`. The response shape is `{ contract_version, handoffs, next_cursor, limit, cursor, route }` and each row is a `StloadsHandoffReadModel`. The route reads Saber-owned loads and local STLoads events only; it does not query STLoads database tables, does not expose raw provider payloads, and does not mutate STLoads board records.

`GET /api/loadboard/stloads/handoffs/:id` retrieves one backend-owned STLoads handoff detail for the Load Boards inspector with company scope, `loads.stloads` or legacy `search.loads` permission, Loads read-bucket rate limiting, and sanitized read audit. The response shape is `{ contract_version, provider_labels, summary, timeline, retry_history, message_handoffs, related_load, related_tasks, technical_metadata, route }`. `summary` is the same `StloadsHandoffReadModel` used by the list route, `timeline` is a plain operator-safe STLoads event timeline, `retry_history` contains retry or requeue entries, `message_handoffs` links carrier messages to the Saber load, carrier, related task, unread state, and assigned operator, `related_load` links back to the Saber load, and `related_tasks` lists open linked Saber tasks. `technical_metadata` is returned only for `loads.admin` or `search.admin` users and contains event count, latest event id, latest event type, latest remote STLoads record id, and source. The route reads Saber-owned loads, local STLoads events, and local task links only; it does not expose raw provider payloads, credentials, tokens, cookies, SQL errors, stack traces, or mutate STLoads board records.

`GET /api/loadboard/stloads/errors` lists backend-owned STLoads sync errors for the Load Boards tab with company scope, `loads.stloads` or legacy `search.loads` permission, Loads read-bucket rate limiting, sanitized read audit, filters, sorting, and cursor pagination. Supported query parameters are `load_id`, `q` for load number, customer, error code, or reason search, `status`, `retryable`, `sort`, `limit` from 1 to 200, and `cursor` from 0 to 5000. Supported sort values are `failed_desc`, `failed_asc`, `status_asc`, `status_desc`, `load_asc`, `load_desc`, `customer_asc`, and `customer_desc`. The response shape is `{ contract_version, errors, next_cursor, limit, cursor, route }`; each row includes `error_event_id`, `load_id`, `load_number`, `customer`, `status`, `code`, `reason`, `source_state`, `retryable`, `failed_at`, `retry_route`, and `resolve_route`. The route reads Saber-owned loads and local STLoads error events only; it does not query STLoads database tables, expose raw provider payloads, or mutate STLoads board records.

### Dashboard Frontend State

`/dashboard` renders the operator dashboard with collapsible production sections for Summary, Load Console, Exceptions, My Work, Operational Health, and Activity.
`/dashboard` fetches `GET /api/dashboard` on load and refresh, splits the dashboard.v1 response into section-owned records, counts, warnings, and errors, and preserves previously rendered section records when the backend marks that section stale.
`/dashboard` renders Summary metrics from `GET /api/dashboard` summary data: active loads, uncovered loads, late pickups, late deliveries, open exceptions, overdue tasks, and optional last refreshed timestamp. The Summary section renders no metric grid until summary data is available; zero values are displayed when the backend returns an available zero-value summary.
`/dashboard` renders a page-level stale-data indicator from `GET /api/dashboard` summary.last_refreshed_at. The indicator shows the last successful refresh time, marks the dashboard stale when that timestamp is older than 60 minutes or the latest refresh fails, and keeps previously rendered rows visible during transient top-level refresh failures. This stale-data behavior uses the existing dashboard data route and adds no new backend route.
`/dashboard` renders the Exceptions queue from `GET /api/dashboard` exception records sorted by severity. Each queue row shows a short severity label, exception type, status, owner, updated timestamp, source-record link, and Open link; selecting a row hydrates the inspector from the same backend exception record. When no exceptions are returned, the Exceptions section renders only `No exception records`.
`/dashboard` renders the My Work queue from `GET /api/dashboard` task records assigned to the signed-in operator. Rows are sorted with overdue tasks first, then due timestamp, and show due state, title, status, owner, source-record link when available, and Open link; selecting a row hydrates the inspector from the same backend task record. When no tasks are returned, My Work renders only `No task records`.
`/dashboard` renders Operational Health from `GET /api/dashboard` health records only when the authenticated user has `search.admin`. Rows show provider state, last check, latency, and failure reason. Health rows are marked stale when the last check is missing or older than the allowed freshness window. When no visible health records are returned, Operational Health renders only `No health records`.
`/dashboard` renders Activity from `GET /api/dashboard` activity records sorted by backend timestamp. Rows are grouped by recency, suppress duplicate activity chatter, show activity type, message, actor, source-record link, timestamp, and route target, and hydrate the inspector from the selected backend activity record. When no activity records are returned, Activity renders only `No activity records`.
Collapsed/open panel state is user-scoped in browser local storage under `sabertms.dashboard.panels.{lowercase_user_email}` and falls back to `sabertms.dashboard.panels.workspace` until `/api/auth/session` returns the authenticated user.
The stored value is a comma-separated allowlist of dashboard section ids. Unknown section ids are ignored. Empty or missing storage opens all production sections.
Dashboard density is user-scoped in browser local storage under `sabertms.dashboard.density.{lowercase_user_email}` and falls back to `sabertms.dashboard.density.workspace` until `/api/auth/session` returns the authenticated user.
Supported density values are `compact` and `comfortable`; missing, blank, or unknown values resolve to `compact`.
Load console column state is user-scoped in browser local storage under `sabertms.dashboard.columns.{lowercase_user_email}` and falls back to `sabertms.dashboard.columns.workspace` until `/api/auth/session` returns the authenticated user.
The stored column value is a comma-separated allowlist of load console column ids in visible order. Unknown and duplicate values are ignored. Required identity columns `load` and `status` are always visible.
Dashboard layout order is user-scoped in browser local storage under `sabertms.dashboard.layout.{lowercase_user_email}` and falls back to `sabertms.dashboard.layout.workspace` until `/api/auth/session` returns the authenticated user.
The stored layout value is a comma-separated allowlist of dashboard section ids in display order. Unknown and duplicate values are ignored. Missing sections are appended in production default order.
Dashboard saved-layout options are user-scoped in browser local storage under `sabertms.dashboard.saved-layouts.{lowercase_user_email}` and active selection is stored under `sabertms.dashboard.active-layout.{lowercase_user_email}`. The selector always includes immutable `Default` and mutable `Workspace` layouts. Switching layouts is frontend-only today and requires no backend route; section reordering persists to `Workspace` so `Default` remains immutable.
`/dashboard` exposes a confirmed Reset command that restores user-scoped panel state, density, column order, layout order, active layout, inspector width, and inspector pin/open state to production defaults. Reset writes the existing local storage keys only and does not require a backend route.
Dashboard inspector width is user-scoped in browser local storage under `sabertms.dashboard.inspector.{lowercase_user_email}` and falls back to `sabertms.dashboard.inspector.workspace` until `/api/auth/session` returns the authenticated user. The accepted inspector width range is 300px to 520px; missing, malformed, or out-of-range values are normalized before rendering.
Dashboard inspector pin/collapse state is user-scoped in browser local storage under `sabertms.dashboard.inspector-state.{lowercase_user_email}` and falls back to `sabertms.dashboard.inspector-state.workspace` until `/api/auth/session` returns the authenticated user. Supported state tokens are `pinned`, `unpinned`, `open`, and `collapsed`; malformed values restore the pinned/open default. Collapsing the inspector hides inspector body controls without clearing the selected dashboard record.
Permission-gated dashboard sections and columns are hidden when the authenticated session lacks the required permission; `operational-health` currently requires `search.admin`, and the Load Console `Acct` column requires `search.accounting`.
`/dashboard` includes a right-side inline inspector for selected load, task, exception, or activity records. Load console rows are rendered from `GET /api/dashboard` load records; selecting a row immediately populates the inspector from that selected backend row and then fetches `GET /api/dashboard/records/:record_kind/:record_id` to hydrate expanded record details from the dashboard.v1 envelope. Load rows include document readiness for POD, rate confirmation, BOL, invoice, and tender. `/dashboard` renders these as terse `Docs` chips using ready, pending, and missing states; present documents link to `/documents/:document_id`, present invoice records link to `/accounting/invoices/:invoice_id`, and missing document states link back to the load's missing-document exception context. Load rows also include accounting readiness when the user has `search.accounting`; `/dashboard` renders terse `Acct` chips for billing hold, invoice ready, invoice sent, payment issue, and margin review states. Accounting source records link to `/accounting/invoices/:invoice_id` or `/tasks/:task_id`, while unresolved accounting exceptions link back to the load's billing-hold exception context. Load rows also include tracking readiness when the user has `search.loads`; `/dashboard` renders terse `Track` chips for stale tracking, missing location, ETA risk, and carrier update needed states. Tracking chips link to `/tracking?load_id=:load_id&event_id=:event_id&indicator=:indicator` when backed by a load event, or `/tracking?load_id=:load_id&indicator=:indicator` when the exception is inferred. Load rows also include message indicators when the user has `search.documents`; `/dashboard` renders terse `Msg` chips with unread customer, carrier, and internal message counts only. Message chips link to `/messages/:message_id` for the latest unread message in that category and do not expose message body or subject in the Load Console contract. When the hydration route returns 401, 403, or 404, or the selected record is absent from the returned envelope, `/dashboard` clears the inspector selection so denied or deleted records are not displayed. When no load records are returned, the load console renders the terse empty row only.
Selected inspector records expose type, route target, owner, status, updated timestamp, and permission-filtered action controls from the selected dashboard row and hydrated record response. `Open` renders as a direct link to the selected `route_target`. `Create task` is shown for selected load, exception, activity, and operational-health records when the session has `search.read`, sends `POST /api/dashboard/actions/create-task` with `{ title, source_record_kind, source_record_id }`, and surfaces terse operator feedback from the existing dashboard.v1 action response. Activity sources use their activity UUID. Health sources use the provider key, such as `database`, `loadboard`, `search`, `document`, `auth`, or `stloads`. `Assign` is shown for selected load, task, and exception records when the session has `search.admin`, opens an assignee email field, sends `POST /api/dashboard/actions/assign` with `{ record_kind, record_id, assignee_email }`, validates that the user belongs to the same company, and refreshes the selected dashboard row from the dashboard.v1 response. `Push to STLoads` is shown only for eligible load records when the session has `search.loads`; it sends `POST /api/dashboard/actions/push-loadboard` with `{ load_id }`, queues the same STLoads handoff event used by `POST /api/loadboard/stloads/push?load_id={load_id}`, refreshes the selected load row from the dashboard.v1 response, and shows `Loadboard push queued`, `Push rejected`, or `Push failed`.
Dashboard optimistic updates are intentionally narrow. Inspector `Create task` immediately adds a pending My Work row with `status=pending` and an `optimistic:{record_kind}:{record_id}` client id, then reconciles that row with the task returned by `POST /api/dashboard/actions/create-task`. Inspector `Push to STLoads` does not create fake board state; it updates the load console only after `POST /api/dashboard/actions/push-loadboard` returns an updated load. Failed requests, invalid responses, 401, 403, 409, or other non-success statuses remove pending create-task rows when applicable and show terse feedback. Existing dashboard rows are not rewritten optimistically for assignment, status, bulk, or export actions; those stay backend-authoritative until their response is available.
Dashboard concurrency handling uses client-side mutation tokens for inspector actions and bulk confirmation actions. Late inspector action responses are ignored when a newer mutation token exists, preventing stale responses from overwriting the current My Work state. Dashboard bulk responses read the backend `bulk.changed`, `bulk.failed`, and `bulk.skipped` counts, display changed-record counts to the operator, and keep existing rows backend-authoritative after partial failures. No additional backend route is introduced for concurrency handling; it uses `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/assign`, and `POST /api/dashboard/bulk`.
Dashboard audit logging writes sanitized `search_audit_log` events for dashboard preference changes, saved layout changes, refresh sync, stream polling, inspector actions, bulk actions, and exports. Audit events include actor user id, company name, route, operation, source, success flag, correlation id when supplied, result type, record id where applicable, changed/result count, duration, and sanitized filters. Dashboard audit routes are `PUT /api/dashboard/preferences`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `POST /api/dashboard/refresh`, `GET /api/dashboard/stream`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, and `GET /api/dashboard/export`. Dashboard audit filters never store secrets, session cookies, bearer tokens, shared secrets, or full request payload dumps.
Dashboard authentication coverage verifies every dashboard API route requires `sabertms_session` before database access and returns JSON `{ "error": "authentication_required" }` with HTTP 401 when unauthenticated. Covered API routes are `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/health`, `GET /api/dashboard/activity`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `POST /api/dashboard/refresh`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, `GET /api/dashboard/export`, and `GET /api/dashboard/stream`. Protected browser routes such as `/dashboard` call `GET /api/auth/session`; unauthenticated sessions are redirected to `/login` without echoing user-supplied redirect targets.
Dashboard permission middleware uses an explicit policy table. `search.read` is the dashboard view permission for `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `POST /api/dashboard/refresh`, `GET /api/dashboard/stream`, `GET /api/dashboard/records/:record_kind/:record_id`, and `POST /api/dashboard/actions/create-task`. `search.admin` is required for `GET /api/dashboard/health`, `POST /api/dashboard/actions/assign`, task/exception status changes through `POST /api/dashboard/actions/status`, and bulk assignment or task/exception status changes through `POST /api/dashboard/bulk`. `search.loads` is required for load status changes through `POST /api/dashboard/actions/status`, loadboard handoff through `POST /api/dashboard/actions/push-loadboard`, and bulk load status changes through `POST /api/dashboard/bulk`. `GET /api/dashboard/export` requires `search.export` or `search.admin`. Denied dashboard view routes return `dashboard_view_forbidden`, export returns `dashboard_export_forbidden`, and action permission denials return `dashboard_action_forbidden`.
Dashboard company scoping is mandatory and fails closed. Dashboard view, admin, export, inspector action, bulk action, selected-record hydration, refresh, stream, and preference routes require the authenticated session to have a non-empty `company_name`; missing company scope returns `dashboard_company_scope_required` instead of broadening queries. Dashboard data access uses required company predicates for `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, `GET /api/dashboard/export`, `POST /api/dashboard/refresh`, and `GET /api/dashboard/stream`. Dashboard SQL must not use `($1::text is null or company_name = $1)` style fallbacks for tenant data.
Dashboard CSRF protection requires custom header `x-sabertms-csrf: dashboard.v1` on dashboard state-changing and export requests after authentication. Protected routes are `PUT /api/dashboard/preferences`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `POST /api/dashboard/refresh`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, and `GET /api/dashboard/export`. Missing or invalid CSRF headers return HTTP 403 with `{ "error": "dashboard_csrf_required" }`. Frontend dashboard preference saves, inspector create-task actions, inspector assignment actions, and inspector loadboard push actions send the header with the same token.
Loads CSRF protection requires custom header `x-sabertms-csrf: loads.v1` on load-owned state-changing requests after authentication. Protected routes are `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/:id/exceptions`, `POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve`, `POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `PUT /api/loadboard/loads/preferences`, `PUT /api/loadboard/loads/notifications/preferences`, `PUT /api/loadboard/loads/requirements`, `PUT /api/loadboard/loads/feature-flags`, `POST /api/loadboard/loads/:id/tracking/events`, `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`, `POST /api/loadboard/loads/:id/notes`, `PATCH /api/loadboard/loads/:id/notes/:note_id/visibility`, `POST /api/loadboard/loads/:id/attachments`, `PATCH /api/loadboard/loads/:id/attachments/:attachment_id`, `DELETE /api/loadboard/loads/:id/attachments/:attachment_id`, `POST /api/loadboard/loads/:id/claims`, `PATCH /api/loadboard/loads/:id/claims/:claim_id`, `POST /api/loadboard/loads/:id/accessorials`, `PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id`, `POST /api/loadboard/loads/:id/rate-confirmation`, `POST /api/loadboard/loads/:id/rate-confirmation/send`, `POST /api/loadboard/loads/:id/rate-confirmation/acceptance`, `POST /api/loadboard/loads/:id/documents`, `PATCH /api/loadboard/loads/:id/documents/:document_id`, `DELETE /api/loadboard/loads/:id/documents/:document_id`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. Missing or invalid CSRF headers return HTTP 403 with `{ "error": "loads_csrf_required" }`. Safe reads remain exempt: `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/claims`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/:id/exceptions`, `GET /api/loadboard/loads/:id/accessorials`, `GET /api/loadboard/loads/:id/rate-confirmation`, `GET /api/loadboard/loads/preferences`, `GET /api/loadboard/loads/service-level`, `GET /api/loadboard/loads/notifications`, `GET /api/loadboard/loads/notifications/preferences`, `GET /api/loadboard/loads/requirements`, `GET /api/loadboard/loads/feature-flags`, `GET /api/loadboard/loads/export`, and `GET /api/loadboard/search`. The inbound STLoads webhook route `POST /api/loadboard/stloads/webhooks/status` is also exempt because it is not a browser-origin operator mutation.
Loads rate limiting runs after authentication and permission/CSRF checks and before load database or STLoads work. Independent user and company buckets are `read`, `write`, `bulk`, `export`, and `stloads`. The `read` bucket covers `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/claims`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/:id/exceptions`, `GET /api/loadboard/loads/:id/accessorials`, `GET /api/loadboard/loads/:id/rate-confirmation`, `GET /api/loadboard/loads/preferences`, `GET /api/loadboard/loads/service-level`, `GET /api/loadboard/loads/notifications`, `GET /api/loadboard/loads/notifications/preferences`, `GET /api/loadboard/loads/requirements`, and `GET /api/loadboard/loads/feature-flags`. The `write` bucket covers `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/:id/exceptions`, `POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve`, `POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate`, `PATCH /api/loadboard/loads/:id/status`, `PUT /api/loadboard/loads/preferences`, `PUT /api/loadboard/loads/notifications/preferences`, `PUT /api/loadboard/loads/requirements`, `PUT /api/loadboard/loads/feature-flags`, `POST /api/loadboard/loads/:id/tracking/events`, `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`, `POST /api/loadboard/loads/:id/notes`, `PATCH /api/loadboard/loads/:id/notes/:note_id/visibility`, `POST /api/loadboard/loads/:id/attachments`, `PATCH /api/loadboard/loads/:id/attachments/:attachment_id`, `DELETE /api/loadboard/loads/:id/attachments/:attachment_id`, `POST /api/loadboard/loads/:id/claims`, `PATCH /api/loadboard/loads/:id/claims/:claim_id`, `POST /api/loadboard/loads/:id/accessorials`, `PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id`, `POST /api/loadboard/loads/:id/rate-confirmation`, `POST /api/loadboard/loads/:id/rate-confirmation/send`, `POST /api/loadboard/loads/:id/rate-confirmation/acceptance`, `POST /api/loadboard/loads/:id/documents`, `PATCH /api/loadboard/loads/:id/documents/:document_id`, and `DELETE /api/loadboard/loads/:id/documents/:document_id`. The `bulk` bucket covers `POST /api/loadboard/loads/bulk`; the `export` bucket covers `GET /api/loadboard/loads/export` and `GET /api/loadboard/loads/tenders/export`; and the `stloads` bucket covers `GET /api/loadboard/search` and `POST /api/loadboard/stloads/push?load_id={load_id}`. Limited Loads requests return HTTP 429 with `{ "error": "rate_limited", "message": "Try again shortly", "retryable": true }` plus `correlation_id` when supplied. Loads rate-limit denials write sanitized audit events with route `loads_rate_limit`, operation `rate_limited`, scope `loads`, source `saber_tms`, success `false`, and the route bucket label when a database is configured.
Loads permission policy is explicit and route-owned. `loads.admin` or legacy `search.admin` grants every Loads action. `loads.read` grants `GET /api/loadboard/search`, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/preferences`, `GET /api/loadboard/loads/service-level`, `GET /api/loadboard/loads/notifications`, `GET /api/loadboard/loads/notifications/preferences`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/claims`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/templates`, `GET /api/loadboard/loads/:id/exceptions`, and `GET /api/loadboard/loads/:id/rate-confirmation`; legacy `search.loads` and selected `search.read` reads remain accepted for compatibility. `loads.admin` is required for `GET /api/loadboard/loads/requirements`, `PUT /api/loadboard/loads/requirements`, `GET /api/loadboard/loads/feature-flags`, and `PUT /api/loadboard/loads/feature-flags`. `loads.create` grants `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, `POST /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/templates`, `POST /api/loadboard/loads/templates/:template_id/create-load`, and `POST /api/loadboard/loads/templates/:template_id/recurrences`. `loads.update` grants `PATCH /api/loadboard/loads/:id/status`, `PATCH /api/loadboard/loads/:id/contacts`, `POST /api/loadboard/loads/:id/exceptions`, `POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve`, `POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate`, `PUT /api/loadboard/loads/preferences`, `PUT /api/loadboard/loads/notifications/preferences`, `POST /api/loadboard/loads/:id/tracking/events`, `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`, `POST /api/loadboard/loads/:id/notes`, `PATCH /api/loadboard/loads/:id/notes/:note_id/visibility`, `POST /api/loadboard/loads/:id/attachments`, `PATCH /api/loadboard/loads/:id/attachments/:attachment_id`, `DELETE /api/loadboard/loads/:id/attachments/:attachment_id`, `POST /api/loadboard/loads/:id/claims`, and `PATCH /api/loadboard/loads/:id/claims/:claim_id`. `loads.assign_carrier` gates assignment-style bulk work through `POST /api/loadboard/loads/bulk`. `loads.accounting` grants permission-filtered accounting visibility through load events, `GET /api/loadboard/loads/:id/accessorials`, `POST /api/loadboard/loads/:id/accessorials`, `PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id`, and planned accounting surfaces; legacy `search.accounting` remains accepted. `loads.export` grants `GET /api/loadboard/loads/export`, `GET /api/loadboard/loads/tenders/export`, and bulk export; legacy `search.export` remains accepted. `loads.documents` grants `POST /api/loadboard/loads/:id/rate-confirmation`, `POST /api/loadboard/loads/:id/rate-confirmation/send`, `POST /api/loadboard/loads/:id/rate-confirmation/acceptance`, `POST /api/loadboard/loads/:id/documents`, `PATCH /api/loadboard/loads/:id/documents/:document_id`, and `DELETE /api/loadboard/loads/:id/documents/:document_id`; legacy `search.documents` remains accepted. `loads.stloads` grants `POST /api/loadboard/stloads/push?load_id={load_id}` and STLoads bulk handoff operations. `loads.override` grants override-gated lifecycle transitions and `POST /api/loadboard/loads/:id/carrier-compliance/override`; legacy `search.admin` remains accepted. Denied Loads policy checks return HTTP 403 with `{ "error": "loads_permission_forbidden" }`. Frontend Loads controls recognize the same `loads.*` tokens and keep legacy `search.*` permissions as compatibility aliases while hiding restricted controls and accounting/document fields.
Loads role management is documented in `docs/loads-role-management.md` and adds no backend route. The role model defines dispatcher, accounting, manager, admin, and read-only expectations; maps each role to `loads.read`, `loads.create`, `loads.update`, `loads.assign_carrier`, `loads.accounting`, `loads.export`, `loads.documents`, `loads.stloads`, `loads.admin`, and `loads.override`; records backend route permissions for list, detail, create, status update, bulk, export, STLoads, document, requirements, and feature-flag routes; and aligns UI visibility for New Load, bulk assign, export, document upload, accounting fields, STLoads actions, and admin configuration. Production release is blocked when a Loads route or visible UI control is missing a matching role and permission entry.
Loads admin-configurable requirements are persisted per company through `GET /api/loadboard/loads/requirements` and `PUT /api/loadboard/loads/requirements`. The response and request contract is `{ required_documents, required_reference_types, customer_reference_rules, reason_codes, status_labels, action_rules }`; required documents are normalized through the Loads document-kind allowlist, required reference types are limited to `po`, `bol`, `pro`, `pickup_number`, `delivery_number`, `customer_reference`, and `custom_reference`, customer reference rules match either `customer_id` or customer name, reason codes are normalized to stable machine tokens, status labels must map to the fixed load lifecycle statuses, and action rules are limited to `dispatch`, `close`, `cancel`, `hold`, `stloads_push`, and `override_status` so core lifecycle rules remain explicit. `POST /api/loadboard/loads` loads the same company requirement config, combines company-level `required_reference_types` with any matching `customer_reference_rules`, and rejects missing configured references with `400 missing_required_reference` before insert. Optional custom references remain allowed and do not change payload shape. `PUT /api/loadboard/loads/requirements` requires `loads.admin` or legacy `search.admin`, requires `x-sabertms-csrf: loads.v1`, writes `load_requirement_configs`, and audits successful changes with route `PUT /api/loadboard/loads/requirements`, operation `load_requirements_update`, counts for required documents, required reference types, customer reference rules, reason codes, status labels, action rules, and configured actions. Audit failure returns `load_requirements_audit_failed`; validation failures return `invalid_required_reference_type`, `invalid_customer_reference_rule`, `invalid_load_reason_code`, `invalid_load_status_label`, or `invalid_load_action_rule`. Migration `0025_load_requirement_configs.sql` creates the persistence table and `docs/migration-rollbacks/0025_load_requirement_configs.sql` documents rollback.
Loads feature flags are persisted per company through `GET /api/loadboard/loads/feature-flags` and `PUT /api/loadboard/loads/feature-flags`. The response and request contract is `{ flags: [{ key, enabled }] }` and accepted keys are `bulk_stloads_actions`, `automated_republish`, and `carrier_compliance_overrides`. Default risky flags are off. `bulk_stloads_actions` gates `POST /api/loadboard/loads/bulk` operations `stloads_push` and `stloads_withdraw`; disabled flags return HTTP 403 with `load_feature_disabled` before STLoads side effects. `automated_republish` is reserved for future automated STLoads republish. `carrier_compliance_overrides` is reserved for planned carrier compliance override workflows. `PUT /api/loadboard/loads/feature-flags` requires `loads.admin` or legacy `search.admin`, requires `x-sabertms-csrf: loads.v1`, writes `load_feature_flags`, and audits successful changes with route `PUT /api/loadboard/loads/feature-flags`, operation `load_feature_flags_update`, and each flag state. Audit failure returns `load_feature_flags_audit_failed`; invalid keys return `invalid_load_feature_flag`. Migration `0026_load_feature_flags.sql` creates the persistence table and `docs/migration-rollbacks/0026_load_feature_flags.sql` documents rollback.
Loads sensitive field redaction is route-owned and applies before audit persistence or unauthorized event responses leave the API. Existing routes covered are `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/export`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `PUT /api/loadboard/loads/preferences`, `POST /api/loadboard/loads/:id/tracking/events`, `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`, `POST /api/loadboard/loads/:id/notes`, `PATCH /api/loadboard/loads/:id/notes/:note_id/visibility`, `POST /api/loadboard/loads/:id/attachments`, `PATCH /api/loadboard/loads/:id/attachments/:attachment_id`, `DELETE /api/loadboard/loads/:id/attachments/:attachment_id`, `POST /api/loadboard/loads/:id/documents`, `PATCH /api/loadboard/loads/:id/documents/:document_id`, `DELETE /api/loadboard/loads/:id/documents/:document_id`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. The backend writes `[redacted]` for credentials, tokens, cookies, sessions, authorization headers, API keys, internal notes, restricted financial keys, and sensitive driver/contact fields in mutation audit payloads, route audit filters, and load event data. Operators without `loads.accounting`, legacy `search.accounting`, `loads.admin`, or legacy `search.admin` also receive redacted accounting fields such as rate, revenue, cost, carrier cost, customer rate, margin, invoice, billing, and accessorial values from `GET /api/loadboard/loads/:id/events`. `GET /api/loadboard/loads/export` and `GET /api/loadboard/loads/tenders/export` remain allowlist-based and exclude internal ids, internal notes, raw payload, restricted contacts, and secret-bearing fields. No new HTTP route is introduced by redaction.
Loads degraded STLoads handling keeps Saber TMS load data usable when the external loadboard is unavailable. `GET /api/loadboard/search?q={term}` returns HTTP 200 with an empty `results` array and a `warnings` entry `{ code: "stloads_unavailable", source: "stloads" }` instead of failing the entire Loads workspace when STLoads search is down. Existing Saber-owned routes continue to operate independently: `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, and document/tracking/alert mutations remain database-backed and are not blocked by STLoads provider failure. The `/loads` UI marks only the STLoads-dependent section unavailable, preserves the current table and inspector data, and exposes the retry scope as `Retry STLoads`. STLoads handoff routes such as `POST /api/loadboard/stloads/push?load_id={load_id}` remain queue-oriented and continue to write local audit events before external reconciliation. No new HTTP route is introduced.
Loads partial database failure handling uses the existing `GET /api/loadboard/loads` response envelope and adds `section_errors` for section-level failures that should not blank usable load rows. Each item carries `{ section, code, retryable }`, where supported section names include summary, alerts, stops, carrier, tracking, documents, messages, tasks, accounting, STLoads, audit, and inspector. The `/loads` UI preserves the current table rows, selected load id, pagination context, and inspector context when `section_errors` is present, then marks only the named sections stale or unavailable with the existing `Partial failure` retry policy. Hard failures for the primary load query still return machine errors such as `load_query_failed`; partial failures are reserved for related/detail section hydration around existing routes including `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, planned `GET /api/loadboard/loads/:id/accounting`, planned `GET /api/loadboard/loads/:id/tracking`, and planned `GET /api/loadboard/loads/:id/stloads`. No new HTTP route is introduced.
Loads structured logging emits a consistent `loads.route` event for route-owned Loads audit construction. The log envelope includes route, operation, company, actor user id, load id when available, correlation id, result, success flag, duration in milliseconds, result count, and sanitized filters. Sensitive values are redacted through the same Loads audit redaction policy before the structured payload is serialized. Route coverage follows existing audit-producing Loads routes: `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `POST /api/loadboard/loads/:id/tracking/events`, `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`, document mutation routes, `GET /api/loadboard/loads/export`, and STLoads handoff audit paths. No new HTTP route is introduced.
Loads metrics emit route and operational samples under log target `saber_tms.loads.metrics`; this adds no new HTTP route. Metric names are `loads_query_latency_ms`, `loads_mutation_failures_total`, `loads_export_rows_total`, `loads_stloads_failures_total`, `loads_tracking_stale_total`, `loads_document_blockers_total`, and `loads_alerts_total`. Route latency is emitted for `GET /api/loadboard/loads`, audit-producing load mutations, `GET /api/loadboard/loads/export`, and STLoads handoff paths; export row volume is emitted for `GET /api/loadboard/loads/export`; visible-row tracking stale, document blocker, STLoads failure, and alert counts are emitted from `GET /api/loadboard/loads`. Alert thresholds and response ownership are linked to `docs/loads-production-readiness-checklist.md#operations-runbook`: query latency warns at p95 over 750ms and critically alerts over 1500ms, mutation failures warn at 5 in 10 minutes and critically alert at 15 in 10 minutes, export volume warns near the export cap, STLoads failures warn at 3 in 10 minutes and critically alert at 10 in 10 minutes, stale tracking and document blockers warn above 10 visible rows and critically alert above 25, and total load alerts warn above 20 and critically alert above 50.
Loads monitoring alerts are documented in `docs/loads-monitoring-alerts.md` and add no backend route. The alert policy covers `high_error_rate`, `slow_queries`, `failed_stloads_push_spike`, `failed_exports`, `auth_failures`, and `stale_tracking_spike`, with explicit owner, severity, threshold, and response steps. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, tracking, alert acknowledgement, and document mutation routes, `GET /api/loadboard/search`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and `POST /api/loadboard/stloads/webhooks/status`. Production release is blocked when any required Loads alert signal lacks an owner, severity, threshold, or response step.
Loads incident runbook is documented in `docs/loads-runbook.md` and adds no backend route. The runbook covers STLoads outage, database issue, auth failure, export failure, and sync backlog incidents with recovery actions, rollback steps, and smoke test commands. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, tracking, alert acknowledgement, and document mutation routes, `GET /api/loadboard/search`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and `POST /api/loadboard/stloads/webhooks/status`. Rollback validation requires authenticated smoke checks for auth session, Loads list, export, STLoads search, and STLoads push before marking the incident recovered.
Loads disaster recovery validation is documented in `docs/loads-disaster-recovery-validation.md` and adds no backend route. The validation covers database backup identifier, restore point, validation environment, load list, archived loads, load detail, events, documents, accounting, tracking, STLoads state, export controls, Code Engine rollback, last known good revision, last known good image digest, recovery gaps, and production signoff. Route impact covers `GET /api/auth/session`, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/archived`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/:id/accounting`, `GET /api/loadboard/loads/:id/tracking`, `GET /api/loadboard/loads/:id/stloads`, `GET /api/loadboard/loads/reconciliation/failures`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/search`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. Production signoff is blocked until restore validation, Code Engine rollback validation, STLoads state validation, tenant isolation checks, and documented recovery gaps are complete.
Loads migration risk classification is documented in `docs/loads-migration-risk-classification.md` and adds no backend route. The classification covers `0024_loads_query_indexes.sql`, `0025_load_requirement_configs.sql`, `0026_load_feature_flags.sql`, `0028_load_duplicate_detection.sql`, `0029_customer_tenders.sql`, `0030_load_templates.sql`, `0031_load_exceptions.sql`, and `0032_load_appointments.sql`; labels each migration as low risk, medium risk, or high risk; identifies blocking migration, destructive migration, backfill migration, tenant isolation risk, data-loss risk, rollback or forward-fix path, and extra verification. Route impact covers `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/requirements`, `PUT /api/loadboard/loads/requirements`, `GET /api/loadboard/loads/feature-flags`, `PUT /api/loadboard/loads/feature-flags`, `POST /api/loadboard/loads`, `POST /api/loadboard/loads/import/validate`, tender routes, template routes, exception routes, appointment routes, and `POST /api/loadboard/stloads/push?load_id={load_id}`. High-risk migration verification is required before production signoff.
Loads STLoads contract tests are documented in `docs/loads-stloads-contract-tests.md` and add no backend route. The contract tests validate the Saber push payload, STLoads response payload, webhook payload, and failure response handling for `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/webhooks/status`, `GET /api/loadboard/loads/:id/stloads`, and `GET /api/loadboard/loads/reconciliation/failures`. Saber push payloads include source, contract version, load id, load number, company, lane, schedule, equipment, references, and callback route. STLoads response payloads normalize `remote_load_id`, status, message, accepted state, and retryable state. Webhook payloads validate event id, remote load id, status normalization, sequence, timestamp, reason redaction, duplicate handling, and out-of-order handling. Failure response handling requires stable machine codes, retryable flags, route names, and no duplicate external side effects.
Loads feature degradation policy is documented in `docs/loads-feature-degradation-policy.md` and adds no new HTTP route. Accounting dependency failures surface as `accounting_unavailable` on planned `GET /api/loadboard/loads/:id/accounting` and accounting read models while `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, status, tracking, documents, notes, alerts, and STLoads handoff remain usable. STLoads dependency failures surface as `stloads_unavailable` on `GET /api/loadboard/search`, `POST /api/loadboard/stloads/push?load_id={load_id}`, webhook reconciliation, and reconciliation failure routes while Saber-owned load workflows remain database-backed. Document dependency failures surface as `documents_unavailable` on `GET /api/loadboard/loads/:id/documents`, document mutation routes, attachment routes, and print-output routes while non-document load workflows remain usable. The `/loads` UI marks only the affected Accounting, STLoads, Documents, Attachments, or Print sections unavailable, preserves table rows, selected load, pagination, and inspector context, and keeps unaffected workflows remain usable with dependency-scoped retry labels.
Loads release phasing is documented in `docs/loads-release-phasing.md` and adds no new HTTP route. It defines scope: v1 required, scope: v1 blocker, scope: later hardening, and first production release cut scope for the Loads tab. V1 required route families include `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/export`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. Release is blocked by failed tests, missing route documentation, broken auth or tenant isolation, unsafe migrations, broken STLoads handoff, demo data, missing feature degradation behavior, failed smoke checks, or missing production signoff.
Loads owner labels are documented in `docs/loads-owner-labels.md` and add no backend route. The ownership map defines frontend owner, backend owner, middleware owner, database owner, docs owner, qa owner, devops owner, business owner, one accountable owner per production task, and production signoff evidence. Route ownership covers `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/export`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. Owner labels govern verification accountability only; they do not change request routing, persistence, permissions, or STLoads behavior.
Loads risk labels are documented in `docs/loads-risk-labels.md` and add no backend route. Required labels are `risk: security`, `risk: migration`, `risk: performance`, `risk: external dependency`, `risk: production deploy`, `risk: compliance`, and `risk: data quality`. High-risk tasks require extra verification before completion and use risk labels to determine release blockers. Route risk coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/search`, and `POST /api/loadboard/stloads/push?load_id={load_id}`.
Loads task dependency labels are documented in `docs/loads-task-dependencies.md` and add no backend route. The dependency map records API prerequisites, migration prerequisites, UI tasks, STLoads contract prerequisites, route documentation prerequisites, owner labels, risk labels, production blockers, and production signoff ordering. Dependency labels include `depends on: loadboard route contracts`, `depends on: loads migrations`, `depends on: STLoads contract tests`, `depends on: route documentation`, `depends on: owner labels`, `depends on: risk labels`, and `depends on: production blockers`. Route impact covers `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/search`, and `POST /api/loadboard/stloads/push?load_id={load_id}`.
Loads ready and done standards are documented in `docs/loads-ready-done-standards.md` and add no backend route. The standards define ready-to-start gates, definition of done, tests for changed behavior, `apiroutes.md` updates, no placeholder data, auth, permission, tenant isolation, smoke-check evidence, accepted UX behavior, desktop and tablet expectations, route gates, and `loads.md` removal rules. Route gates cover `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/search`, and `POST /api/loadboard/stloads/push?load_id={load_id}`.
Loads production blockers are documented in `docs/loads-production-blockers.md` and add no backend route. The blocker policy covers failed tests, missing routes, broken auth, cross-company leak, failed STLoads sync, unverified migrations, missing rollback path, failed Code Engine smoke checks, release documentation, explicit resolution before deploy, blocker owner, and risk label requirements. Route impact covers `GET /api/auth/session`, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/search`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and `POST /api/loadboard/stloads/webhooks/status`.
Loads manual QA credential policy is documented in `docs/loads-manual-qa-credential-policy.md` and adds no backend route. The policy states that credentials are never stored in the repo, screenshots, logs, fixtures, or release notes; smoke tests must use environment variables or secret manager references; and teams must rotate any credential accidentally exposed before production signoff. Route impact covers `GET /api/auth/session`, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/search`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and `POST /api/loadboard/stloads/webhooks/status`.
Loads production signoff checklist is documented in `docs/loads-production-signoff-checklist.md` and adds no backend route. The checklist requires engineering signoff, ops signoff, dispatcher signoff, business signoff, tests, migrations, route contracts, tenant isolation, rollback, Code Engine evidence, secrets validation, monitoring checks, smoke tests, workflow correctness, and release documentation before deployment. Route impact covers `GET /api/auth/session`, `GET /api/loadboard/loads`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, and `POST /api/loadboard/stloads/push?load_id={load_id}`.
Dashboard rate limiting runs after authentication and permission checks and before dashboard database work. Route families use independent buckets: search/data routes `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/preferences`, `GET /api/dashboard/layouts`, and `GET /api/dashboard/records/:record_kind/:record_id`; refresh route `POST /api/dashboard/refresh`; stream route `GET /api/dashboard/stream`; export route `GET /api/dashboard/export`; action routes `PUT /api/dashboard/preferences`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, and `POST /api/dashboard/actions/push-loadboard`; and bulk route `POST /api/dashboard/bulk`. Limited dashboard requests return HTTP 429 with the standard dashboard error envelope `{ "error": "rate_limited", "message": "Try again shortly", "retryable": true }` and a correlation id header. Dashboard rate-limit denials write sanitized `search_audit_log` events with operation `rate_limited`, route `dashboard_rate_limit`, scope `dashboard`, source `saber_tms`, success `false`, and the route-family tier for audit review when the database is configured.
Dashboard input validation rejects malformed query and mutation payloads before database work. Dashboard route query params validate sort tokens, selected record ids, date fields, date bounds, date ranges, page limits, and cursors; `limit` must be 1-100 and `cursor` must be 0-5000. Unknown optional text filters remain safe text filters, while malformed UUID-only fields such as `selected_id` return `invalid_selected_id`. Mutation routes validate action payloads for record kind, record id UUIDs, required status values, assignee email shape, paired source record kind/id values, and nonempty bulk selections. Malformed dashboard requests return HTTP 400 with stable machine codes such as `invalid_limit`, `invalid_cursor`, `invalid_sort`, `invalid_dashboard_record_kind`, `invalid_dashboard_record_id`, `invalid_dashboard_action`, `invalid_dashboard_assignee`, and `invalid_dashboard_bulk_selection`.
Dashboard database query layer uses typed SQL hydration functions for all dashboard sections: `GET /api/dashboard/summary` uses `dashboard_summary` with `DashboardSummaryCounts`; `GET /api/dashboard/loads` uses `dashboard_loads` with `DashboardLoadRow` plus company-scoped `documents`, `invoices`, accounting task readiness hydration, `load_events` tracking readiness hydration, and unread `messages` count hydration; `GET /api/dashboard/exceptions` uses `dashboard_exceptions` with `DashboardExceptionRow`; `GET /api/dashboard/tasks` uses `dashboard_tasks` with `DashboardTaskRow`; `GET /api/dashboard/health` uses `dashboard_health`; `GET /api/dashboard/activity` uses `dashboard_activity` with `DashboardActivityRow`; and `GET /api/dashboard/preferences` plus `GET /api/dashboard/layouts` use `dashboard_preferences_from_db` with `DashboardPreferencesRow`. Tenant data queries remain company-scoped except user-owned preferences, which are keyed by authenticated user id and store company name for audit/filtering. Local verification fixture `backend/fixtures/dashboard_query_seed.sql` seeds summary, loads, exceptions, tasks, health readiness, activity, and preferences domains for PostgreSQL-backed dashboard testing.
Dashboard migration `0019_dashboard_operational_tables.sql` adds `dashboard_saved_layouts`, `dashboard_audit_events`, and optional `dashboard_health_snapshots`; adds `dashboard_preferences_company_user_idx`; and keeps dashboard operational data company-scoped. Rollback SQL is documented in `docs/migration-rollbacks/0019_dashboard_operational_tables.sql`, and migration order is documented in `docs/dashboard-migrations.md`. No new HTTP route is introduced by the migration; existing dashboard routes continue to use `/api/dashboard/preferences`, `/api/dashboard/layouts`, `/api/dashboard/health`, and dashboard action/audit route families.
Dashboard migration `0020_dashboard_indexes.sql` adds production indexes for dashboard company/status/owner/due/pickup/delivery/updated/source-id access patterns. It covers `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/preferences`, `GET /api/dashboard/layouts`, and future persisted `GET /api/dashboard/health` snapshots. Expected query-plan checks are documented in `docs/dashboard-query-plans.md` and use `EXPLAIN (ANALYZE, BUFFERS)`. No new HTTP route is introduced by the index migration.
Loads migration `0024_loads_query_indexes.sql` adds production indexes for Loads company/status/owner/customer/origin/destination/updated access patterns, plus partial expression indexes for pickup, delivery, carrier, reference, tracking, STLoads state, and load document readiness. It covers `GET /api/loadboard/loads`, `GET /api/loadboard/loads/export`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, and `GET /api/loadboard/loads/:id/documents`. Expected query-plan checks are documented in `docs/loads-query-plans.md` and use `EXPLAIN (ANALYZE, BUFFERS)`. No new HTTP route is introduced by the index migration.
Loads performance budgets are documented in `docs/loads-performance-budgets.md`. The budgets cover list, detail, refresh, export, STLoads handoff, browser virtualization, maximum expected row counts, load testing evidence, performance risks, and production signoff gates. Route coverage includes `/loads`, `/loads?limit={1-100}&cursor={offset}`, `/loads?selected_id={load_id}&inspector=open`, `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `GET /api/loadboard/loads/:id/events`, `GET /api/loadboard/loads/:id/notes`, `GET /api/loadboard/loads/:id/attachments`, `GET /api/loadboard/loads/:id/documents`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/export`, and `POST /api/loadboard/stloads/push?load_id={load_id}`. This governance document adds no new backend route.
Dashboard migration risk classification is documented in `docs/dashboard-migration-risk-classification.md`. The classification covers `0018_dashboard_preferences.sql`, `0019_dashboard_operational_tables.sql`, `0020_dashboard_indexes.sql`, `0021_task_source_record_refs.sql`, `0022_load_assignment.sql`, and `0023_dashboard_idempotency_keys.sql`; labels each migration as low risk, medium risk, or high risk; identifies blocking migration, destructive migration, and backfill migration status; and requires rollback notes before production deploy. This governance document adds no backend route. It records route impact for `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/actions/create-task`, and `POST /api/dashboard/actions/assign`.
Dashboard load testing is documented in `docs/dashboard-load-testing.md`. The load test plan covers initial load, refresh, filters, pagination, and exports against realistic company-scoped record volumes for small company, operating company, and large company profiles, with cross-company isolation verification. This governance document adds no backend route. It records load-test route coverage for `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/refresh`, and `GET /api/dashboard/export`. Required evidence includes p95, p99, error rate, bottleneck notes, production documentation, and release blocker status before production deploy.
Dashboard browser support is documented in `docs/dashboard-browser-support.md`. The browser matrix covers supported desktop browsers Chrome, Edge, Firefox, and Safari, plus supported mobile browsers iOS Safari and Android Chrome. Manual QA must verify scrolling, tables, inspector, filters, and modals in every supported browser, and unsupported browser behavior must remain safe without demo data, cross-company exposure, executable hidden mutations, credential leaks, or stack traces. This governance document adds no backend route. It records browser verification coverage for `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/refresh`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, and `GET /api/dashboard/export`.
Dashboard WCAG target is documented in `docs/dashboard-wcag-target.md`. The dashboard targets WCAG 2.2 AA and requires verification for contrast, keyboard access, focus visibility, labels, and reduced motion on the dark theme. Failed checks require remediation tasks with owner, user impact, affected section, route or frontend surface, verification step, and release blocker status. This governance document adds no backend route. It records accessibility route coverage for `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/refresh`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, and `GET /api/dashboard/export`.
Dashboard incident response is documented in `docs/dashboard-incident-response.md`. The runbook covers dashboard outage, stale data, failed loadboard sync, and database errors; names Code Engine logs, Code Engine events, application logs, database logs, Code Engine metrics, database metrics, loadboard metrics, dashboard route metrics, escalation owner roles, and rollback references. This governance document adds no backend route. It records incident route coverage for `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/refresh`, `GET /api/dashboard/stream`, `POST /api/dashboard/actions/push-loadboard`, and `GET /api/dashboard/export`.
Dashboard configuration validation is implemented at startup through `AppConfig::validate_dashboard_startup` and documented in `docs/dashboard-configuration-validation.md`. Startup validation requires `DATABASE_URL`, `DATABASE_SCHEMA`, `RUN_MIGRATIONS=true`, URL-shaped `LOADBOARD_BASE_URL`, `COOKIE_SECURE=true`, and validates optional `DEV_ADMIN_PASSWORD` length. Invalid configuration logs `dashboard configuration invalid` with variable names only and exits before binding the listener, connecting to the database, running migrations, activating developer admin, or serving routes. This adds no backend route. It protects `GET /api/dashboard`, `GET /api/dashboard/summary`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/refresh`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, and `GET /api/dashboard/export`.
Dashboard data quality checks are implemented in admin-only Operational Health through `dashboard_data_quality_health_checks` and documented in `docs/dashboard-data-quality.md`. The checks detect orphaned load references, orphaned task references, orphaned exception references, orphaned document references, orphaned activity references, invalid statuses, and missing company ids. Failures surface only as admin health providers: `data-quality-loads`, `data-quality-tasks`, `data-quality-exceptions`, `data-quality-documents`, `data-quality-activity`, `data-quality-status`, and `data-quality-company`; non-admin dashboard responses continue to clear health records. This adds no backend route. It affects `GET /api/dashboard/health`, admin-visible `GET /api/dashboard` health rows, and `POST /api/dashboard/refresh` when health is requested by an admin.

Dashboard idempotency is implemented through the `idempotency-key` request header and `dashboard_idempotency_keys`, documented in `docs/dashboard-idempotency.md`. Retry-safe routes are `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, and `GET /api/dashboard/export`. The backend reserves the key before side effects, scopes it by user, route, and request hash, stores successful JSON or CSV responses, and replays exact retries with `x-sabertms-idempotency-replay: true`. Missing or malformed keys return `dashboard_idempotency_required`, reused keys with different payloads return `dashboard_idempotency_conflict`, and repeated in-flight keys return `dashboard_idempotency_in_progress`. This adds no HTTP route; it adds migration `backend/migrations/0023_dashboard_idempotency_keys.sql` with rollback `docs/migration-rollbacks/0023_dashboard_idempotency_keys.sql`.
Dashboard pagination consistency is documented in `docs/dashboard-pagination-consistency.md`. Paginated dashboard routes are `GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, and `GET /api/dashboard/activity`; `POST /api/dashboard/refresh` reuses those section contracts and does not add a separate cursor shape. Load Console, Exceptions, My Work, and Activity use deterministic ordering with stable id tie-breakers so equal timestamps or sort values do not shuffle within a page. `GET /api/dashboard` accepts valid UUID `selected_id` values for selected-load hydration and the frontend drops malformed selected ids before requesting the backend. Search and sort transitions reset `cursor`; pagination links preserve filters and only change the cursor.
Dashboard contract tests are documented in `docs/dashboard-contract-tests.md`. Backend contract tests in `backend/src/api/dashboard_types.rs` verify the `dashboard.v1` envelope, route documentation alignment, nested readiness fields, warnings, bulk state, and optional cursor fields. Frontend contract tests in `frontend/src/pages/dashboard.rs` deserialize backend-shaped payloads and verify backwards-compatible optional fields can be omitted without breaking `/dashboard`. The route drift surface covers `GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/health`, `GET /api/dashboard/activity`, `GET /api/dashboard/records/:record_kind/:record_id`, and `POST /api/dashboard/refresh`. This adds no backend route.
Dashboard post-deploy smoke testing is documented in `docs/dashboard-post-deploy-smoke-test.md`. The smoke test verifies login, dashboard load, refresh, filters, inspector hydration, permissions, one safe action, absence of demo records, and a release notes entry after Code Engine deployment. Route coverage includes `/`, `/login`, `/dashboard`, `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/records/:record_kind/:record_id`, and `POST /api/dashboard/actions/create-task`. This adds no backend route.
Dashboard monitoring alerts are documented in `docs/dashboard-monitoring-alerts.md`. The alert plan covers route error rate, route latency, stale data, loadboard failures, database failures, performance-budget thresholds, and alert owners for ops, backend, loadboard, and database response. Route coverage includes `GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/stream`, `POST /api/dashboard/refresh`, and `POST /api/dashboard/actions/push-loadboard`. This adds no backend route.
Dashboard export controls are documented in `docs/dashboard-export-controls.md`. `GET /api/dashboard/export` requires `search.export` or `search.admin`, denies missing permission with `dashboard_export_forbidden`, caps export size with max rows `DASHBOARD_EXPORT_MAX_ROWS`, rate limits export frequency through the dashboard export bucket, and audits every attempt to `search_audit_log` with actor, company, filters, row count, max rows, frequency bucket, correlation id, and success state. This adds no backend route.
Dashboard retention compliance is documented in `docs/dashboard-retention-compliance.md`. Retention classes cover dashboard audit events in `dashboard_audit_events` and dashboard-scoped `search_audit_log`, dashboard export audit metadata in `search_audit_log`, activity rows in `load_events` and related dashboard activity sources, and optional `dashboard_health_snapshots`. Cleanup is owned by a scheduled cleanup task outside request handling and must honor company and regulatory requirements plus retention holds. Route impact covers `GET /api/dashboard`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, `GET /api/dashboard/stream`, `POST /api/dashboard/refresh`, `GET /api/dashboard/records/:record_kind/:record_id`, and dashboard action/audit route families. This adds no backend route.
Dashboard disaster recovery validation is documented in `docs/dashboard-disaster-recovery-validation.md`. The validation covers database restore, Code Engine rollback, preference recovery, audit data recovery, recovery gaps, restore point, last known good revision, and last known good image before production signoff. Route impact covers `/`, `/login`, `/dashboard`, `GET /api/auth/session`, `GET /api/dashboard`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, `POST /api/dashboard/refresh`, and `GET /api/dashboard/records/:record_kind/:record_id`. This adds no backend route.

Dashboard task dependency labels are documented in `docs/dashboard-task-dependencies.md`. The dependency map records API prerequisites, migration prerequisites, UI tasks, release controls, and signoff ordering before production release. Route impact covers `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, and `GET /api/dashboard/stream`. This adds no backend route.

Dashboard owner labels are documented in `docs/dashboard-owner-labels.md`. The owner map covers frontend owner, backend owner, middleware owner, database owner, docs owner, QA owner, DevOps owner, release owner, and task labels for `owner: release`, `owner: qa`, `owner: devops`, and `owner: engineering`. Route impact covers `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, and `GET /api/dashboard/stream`. This adds no backend route.

Dashboard risk labels are documented in `docs/dashboard-risk-labels.md`. The risk map covers `risk: migration`, `risk: security`, `risk: performance`, `risk: production deploy`, `risk: external dependency`, extra verification, and high-risk tasks. Route impact covers `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, `GET /api/dashboard/stream`, and `POST /api/loadboard/stloads/push`. This adds no backend route.

Dashboard v1 production scope is documented in `docs/dashboard-v1-production-scope.md`. The scope map covers `scope: v1 required`, `scope: v1 release blocker`, `scope: later hardening`, release blocker handling, and non-v1 work that is not a release blocker unless it exposes a safety issue. Route impact covers `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, `GET /api/dashboard/stream`, and `POST /api/loadboard/stloads/push`. This adds no backend route.

Dashboard production blockers are documented in `docs/dashboard-production-blockers.md`. The blocker policy covers failed tests, missing route docs, unverified migrations, demo data, broken auth, cross-company leak risk, failed Code Engine smoke test, release documentation, and explicit resolution before deploy. Route impact covers `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, `GET /api/dashboard/stream`, `GET /api/dashboard/records/:record_kind/:record_id`, and `POST /api/loadboard/stloads/push`. This adds no backend route.

Dashboard manual QA credential policy is documented in `docs/dashboard-manual-qa-credential-policy.md`. The policy states that credentials are never stored in the repo, manual QA and smoke tests must use environment variables or secret manager references, developer admin credentials must be temporary and environment-controlled, and any accidentally exposed credential must rotate before production signoff. Route impact covers `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, `GET /api/dashboard/stream`, and `POST /api/loadboard/stloads/push`. This adds no backend route.

Dashboard production signoff checklist is documented in `docs/dashboard-production-signoff-checklist.md`. The checklist requires engineering signoff, ops signoff, business signoff, dispatcher signoff, tests, migrations, route contracts, rollback evidence, Code Engine checks, secrets validation, monitoring checks, smoke tests, and release documentation before deployment. Route impact covers `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/activity`, `GET /api/dashboard/health`, `GET /api/dashboard/export`, `GET /api/dashboard/stream`, `GET /api/dashboard/records/:record_kind/:record_id`, and `POST /api/loadboard/stloads/push`. This adds no backend route.
Dashboard cache policy is documented in `docs/dashboard-cache-policy.md`. Cacheable routes are `GET /api/dashboard/summary` with a 15-second company-scoped TTL, `GET /api/dashboard/health` with a 30-second user-permission-scoped TTL, and `GET /api/dashboard/activity` with a 10-second company-scoped TTL. `GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `GET /api/dashboard/records/:record_kind/:record_id`, `GET /api/dashboard/export`, and `GET /api/dashboard/stream` are not cached. Mutations that invalidate cacheable dashboard sections are `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/bulk`, and `POST /api/dashboard/refresh`. Preference and layout writes are not cache invalidators because those routes are user-owned and not cached.
Dashboard loadboard integration fields are surfaced on `GET /api/dashboard`, `GET /api/dashboard/loads`, and `GET /api/dashboard/records/load/:record_id` load records. Load rows include `loadboard_source_id`, `push_status`, `loadboard_last_sync_at`, `loadboard_sync_error`, and `loadboard_route_target`. `loadboard_route_target` points directly to the STLoads portal load URL when a pushed/queued/posted load has a source id, and the `/dashboard` Load Console exposes these values through the Board column without adding a new backend route.
Dashboard inspector history is stored per user in browser local storage under `sabertms.dashboard.inspector-history.{lowercase_user_email}` and falls back to `sabertms.dashboard.inspector-history.workspace` until `/api/auth/session` returns. The inspector shows a Recent list for reopening recently inspected records, stores newest records first, de-duplicates by `{record_kind}:{record_id}`, caps history at eight records, and removes records when `GET /api/dashboard/records/:record_kind/:record_id` returns 401, 403, 404, or returns an envelope without the selected record. No additional backend route is introduced for inspector history.
Dashboard selected rows are preserved across refresh by matching refreshed records on stable record kind plus record id. The selected inspector record is updated from the refreshed row when the same record still exists and cleared when the record is absent.
`/dashboard` defines stable load-console row state classes for future dashboard rows: `dashboard-row`, `dashboard-row-selected`, and `dashboard-row-disabled`. Hover and keyboard focus styles are CSS-owned so selected, hover, focus, and disabled states remain visually distinct on the dark theme without rendering demo rows.
`/dashboard` reads active dashboard filters from URL query parameters and renders terse filter chips for `q`, `section`, `status`, `owner`, `exception`, `date_range`, `date_field`, `date_from`, `date_to`, `customer`, `carrier`, and `loadboard_scope`.
`/dashboard` submits the header search input to `/dashboard?q={value}` while preserving active dashboard filters and non-dashboard query state. Blank search submissions remove only `q`; dashboard API refreshes forward nonblank dashboard filter keys to `GET /api/dashboard`.
`/dashboard?section={section_id}` renders only the selected dashboard section when the section id is known and permitted for the authenticated user. Unknown section ids fall back to the user's normal dashboard layout. Removing the Section filter chip clears only `section` and preserves unrelated query parameters.
`/dashboard?status={status}` filters Load Console rows by load status when the status is one of entered, covered, dispatched, in-transit, delivered, or cancelled. The same status parameter filters Exceptions rows by severity when the value is critical, high, medium, or low. Blank or unknown status values keep the affected section unfiltered, and clearing the Status chip removes only `status`.
`/dashboard?owner={owner}` filters Load Console, Exceptions, and My Work rows by owner id or email using normalized exact matching. My Work defaults to the signed-in operator when `owner` is absent; explicit owner filters override that default so admin-wide owner views remain intentional.
`/dashboard?exception={exception}` filters Exceptions rows when the value is late_pickup, late_delivery, missing_document, billing_hold, or carrier_issue; hyphenated and spaced aliases are normalized to the same planned exception class. Unknown exception values leave Exceptions unfiltered, and clearing the Exception chip removes only `exception`.
`/dashboard?customer={customer_id}&carrier={carrier_id}` filters Load Console rows by backend customer and carrier UUIDs. Customer and carrier chips resolve their display labels from the returned dashboard load records, fall back to the raw id until data is available, and ignore malformed id values client-side. Backend dashboard load queries keep customer and carrier id filters company-scoped through the load/customer join and load event carrier data.
`/dashboard?date_field={pickup|delivery}&date_from={YYYY-MM-DD}&date_to={YYYY-MM-DD}` filters Load Console rows by pickup or delivery window. `date_from` is inclusive, `date_to` is inclusive in the browser and normalized to an exclusive next-day upper bound in PostgreSQL for date-only values. Invalid date fields, invalid dates, or reversed ranges are rejected before querying.
`/dashboard?loadboard_scope={internal|stloads|posted|queued|withdrawn|closed}` filters Load Console rows by load board state. `internal` returns loads with no recorded loadboard source or push status, `stloads` returns loads with a StLoads/loadboard source id, and pushed-to-loadboard states match the latest loadboard event `push_status`. Aliases `stloads-originated`, `pushed`, and `pushed-to-loadboard` are accepted by the backend for integration URLs.
`/dashboard?limit={1-100}&cursor={offset}` pages the Load Console section only. `cursor` is a numeric offset returned from the dashboard API as `next_cursor`; `limit` defaults to 25. The frontend omits invalid pagination values before calling `GET /api/dashboard`, preserves selected rows across page navigation when the selected load is present in the new page, and hides pagination controls when no load-console rows are rendered.
`/dashboard?sort={sort_key}` sorts the Load Console section from clickable table headers and resets `cursor` when the sort changes. Supported sort keys are `updated_desc`, `updated_asc`, `load_asc`, `load_desc`, `status_asc`, `status_desc`, `customer_asc`, `customer_desc`, `origin_asc`, `origin_desc`, `destination_asc`, `destination_desc`, `pickup_asc`, `pickup_desc`, `delivery_asc`, `delivery_desc`, `carrier_asc`, and `carrier_desc`; legacy `status` and `customer` aliases are accepted as ascending sort.
`/dashboard` defines Load Console column metadata in the frontend for id, label, data type, optional sort keys, optional permission requirement, required state, and identity state. Current columns are load, status, customer, origin, destination, pickup, delivery, carrier, board, docs, acct, track, msg, owner, and updated. `acct` requires `search.accounting`; `track` requires `search.loads`; `msg` requires `search.documents`; `load` and `status` are required identity columns and cannot be hidden through storage restore or column toggles. Unknown and duplicate stored column ids are ignored. This metadata does not add a backend route.
Active dashboard filter summary is hidden when no dashboard filters are active. When filters are active, it shows a terse filter count, one removable chip per active filter, and `Clear all`. Filter chips remove their own query parameter when clicked. `Clear all` removes only dashboard filter parameters and preserves unrelated query parameters.
`/dashboard` renders an advanced filter drawer opened from the command bar Filters command. The drawer edits `section`, `status`, `owner`, `exception`, `date_range`, `date_field`, `date_from`, `date_to`, `customer`, `carrier`, and `loadboard_scope`, applies them by navigating to the equivalent `/dashboard?...` URL, preserves unrelated query parameters, and removes blank filter values. `date_range=today`, `tomorrow`, and `this_week` resolve to concrete `date_from` and `date_to` values on apply. `date_range=custom` supports `date_field=pickup` and `date_field=delivery`; invalid custom ranges are rejected client-side. No backend route is required.
Dashboard section headers expose section-owned actions. Every section renders `Refresh` and `More`; filterable sections (`load-console`, `exceptions`, `my-work`, and `activity`) also render `Filter`, which navigates to `/dashboard?section={section_id}`. `summary` and `operational-health` omit Filter because it does not apply. `More` contains layout and visibility controls.
Dashboard section count badges are rendered only when live dashboard data supplies counts. Supported count sections are `load-console`, `exceptions`, `my-work`, `operational-health`, and `activity`; `summary` does not render a count badge. Missing counts render no badge and no demo or placeholder counts.
`/dashboard` supports keyboard operations when focus is not inside an editable control: `/` focuses the dashboard search input, `r` refreshes dashboard state, ArrowUp and ArrowDown move selection within available dashboard records, Enter opens the selected record route, and Escape clears the selected inspector record. Escape remains available while editing.
`/dashboard` renders a keyboard help modal opened from the command bar Help command. The modal lists only current dashboard shortcuts from the same shortcut source used by the dashboard UI. Escape closes keyboard help before clearing the inspector selection; the modal close button also dismisses it. No backend route is required.
`/dashboard` renders a compact command bar with Refresh, Density, Columns, Filters, Reset, Export, Bulk, and Help commands. Export remains disabled until dashboard records are available. Bulk remains disabled until at least one record is selected. Columns opens the load-console section so its column controls stay reachable. Filters opens the advanced filter drawer. Reset opens the reset confirmation. Help opens the keyboard help modal.
`/dashboard` detects browser online/offline state with `navigator.onLine` and `online`/`offline` browser events. Offline mode renders a terse dashboard banner, keeps already rendered read-only records visible, disables mutation commands including Reset and Bulk, blocks bulk/reset confirmation actions while offline, and skips preference API writes until connectivity returns. This is frontend-only and adds no backend route.
`/dashboard` mobile behavior is frontend-only and requires no backend route. At tablet widths the left navigation rail becomes a bounded scrollable top rail with horizontal nav groups, the dashboard inspector opens as a fixed full-height sheet, and dashboard table wrappers keep horizontal scrolling with real table layout so load-console columns remain scannable.
`/dashboard` defines stable visual classes for load status, exception severity, and provider state. Load status classes cover entered, covered, dispatched, in-transit, delivered, cancelled, and neutral. Severity classes cover critical, high, medium, low, and neutral. Provider state classes cover online, degraded, offline, stale, and neutral.
`/dashboard` acceptance criteria are documented in `docs/dashboard-acceptance-criteria.md`. The criteria cover Summary, Load Console, Exceptions, My Work, Operational Health, Activity, Inspector, and Preferences across empty, loading, loaded, error, permission-denied, and stale states. This governance document adds no backend route; it records route evidence for `GET /api/dashboard`, section routes, selected-record hydration, inspector actions, preferences, layouts, refresh, export, and stream usage.
`/dashboard` ready and done standards are documented in `docs/dashboard-ready-done-standards.md`. The standards define ready-to-start gates, definition-of-done gates, route documentation requirements, migration notes, local verification, manual QA, release blockers, and removal rules for `dashboard.md`. This governance document adds no backend route; it names the dashboard route families that must be checked when dashboard code, middleware, migrations, or UI behavior changes.
`/dashboard` release phasing is documented in `docs/dashboard-release-phasing.md`. The phasing document splits dashboard work into v1 production, v1 hardening, and later enhancements, keeps v1 limited to required operator workflows, marks non-v1 work explicitly, and names the v1 route family for dashboard data, selected-record hydration, inspector actions, preferences, refresh, and Code Engine smoke checks. This governance document adds no backend route.
`/dashboard` per-phase rollback planning is documented in `docs/dashboard-per-phase-rollback.md`. The rollback plan covers frontend-only rollback, API rollback, migration rollback, and Code Engine revision rollback for v1 production, v1 hardening, and later enhancements. It requires rollback verification before production deploy and names the affected dashboard route families, including dashboard data, selected-record hydration, inspector actions, export, refresh, auth/session smoke, and Code Engine smoke checks. This governance document adds no backend route.
`/dashboard` defines urgency indicators for future dashboard data without rendering demo alerts. Supported urgency keys are `late-pickup`, `late-delivery`, `overdue-task`, and `failed-health`. Late pickup and late delivery use `dashboard-severity-high`, overdue task uses `dashboard-severity-medium`, and failed health uses `dashboard-severity-critical`, all with `dashboard-urgency-chip`.
`/dashboard` defines compact table cell formatting for future load-console rows. Location cells render `City, ST` while retaining the full location as the title value; timestamp cells use the dashboard timestamp formatter; money cells use grouped currency with tabular numerals; owner cells show the mailbox/user portion while retaining the full owner value. Blank values render `-` with `dashboard-cell-empty`; no placeholder rows are created.
`/dashboard` normalizes backend timestamp strings before display. Near-term timestamps for the current dashboard date render as `Today HH:MM`; historical timestamps render as `YYYY-MM-DD HH:MM`; blank timestamps render `-`. Late durations render as `Due now`, `45m late`, `2h late`, `3h 5m late`, or `1d 1h late` depending on duration.
No demo rows or placeholder records are written for dashboard panel state; empty dashboard sections render section-owned empty states until real dashboard APIs are implemented: `No summary records`, `No load records`, `No exception records`, `No task records`, `No health records`, and `No activity records`. Dashboard panel and load-console table empty states share the same `dashboard-empty-state` surface for spacing, border, color, and terse production copy; no onboarding, demo, placeholder, or marketing language is rendered.
`/dashboard` renders frontend-only loading states for initial dashboard loads and section refreshes. Initial loads render stable skeletons with reserved section dimensions: card-grid sections use `dashboard-skeleton-card` surfaces, and the load-console table preserves its header/column widths while rendering `dashboard-skeleton-table-row` rows. Refreshes with existing section data keep the live rows or cards visible and show a compact `Refreshing` status strip instead of replacing records. Skeleton markup contains no fake load ids, customers, carriers, demo rows, placeholder records, or seeded data. No backend route is required for this loading policy.
`/dashboard` defines section-scoped error states for Summary, Load Console, Exceptions, My Work, Operational Health, and Activity. Failed dashboard API responses that include the dashboard error contract `section` field mark only that section unavailable, render its own `dashboard-section-error` surface with a retry control inside the same panel, and keep other successful sections in their current loading, empty, or loaded state. Retry clears only that section's error and refreshes that section. This uses the existing dashboard error contract and adds no new backend route.
`/dashboard` defines frontend accessibility labels for the command bar, panel actions, inspector controls, filter chips, column controls, loading states, and error retry controls. Keyboard entry remains on the dashboard root, `/` focuses dashboard search, `r` refreshes, ArrowUp/ArrowDown move the selected dashboard record, Enter opens the selected record route, and Escape closes keyboard help before clearing inspector selection. Dark-theme focus-visible styling is explicitly applied to dashboard command, panel, filter, column, inspector, and error controls. No backend route is required for this accessibility policy.
Dashboard API responses use the `dashboard.v1` contract envelope defined in `backend/src/api/dashboard_types.rs`. The envelope fields are `contract_version`, `summary`, `loads`, `exceptions`, `tasks`, `health`, `activity`, `preferences`, nullable `bulk`, nullable `next_cursor`, and `warnings`. Nullable record fields are explicit in the contract: load customer_id/pickup/delivery/carrier_id/carrier/owner/loadboard source/push status/document readiness route targets/accounting readiness route targets/tracking readiness route targets/message indicator route targets, exception owner/updated timestamp, task owner/due/source links, health latency/last checked/failure reason, activity actor/source links/route target, preference active layout id, and bulk message. Load `document_readiness` is an array of `{ kind, label, state, route_target }` for POD, rate confirmation, BOL, invoice, and tender; `state` is `ready`, `pending`, or `missing`. Load `accounting_readiness` is an array of `{ kind, label, state, route_target }` for billing hold, invoice ready, invoice sent, payment issue, and margin review; states are `ready`, `pending`, `issue`, or `clear`, and values are cleared for users without `search.accounting`. Load `tracking_readiness` is an array of `{ kind, label, state, route_target }` for tracking stale, location missing, ETA risk, and carrier update needed; states are `ok`, `stale`, `missing`, `risk`, or `needed`, and values are cleared for users without `search.loads`. Load `message_indicators` is an array of `{ kind, label, unread_count, route_target }` for customer, carrier, and internal unread message counts; values are cleared for users without `search.documents`, and message content is not included. Empty and older responses deserialize with default empty collections and null optional values. These are contract types only today; dashboard data routes remain planned below.
Dashboard API error responses use the dashboard route error contract: `error`, `message`, `correlation_id`, `retryable`, and nullable `section`. Authentication, permission, validation, stale section, rate limit, and server failure paths keep terse operator-facing messages and machine-readable error codes. Retryable is true for rate limits, service unavailable, and server failures; validation, permission, auth, and not-found responses are not retryable. Dashboard JSON error responses also echo the correlation id in `x-correlation-id`.

Current route usage:

```text
GET /api/auth/session
  -> used by /dashboard to scope panel-state persistence to the authenticated user
GET /api/dashboard
  -> authenticated dashboard data envelope using dashboard.v1; `/dashboard` uses this as its frontend data loader, forwards nonblank dashboard URL filters including q/section/status/owner/exception/date/customer/carrier/loadboard_scope plus numeric limit/cursor pagination and validated sort keys, renders only the selected section when `section` is a known permitted section id, filters load-console rows by load status and exception rows by severity from `status` when applicable, filters load-console, exception, and task rows by `owner` when explicit, filters load-console rows by customer_id and carrier_id when those filters are valid UUIDs, filters load-console rows by pickup or delivery window from `date_field`, `date_from`, and `date_to`, filters load-console rows by `loadboard_scope` values `internal`, `stloads`, `posted`, `queued`, `withdrawn`, and `closed`, defaults My Work to the signed-in operator when `owner` is absent, filters exception rows by planned exception classes from `exception`, renders Summary metrics from `summary`, renders load-console table rows from `loads`, renders severity-sorted Exceptions queue rows from `exceptions`, renders overdue-first My Work rows from `tasks`, renders admin-gated Operational Health rows from `health`, renders recency-grouped Activity rows from `activity`, wires load, exception, task, and activity row selection to the inspector, splits summary/load/exception/task/health/activity/preferences into section state, preserves existing summary/rows/records for stale sections, and returns summary, loads, exceptions, tasks, admin-visible health, activity, preferences, nullable bulk, nullable next_cursor, and warnings from PostgreSQL with company scoping
GET /api/dashboard/summary
  -> authenticated dashboard summary; returns active loads, uncovered loads, late pickups, late deliveries, open exceptions, overdue tasks, and last_refreshed_at from PostgreSQL with company scoping; `/dashboard` can render the same fields as the Summary metric grid when supplied by the dashboard.v1 envelope
GET /api/dashboard/loads
  -> authenticated dashboard load console envelope using dashboard.v1; returns loads and next_cursor from PostgreSQL with company scoping, bounded limit/cursor paging, stable sort values for load/status/customer/origin/destination/pickup/delivery/carrier/updated columns, q/status/customer/carrier/date/loadboard_scope filters, customer_id and carrier_id fields for label resolution, assigned owner email from loads.assigned_user_id, pickup_at and delivery_at from schedule event data, loadboard_source_id, push_status, loadboard_last_sync_at, loadboard_sync_error, loadboard_route_target from the latest StLoads/loadboard event data, document_readiness from company-scoped documents/invoices, accounting_readiness from company-scoped invoices and billing/payment/margin tasks when `search.accounting` is present, tracking_readiness from company-scoped load_events using event timestamps and event_data when `search.loads` is present, message_indicators from company-scoped unread messages when `search.documents` is present, and selected_id hydration ordering; `/dashboard` uses this same limit/cursor/sort contract through `GET /api/dashboard` for the Load Console pager and sortable headers
GET /api/dashboard/exceptions
  -> authenticated dashboard exceptions envelope using dashboard.v1; returns exceptions and next_cursor from PostgreSQL with company scoping, owner/status/query filters, and exception filters for late pickup, late delivery, missing document, billing hold, and carrier issue; `/dashboard` renders these records as the Exceptions queue with source-record links and inspector selection
GET /api/dashboard/tasks
  -> authenticated dashboard my-work envelope using dashboard.v1; requires non-empty company scope and returns tasks and next_cursor from PostgreSQL with `tasks.company_name = user.company_name`, bounded `limit` and numeric offset `cursor` paging, stable task sort keys, saved-view filter values `my_tasks`, `unassigned`, `overdue`, `due_today`, `exceptions`, `load_followups`, `document_followups`, `accounting_followups`, and `stloads_issues`, and command-bar filters `q`, `owner`, `status`, `priority`, `queue`, `due`, `type`, `source`, `related_type`, `related`, `sla`, and `escalation`; defaults to tasks assigned to the signed-in operator for `my_tasks` and allows admin owner filtering when permissioned; invoice search joins the current invoices schema through `invoices.id` for invoice tasks and `invoices.load_id` for load tasks while rejecting null-company task bypass; `/dashboard` renders these records as the My Work queue with due state, source links, and inspector selection, and `/tasks` uses the same route as the loadboard-of-record task table data source with compact pagination controls
GET /api/dashboard/health
  -> admin-only authenticated dashboard health envelope using dashboard.v1; returns database, loadboard, search, document, auth, and queue provider states; `/dashboard` renders these records as the Operational Health feed with provider state, last check, latency, failure reason, and stale indicators
GET /api/dashboard/activity
  -> authenticated dashboard activity envelope using dashboard.v1; returns activity and next_cursor from PostgreSQL with company scoping across load, task, document, message, accounting, and loadboard domains using backend timestamps; `/dashboard` sorts these records newest first, groups them by recency, suppresses duplicate chatter, shows actor/source/timestamp/route target, and hydrates the inspector from selected activity rows
GET /api/dashboard/preferences
  -> authenticated dashboard preferences envelope using dashboard.v1; /dashboard loads this after session resolution and uses it for persisted layout, density, columns, panel state, inspector state, active layout, and saved layouts for the signed-in user
PUT /api/dashboard/preferences
  -> authenticated dashboard preferences upsert using dashboard.v1; /dashboard debounces writes for layout, density, columns, panel state, inspector state, active layout, and saved layouts per signed-in user and company, with local storage fallback only when the API is unavailable
GET /api/dashboard/layouts
  -> authenticated dashboard saved layouts envelope using dashboard.v1; returns preferences.saved_layouts for the signed-in user from dashboard_preferences
POST /api/dashboard/layouts
  -> authenticated dashboard saved layout create/upsert using dashboard.v1; persists a mutable saved layout into preferences.saved_layouts for the signed-in user
PUT /api/dashboard/layouts/:layout_id
  -> authenticated dashboard saved layout update using dashboard.v1; replaces the matching mutable saved layout id inside preferences.saved_layouts for the signed-in user
DELETE /api/dashboard/layouts/:layout_id
  -> authenticated dashboard saved layout delete using dashboard.v1; removes the matching mutable saved layout id and resets active_layout_id to default when needed
POST /api/dashboard/refresh
  -> authenticated dashboard refresh envelope using dashboard.v1; accepts optional body { sections: [] }, refreshes requested dashboard sections, omits admin health for non-admin users, returns stale_section warnings for section-level failures, and echoes/creates x-correlation-id on the response
GET /api/dashboard/records/:record_kind/:record_id
  -> authenticated dashboard selected-record hydration envelope using dashboard.v1; supports load, task, exception, health, and activity inspector records, applies company scope and task ownership/admin rules, requires admin for health records, returns 400 for invalid kind/id, and returns 404 {"error":"dashboard_record_not_found"} when the record disappears
POST /api/dashboard/actions/create-task
  -> authenticated dashboard action using dashboard.v1; requires search.read, creates a company-scoped task, validates optional load/task/exception/activity source record company scope or known operational-health provider scope, persists source_record_ref for durable non-UUID source links, optionally assigns to a user in the same company, and returns the created task plus bulk counts
POST /api/dashboard/actions/assign
  -> authenticated dashboard action using dashboard.v1; requires search.admin, assigns load, task, or exception records to a user in the same company, validates record company scope, writes assignment audit metadata, and returns the updated load/task/exception plus bulk counts
POST /api/dashboard/actions/status
  -> authenticated dashboard action using dashboard.v1; requires search.loads for loads or search.admin for task/exception records, validates company scope, updates status, and returns the updated record plus bulk counts
POST /api/dashboard/actions/push-loadboard
  -> authenticated dashboard loadboard action using dashboard.v1; requires search.loads, validates CSRF and company scope, rejects delivered/closed/cancelled loads and loads already queued/posted/published/synced/closed on STLoads, writes load_events event_type=stloads_push_queued with push_status=queued and loadboard_source_id=stloads, records the integration route as POST /api/loadboard/stloads/push, writes dashboard_push_loadboard audit entries, and returns the updated load plus bulk counts for /dashboard inspector feedback
POST /api/dashboard/bulk
  -> authenticated dashboard bulk action using dashboard.v1; accepts selected record ids for status or assignment actions, validates ids server-side, applies company scope and permissions per record, skips duplicate ids, and returns succeeded, failed, skipped, and changed counts
GET /api/dashboard/export
  -> authenticated dashboard CSV export; supports `section=loads`/`load-console`, `section=exceptions`, and `section=tasks`, applies existing dashboard filters with company scope, requires `search.export` or `search.admin`, caps max rows through `DASHBOARD_EXPORT_MAX_ROWS`, rate-limits export frequency through the dashboard export bucket, writes search_audit_log export events with actor, company, filters, row count, max rows, frequency bucket, and correlation id, and returns text/csv attachments

GET /api/dashboard/export?section=tasks
  -> authenticated task CSV export over the existing dashboard export route; requires `search.export` or `search.admin`, applies task filters with company scope, caps rows through `DASHBOARD_EXPORT_MAX_ROWS`, uses the dashboard export rate-limit bucket, writes sanitized `search_audit_log` metadata with task filter values and allowlisted columns, excludes restricted task fields, and returns `saber-dashboard-tasks.csv`
GET /api/dashboard/stream
  -> authenticated dashboard polling stream contract using dashboard.v1; accepts optional comma-separated `sections`, reuses dashboard refresh company scope and admin health gating, returns aggregate changed counts in `bulk`, stale section notifications in `warnings`, and supports regular polling as the fallback to long-lived streaming
```

### Current Saber Nav Groups

Operations:

```text
Search
Dashboard
Loads
Tasks
Load Boards
Tracking
LTL Orders
EDI / Tenders
Documents
Doc Templates
```

Network:

```text
Customers
Shippers
Assets
Carriers
Locations
```

Finance:

```text
Rates
Reporting
Accounting
Factoring
Carrier Payments
IFTA
Fuel
```

Admin:

```text
Settings
Integrations
Compliance
Audit
Search Quality
```

Support:

```text
Help
Messages
Contact Log
```

## Current STLoads Rust-Port Routes

### Frontend Pages

```text
/
/dashboard
/loads
/loads/new
/loads/:load_id/edit
/loads/:load_id
/execution/legs/:leg_id
/chat
/profile
/desk/:desk_key
/auth/login
/admin-login
/auth/register
/auth/verify-otp
/auth/forgot-password
/auth/reset-password
/auth/onboarding
/admin
/admin/payments
/admin/master-data
/admin/onboarding-reviews
/admin/account-lifecycle
/admin/users
/admin/users/role/:role_key
/admin/change-password
/admin/loads
/admin/loads/:load_id
/admin/roles
/admin/stloads
/admin/stloads/operations
/admin/stloads/reconciliation
```

### STLoads User Nav / Subnav

General:

```text
Dashboard -> /dashboard
```

Load Management:

```text
My Loads -> /loads
Create Load -> /loads/new
```

Dispatch Desks:

```text
Quote Desk -> /desk/quote
```

STLOADS Integration:

```text
STLOADS Ops -> /admin/stloads
Reconciliation -> /admin/stloads/reconciliation
```

Communication:

```text
Messages -> /chat
```

Account:

```text
My Profile -> /profile
Onboarding -> /auth/onboarding
Admin -> /admin
```

### STLoads Backend Route Groups

Root health:

```text
GET /health
```

Auth:

```text
GET  /auth
GET  /auth/health
GET  /auth/roles
GET  /auth/permissions
GET  /auth/account-statuses
GET  /auth/session-contract
GET  /auth/rbac-contract
GET  /auth/public-role-counts
GET  /auth/session
POST /auth/login
POST /auth/logout
POST /auth/register
POST /auth/verify-otp
POST /auth/otp/resend
POST /auth/forgot-password
POST /auth/reset-password
GET  /auth/onboarding-screen
POST /auth/onboarding
GET  /auth/profile-screen
POST /auth/profile
POST /auth/change-password
POST /auth/profile/documents/upload
POST /auth/profile/documents/{document_id}
POST /auth/profile/documents/{document_id}/upload
POST /auth/profile/documents/{document_id}/verify-blockchain
POST /auth/profile/documents/{document_id}/delete
POST /auth/onboarding/documents/upload
GET  /auth/onboarding/documents/{document_id}/file
```

Dispatch:

```text
GET  /dispatch
GET  /dispatch/health
GET  /dispatch/contract
GET  /dispatch/legacy-statuses
GET  /dispatch/load-board
GET  /dispatch/load-board?tab={tab}
GET  /dispatch/desk/{desk_key}
POST /dispatch/desk/legs/{leg_id}/follow-up
GET  /dispatch/load-builder
POST /dispatch/loads
GET  /dispatch/loads/{load_id}/builder
POST /dispatch/loads/{load_id}/update
GET  /dispatch/loads/{load_id}
POST /dispatch/loads/{load_id}/documents
POST /dispatch/documents/{document_id}
POST /dispatch/documents/{document_id}/verify-blockchain
POST /dispatch/load-board/{leg_id}/book
```

Required STLoads search route for Saber integration:

```text
GET /api/search?q={query}&limit={limit}
```

Purpose:

```text
Return posted STLoads load board records in a SearchResponse-compatible shape so Saber can merge them into /api/search and proxy them through /api/loadboard/search.
```

Execution:

```text
GET  /execution
GET  /execution/health
GET  /execution/contract
GET  /execution/leg-event-types
GET  /execution/legs/{leg_id}
POST /execution/legs/{leg_id}/actions
POST /execution/legs/{leg_id}/location
```

Marketplace:

```text
GET  /marketplace
GET  /marketplace/health
GET  /marketplace/contract
GET  /marketplace/offer-statuses
GET  /marketplace/chat-workspace
GET  /marketplace/chat-workspace?conversation_id={conversation_id}
POST /marketplace/offers/{offer_id}/review
POST /marketplace/conversations/{conversation_id}/messages
POST /marketplace/conversations/{conversation_id}/read
```

Master data:

```text
GET  /master-data
GET  /master-data/health
GET  /master-data/catalog
GET  /master-data/load-creation
GET  /master-data/screen
POST /master-data/countries
POST /master-data/cities
POST /master-data/load-types
POST /master-data/equipments
POST /master-data/commodity-types
POST /master-data/locations
POST /master-data/countries/delete
POST /master-data/cities/delete
POST /master-data/load-types/delete
POST /master-data/equipments/delete
POST /master-data/commodity-types/delete
POST /master-data/locations/delete
```

Payments:

```text
GET  /payments
GET  /payments/health
GET  /payments/contract
GET  /payments/escrow-statuses
GET  /payments/webhook-events
POST /payments/legs/{leg_id}/fund
POST /payments/legs/{leg_id}/hold
POST /payments/legs/{leg_id}/release
POST /payments/connect/onboarding-link
POST /payments/webhooks/stripe
```

TMS / STLoads handoff:

```text
GET  /tms
GET  /tms/health
GET  /tms/contract
GET  /tms/handoff-statuses
GET  /tms/dispatch-statuses
GET  /tms/webhook-surfaces
GET  /tms/reconciliation-actions
POST /tms/push
POST /tms/queue
POST /tms/requeue
POST /tms/withdraw
POST /tms/close
POST /tms/webhook/status
POST /tms/webhook/bulk-status
POST /tms/webhook/cancel
POST /tms/webhook/close
```

Admin:

```text
GET  /admin
GET  /admin/health
GET  /admin/stloads/operations
GET  /admin/stloads/operations?status={status}
GET  /admin/stloads/reconciliation
GET  /admin/stloads/reconciliation?action={action}
POST /admin/stloads/sync-errors/{sync_error_id}/resolve
GET  /admin/users
POST /admin/users
GET  /admin/users/{user_id}/profile
POST /admin/users/{user_id}/profile
POST /admin/users/{user_id}/account
POST /admin/users/{user_id}/delete
GET  /admin/users/role/{role_key}
GET  /admin/roles/permissions
POST /admin/roles/{role_key}/permissions
GET  /admin/onboarding-reviews
POST /admin/users/{user_id}/review
GET  /admin/loads
GET  /admin/loads?tab={tab}
POST /admin/loads/{load_id}/review
```

Realtime:

```text
GET /realtime/ws?token={token}
GET /realtime/ws?token={token}&conversation_id={conversation_id}&topics={topics}
```

## Saber Routes To Create

These routes should be created in Saber TMS to connect the systems cleanly.

### STLoads Connection Settings

```text
GET  /api/integrations/stloads/config
PUT  /api/integrations/stloads/config
POST /api/integrations/stloads/test
GET  /api/integrations/stloads/health
```

Purpose:

```text
Store portal base URL, shared secret reference, environment label, timeout policy, retry policy, and enabled flag.
```

### Publish Load To STLoads

```text
POST /api/loadboard/stloads/queue
POST /api/loadboard/stloads/withdraw
POST /api/loadboard/stloads/close
POST /api/loadboard/stloads/requeue
```

Implemented scaffold:

```text
POST /api/loadboard/stloads/push?load_id={load_id}
POST /api/loadboard/stloads/queue?load_id={load_id}
```

Outbound STLoads targets:

```text
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/push
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/queue
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/withdraw
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/close
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/requeue
```

Minimum `push` payload mapping:

```text
Saber load id -> tms_load_id
Saber tenant/company id -> tenant_id
Saber load number -> external_handoff_id
Customer/account type -> party_type
Mode -> freight_mode
Equipment -> equipment_type
Commodity -> commodity_description
Weight -> weight
Weight unit -> weight_unit
Piece count -> piece_count
Hazmat flag -> is_hazardous
Origin city/state/zip/country/address -> pickup_*
Pickup appointment/window -> pickup_window_*
Destination city/state/zip/country/address -> dropoff_*
Delivery appointment/window -> dropoff_window_*
Target board rate -> board_rate
Currency -> rate_currency
Operator email/id -> pushed_by
Saber module -> source_module
```

### STLoads Sync State In Saber

```text
GET  /api/loadboard/stloads/handoffs
GET  /api/loadboard/stloads/handoffs/:id
GET  /api/loadboard/stloads/events
GET  /api/loadboard/stloads/errors
GET  /api/loadboard/stloads/health
POST /api/loadboard/stloads/errors/:id/resolve
POST /api/loadboard/stloads/handoffs/:id/retry
```

Purpose:

```text
Track what Saber sent, what STLoads accepted, current handoff status, failures, retries, and operator resolution.
```

### STLoads Webhooks Back Into Saber

```text
POST /api/webhooks/stloads/status
POST /api/webhooks/stloads/bulk-status
POST /api/webhooks/stloads/cancel
POST /api/webhooks/stloads/close
POST /api/webhooks/stloads/booked
POST /api/webhooks/stloads/message
```

Purpose:

```text
Receive STLoads lifecycle changes and update Saber load board status, carrier assignment, audit trail, and notifications.
```

### Saber Loadboard Read Model

```text
GET  /api/loadboard/loads
POST /api/loadboard/loads
GET  /api/loadboard/loads/:id
PATCH /api/loadboard/loads/:id/status
GET  /api/loadboard/loads/:id/events
GET  /api/loadboard/loads/:id/stloads
GET  /api/loadboard/search
```

Currently implemented:

```text
GET  /api/loadboard/loads
GET  /api/loadboard/search
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
```

Still needed:

```text
GET /api/loadboard/loads/:id
GET /api/loadboard/loads/:id/events
GET /api/loadboard/loads/:id/stloads
```

## Saber Nav / Subnav To Add

The current `Load Boards` area should become the operator integration surface.

Load Boards main nav:

```text
Board Monitor -> /load-boards
Publish Queue -> /load-boards/publish-queue
STLoads Handoffs -> /load-boards/stloads
Sync Errors -> /load-boards/sync-errors
Webhook Events -> /load-boards/webhooks
```

Loads subnav:

```text
Overview -> /loads/:id
Stops -> /loads/:id/stops
Rates -> /loads/:id/rates
Documents -> /loads/:id/documents
Loadboard -> /loads/:id/loadboard
Events -> /loads/:id/events
```

Integrations subnav:

```text
STLoads -> /integrations/stloads
API Keys -> /integrations/api-keys
Webhook Logs -> /integrations/webhook-logs
Retry Policy -> /integrations/retry-policy
```

Admin subnav:

```text
Users -> /settings/users
Roles -> /settings/roles
Audit -> /audit
Feature Flags -> /settings/features
```

## Implementation Notes

1. Saber should not mirror the entire STLoads UI. It should expose broker/operator controls and link out to the load board portal when a full STLoads workspace is needed.
2. Saber writes to STLoads through TMS handoff routes, not directly into the STLoads database.
3. Saber should persist every outbound request and inbound webhook in local audit tables before and after network calls.
4. Use idempotency keys for push/queue/withdraw/close/requeue.
5. The first production path should be `POST /api/loadboard/stloads/push` in Saber calling the portal route:

```text
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/push
```

Load Boards permission-gate regression coverage adds no backend route. It verifies `/load-boards` frontend behavior for existing route surfaces: financial fields remain hidden without `loads.financials` or admin permission, technical diagnostics remain admin/support-only, mutation controls remain gated for push, withdraw, close, and requeue, and export remains gated over `GET /api/loadboard/loads/export`.

Load Boards operator state regression coverage adds no backend route. It verifies `/load-boards` frontend behavior for filters, sorting, bounded pagination routes, built-in saved views, column preferences, compact density, serialized user preferences, and URL state over existing read routes `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc`, `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc&cursor={cursor}`, and `GET /api/loadboard/stloads/events?limit=75&cursor={cursor}`.

Load Boards production state regression coverage adds no backend route. It verifies `/load-boards` frontend behavior for empty, loading, backend error, stale refresh, partial failure, and degraded STLoads states over existing read and event surfaces, including `GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc` and `GET /api/loadboard/stloads/events?limit=75`.

Load Boards backend company scope tests add no backend route. They verify existing route families require a non-empty authenticated company scope and use company-scoped lookups before returning or mutating Load Boards data: `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`.

Saber-to-STLoads action contract tests add no backend route. They verify the existing action payload and audit contracts for `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, and `POST /api/loadboard/stloads/requeue?load_id={load_id}`. Push and queue responses must return `contract_version`, `load_id`, queued status, and stable route names. Withdraw, close, and requeue responses must return `contract_version`, `load_id`, action, status, operator-safe message, and stable route names while recording `stloads_withdraw_queued`, `stloads_close_queued`, or `stloads_requeue_requested` local handoff facts before external processing. Contract coverage is documented in `docs/loads-stloads-contract-tests.md`.

STLoads webhook event contract tests add no backend route. They verify the existing inbound `POST /api/loadboard/stloads/webhooks/status` payload and recorded event contract for booked, cancelled, closed, message, status update, rate response, and document update events. Covered payload fields include `contract_version`, `load_id`, `event_id`, `status`, `decision`, `normalized_status`, `stloads_state`, and `notification_kind`. Status normalization keeps booked events as `covered`, cancelled events as `cancelled`, closed events as `closed`, message events as `carrier_message`, status update events as `status_update`, rate response events as `rate_response`, and document update events as `document_update`. Contract coverage is documented in `docs/loads-stloads-contract-tests.md`.

Load Boards export contract tests add no backend route. They verify permission checks, filters, redaction, row limits, and audit log creation for the existing `GET /api/loadboard/loads/export` route. Coverage confirms `loads.export` and legacy `search.export` permission acceptance, read-only permission denial, company scope, Loads export rate limiting, selected-id filtering, archive-scope filtering, all operator filters, `LOADS_EXPORT_MAX_ROWS`, profitability redaction, allowlisted CSV headers, `loads_export` audit event creation, route `GET /api/loadboard/loads/export`, operation `export`, selected count, max rows, result count, duration, and correlation id. Contract coverage is documented in `docs/loads-csv-export.md`.

Load Boards migration schema checks add no backend route. They verify that schema support exists for handoff, sync error, webhook event, reconciliation, and audit workflows before Load Boards route code depends on those records. Covered migrations are `backend/migrations/0002_loadboard_core.sql`, `backend/migrations/0008_search_audit.sql`, `backend/migrations/0013_tenant_isolation.sql`, `backend/migrations/0014_standardized_search_audit.sql`, `backend/migrations/0050_task_loadboard_links.sql`, and `backend/migrations/0053_loadboard_webhook_state_columns.sql`. The checks pin `loads`, `load_events`, `search_audit_log`, `task_loadboard_links`, STLoads webhook state columns, company-scope indexes, audit route fields, and reconciliation indexes. Schema coverage is documented in `docs/loadboards-migration-schema-checks.md`.

Load Boards production runbook is documented in `docs/loadboards-runbook.md` and adds no backend route. The runbook covers STLoads outage, push failures, webhook backlog, credential failure, duplicate remote loads, reconciliation drift, recovery actions, rollback steps, smoke test commands, and credential-safe evidence handling. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, lifecycle routes, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, and `POST /api/loadboard/stloads/webhooks/status`. STLoads remains the load board of record; runbook recovery must not bypass explicit STLoads handoff routes or local Saber audit evidence.

Load Boards post-deploy smoke checks are documented in `docs/loadboards-post-deploy-smoke-test.md` and automated by `scripts/loadboards-post-deploy-smoke.ps1`. The checks add no backend route and call only read-only surfaces: `/load-boards`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs?limit=25`, `GET /api/loadboard/stloads/errors?limit=25`, `GET /api/loadboard/stloads/events?limit=25`, and `GET /api/loadboard/loads?archive_scope=all&limit=10&stloads_state=posted`. No mutation route is allowed. Failed page load, failed health route, failed handoffs route, failed sync errors route, failed webhook events route, failed safe read-only filtered query, cross-company data, exposed provider payloads, or leaked credentials are release blockers.

Load Boards production blockers are documented in `docs/loadboards-production-blockers.md` and add no backend route. Release is blocked by failed route docs, missing company scope, missing idempotency, missing audit log, exposed raw payloads, demo data, broken permissions, failed tests, or failed Code Engine smoke test. Covered route surfaces are `/load-boards`, `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/loads/export`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, lifecycle routes, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, `POST /api/loadboard/stloads/webhooks/status`, and `POST /api/loadboard/loads/bulk`. Closure requires owner, evidence, route documentation, company-scope proof, `idempotency-key` proof, sanitized `search_audit_log` proof, operator-safe output, permission proof, passing focused tests, passing `scripts/loadboards-post-deploy-smoke.ps1`, and rollback evidence. STLoads remains the load board of record.

Load Boards acceptance criteria are documented in `docs/loadboards-acceptance-criteria.md` and add no backend route. The criteria require `/load-boards` to manage end-to-end STLoads handoffs without exposing computer-speak to operators or bypassing STLoads as the load board of record. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, and `POST /api/loadboard/stloads/webhooks/status`. Acceptance requires plain English operator-safe copy, no demo data, company scope, permissions, `idempotency-key`, `x-sabertms-csrf: loads.v1`, sanitized `search_audit_log` evidence, passing focused tests, passing Code Engine smoke checks, and no direct STLoads database writes.

Load Boards carrier response workflow is documented in `docs/loadboards-carrier-response-workflow.md`. Planned response surfaces are `GET /api/loadboard/stloads/carrier-responses`, `GET /api/loadboard/stloads/carrier-responses/:id`, `POST /api/loadboard/stloads/carrier-responses/:id/accept`, `POST /api/loadboard/stloads/carrier-responses/:id/reject`, and `POST /api/loadboard/stloads/carrier-responses/:id/counter`; local follow-up continues to use `POST /api/dashboard/actions/create-task`, and STLoads response webhooks continue through `POST /api/loadboard/stloads/webhooks/status`. The workflow covers STLoads offers, counteroffers, accept, reject, expired responses, duplicate carrier interest, and operator follow-up state using plain English operator-safe labels. Writes require company scope, permission, `idempotency-key`, `x-sabertms-csrf: loads.v1`, rate limiting, and sanitized `search_audit_log` evidence. STLoads remains the load board of record; Saber TMS must not directly write STLoads database tables or render demo carrier response rows.

Load Boards carrier response table columns are defined in `docs/loadboards-carrier-response-workflow.md` and add no backend route beyond the planned `GET /api/loadboard/stloads/carrier-responses` read model. Required operator columns are Carrier, Offer amount, Response type, Response time, Expiration, Related load, Related message, and Next action. Backend fields are `carrier_name`, `offer_amount`, `response_type`, `response_time`, `expires_at`, `related_load`, `related_message`, and `next_action`. The table must render plain English operator-safe values, avoid raw provider codes, avoid placeholder values, respect rate visibility permissions for offer amount, and never synthesize demo carrier response rows.

Load Boards carrier response inspector details are defined in `docs/loadboards-carrier-response-workflow.md` and add no backend route beyond the planned `GET /api/loadboard/stloads/carrier-responses/:id` detail read. Required inspector sections are Response history, Message thread link, Carrier profile link, Load link, Task link, and Decision audit. Backend fields are `response_history`, `message_thread_route`, `carrier_profile_route`, `load_route`, `task_route`, and `decision_audit`. The inspector must enforce company scope and permission, write sanitized `search_audit_log` evidence for sensitive response views and actions, render plain English operator-safe values, and avoid raw provider payloads, credentials, tokens, SQL errors, stack traces, unrestricted internal ids, or computer-speak. STLoads remains the load board of record.

Load Boards posting rules are documented in `docs/loadboards-posting-rules.md` and add no backend route beyond the existing/planned Load Boards read and mutation surfaces. The rule contract defines which loads can Post automatically, require Operator approval required, require Manager approval required, or are Never postable. Route coverage includes `/load-boards`, `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Backend fields include `posting_rule_decision`, `posting_rule_label`, `posting_rule_reasons`, `approval_required_role`, `approval_status`, `approval_route`, and `blocked_actions`. Queue, push, requeue, and bulk publish must enforce company scope, permission, `idempotency-key`, `x-sabertms-csrf: loads.v1`, sanitized `search_audit_log` evidence, operator-safe plain English reasons, and no direct STLoads database writes. STLoads remains the load board of record.

Load Boards posting rule enforcement is documented in `docs/loadboards-posting-rules.md` and adds no backend route beyond the protected mutation surfaces. Enforcement runs before queue, push, requeue, and bulk publish on `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. The gate evaluates `posting_rule_decision`, `posting_rule_reasons`, `approval_status`, `blocked_actions`, and `expected_updated_at` before any handoff intent or STLoads side effect is created. Allowed attempts write `posting_rule_enforced`; blocked attempts write `posting_rule_blocked`; invalid override attempts write `posting_rule_override_denied`, all through sanitized `search_audit_log`. Enforcement still requires company scope, permission, `idempotency-key`, `x-sabertms-csrf: loads.v1`, and operator-safe response text. STLoads remains the load board of record.

Load Boards rate visibility policy is documented in `docs/loadboards-posting-rules.md` and adds no backend route beyond the Load Boards read and protected posting surfaces. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. The policy covers Posting with rate, Posting without rate, Masked rate, Minimum visible rate, and Customer-specific rate display. Backend fields include `rate_visibility_policy`, `rate_display_mode`, `visible_rate_amount`, `minimum_visible_rate`, `customer_rate_display_rule`, `rate_visibility_reasons`, and `rate_visibility_blocked_actions`. Visible rate details require `loads.financials` or admin-equivalent permission. Valid attempts write `rate_visibility_applied`; blocked attempts write `rate_visibility_blocked` through sanitized `search_audit_log`. STLoads remains the load board of record.

Load Boards margin guardrails are documented in `docs/loadboards-posting-rules.md` and add no backend route beyond the Load Boards read and protected posting surfaces. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Margin checks run before posting any visible rate to STLoads when the rate visibility policy is Posting with rate or Minimum visible rate. Backend fields include `margin_guardrail_state`, `minimum_margin_amount`, `minimum_margin_percent`, `projected_margin_amount`, `projected_margin_percent`, `margin_guardrail_reasons`, and `margin_guardrail_blocked_actions`. Valid attempts write `margin_guardrail_applied`; blocked attempts write `margin_guardrail_blocked`; unauthorized overrides write `margin_guardrail_override_denied` through sanitized `search_audit_log`. Failed visible-rate margin guardrails require Manager approval required and create No STLoads side effect. STLoads remains the load board of record.

Load Boards customer contract guardrails are documented in `docs/loadboards-posting-rules.md` and add no backend route beyond the Load Boards read and protected posting surfaces. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Guardrails run before publishing rate, lane, equipment, or accessorial details to STLoads. Backend fields include `customer_contract_guardrail_state`, `customer_contract_rate_rule`, `customer_contract_lane_rule`, `customer_contract_equipment_rule`, `customer_contract_accessorial_rule`, `customer_contract_guardrail_reasons`, and `customer_contract_blocked_actions`. Valid attempts write `customer_contract_guardrail_applied`; blocked attempts write `customer_contract_guardrail_blocked`; unauthorized overrides write `customer_contract_override_denied` through sanitized `search_audit_log`. Blocked customer contract rules require Manager approval required or Never postable, return operator-safe reasons, and create No STLoads side effect. STLoads remains the load board of record.

Load Boards company policy guardrails are documented in `docs/loadboards-posting-rules.md` and add no backend route beyond the Load Boards read and protected posting surfaces. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Guardrails cover minimum margin, maximum exposure, restricted lanes, restricted equipment, and approval-required customers before STLoads handoff intent. Backend fields include `company_policy_guardrail_state`, `company_minimum_margin_rule`, `company_maximum_exposure_rule`, `company_restricted_lane_rule`, `company_restricted_equipment_rule`, `company_approval_required_customer_rule`, `company_policy_guardrail_reasons`, and `company_policy_blocked_actions`. Valid attempts write `company_policy_guardrail_applied`; blocked attempts write `company_policy_guardrail_blocked`; unauthorized overrides write `company_policy_override_denied` through sanitized `search_audit_log`. Blocked company policy rules require Manager approval required or Never postable, return operator-safe reasons, and create No STLoads side effect. STLoads remains the load board of record.

Load Boards fraud and carrier safety indicators are documented in `docs/loadboards-carrier-safety.md` and add no backend route beyond carrier response, handoff, and local task surfaces. Route coverage includes `GET /api/loadboard/stloads/carrier-responses`, `GET /api/loadboard/stloads/carrier-responses/:id`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/carrier-responses/:id/accept`, and `POST /api/dashboard/actions/create-task`. Indicator fields include `carrier_safety_state`, `blocked_carrier`, `do_not_use_carrier`, `insurance_status`, `authority_status`, `carrier_identity_state`, `carrier_risk_flags`, `fraud_review_required`, `carrier_safety_reasons`, `carrier_profile_route`, and `task_route`. Indicators must render plain English operator-safe labels, avoid raw provider payloads, write sanitized `search_audit_log` evidence for sensitive views or unsafe attempts, and preserve STLoads as the load board of record.

Load Boards carrier safety blocking is documented in `docs/loadboards-carrier-safety.md` and adds no backend route beyond carrier response accept and local task surfaces. Route coverage includes `GET /api/loadboard/stloads/carrier-responses/:id`, `POST /api/loadboard/stloads/carrier-responses/:id/accept`, and `POST /api/dashboard/actions/create-task`. The accept route must block unsafe carrier responses unless an authorized override is recorded. Backend fields include `carrier_safety_acceptance_state`, `carrier_safety_acceptance_blockers`, `authorized_override_id`, `authorized_override_reason`, `authorized_override_actor`, `authorized_override_at`, `carrier_safety_state`, and `carrier_safety_reasons`. Blocked attempts write `carrier_safety_accept_blocked`, authorized overrides write `carrier_safety_override_recorded`, accepted safe responses write `carrier_safety_accept_allowed`, all through sanitized `search_audit_log`. Blocked carrier, Do not use, Insurance expired, Authority inactive, Identity mismatch, and Fraud review states create No STLoads side effect until authorized override evidence exists. STLoads remains the load board of record.

Load Boards lifecycle SLA rules are documented in `docs/loadboards-lifecycle-sla.md` and add no backend route beyond handoff, event, error, and local task surfaces. Route coverage includes `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, and `POST /api/dashboard/actions/create-task`. SLA states cover queued, posted, failed, stale, booked, withdrawn, and closed records. Backend fields include `lifecycle_sla_state`, `lifecycle_sla_deadline_at`, `lifecycle_sla_age_minutes`, `lifecycle_sla_threshold_minutes`, `lifecycle_sla_breach`, `lifecycle_next_action`, `queued_sla_minutes`, `posted_sla_minutes`, `failed_sla_minutes`, `stale_sla_minutes`, `booked_sla_minutes`, `withdrawn_sla_minutes`, and `closed_sla_minutes`. The browser must render operator-safe SLA labels and must not invent SLA ages, deadlines, breaches, or placeholder board rows. STLoads remains the load board of record.

Load Boards lifecycle escalation tasks are documented in `docs/loadboards-lifecycle-sla.md` and add no backend route beyond handoff, event, error, and local task surfaces. Route coverage includes `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, and `POST /api/dashboard/actions/create-task`. Escalation applies when queued, posted, failed, or stale records exceed configured SLA thresholds. Backend fields include `lifecycle_escalation_required`, `lifecycle_escalation_task_route`, `lifecycle_escalation_task_id`, `lifecycle_escalation_reason`, `lifecycle_escalation_owner`, and `lifecycle_escalation_due_at`. Created tasks write `lifecycle_escalation_created`; ineligible rows write `lifecycle_escalation_skipped`; duplicate open tasks write `lifecycle_escalation_duplicate_suppressed`. Escalation task copy must be operator-safe, and task creation creates No STLoads side effect. STLoads remains the load board of record.

Load Boards cross-board readiness boundaries are documented in `docs/loadboards-provider-boundaries.md` and add no backend route beyond current STLoads provider surfaces. STLoads is the current board of record and the only active provider. Route coverage includes `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/health`, `POST /api/loadboard/stloads/push?load_id={load_id}`, and `POST /api/loadboard/stloads/queue?load_id={load_id}`. The Load Boards tab must use a provider-neutral read model, provider-neutral labels, and a provider-owned route adapter so future board providers can be added without hard-coding UI, models, or routes. Provider fields include `board_provider`, `provider_record_id`, `provider_status`, `provider_route_target`, and `provider_health`. No hard-coded UI, No direct provider database writes, No provider-specific raw payloads, and all handoff intent remains local, auditable, and operator-safe. STLoads remains the load board of record.

Load Boards provider abstraction labels are documented in `docs/loadboards-provider-labels.md` and add `provider_labels` to `GET /api/loadboard/stloads/handoffs` and `GET /api/loadboard/stloads/handoffs/:id` responses. Label fields are `board_provider`, `provider_record_id`, `provider_status`, `provider_route_target`, `provider_health`, `active_provider`, and `active_provider_key`. Current labels are Board provider, Provider record, Provider status, Provider route, Provider health, STLoads, and stloads. STLoads remains the load board of record and the only active provider; future board providers must supply the same label contract before becoming visible in the Load Boards tab.

Load Boards STLoads carrier message handoff is documented in `docs/loadboards-message-handoffs.md` and adds `message_handoffs` to `GET /api/loadboard/stloads/handoffs/:id`. Each row provides the local message id, operator-safe label, load link, carrier link, task link, unread state, operator assignment, received timestamp, and Load Boards route target. The route reads Saber-owned loads, local STLoads carrier message events, and local task links only. It does not expose raw provider payloads, credentials, tokens, provider response bodies, SQL errors, or stack traces, and it does not mutate STLoads board records. STLoads remains the load board of record.

Load Boards carrier message handoff filters are documented in `docs/loadboards-message-handoffs.md` and apply to `message_handoffs` returned by `GET /api/loadboard/stloads/handoffs/:id`. Backend contract `StloadsCarrierMessageHandoffFilters` is applied by `stloads_filter_carrier_message_handoffs(`. Filter tokens are `unread`, `needs_response`, `carrier_response`, `internal_follow_up`, `load_id`, and `failed_processing`. Filters are backend-owned operator triage semantics over local Saber message handoff data and do not add a mutation route, expose raw provider payloads, or mutate STLoads board records. STLoads remains the load board of record.

Load Boards duplicate posting prevention is documented in `docs/loadboards-posting-rules.md` and applies before `POST /api/loadboard/stloads/push?load_id={load_id}` or `POST /api/loadboard/stloads/queue?load_id={load_id}` writes any local handoff event. Backend contracts are `StloadsDuplicatePostingDecision`, `StloadsDuplicatePostingAction`, `stloads_duplicate_posting_decision(`, and `stloads_active_post_state_for_load(`. Active STLoads states block duplicate queue or push attempts with `duplicate_stloads_post_blocked` and audit `stloads_duplicate_posting_blocked`. Exceptions are explicit requeue through `POST /api/loadboard/stloads/requeue?load_id={load_id}` or approved repost with `approved_repost=true` and `repost_approval_id`. STLoads remains the load board of record.

Load Boards duplicate detection is documented in `docs/loadboards-duplicate-detection.md` and adds no backend route. Backend contracts are `LoadBoardDuplicateCandidate`, `LoadBoardDuplicateDetection`, `load_board_duplicate_detection(`, and `load_board_duplicate_key(`. Duplicate matching covers `saber_load_id`, `load_number`, `lane`, `customer_reference`, `pickup_window`, `delivery_window`, and `stloads_provider_record_id`. The contract normalizes operator-visible identity evidence and supports warning or blocking unsafe duplicate backfill, repost, and reconciliation workflows before they create conflicting local state. STLoads remains the load board of record.

Load Boards pre-action audit evidence is documented in `docs/loadboards-audit-evidence.md` and adds no backend route. Backend contracts are `LoadBoardPreActionEvidence`, `load_board_pre_action_evidence(`, `load_board_pre_action_evidence_for_load(`, `load_board_pre_action_evidence_for_bulk(`, `load_board_pre_action_evidence_for_route(`, and `load_board_pre_action_evidence_audit_event(`. Covered actions are push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk. Route coverage includes `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, and `POST /api/loadboard/loads/bulk`. Single-load action routes accept optional query evidence fields `visible_status`, `validation_state`, `selected_records`, and `confirmation_text`; bulk accepts the same fields in the JSON body with `selected_records` as a string array. The audit event `loadboard_pre_action_evidence_captured` records what the operator saw before action using visible status, validation state, selected records, confirmation text, operator id, company, timestamp, and correlation id. It must not store raw provider payloads, provider response bodies, credentials, bearer tokens, cookies, passwords, SQL errors, stack traces, or unrestricted internal notes. STLoads remains the load board of record.

Load Boards redacted pre-action snapshot storage is documented in `docs/loadboards-audit-evidence.md` and adds no backend route. Backend contracts are `LoadBoardPreActionSnapshot`, `load_board_pre_action_snapshot(`, `"pre_action_snapshot"`, `"storage": "search_audit_log"`, and `redact_load_audit_value`. The snapshot is stored in sanitized `search_audit_log` metadata and related local `load_events.event_data` for existing mutation routes and contains only visible status, validation state, selected records, confirmation text, operator id, company, timestamp, correlation id, route, and action. Push, queue, withdraw, close, and requeue accept evidence as optional query fields; retry, resolve, and dismiss accept evidence in the JSON body; bulk accepts evidence in the JSON body with `selected_records` as a string array. Secret-looking values are stored as `[redacted]`, selected records are capped, raw provider payloads and provider response bodies are omitted, and STLoads remains the load board of record.

Load Boards emergency stop is documented in `docs/loadboards-emergency-stop.md` and adds no backend route. Runtime control `LOADBOARDS_STLOADS_EMERGENCY_STOP` enables the stop when set to `1`, `true`, `enabled`, `on`, or `yes`. Backend contracts are `LoadBoardEmergencyStopDecision`, `load_board_emergency_stop_decision(`, `load_board_emergency_stop_guard(`, and `load_board_stloads_emergency_stop_enabled(`. When enabled, the guard blocks `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/errors/:id/retry`, `POST /api/loadboard/stloads/errors/:id/resolve`, `POST /api/loadboard/stloads/errors/:id/dismiss`, and mutation operations on `POST /api/loadboard/loads/bulk` before any handoff, retry, resolve, dismiss, or bulk mutation event is written. Blocked calls return `423 Locked` with `loadboards_emergency_stop_enabled` and `Load board outbound actions are paused.` Bulk export and read-only Load Boards routes remain available, and STLoads remains the load board of record.

Load Boards emergency stop status banner is documented in `docs/loadboards-emergency-stop.md` and adds no route beyond `GET /api/loadboard/stloads/health`. The health response includes `emergency_stop_enabled` and `emergency_stop_message`; the `/load-boards` browser route reads that health response through `StloadsOperationalHealthResponse` and `load_board_emergency_stop_banner(`, then renders `loadboards-emergency-stop-banner` with `Outbound actions paused` and `Load board outbound actions are paused.` when outbound STLoads mutations are disabled. The banner is operator-facing status only; it does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, or mutate STLoads records.

Load Boards admin-only emergency stop audit log is documented in `docs/loadboards-emergency-stop.md`. Route `GET /api/loadboard/stloads/emergency-stop/audit` requires `loads.admin` or legacy `search.admin`, company scope, authentication, and the Loads read rate-limit bucket; permission policy marker `permission: LOADS_ADMIN`, `legacy_permissions: &["search.admin"]`. Backend contracts are `get_stloads_emergency_stop_audit`, `LoadBoardEmergencyStopAuditEntry`, `LoadBoardEmergencyStopAuditResponse`, `load_board_emergency_stop_audit_entry(`, and `load_board_emergency_stop_audit_payload(`. The route writes sanitized `search_audit_log` evidence with event `loadboards_emergency_stop_audit`, reason `Current emergency stop state reviewed`, actor, enabled state, disabled state, timestamp, and correlation id, then returns the current audit entry. This route is read/audit only and does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, or mutate STLoads records.

Load Boards STLoads backfill import workflow is documented in `docs/loadboards-backfill-import.md`. Route `POST /api/loadboard/stloads/backfill/import` requires authentication, company scope, `x-sabertms-csrf: loads.v1`, idempotency, Loads bulk rate limiting, and admin permission; permission policy marker `permission: LOADS_ADMIN`, `legacy_permissions: &["search.admin"]`. Backend contracts are `import_stloads_backfill_records`, `StloadsBackfillImportRequest`, `StloadsBackfillImportAction`, `StloadsBackfillImportResponse`, `load_board_stloads_backfill_import_plan(`, and `load_board_stloads_backfill_import_audit_payload(`. Supported actions are `link`, `reconcile`, and `external_only`. The workflow writes local Saber evidence events `stloads_backfill_linked`, `stloads_backfill_reconciled`, and `stloads_backfill_external_only` when a local load id is present, records sanitized `search_audit_log` metadata for the import run, and returns linked, reconciled, and external-only counts. It does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads records. Validation for duplicates, missing Saber load links, unsupported statuses, missing carrier/customer data, and stale records is handled by the separate backfill/import validation task.

Load Boards STLoads backfill import validation is documented in `docs/loadboards-backfill-import-validation.md`. Route `POST /api/loadboard/stloads/backfill/import/validate` requires authentication, company scope, `x-sabertms-csrf: loads.v1`, Loads bulk rate limiting, and admin permission; permission policy marker `permission: LOADS_ADMIN`, `legacy_permissions: &["search.admin"]`. Backend contracts are `validate_stloads_backfill_import_records`, `StloadsBackfillImportValidationResponse`, `StloadsBackfillImportValidationError`, `validate_stloads_backfill_import_records_for_request(`, and `load_board_stloads_backfill_validation_audit_payload(`. The route is `validation_only`, returns `created_count: 0`, and checks `duplicate_remote_record_id`, `duplicate_saber_load_link`, `missing_saber_load_link`, `unsupported_stloads_status`, `missing_carrier_data`, `missing_customer_data`, and `stale_stloads_record`. It writes sanitized validation audit evidence and does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads records.

Load Boards retention policy is documented in `docs/loadboards-retention-policy.md` and adds no backend route. Retention classes cover handoff payloads, webhook events, sync errors, reconciliation records, redacted technical metadata, and audit snapshots stored through `load_events`, STLoads handoff and webhook read models, sync error queues, reconciliation evidence, health and technical summaries, and `search_audit_log`. Standard retention is long-term for operational board evidence and audit snapshots, shorter for redacted technical metadata unless tied to a dispute, claim, audit, or incident. Cleanup must run outside request handling, stay company-scoped, remain batch-limited and audited, and skip records under legal hold, regulatory retention hold, unresolved STLoads reconciliation, open sync error, customer dispute, carrier dispute, insurance review, open claim, billing dispute, settlement dispute, or security investigation. This adds no backend route. Route impact includes `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/events`, `POST /api/loadboard/stloads/webhooks/status`, `GET /api/loadboard/stloads/errors`, retry/resolve/dismiss error routes, STLoads push/queue/withdraw/close/requeue routes, `POST /api/loadboard/loads/reconciliation/run`, and `GET /api/loadboard/loads/reconciliation/failures`. STLoads remains the load board of record; retention cleanup governs local Saber TMS evidence and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads records.

Load Boards retention controls are documented in `docs/loadboards-retention-controls.md` and add no backend route. Enforcement must run outside request handling through a scheduled cleanup task, Code Engine job, or operations-controlled database job. The job must be company-scoped, batch-limited, dry run capable, approval gate protected, hold precheck protected, audited to `search_audit_log`, and able to review affected `load_events` evidence before destructive action. Required gates include legal hold, regulatory retention hold, unresolved STLoads reconciliation, open sync error, dispute, claim, billing, insurance, settlement, and security checks. This adds no backend route; existing Load Boards read and mutation routes continue to serve retained evidence while cleanup operates through reviewed operations controls. STLoads remains the load board of record.

Load Boards support diagnostics are documented in `docs/loadboards-support-diagnostics.md`. Backend contracts are `LoadBoardSupportDiagnosticsBundle`, `LoadBoardSupportDiagnosticsTimestamps`, `LoadBoardSupportDiagnosticsRetryEntry`, `load_board_support_diagnostics_bundle(`, and `load_board_support_diagnostics_correlation_ids(`. The single-record diagnostics bundle includes handoff id, provider record id, correlation ids, timestamps, retry trail, redacted request metadata, redacted response metadata, and current state. It is assembled from existing company-scoped evidence, especially `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/errors`, and `GET /api/loadboard/loads/reconciliation/failures`. STLoads remains the load board of record.

Load Boards admin-only support diagnostics export is documented in `docs/loadboards-support-diagnostics.md`. Route `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export` requires authentication, company scope, export rate limiting, permission checks, redaction, audit logging, and expiration. Permission policy marker `permission: LOADS_ADMIN`, `legacy_permissions: &["search.admin"]`. Backend contracts are `LoadBoardSupportDiagnosticsExportResponse`, `load_board_support_diagnostics_export_response(`, `export_stloads_support_diagnostics`, and `loadboards_support_diagnostics_export`. The response includes a redacted support diagnostics bundle, export id, and 24-hour expiration. It writes sanitized `search_audit_log` evidence through `load_route_audit_event(` and does not expose raw provider payloads, credentials, tokens, sessions, cookies, authorization headers, contact details, restricted financial values, or private notes. STLoads remains the load board of record.

Load Boards operator language review is documented in `docs/loadboards-operator-language-review.md` and adds no backend route. The review covers statuses, actions, filters, errors, confirmations, and empty states across the normal `/load-boards` workspace and related Load Boards API messages. Operator-facing copy must be operator-safe, plain English, and use No computer-speak. Normal operator surfaces must avoid route names, database names, provider codes, raw validation keys, SQL errors, stack traces, credentials, tokens, cookies, authorization headers, raw provider payloads, and internal table names. Raw codes may remain only in restricted, redacted, permission-gated audit or support diagnostics evidence. STLoads remains the load board of record.

Load Boards operator state taxonomy is documented in `docs/loadboards-operator-state-taxonomy.md` and adds no backend route. Backend contracts are `load_board_operator_state_taxonomy(` and `load_board_operator_state_label(`. Canonical operator states are Ready, Needs review, Waiting, Posted, Booked, Failed, Retry available, Withdrawn, Closed, Stale, and Disabled. The taxonomy normalizes provider and backend state tokens into these labels for the existing `/load-boards` browser surface, Load Boards API messages, route documentation, and support diagnostics. This adds no backend route and creates no STLoads side effects. STLoads remains the load board of record.

Load Boards route documentation index is documented in `docs/loadboards-route-documentation-index.md` and adds no backend route. The index proves route documentation coverage for carrier responses, posting rules, rate visibility policy, carrier safety, lifecycle SLA, message handoff, duplicate prevention, emergency stop, backfill/import, retention, and support diagnostics. Covered route surfaces include `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/emergency-stop/audit`, `POST /api/loadboard/stloads/backfill/import`, `POST /api/loadboard/stloads/backfill/import/validate`, and `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`. This adds no backend route. STLoads remains the load board of record.

Load Boards legal and compliance controls are documented in `docs/loadboards-legal-compliance-controls.md` and add no backend route. Backend contract `load_board_legal_compliance_controls(` defines externally shareable fields, approval-required fields, and never-published fields before any public board handoff is created. Route coverage includes `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Externally shareable fields include load number, origin city and state, destination city and state, equipment type, weight, pickup window, delivery window, and public contact method. Approval-required fields include exact pickup address, exact delivery address, visible rate, customer name, commodity details, hazmat details, temperature requirements, and accessorial instructions. Never-published fields include customer contract text, internal rate math, margin, carrier cost, private notes, credentials, tokens, raw provider payloads, legal notes, and claim strategy. Audit events are `loadboard_external_share_allowed`, `loadboard_external_share_approval_required`, and `loadboard_external_share_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards posting approval evidence is documented in `docs/loadboards-posting-approval-evidence.md` and adds no backend route. Backend contract `load_board_posting_approval_evidence_requirements(` defines the required approval evidence for customer details, lane details, rate details, equipment details, and document visibility before public board handoff intent is created. Route coverage includes `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Customer details evidence includes customer posting policy and customer disclosure approval. Lane details evidence includes origin visibility and destination visibility. Rate details evidence includes rate visibility policy and rate approval reference. Equipment details evidence includes equipment type and special handling approval. Document visibility evidence includes public document list and restricted document review. Audit events are `loadboard_posting_approval_evidence_recorded`, `loadboard_posting_approval_evidence_missing`, and `loadboard_posting_approval_evidence_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards legal hold behavior is documented in `docs/loadboards-legal-hold-behavior.md` and adds no backend route. Backend contract `load_board_legal_hold_behavior(` defines hold behavior for disputed loads, disputed postings, carrier disputes, customer disputes, and regulator-reviewed load board records. Route coverage includes `GET /api/loadboard/loads/:id/legal-hold`, `PUT /api/loadboard/loads/:id/legal-hold`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Active holds block publish, queue, requeue, withdraw, close, bulk publish, retention cleanup, and hard delete until release evidence is recorded. Required evidence includes hold reason, hold owner, hold source, affected load id, affected STLoads record, review reference, and release reason. Audit events are `loadboard_legal_hold_applied`, `loadboard_legal_hold_blocked_action`, and `loadboard_legal_hold_released`. This adds no backend route. STLoads remains the load board of record.

Load Boards tender-to-board rules are documented in `docs/loadboards-tender-to-board-rules.md` and add no backend route. Backend contract `load_board_tender_to_board_rules(` prevents posting private tender loads when the customer contract forbids public board exposure. Route coverage includes `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Private tender sources include customer tender, EDI tender, API tender, and email tender. Customer contract blocks include no public board exposure, private tender only, customer approval required, masked lane required, and no visible rate. Blocked actions include publish, queue, requeue, and bulk publish until contract-safe approval or masking evidence is recorded. Audit events are `loadboard_tender_to_board_allowed`, `loadboard_tender_to_board_approval_required`, and `loadboard_tender_to_board_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards tender source indicators are documented in `docs/loadboards-tender-source-indicators.md` and add no backend route. Backend contract `load_board_tender_source_indicators(` defines source keys and plain-English labels for customer tender, EDI tender, manual load, imported load, recovered load, and STLoads-origin record rows. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `GET /api/loadboard/stloads/handoffs`. Source indicator audit events are `loadboard_tender_source_recorded`, `loadboard_tender_source_corrected`, and `loadboard_tender_source_missing`. Unknown source indicators must render as Needs review and must not be silently converted to Manual load. This adds no backend route. STLoads remains the load board of record.

Load Boards customer-specific posting profiles are documented in `docs/loadboards-customer-posting-profiles.md` and add no backend route. Backend contract `load_board_customer_specific_posting_profiles(` defines supported profiles for full detail posting, masked pickup/delivery, masked customer, no visible rate, approval-required posting, and no-public-board posting. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Profile decisions may allow, mask, require approval, or block public board exposure; restricted fields include exact pickup, exact delivery, customer name, customer contact, visible rate, rate math, margin, public board exposure, and unapproved details. Audit events are `loadboard_customer_posting_profile_applied`, `loadboard_customer_posting_profile_approval_required`, and `loadboard_customer_posting_profile_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards customer posting profile enforcement is documented in `docs/loadboards-customer-posting-profile-enforcement.md` and adds no backend route. Backend contract `load_board_customer_posting_profile_enforcement(` requires customer profile checks before push, queue, requeue, bulk publish, and template-based posting. Route coverage includes `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/loads/bulk`, and `POST /api/loadboard/loads/templates/:template_id/create-load`. Required gates are profile lookup, restricted field masking, approval status check, no-public-board block, and audit before handoff. Failure codes are `customer_posting_profile_missing`, `customer_posting_profile_approval_required`, `customer_posting_profile_public_board_blocked`, and `customer_posting_profile_template_blocked`. Audit events are `loadboard_customer_posting_profile_enforced`, `loadboard_customer_posting_profile_enforcement_blocked`, and `loadboard_customer_posting_profile_template_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards lane confidentiality rules are documented in `docs/loadboards-lane-confidentiality.md` and add no backend route. Backend contract `load_board_lane_confidentiality_rules(` requires the backend to mask exact pickup and delivery addresses until carrier approval or another configured workflow state allows release. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Masked fields are exact pickup address and exact delivery address. Reveal states are carrier approved, carrier booked, dispatched, and manager approved address release; masked-until states are not posted, queued, posted, carrier interested, and needs review. Audit events are `loadboard_lane_confidentiality_applied`, `loadboard_lane_confidentiality_released`, and `loadboard_lane_confidentiality_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards location visibility options are documented in `docs/loadboards-location-visibility.md` and add no backend route. Backend contract `load_board_location_visibility_options(` defines display levels for city/state only, city/state/zip, approximate pickup area, approximate delivery area, and full address after booking. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. City/state only, city/state/zip, approximate pickup area, and approximate delivery area may be shown before booking without exact address exposure; full address after booking includes exact address data and must stay blocked before booking unless a documented approval workflow permits release. Audit events are `loadboard_location_visibility_applied`, `loadboard_location_visibility_restricted`, and `loadboard_location_visibility_released_after_booking`. This adds no backend route. STLoads remains the load board of record.

Load Boards capacity strategy workflow is documented in `docs/loadboards-capacity-strategy-workflow.md` and adds no backend route. Backend contract `load_board_capacity_strategy_workflow(` defines coverage sequencing for preferred carrier first, internal carrier pool first, spot-post after timeout, public board after approval, and no-public-board loads. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Public board after approval requires approval before public posting; no-public-board loads block public board posting. Audit events are `loadboard_capacity_strategy_selected`, `loadboard_capacity_strategy_advanced`, and `loadboard_capacity_strategy_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards capacity strategy timing rules are documented in `docs/loadboards-capacity-strategy-timing.md` and add no backend route. Backend contract `load_board_capacity_strategy_timing_rules(` moves eligible loads from internal coverage to STLoads posting only after configured thresholds are met. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Timing rules include preferred carrier timeout from preferred carrier coverage to internal carrier pool after 60 minutes, internal carrier pool timeout to spot-post eligible after 120 minutes, spot-post timeout to STLoads posting eligible after 180 minutes, approval window to STLoads posting eligible after 240 minutes, and no-public-board block to blocked from STLoads posting with no threshold. Audit events are `loadboard_capacity_timing_waiting`, `loadboard_capacity_timing_advanced`, and `loadboard_capacity_timing_blocked`. This adds no backend route. STLoads remains the load board of record.

Load Boards manager approval actions are documented in `docs/loadboards-manager-approval-actions.md` and add no backend route. Backend contract `load_board_manager_approval_actions(` defines approve, reject, request changes, and expire approval decisions for posting-rule reviews that require manager approval before STLoads handoff intent is created. Route coverage includes `GET /api/loadboard/loads`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Approve moves review to Approved and allows STLoads handoff only after all other posting gates pass; reject moves review to Rejected and requires a reason; request changes moves review to Changes requested and requires a reason; expire approval moves review to Expired. Audit trail events are `loadboard_manager_approval_approved`, `loadboard_manager_approval_rejected`, `loadboard_manager_approval_changes_requested`, and `loadboard_manager_approval_expired`. This adds no backend route. STLoads remains the load board of record.

Load Boards reputation protection checks are documented in `docs/loadboards-reputation-protection.md` and add no backend route. Backend contract `load_board_reputation_protection_checks(` blocks unsafe public board posting before STLoads handoff intent is created. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Blocking checks include stale loads, duplicate loads, bad rates, impossible appointment windows, incomplete equipment, incomplete contact details, and invalid lane data. Stable failure codes are `loadboard_reputation_stale_load`, `loadboard_reputation_duplicate_load`, `loadboard_reputation_bad_rate`, `loadboard_reputation_impossible_appointment_window`, `loadboard_reputation_incomplete_equipment`, `loadboard_reputation_incomplete_contact_details`, and `loadboard_reputation_invalid_lane_data`. Audit events are `loadboard_reputation_check_passed`, `loadboard_reputation_check_blocked`, and `loadboard_reputation_check_review_required`. Blocked checks return plain English operator-safe reasons and create No STLoads side effect. This adds no backend route. STLoads remains the load board of record.

Load Boards carrier engagement analytics are documented in `docs/loadboards-carrier-engagement-analytics.md` and add no backend route. Backend contract `load_board_carrier_engagement_analytics(` defines backend-owned metrics for views, offers, messages, response time, accepted rate versus posted rate, rejected offers, expired offers, and lane response quality. Route coverage includes `GET /api/loadboard/stloads/carrier-responses`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/events`, and `GET /api/loadboard/stloads/errors`. Metric sources include carrier view events, carrier response events, carrier message events, posted rate and accepted offer, and lane engagement rollup. Audit events are `loadboard_carrier_engagement_view_recorded`, `loadboard_carrier_engagement_offer_recorded`, `loadboard_carrier_engagement_message_recorded`, and `loadboard_carrier_engagement_rollup_refreshed`. This adds no backend route. STLoads remains the load board of record.

Load Boards board performance analytics are documented in `docs/loadboards-board-performance-analytics.md` and add no backend route. Backend contract `load_board_board_performance_analytics(` defines backend-owned operating metrics for lane performance, time to cover, failed post rate, repost rate, withdrawal rate, booking quality, and provider response latency. Route coverage includes `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/errors`, and `GET /api/loadboard/stloads/health`. Metric sources include lane posting and booking rollups, posted and booked events, handoff failure events, requeue and repost events, withdrawn posting events, booking and exception outcomes, and provider request timings. Audit events are `loadboard_board_performance_rollup_started`, `loadboard_board_performance_rollup_refreshed`, and `loadboard_board_performance_rollup_failed`. This adds no backend route. STLoads remains the load board of record.

Load Boards dispute evidence snapshots are documented in `docs/loadboards-dispute-evidence-snapshots.md` and add no backend route. Backend contract `load_board_dispute_evidence_snapshots(` preserves posted details at carrier view, carrier offer, carrier acceptance, withdrawal, close, and dispute creation. Route coverage includes `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/events`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, and `POST /api/dashboard/actions/create-task`. Snapshot storage is `search_audit_log and load_events`; required fields include posted details, carrier identity, visible rate when permitted, lane details, offer amount, accepted offer, message context, booking context, withdrawal reason, close reason, prior board state, dispute reason, related task, operator, and timestamp. Audit events are `loadboard_dispute_snapshot_recorded`, `loadboard_dispute_snapshot_missing`, and `loadboard_dispute_snapshot_redacted`. This adds no backend route. STLoads remains the load board of record.

Load Boards outbound STLoads security controls are documented in `docs/loadboards-outbound-stloads-security.md` and add no backend route. Backend contract `load_board_outbound_stloads_security_controls(` protects outbound STLoads calls with allowlisted base URL, SSRF protection, request timeout, payload size limits, response size limits, and redacted logging. Route coverage includes `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/stloads/withdraw?load_id={load_id}`, `POST /api/loadboard/stloads/close?load_id={load_id}`, and `POST /api/loadboard/stloads/errors/:id/retry`. Stable failure codes are `stloads_base_url_not_allowed`, `stloads_ssrf_blocked`, `stloads_request_timeout`, `stloads_payload_too_large`, `stloads_response_too_large`, and `stloads_log_redaction_required`. Audit events are `stloads_outbound_security_checked`, `stloads_outbound_security_blocked`, and `stloads_outbound_log_redacted`. This adds no backend route. STLoads remains the load board of record.

Load Boards webhook security controls are documented in `docs/loadboards-webhook-security.md` and add no backend route. Backend contract `load_board_webhook_security_controls(` protects inbound STLoads webhook processing with signature verification, timestamp tolerance, replay protection, payload size limits, event id deduplication, and malformed payload rejection. Route coverage includes `POST /api/loadboard/stloads/webhooks/status` and `GET /api/loadboard/stloads/events`. Stable failure codes are `stloads_webhook_signature_invalid`, `stloads_webhook_timestamp_out_of_tolerance`, `stloads_webhook_replay_blocked`, `stloads_webhook_payload_too_large`, `stloads_webhook_event_duplicate`, and `stloads_webhook_payload_malformed`. Audit events are `stloads_webhook_security_checked`, `stloads_webhook_security_blocked`, and `stloads_webhook_security_duplicate_ignored`. This adds no backend route. STLoads remains the load board of record.

Load Boards operational override workflow is documented in `docs/loadboards-operational-override-workflow.md` and adds no backend route. Backend contract `load_board_operational_override_workflow(` defines required reason, permission checks, optional dual approval, override expiry, and visible override state for protected Load Boards workflows. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, `POST /api/loadboard/loads/:id/carrier-compliance/override`, and `POST /api/loadboard/loads/bulk`. Stable failure codes are `loadboard_override_reason_required`, `loadboard_override_permission_required`, `loadboard_override_dual_approval_required`, `loadboard_override_expired`, and `loadboard_override_state_hidden`. Audit events are `loadboard_override_requested`, `loadboard_override_approved`, `loadboard_override_rejected`, and `loadboard_override_expired`. This adds no backend route. STLoads remains the load board of record.

Load Boards dangerous override controls are documented in `docs/loadboards-dangerous-override-controls.md` and add no backend route. Backend contract `load_board_dangerous_override_controls(` blocks high-risk overrides for blocked carrier acceptance, low-margin posting, restricted customer posting, public posting of private tender loads, and stale load reposting unless dual approval evidence exists. Route coverage includes `GET /api/loadboard/stloads/carrier-responses/:id`, `POST /api/loadboard/stloads/carrier-responses/:id/accept`, `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`. Stable failure codes are `loadboard_dangerous_override_blocked_carrier_acceptance`, `loadboard_dangerous_override_low_margin_posting`, `loadboard_dangerous_override_restricted_customer_posting`, `loadboard_dangerous_override_private_tender_public_post`, and `loadboard_dangerous_override_stale_load_repost`. Audit events are `loadboard_dangerous_override_blocked`, `loadboard_dangerous_override_dual_approval_requested`, `loadboard_dangerous_override_approved`, and `loadboard_dangerous_override_denied`. This adds no backend route. STLoads remains the load board of record.

Load Boards notification rules are documented in `docs/loadboards-notification-rules.md` and add no backend route. Backend contract `load_board_notification_rules(` defines notification rules for posted load offer, carrier message, booking, failure, stale status, webhook error, approval request, approval decision, and reconciliation issue. Route coverage includes `GET /api/loadboard/loads/notifications`, `GET /api/loadboard/loads/notifications/preferences`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/errors`, and `POST /api/dashboard/actions/create-task`. Notification kinds are `loadboard_posted_load_offer`, `loadboard_carrier_message`, `loadboard_booking`, `loadboard_failure`, `loadboard_stale_status`, `loadboard_webhook_error`, `loadboard_approval_request`, `loadboard_approval_decision`, and `loadboard_reconciliation_issue`. Audit events are `loadboard_notification_rule_matched`, `loadboard_notification_queued`, `loadboard_notification_suppressed`, and `loadboard_notification_failed`. This adds no backend route. STLoads remains the load board of record.

Load Boards notification preferences are documented in `docs/loadboards-notification-preferences.md` and add no backend route. Backend contract `load_board_notification_preferences(` defines recipient defaults for dispatcher, load owner, manager, accounting, admin, and support recipients. Route coverage includes `GET /api/loadboard/loads/notifications/preferences`, `PUT /api/loadboard/loads/notifications/preferences`, and `GET /api/loadboard/loads/notifications`. Recipient defaults cover board notification kinds such as `loadboard_carrier_message`, `loadboard_failure`, `loadboard_stale_status`, `loadboard_reconciliation_issue`, `loadboard_posted_load_offer`, `loadboard_booking`, `loadboard_approval_request`, `loadboard_approval_decision`, `loadboard_dangerous_override_requested`, and `loadboard_webhook_error`. Audit events are `loadboard_notification_preferences_read`, `loadboard_notification_preferences_updated`, and `loadboard_notification_preferences_suppressed`. This adds no backend route. STLoads remains the load board of record.

Load Boards data freshness contract is documented in `docs/loadboards-data-freshness-contract.md` and adds no backend route. Backend contract `load_board_data_freshness_contract` defines fresh, stale, delayed, out of sync, failed, unknown, and provider unavailable states. Route coverage includes `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/health`, and `GET /api/loadboard/loads/export`. Operator states include Current, Refresh needed, Delayed, Review mismatch, Failed, Unknown, and STLoads unavailable. Audit events are `loadboard_freshness_evaluated`, `loadboard_freshness_changed`, and `loadboard_freshness_unavailable`. This adds no backend route. STLoads remains the load board of record.

Load Boards freshness display rules are documented in `docs/loadboards-freshness-display-rules.md` and add no backend route. The browser route `/load-boards` maps backend-owned freshness states to operator labels across overview metrics, handoff rows, inspector, webhook events, sync errors, health panels, and exports. Existing route coverage remains `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/health`, and `GET /api/loadboard/loads/export`. Operator labels are Current, Refresh needed, Delayed, Review mismatch, Failed, Unknown, and STLoads unavailable. CSS classes are `loadboards-freshness-fresh`, `loadboards-freshness-stale`, `loadboards-freshness-delayed`, `loadboards-freshness-out-of-sync`, `loadboards-freshness-failed`, `loadboards-freshness-unknown`, and `loadboards-freshness-provider-unavailable`. This adds no backend route. STLoads remains the load board of record.

Load Boards provider outage mode is documented in `docs/loadboards-provider-outage-mode.md` and adds no backend route. The browser route `/load-boards` enters outage mode when `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/events`, or `GET /api/loadboard/stloads/errors` indicates STLoads is unavailable. Push, requeue, and webhook retry actions are queued locally; withdraw and close are blocked until STLoads returns; rows, inspector, and export remain read-only; STLoads provider links are hidden. Affected mutation routes remain `POST /api/loadboard/stloads/push`, `POST /api/loadboard/stloads/requeue`, `POST /api/loadboard/stloads/withdraw`, `POST /api/loadboard/stloads/close`, and `POST /api/loadboard/stloads/errors/:id/retry`. Outage audit event is `loadboard_provider_outage_mode_applied`. This adds no backend route. STLoads remains the load board of record.

Load Boards outage recovery behavior is documented in `docs/loadboards-outage-recovery.md` and adds no backend route. Recovery rechecks STLoads credentials through `GET /api/loadboard/stloads/health`, drains queued actions through existing queue routes such as `POST /api/loadboard/stloads/requeue`, retries safe failures through `POST /api/loadboard/stloads/errors/:id/retry`, marks unsafe failures for review through `POST /api/dashboard/actions/create-task`, and records audit events `loadboard_outage_recovery_started`, `loadboard_outage_credentials_rechecked`, `loadboard_outage_queue_drained`, `loadboard_outage_safe_retry_requested`, `loadboard_outage_unsafe_failure_marked_for_review`, and `loadboard_outage_recovery_completed`. Read routes remain `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/events`, and `GET /api/loadboard/stloads/errors`. This adds no backend route. STLoads remains the load board of record.

Load Boards public board acceptance criteria are documented in `docs/loadboards-public-board-acceptance-criteria.md` and add no backend route. Public board actions must pass customer contract, carrier safety, company reputation, and operator clarity gates before `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, or `POST /api/loadboard/loads/bulk` creates public STLoads exposure. Failed gates return plain English reasons such as `Customer contract blocks public board posting`, `Carrier safety review required`, `Appointment window needs review`, `Operator needs contact clarity`, and `Operator needs document clarity`, and create no STLoads side effect. Read route coverage remains `GET /api/loadboard/loads` and `GET /api/loadboard/stloads/handoffs`. This adds no backend route. STLoads remains the load board of record.

Load Boards task dependency labels are documented in `docs/loadboards-task-dependency-labels.md` and add no backend route. Remaining `loadboards.md` tasks must include visible `depends on:` labels for dependency labels, route documentation, owner labels, risk labels, production blockers, smoke coverage, definition of done, and production smoke. Dependency labels sequence owner, risk, v1 scope, definition of done, and release signoff work before production. This governance work changes no backend route, request routing, persistence, permissions, middleware, or STLoads behavior. STLoads remains the load board of record.

Load Boards owner labels are documented in `docs/loadboards-owner-labels.md` and add no backend route. Remaining `loadboards.md` tasks must include visible `[owners: ...]` labels covering frontend, backend, middleware, database, devops, QA, docs, security, operations, and business accountability as applicable. Owner labels govern review accountability only and change no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior. STLoads remains the load board of record.

Load Boards risk labels are documented in `docs/loadboards-risk-labels.md` and add no backend route. Remaining `loadboards.md` tasks must include visible `[risks: ...]` labels covering `risk: security`, `risk: financial`, `risk: compliance`, `risk: data exposure`, `risk: external provider`, `risk: migration`, `risk: production deploy`, and `risk: operator workflow` as applicable. Risk labels classify verification requirements only and change no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior. STLoads remains the load board of record.

Load Boards v1 production scope is documented in `docs/loadboards-v1-production-scope.md` and adds no backend route. V1 release scope covers `/load-boards`, `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/loads/export`, STLoads push/queue/withdraw/close/requeue mutation routes, STLoads sync error retry/resolve/dismiss routes, `POST /api/loadboard/stloads/webhooks/status`, and `POST /api/loadboard/loads/bulk`. The v1 cut line requires no demo data, plain English operator copy, company scope, permission checks, redaction, idempotency, CSRF, sanitized audit evidence, production blocker closure, focused tests, and Code Engine smoke evidence before release. Later hardening may include advanced analytics, expanded diagnostics, additional provider support, and extended automation, but no work may be deferred if it weakens authentication, company scope, permissions, redaction, audit evidence, idempotency, CSRF, production smoke checks, or the STLoads record boundary. This governance work changes no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior. STLoads remains the load board of record.

Load Boards ready and done standards are documented in `docs/loadboards-ready-done-standards.md` and add no backend route. The standards define ready-to-start gates, definition-of-done gates, route documentation requirements, tests or document coverage checks, no demo data, plain English operator copy, company scope, permission checks, CSRF, idempotency, rate limiting, audit evidence, redaction, smoke coverage, manual QA expectations, accepted UX behavior, release blockers, and removal rules for `loadboards.md`. Route gates cover `/load-boards`, `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/loads/export`, STLoads push/queue/withdraw/close/requeue routes, STLoads sync error retry/resolve/dismiss routes, `POST /api/loadboard/stloads/webhooks/status`, and `POST /api/loadboard/loads/bulk`. This governance work changes no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior. STLoads remains the load board of record.

Load Boards production signoff checklist is documented in `docs/loadboards-production-signoff-checklist.md` and adds no backend route. The checklist requires engineering signoff, operations signoff, security signoff, and dispatcher or business signoff before deployment. Required evidence covers tests or document coverage checks, route contracts in `apiroutes.md`, company scope, tenant isolation, permissions, CSRF, idempotency, rate limits, audit evidence, redaction, migration rollback or forward-fix notes, Code Engine revision and rollback evidence, smoke tests, monitoring and alert ownership, secrets validation without secret values, provider outage procedure, emergency stop procedure, accepted deferrals, and residual risk. Smoke route coverage includes `/load-boards`, `GET /api/auth/session`, `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/handoffs/:id`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/loads/export`, STLoads push/queue/withdraw/close/requeue routes, STLoads sync error retry/resolve/dismiss routes, `POST /api/loadboard/stloads/webhooks/status`, and `POST /api/loadboard/loads/bulk`. This governance work changes no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior. STLoads remains the load board of record.

Load Boards backend idempotency tests add no backend route. They verify `loads_idempotency_claim` and `loads_store_idempotency_json` protect existing retryable action routes for push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk actions, and that exact replays return `x-sabertms-idempotency-replay` instead of repeating side effects.

Load Boards backend STLoads failure-mode tests add no backend route. They verify operator-safe classification for STLoads unavailable, credential failure, provider rejection, timeout, conflict, duplicate request, and retry exhaustion across the existing STLoads handoff, webhook, health, idempotency, and retryability helpers. Retryable transient failures such as unavailable and timeout remain retryable; credential, provider rejection, validation, missing-data, permission, and retry-exhausted failures require operator correction or review before another handoff is queued.

EDI / Tenders responsive layout adds no backend route. The browser route `/edi` keeps the dense desktop tender table horizontally scrollable, preserves the existing read route `GET /api/loadboard/loads/tenders`, keeps export on `GET /api/loadboard/loads/tenders/export`, and leaves tender mutations on the existing documented action routes such as accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation resolution, response retry, task creation, and load creation. The command bar remains usable on tablet and mobile through responsive grid controls, and the inspector becomes a full-height mobile sheet without changing authentication, company scope, permissions, CSRF, idempotency, middleware, persistence, or STLoads behavior.

EDI / Tenders accessibility coverage adds no backend route. The browser route `/edi` keeps native table semantics plus explicit grid, rowgroup, row, columnheader, and gridcell roles for the tender table that reads from `GET /api/loadboard/loads/tenders`. Command bar, saved view, filter clear, export, task, refresh, queue tab, inspector, and tender-open controls carry accessible labels or current-state markers. Focus and dark-mode contrast changes are frontend-only and do not change authentication, company scope, permissions, CSRF, idempotency, middleware, persistence, or STLoads behavior.

EDI / Tenders user preference persistence uses planned route `GET /api/users/me/preferences/edi-tenders` / `PUT /api/users/me/preferences/edi-tenders` for backend preference restore and save when that user-preference API is implemented. Current browser behavior uses scoped local fallback key `sabertms.edi.preferences.{user}` plus existing saved-view and sort fallback keys, preserving column visibility, density, selected view, sort, filters, inspector width, and custom saved views per user. Reset removes the local EDI preference keys and returns `/edi` to production defaults. This changes no tender data route, mutation route, authentication boundary, company scope, CSRF, idempotency, middleware, database schema, or STLoads behavior.

EDI / Tenders observability is documented in `docs/edi-tender-observability.md` and adds no backend route. Structured logs use event `edi_tenders.route`, source `saber_tms`, scope `edi_tenders`, and include route, operation, company, actor, tender id, partner id, control number, correlation id, result, duration, result count, and redacted filters. Metric coverage includes `edi_tenders_query_latency_ms`, `edi_tenders_mutation_failures_total`, `edi_tenders_deadline_misses_total`, `edi_tenders_response_failures_total`, `edi_tenders_validation_failures_total`, `edi_tenders_duplicate_count`, `edi_tenders_dead_letter_count`, `edi_tenders_replay_failures_total`, `edi_tenders_partner_ack_delay_ms`, and `edi_tenders_export_failures_total`. Alert thresholds and runbook anchors include `slow-edi-tender-queries`, `edi-tender-mutation-failures`, `edi-tender-deadline-misses`, `edi-response-failures`, `edi-validation-failures`, `edi-duplicate-spike`, `edi-dead-letter-backlog`, `edi-replay-failures`, `edi-partner-ack-delay`, and `edi-export-failures`. Covered routes remain the existing EDI tender route family under `/api/loadboard/loads/tenders`, including `GET /api/loadboard/loads/tenders` and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`; this changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, or STLoads behavior. STLoads remains the loadboard of record.

EDI / Tenders monitoring alerts are documented in `docs/edi-tender-monitoring-alerts.md` and add no backend route. Alert policy covers `high_error_rate`, `slow_tender_queries`, `inbound_failure_spike`, `response_failure_spike`, `deadline_miss_spike`, `duplicate_spike`, `dead_letter_backlog`, `partner_ack_delay`, `failed_exports`, and `replay_failures`. Alert owners are `backend owner`, `database owner`, `edi owner`, `integration owner`, `operations owner`, and `ops owner`. Each alert has an owner, severity, threshold, response steps, route coverage, and a matching observability metric such as `edi_tenders_mutation_failures_total`, `edi_tenders_query_latency_ms`, `edi_tenders_validation_failures_total`, `edi_tenders_response_failures_total`, `edi_tenders_deadline_misses_total`, `edi_tenders_duplicate_count`, `edi_tenders_dead_letter_count`, `edi_tenders_partner_ack_delay_ms`, `edi_tenders_export_failures_total`, or `edi_tenders_replay_failures_total`. Route coverage remains the existing `/api/loadboard/loads/tenders` route family plus planned replay/dead-letter route placeholders. Production release is blocked when owner, severity, threshold, response step, route coverage, or runbook anchor evidence is missing. This changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, or STLoads behavior.

EDI / Tenders runbook is documented in `docs/edi-tender-runbook.md` and adds no backend route. It covers `Auth Failure`, `Partner Outage`, `Inbound Parsing Failure`, `Outbound Response Failure`, `Deadline Miss`, `Dead-Letter Backlog`, `Replay Failure`, `Export Failure`, and `Database Issue` recovery actions. `Rollback` guidance requires identifying the last known good Git commit, Docker image, and Code Engine revision, confirming whether the issue is code, config, database, partner, transport, or data-specific, and avoiding rollback across incompatible migrations without review. `Smoke Tests` include `cargo test -p broker-backend --bin broker-backend edi_tender_runbook_documents_incidents_rollback_smoke_and_routes`, focused backend observability and monitoring alert tests, plus manual checks for `/edi`, `GET /api/loadboard/loads/tenders`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, unauthenticated route rejection, redacted export, and permission/CSRF/idempotency/audit coverage for tender actions. This changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, database schema, or STLoads behavior. STLoads remains the loadboard of record.

EDI tender API contract versioning is documented in `docs/edi-tender-api-contract-versioning.md` and adds no backend route. Contract version: edi.tenders.v1. Versioned response contracts cover `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/events`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `POST /api/loadboard/loads/tenders/:tender_id/create-load`, `GET /api/loadboard/loads/tenders/partners/health`, and `GET /api/loadboard/loads/tenders/export`. JSON envelopes include `contract_version`; CSV export carries `x-sabertms-contract-version`. Backward-compatible additions allow that `new nullable fields may be added`; breaking-change rules state `do not remove or rename existing fields within edi.tenders.v1`, do not change field meaning or unit within the same version, and require `edi.tenders.v2` plus route documentation before incompatible rollout. This changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, database schema, tender workflow behavior, or STLoads behavior. STLoads remains the loadboard of record.

EDI tender multi-tab and multi-user behavior is documented in `docs/edi-tender-multi-user-conflict-behavior.md` and adds no standalone endpoint. Same user editing a tender in two tabs and two users editing the same tender both use the tender row `updated_at` as `expected_updated_at` on `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response`. Missing or malformed guards return `customer_tender_concurrency_required`; stale guards return HTTP 409 `customer_tender_updated_by_another_user` with `superseded_by_update`, `current_updated_at`, and `refresh_route`. The `/edi` UI must preserve selected tender, filters, pagination, visible rows, draft reason text, and inspector context, show `Updated by another user. Refresh.`, and refresh through `GET /api/loadboard/loads/tenders/:tender_id` or the current list route before retry. This changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, database schema, tender workflow behavior, or STLoads behavior. STLoads remains the loadboard of record.

EDI tender feature degradation policy is documented in `docs/edi-tender-feature-degradation-policy.md` and adds no backend route. Keep unaffected tender workflows usable. Scoped degraded states are `partner_health_unavailable` with operator copy `Partner health unavailable`, `pricing_data_unavailable` with operator copy `Pricing unavailable`, `capacity_data_unavailable` with operator copy `Capacity unavailable`, and `response_delivery_unavailable` with operator copy `Response delivery unavailable`. Covered read routes include `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/partners/health`, `GET /api/loadboard/loads/tenders/partners/:partner_id/health`, and `GET /api/loadboard/loads/tenders/export`; covered write or action routes include `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, and `POST /api/dashboard/actions/create-task`. Partner health failure disables only health drilldown; pricing failure disables pricing-dependent decisions such as accept and auto-accept; capacity failure disables capacity-dependent decisions such as accept and auto-accept; response delivery failure disables response retry and auto-response only. The `/edi` UI preserves existing usable rows, selected tender, filters, pagination, visible columns, and inspector context, never fabricates partner health, pricing, capacity, response, or placeholder tender records, and shows scoped retry labels. This changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, database schema, tender workflow behavior, or STLoads behavior. STLoads remains the loadboard of record.

EDI tender archival policy is documented in `docs/edi-tender-archival-policy.md` and adds no mutation route. Tender list and export routes support `archive_scope={active|archived|all}` on `GET /api/loadboard/loads/tenders` and `GET /api/loadboard/loads/tenders/export`; invalid values return `invalid_customer_tender_archive_scope`. The default scope is active and must exclude archived tenders from active views by default. Archived terminal states are `accepted`, `rejected`, `canceled`, `cancelled`, `duplicate`, `closed`, and `archived`; active states include received, pending, review, and hold. Status filters for terminal states and specific search queries may expand backend scope to all to keep archived tenders searchable for authorized users without returning them to default active queues. Archival is visibility-only and must preserve audit history after archival, including tender rows, payload references, load creation evidence, response history, `load_events`, `search_audit_log`, and `GET /api/loadboard/loads/tenders/:tender_id/events`. This changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, database schema, tender workflow behavior, or STLoads behavior. STLoads remains the loadboard of record.

Carriers tab shell uses browser route `/carriers` and detail route `/carriers/:carrier_id`. The shell reads real carrier data only from `GET /api/carriers?q=&limit=25`, which is authenticated, company-scoped, and protected by `search.network`; it renders loading, empty, unavailable, and permission-denied states without demo rows, placeholder carriers, or seeded records. Detail navigation continues to use `GET /api/carriers/:id` for selected carrier records. No new backend route is added for this shell pass.

Carrier directory table uses the existing `/carriers` browser route and `GET /api/carriers?q={query}&limit={limit}` data route. The table is horizontally scrollable and maps one real API carrier row to carrier name, status, MC number, DOT number, primary dispatch contact, safety rating, insurance status, compliance status, preferred lanes, equipment types, open loads, last load, on-time score, claims flag, tracking responsiveness, assigned owner, risk flags, and updated timestamp. Carrier links preserve selected state through `/carriers/:carrier_id`, which reads `GET /api/carriers/:id`. The carrier list response now exposes nullable contract fields for `preferred_lanes`, `equipment_types`, `open_loads`, `last_load`, `on_time_score`, `claims_flag`, `tracking_responsiveness`, `assigned_owner`, and `risk_flags`; unavailable production data renders as a blank operator-safe dash and never creates demo carrier rows.

Carrier directory filters use `/carriers?status={status}&equipment={equipment}&lane={lane}&region={region}&safety={safety}&owner={owner}&flag={flag}` for browser state and keep selected carrier links on `/carriers/:carrier_id`. The current list request remains `GET /api/carriers?q={query}&limit={limit}` and accepts optional `status`, `equipment`, `lane`, `region`, `safety`, `owner`, and `flag` query fields; empty `q` returns real company carriers, one-character `q` returns no rows, and unsupported production fields stay nullable until carrier schema tasks add durable columns. The frontend applies the same filters to the loaded real carrier rows, supports clearing one filter without resetting the others, supports clearing all carrier filters back to `/carriers`, and never fabricates rows for active, inactive, onboarding, compliance hold, insurance expired, blocked, equipment, lane, region, safety, preferred carrier, do-not-use, poor tracking, missing documents, or owner views.

Carrier directory sorting and pagination use `/carriers?q={query}&status={status}&equipment={equipment}&lane={lane}&region={region}&safety={safety}&owner={owner}&flag={flag}&sort={sort_key}&limit={25|50|75|100}&cursor={cursor}&selected_id={carrier_id}` for browser state and `GET /api/carriers?q={query}&limit={limit}&cursor={cursor}&sort={sort_key}&status={status}&equipment={equipment}&lane={lane}&region={region}&safety={safety}&owner={owner}&flag={flag}` for data. Supported sort keys are `name_asc`, `name_desc`, `status_asc`, `status_desc`, `mc_asc`, `mc_desc`, `safety_asc`, `safety_desc`, `insurance_asc`, `insurance_desc`, `compliance_asc`, `compliance_desc`, `last_load_asc`, `last_load_desc`, `on_time_asc`, `on_time_desc`, `tracking_asc`, `tracking_desc`, `owner_asc`, `owner_desc`, `updated_asc`, and `updated_desc`. Page size is bounded to 1-100 server-side and 25/50/75/100 in the browser; cursor is bounded to 0-10000. Changing filters, sort, or page size resets cursor to zero. Previous and next pagination preserve filters, sort, page size, and selected carrier id when present. Nullable production-only columns sort deterministically but remain blank until later schema tasks add durable carrier performance, lane, owner, and risk fields.

Carrier create workflow uses `POST /api/carriers`. The route requires an authenticated Saber session, non-empty company scope, and `search.network` until dedicated carrier create permissions are introduced. Request fields are `legal_name`, optional `dba_name`, required `status`, optional `status_reason`, required `owner`, required `carrier_type`, required `dispatch_contact`, optional `mc_number`, optional `dot_number`, optional `scac`, `approved_exemption`, optional `after_hours_contact`, optional `billing_contact`, optional `remittance_address`, optional `operating_regions`, optional `equipment_offered`, and optional `notes`. The route requires legal name, carrier status, owner, carrier type, dispatch contact, and at least one of MC number, DOT number, or approved exemption. Supported statuses are `active`, `onboarding`, `inactive`, `blocked`, `compliance_hold`, `insurance_hold`, `do_not_use`, and `archived`; `blocked`, `compliance_hold`, `insurance_hold`, `do_not_use`, and `archived` require `status_reason`. Supported carrier types normalize to `motor_carrier`, `drayage`, `intermodal`, `parcel`, `courier`, `broker_partner`, `fleet_partner`, and `other`; each type has a stable operator label, compliance requirement list, and dispatch eligibility policy. Successful responses return `{ carrier }` using the carrier detail/list record shape, including id, legal name, status, status reason, MC number, DOT number, SCAC, carrier type, owner, dispatch contact, timestamps, and nullable profile fields. Duplicate checks are scoped by `company_name` and reject duplicate legal name, normalized MC number, normalized DOT number, and normalized SCAC before insert. Stable errors are `authentication_required`, `forbidden`, `missing_company_scope`, `database_unconfigured`, `missing_carrier_legal_name`, `missing_carrier_status`, `invalid_carrier_status`, `carrier_status_reason_required`, `missing_carrier_owner`, `missing_carrier_type`, `invalid_carrier_type`, `missing_carrier_dispatch_contact`, `missing_carrier_identifier_or_exemption`, `duplicate_carrier_mc_number`, `duplicate_carrier_dot_number`, `duplicate_carrier_scac`, `duplicate_carrier_name`, `carrier_duplicate_check_failed`, `carrier_create_failed`, and `carrier_create_audit_failed`. Successful creates write `search_audit_log` evidence with route `POST /api/carriers`, operation `carrier_create`, actor, company, carrier id, correlation id when supplied, and the created non-sensitive carrier profile snapshot. Durable create-profile columns are added by `backend/migrations/0061_carrier_create_profile.sql`; durable status reason storage is added by `backend/migrations/0063_carrier_status_controls.sql`.

Carrier edit workflow uses `PATCH /api/carriers/:id`. The route requires an authenticated Saber session, non-empty company scope, and `search.network` until dedicated carrier update permissions are introduced. Request fields are optional and controlled: `legal_name`, `dba_name`, `status`, `status_reason`, `owner`, `carrier_type`, `dispatch_contact`, `after_hours_contact`, `billing_contact`, `remittance_address`, `tax_id`, `banking_profile`, `operating_regions`, `equipment_offered`, `notes`, `mc_number`, `dot_number`, and `scac`. Status updates use the same supported statuses as create; `blocked`, `compliance_hold`, `insurance_hold`, `do_not_use`, and `archived` require `status_reason`. Carrier type updates use the same classification as create and reject unsupported values with `invalid_carrier_type`. The route reads the existing carrier inside the current `company_name` boundary, returns `not_found` for missing or cross-company ids, rejects requests with no actual field changes, checks company-scoped duplicates for changed legal name, normalized MC number, normalized DOT number, and normalized SCAC, and updates only supplied allowed fields. Successful responses return `{ carrier, changed_fields }` with the updated carrier detail/list record shape. Stable errors are `authentication_required`, `forbidden`, `missing_company_scope`, `database_unconfigured`, `not_found`, `invalid_carrier_status`, `carrier_status_reason_required`, `invalid_carrier_type`, `carrier_update_no_changes`, `carrier_update_duplicate_mc_number`, `carrier_update_duplicate_dot_number`, `carrier_update_duplicate_scac`, `carrier_update_duplicate_name`, `carrier_duplicate_check_failed`, `carrier_update_failed`, and `carrier_update_audit_failed`. Successful edits write `search_audit_log` evidence with route `PATCH /api/carriers/:id`, operation `carrier_update`, actor, company, carrier id, correlation id when supplied, changed field names, and before/after values for every changed field, including status reason when changed. Durable edit remittance columns are added by `backend/migrations/0062_carrier_edit_remittance_fields.sql`; durable status reason storage is added by `backend/migrations/0063_carrier_status_controls.sql`.

Carrier status and type controls are enforced through `POST /api/carriers`, `PATCH /api/carriers/:id`, and dispatch-ready load creation through `POST /api/loadboard/loads`. Carrier statuses `blocked`, `compliance_hold`, `insurance_hold`, `do_not_use`, and `archived` block dispatch assignment. Carrier types `motor_carrier`, `drayage`, `intermodal`, `parcel`, `courier`, and `fleet_partner` are dispatch eligible when other assignment gates pass; `broker_partner` and `other` require non-dispatch/manual handling and are not dispatch eligible. When a create-load request has `carrier_assignment_state=dispatch_ready`, the backend looks up the named carrier within the current company by legal name or DBA; if the known carrier has a dispatch-blocking status, the route rejects the load create with stable error `carrier_status_blocks_dispatch`, and if the known carrier type is not assignment eligible it rejects with `carrier_type_assignment_ineligible` before creating load or audit side effects. Lookup failures return `carrier_status_lookup_failed`. This adds no new browser route and no standalone carrier status or type route.

Carrier contacts use `GET /api/carriers/:id/contacts` and `POST /api/carriers/:id/contacts`. Both routes require an authenticated Saber session, non-empty company scope, and `search.network`; the carrier id must exist inside the current company or the routes return `not_found`. The list route returns `{ contacts }` from company-scoped `contacts` rows where `entity_type='carrier'` and `entity_id=:id`, ordered with active reachable contacts first. Contact response fields are `id`, `carrier_id`, `name`, `email`, `phone`, `role`, `preferred_communication_method`, `active`, `do_not_contact`, `created_at`, and `updated_at`. Create request fields are `name`, optional `email`, optional `phone`, required `role`, optional `preferred_communication_method`, optional `inactive`, and optional `do_not_contact`. Supported roles are `dispatch`, `after_hours_dispatch`, `tracking`, `billing`, `claims`, `safety`, `compliance`, and `executive_escalation`; supported preferred communication methods are `email`, `phone`, `sms`, `portal`, and `none`. Create requires name, valid role, valid preferred method when supplied, valid email or phone when supplied, and at least one reachable channel unless `do_not_contact=true`; `inactive=true` stores `active=false`. Stable errors are `authentication_required`, `forbidden`, `missing_company_scope`, `database_unconfigured`, `not_found`, `carrier_query_failed`, `carrier_contacts_query_failed`, `carrier_contact_name_required`, `carrier_contact_role_required`, `invalid_carrier_contact_role`, `invalid_carrier_contact_method`, `invalid_carrier_contact_email`, `invalid_carrier_contact_phone`, `carrier_contact_channel_required`, `carrier_contact_create_failed`, and `carrier_contact_create_audit_failed`. Successful creates write `search_audit_log` evidence with route `POST /api/carriers/:id/contacts`, operation `carrier_contact_create`, actor, company, carrier id, contact id, correlation id when supplied, and the created non-sensitive contact profile snapshot. Durable contact preference and flag columns are added by `backend/migrations/0064_carrier_contacts_preferences.sql`.

Carrier contact edit workflow uses `PATCH /api/carriers/:id/contacts/:contact_id`. The route requires an authenticated Saber session, non-empty company scope, and `search.network`; the contact must be a company-scoped `contacts` row with `entity_type='carrier'`, `entity_id=:id`, and matching `contact_id`, otherwise the route returns `not_found`. Request fields are optional and controlled: `name`, `email`, `phone`, `role`, `preferred_communication_method`, `active`, and `do_not_contact`. Role and preferred-method values use the same supported taxonomy as carrier contact create. Email and phone updates are sensitive contact-field edits and additionally require `carriers.contacts.sensitive`, `carriers.admin`, or `search.admin`; otherwise the route returns `carrier_contact_sensitive_forbidden`. Empty email or phone strings clear those fields. Requests with invalid email, invalid phone, invalid role, invalid preferred method, no actual changes, or no reachable channel when both email and phone are cleared while `do_not_contact=false` are rejected before persistence. Successful responses return `{ contact, changed_fields }` with the same contact response shape as list/create. Stable errors are `authentication_required`, `forbidden`, `missing_company_scope`, `database_unconfigured`, `not_found`, `carrier_contact_query_failed`, `carrier_contact_name_required`, `invalid_carrier_contact_role`, `invalid_carrier_contact_method`, `invalid_carrier_contact_email`, `invalid_carrier_contact_phone`, `carrier_contact_channel_required`, `carrier_contact_sensitive_forbidden`, `carrier_contact_update_no_changes`, `carrier_contact_update_failed`, and `carrier_contact_update_audit_failed`. Successful edits write `search_audit_log` evidence with route `PATCH /api/carriers/:id/contacts/:contact_id`, operation `carrier_contact_update`, actor, company, carrier id, contact id, correlation id when supplied, changed field names, and before/after values for every changed contact field.

Carrier profile inspector uses `/carriers/:carrier_id`, `GET /api/carriers/:id`, and `GET /api/auth/session`. The inspector shows legal name, DBA, MC number, DOT number, SCAC, carrier type, status, status reason, owner, dispatch contact, after-hours contact, billing contact, remittance address, operating regions, equipment offered, notes, risk notes, and audit summary from the carrier detail response. Sensitive remittance, tax, and banking fields render `Restricted` unless the user has `carriers.sensitive`, `carriers.admin`, or `search.admin`; risk notes render `Restricted` unless the user has `carriers.risk`, `carriers.admin`, or `search.admin`. Profile links preserve route ownership for related work: `/loads?carrier={carrier}`, `/documents?carrier={carrier}`, `/carriers/:carrier_id/compliance`, `/carriers/:carrier_id/lanes`, `/carriers/:carrier_id/rates`, `/carriers/:carrier_id/onboarding`, `/carriers/:carrier_id/performance`, `/tasks?related_type=carrier&related={carrier_id}`, and `/carriers/:carrier_id/audit`. Nullable profile fields remain blank or restricted until durable carrier profile, remittance, risk, and audit storage is implemented; no demo profile records are created.

Locations tab shell uses browser route `/locations` and detail route `/locations/:location_id`. The shell stays inside the authenticated Saber TMS app layout and left navigation, reads real location data only from `GET /api/locations?q=&limit=25`, and renders loading, empty, unavailable, and permission-denied states without demo rows, placeholder locations, seeded records, or synthetic facility data. The data route requires authentication, company scope, and `search.network`; short or empty query terms return an empty `locations[]` response until later directory tasks add full list semantics. Existing detail navigation continues to use `GET /api/locations/:id` for company-scoped location reads. No new backend route, mutation route, audit requirement, CSRF requirement, idempotency requirement, database schema, or STLoads route is added for this shell pass.

Location create workflow uses `POST /api/locations`. The route requires an authenticated Saber session, non-empty company scope, and `search.network` until dedicated location create permissions are introduced. Request fields are `facility_name`, `location_type`, `status`, `address`, `city`, `state`, `postal_code`, `country`, optional `timezone`, and optional `geocode_lookup`; it requires every profile/address field and accepts the timezone requirement only when `timezone` is present or `geocode_lookup=true`. Duplicate detection is company-scoped and rejects an existing durable location with the same normalized facility name, city, state, postal code, and country with `409 duplicate_location`. Successful creates insert a real `locations` row for the currently durable fields, return `201 { location }`, and write `search_audit_log` evidence with route `POST /api/locations`, operation `location_create`, actor, company, location id, correlation id when supplied, and the submitted create profile snapshot including address, type, status, timezone, and geocode lookup intent. Stable errors are `authentication_required`, `forbidden`, `missing_company_scope`, `database_unconfigured`, `missing_location_facility_name`, `missing_location_type`, `missing_location_status`, `missing_location_address`, `missing_location_city`, `missing_location_state`, `missing_location_postal_code`, `missing_location_country`, `missing_location_timezone_or_geocode`, `duplicate_location`, `location_duplicate_check_failed`, `location_create_failed`, and `location_create_audit_failed`. No STLoads route, IBM deployment route, or external publication route is added.

Location directory table uses `/locations?selected_id={location_id}` for browser selected-row state and `GET /api/locations?q={query}&limit={limit}` for data. The table is compact and horizontally scrollable and maps one real API location row to location name, location type, status, address, city, state, ZIP, timezone, primary contact, linked customer, linked carrier, appointment required, hours status, dock restrictions, geofence status, last load, open loads, risk flags, and owner. Location row selection is preserved in the URL with `selected_id`; missing production fields render as a blank operator-safe dash and never create demo or placeholder location records. Current backend list responses already provide id, name, city, state, postal code, country, and updated timestamp; nullable frontend contract fields for type, status, address, timezone, contacts, linked customer/carrier, appointment, hours, dock, geofence, load counts, risk, and owner remain blank until later location schema and list-route tasks add durable columns. This adds no backend route, mutation route, audit requirement, CSRF requirement, idempotency requirement, database schema, or STLoads route.

Location directory filters use `/locations?type={type}&status={status}&state={state}&region={region}&customer={customer}&carrier={carrier}&appointment_required={required|not_required}&missing_hours=true&missing_geocode=true&geofence_missing=true&blocked=true&needs_review=true&owner={owner}&selected_id={location_id}` for browser state and forward the active values to `GET /api/locations?q={query}&limit={limit}` as optional query fields. Clearing one filter removes only that query value and preserves the rest of the browser state, including selected location id when present. Supported filter coverage includes location type, status, state, region, linked customer, linked carrier, appointment required, missing hours, missing geocode, geofence missing, blocked, needs review, and owner. Current filtering is applied to the loaded real location rows and nullable production-only fields remain blank until durable location schema tasks add backend predicates; the UI never fabricates matching rows for filtered views. This adds no backend route, mutation route, audit requirement, CSRF requirement, idempotency requirement, database schema, or STLoads route.

Location directory sorting and pagination use `/locations?type={type}&status={status}&state={state}&region={region}&customer={customer}&carrier={carrier}&appointment_required={required|not_required}&missing_hours=true&missing_geocode=true&geofence_missing=true&blocked=true&needs_review=true&owner={owner}&sort={sort_key}&limit={25|50|75|100}&cursor={cursor}&selected_id={location_id}` for browser state and forward active filters, `sort`, bounded `limit`, and bounded `cursor` to `GET /api/locations?q={query}&limit={limit}` as optional query fields. Supported sort keys are `name_asc`, `name_desc`, `type_asc`, `type_desc`, `status_asc`, `status_desc`, `city_asc`, `city_desc`, `state_asc`, `state_desc`, `timezone_asc`, `timezone_desc`, `last_load_asc`, `last_load_desc`, `open_loads_asc`, `open_loads_desc`, `owner_asc`, `owner_desc`, `risk_asc`, `risk_desc`, `updated_asc`, and `updated_desc`. Page size is bounded to 25, 50, 75, or 100 in the browser; cursor is bounded to 0-10000. Previous and next pagination preserve filters, sort, page size, and selected location id when present. Current sorting and pagination are applied to loaded real location rows until durable backend list-route sorting and cursor predicates are implemented; no placeholder or demo rows are created. This adds no backend route, mutation route, audit requirement, CSRF requirement, idempotency requirement, database schema, or STLoads route.

Location profile inspector uses `/locations?selected_id={location_id}`, `GET /api/locations?q={query}&limit={limit}`, and `GET /api/auth/session`. The inspector hydrates only from the selected real location row returned by the list response and shows facility name, legal/entity name, location type, status, address, timezone, geocode state, precise coordinates, geofence radius, primary contact, after-hours contact, linked customers, linked carriers, owner, notes, dispatch instructions, restricted instructions, and audit summary. Precise coordinates render `Restricted` unless the session includes `locations.coordinates`, `locations.admin`, or `search.admin`; restricted instructions render `Restricted` unless the session includes `locations.instructions`, `locations.admin`, or `search.admin`. Related workflow links route to `/loads?location={location}`, `/documents?location={location}`, `/tasks?related_type=location&related={location_id}`, `/customers?location={location}`, `/carriers?location={location}`, and `/locations/:location_id/audit`. Missing selected rows render no placeholder profile record; nullable profile fields remain blank or restricted until durable location detail/profile storage is implemented. This adds no backend route, mutation route, audit requirement, CSRF requirement, idempotency requirement, database schema, or STLoads route.

Shippers tab shell uses browser route `/shippers` and data route `GET /api/shippers?limit={limit}`. The data route requires an authenticated Saber session, company scope, and `search.network`; page size is bounded from 1 to 100. The current shell returns an empty `shippers[]` collection until durable shipper directory storage is implemented, and the browser renders loading, empty, unavailable, and permission-denied states without demo rows, placeholder shippers, or seeded records. The shell stays inside the authenticated Saber TMS layout and left navigation through the existing `/shippers` route registration.

Shipper directory table uses `/shippers?selected_id={shipper_id}` for browser selected-row state and `GET /api/shippers?limit={limit}` for data. The list response contract exposes shipper name, status, primary pickup location, primary contact, linked customer, open pickup loads, appointment required, pickup hours status, dock restrictions, commodity profile, document requirements, last pickup, missed pickup rate, detention risk, risk flags, owner, and updated timestamp. The table is compact and horizontally scrollable; missing production data renders as a blank operator-safe dash. Until durable shipper storage is implemented, the route returns an empty company-scoped `shippers[]` collection and never fabricates placeholder rows.

Shipper directory filters use `/shippers?status={status}&linked_customer={customer}&pickup_location={location}&appointment_required={required|not_required}&flag={missing_hours|dock_restrictions|missing_documents|blocked|onboarding|needs_review}&commodity_profile={commodity}&detention_risk={risk}&owner={owner}` for browser state and forward the same fields to `GET /api/shippers?limit={limit}`. Clearing one filter removes only that query value and preserves the rest of the browser state, including selected shipper id when present. Supported filter coverage includes status, linked customer, pickup location, appointment required, missing hours, dock restrictions, commodity profile, missing documents, blocked, onboarding, needs review, detention risk, and owner. Unsupported appointment and flag tokens are ignored by the backend filter contract until durable shipper storage implements database-backed predicates.

Shipper directory sorting and pagination use `/shippers?sort={sort_key}&limit={25|50|75|100}&cursor={cursor}&selected_id={shipper_id}` plus the active filter query values for browser state and forward `sort`, bounded `limit`, bounded `cursor`, and active filters to `GET /api/shippers`. Supported sort keys are `name_asc`, `name_desc`, `status_asc`, `status_desc`, `customer_asc`, `customer_desc`, `open_pickups_asc`, `open_pickups_desc`, `appointment_asc`, `appointment_desc`, `last_pickup_asc`, `last_pickup_desc`, `missed_pickup_asc`, `missed_pickup_desc`, `detention_asc`, `detention_desc`, `owner_asc`, `owner_desc`, `updated_asc`, and `updated_desc`. Page size is bounded to 25, 50, 75, or 100 in the browser and 1-100 in the backend contract; cursor is bounded to 0-10000. Pagination preserves selected shipper id when present and resets cursor when filters, sort, or page size change.

Shipper profile inspector uses `/shippers?selected_id={shipper_id}`, `GET /api/shippers`, and `GET /api/auth/session`. The inspector hydrates from the selected shipper row returned by the list response and shows legal name, DBA, shipper type, status, linked customers, default pickup locations, primary contact, after-hours contact, owner, pickup instructions, driver-facing instructions, internal notes, and audit summary. Restricted pickup and driver instructions render `Restricted` unless the session has `shippers.instructions`, `shippers.admin`, or `search.admin`; internal notes render `Restricted` unless the session has `shippers.sensitive`, `shippers.admin`, or `search.admin`. Related workflow links route to `/loads?shipper={shipper}`, `/customers?shipper={shipper}`, `/locations?shipper={shipper}`, `/documents?shipper={shipper}`, `/tasks?related_type=shipper&related={shipper_id}`, `/shippers/:shipper_id/performance`, and `/shippers/:shipper_id/audit`. Missing production data renders as a blank operator-safe dash and no demo profile data is created.

Assets tab shell uses browser route `/assets` and data route `GET /api/assets?limit={limit}`. The data route requires an authenticated Saber session, company scope, and `search.network`; page size is bounded from 1 to 100. The current shell returns an empty `assets[]` collection until durable asset directory storage is implemented, and the browser renders loading, empty, unavailable, and permission-denied states without demo rows, placeholder assets, or seeded records. The shell stays inside the authenticated Saber TMS layout and left navigation through the existing `/assets` route registration.

Asset directory table uses `/assets?selected_id={asset_id}` for browser selected-row state and `GET /api/assets?limit={limit}` for data. The list response contract exposes unit number, asset type, status, current location, assigned driver, assigned carrier, terminal, current load, equipment type, VIN or serial, plate, compliance flags, maintenance due, last inspection, last movement, owner, and risk flags. The table is compact and horizontally scrollable; missing production data renders as a blank operator-safe dash. Until durable asset storage is implemented, the route returns an empty company-scoped `assets[]` collection and never fabricates placeholder asset rows.

Asset directory filters use `/assets?asset_type={asset_type}&status={status}&equipment_type={equipment_type}&terminal={terminal}&assigned_state={assigned|unassigned}&maintenance_due={due|overdue|clear}&expired_compliance=true&reefer_capable=true&hazmat_capable=true&available_now=true&out_of_service=true&retired=true&selected_id={asset_id}` for browser state and forward the same filter fields to `GET /api/assets?limit={limit}`. Clearing one filter removes only that query value and preserves the rest of the browser state, including selected asset id when present; clearing all filters preserves selected asset id. Unsupported assignment and maintenance tokens are ignored by the backend filter contract until durable asset storage implements database-backed predicates.

Asset directory sorting and pagination use `/assets?sort={sort_key}&limit={25|50|75|100}&cursor={cursor}&selected_id={asset_id}` plus active filter query values for browser state and forward `sort`, bounded `limit`, bounded `cursor`, and active filters to `GET /api/assets`. Supported sort keys are `unit_number_asc`, `unit_number_desc`, `status_asc`, `status_desc`, `asset_type_asc`, `asset_type_desc`, `terminal_asc`, `terminal_desc`, `maintenance_due_asc`, `maintenance_due_desc`, `inspection_date_asc`, `inspection_date_desc`, `last_movement_asc`, `last_movement_desc`, `owner_asc`, `owner_desc`, `updated_asc`, and `updated_desc`. Page size is bounded to 1-100 server-side and 25/50/75/100 in the browser; cursor is bounded to 0-10000. Changing filters, sort, or page size resets cursor to zero. Previous and next pagination preserve active filters, sort, page size, and selected asset id when present.

Asset profile inspector uses `/assets?selected_id={asset_id}`, `GET /api/assets`, and `GET /api/auth/session`. The inspector hydrates from the selected asset row returned by the list response and shows unit number, VIN or serial, plate, plate state, make, model, year, asset type, equipment class, dimensions, weight capacity, capabilities, ownership type, owner, lessor, terminal, status, current load, current location, notes, and ownership cost when permissioned. Sensitive lessor and ownership cost fields render `Restricted` unless the session has `assets.sensitive`, `assets.admin`, or `search.admin`. Related workflow links route to `/loads?asset={asset_id}`, `/documents?asset={asset_id}`, `/assets/:asset_id/maintenance`, `/assets/:asset_id/compliance`, `/tracking?asset={asset_id}`, `/assets/:asset_id/assignments`, and `/assets/:asset_id/audit`. Missing production data renders as a blank operator-safe dash and no demo profile data is created.
