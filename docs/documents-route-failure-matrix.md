# Documents route failure matrix

Documents route failure matrix defines the stable failure behavior for every production Documents workflow. It blocks blank screens, unsafe retries, ambiguous permission failures, cross-company leakage, and destructive-looking actions while documents are loading, stale, quarantined, unsafe, retained, or legally held.

Route coverage:
- Browser route: `/documents`
- `GET /api/auth/session`
- `GET /api/documents`
- `POST /api/documents`
- `POST /api/documents/batch`
- `POST /api/documents/generate`
- `POST /api/documents/email/ingest`
- `POST /api/documents/stloads/sync`
- `POST /api/documents/export`
- `POST /api/documents/bulk`
- `POST /api/documents/duplicates/validate`
- `POST /api/documents/packages`
- `POST /api/documents/packages/:package_id/download`
- `POST /api/documents/requests`
- `GET /api/documents/request-templates`
- `POST /api/documents/request-templates`
- `POST /api/documents/request-templates/:template_id/send`
- `GET /api/documents/requests/:request_id`
- `POST /api/documents/requests/:request_id/reminders`
- `POST /api/documents/requests/:request_id/documents`
- `POST /api/documents/subscription-events`
- `POST /api/documents/webhooks/deliveries`
- `GET /api/documents/webhooks/deliveries/:delivery_id`
- `POST /api/documents/imports/legacy`
- `GET /api/documents/imports/legacy/:batch_id`
- `GET /api/documents/intake`
- `GET /api/documents/tags`
- `GET /api/documents/classification-rules`
- `POST /api/documents/classification-rules`
- `GET /api/documents/compliance/validation-rules`
- `POST /api/documents/compliance/validation-rules`
- `POST /api/documents/merge`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `POST /api/documents/:id/download`
- `GET /api/documents/:id/audit`
- `GET /api/documents/:id/timeline`
- `GET /api/documents/:id/graph`
- `GET /api/documents/:id/compare`
- `GET /api/documents/:id/photo-metadata`
- `PUT /api/documents/:id/photo-metadata`
- `GET /api/documents/:id/photo-evidence`
- `PUT /api/documents/:id/photo-evidence`
- `GET /api/documents/:id/quality`
- `PUT /api/documents/:id/quality`
- `GET /api/documents/:id/matching-confidence`
- `PUT /api/documents/:id/matching-confidence`
- `GET /api/documents/:id/matching-conflicts`
- `POST /api/documents/:id/matching-conflicts/resolve`
- `GET /api/documents/:id/recognized-codes`
- `POST /api/documents/:id/recognized-codes`
- `POST /api/documents/:id/compliance/validate`
- `GET /api/documents/:id/portal-publications`
- `POST /api/documents/:id/portal-publications`
- `POST /api/documents/:id/portal-publications/:publication_id/unpublish`
- `POST /api/documents/:id/archive`
- `POST /api/documents/:id/delete`
- `POST /api/documents/:id/restore`
- `POST /api/documents/:id/purge`
- `POST /api/documents/:id/split`
- `POST /api/documents/:id/page-operations`
- `POST /api/documents/:id/share`
- `GET /api/documents/:id/tags`
- `PUT /api/documents/:id/tags`
- `POST /api/documents/:id/storage-lifecycle`

Failure state coverage:
- Empty states keep filters visible, show no demo rows, and do not invent document records.
- Loading states disable upload completion, page operations, share, publish, export, download, archive, delete, restore, purge, and package download until the source route returns.
- Degraded states preserve read-only company-scoped rows when cached route data is available and mark unavailable panels by workflow name instead of raw API text.
- Unauthorized states show sign-in recovery and no tenant data.
- Forbidden states show permission denial with the attempted workflow name and no restricted row details.
- Validation failures show field-level repair guidance for upload metadata, photo evidence, split ranges, merge sources, page operation reason, export format, package content, email ingestion, subscription payload, webhook delivery, retention, legal hold, purge, and share recipients.
- Conflict and stale-source states require refresh or review before mutation.
- Unsafe file, scan pending, scan failed, infected, and unknown scan states block preview, download, export, package, share, portal publication, billing handoff, compliance handoff, claims packet, and external release.
- Retention, legal hold, claim hold, billing retention, compliance retention, customer policy, and purge approval states block destructive actions and external release until evidence is cleared.
- Server failure and unavailable states keep the page nonblank, preserve operator context, and expose retry only for idempotent or explicitly retryable routes.

Required test evidence:
- Route-level failure rendering for list, detail, upload, download, preview, generate, classify, match, resolve, annotate, request, package, share, import, export, archive, purge, and restore routes.
- Retry behavior for safe reads, intake, webhook delivery status, legacy import status, and page refresh.
- Disabled unsafe actions during loading, degraded, forbidden, conflict, stale-source, scan-pending, scan-failed, retention, legal-hold, and unavailable states.
- Permission denial for view, upload, preview, download, approve, reject, archive, delete, restore, purge, OCR, link, export, share, portal publication, webhook, subscription, import, and admin policy routes.
- No blank screen and no raw API labels in every documented failure state.

Audit evidence includes `documents_route_failure_rendered`, `documents_route_failure_retry_offered`, and `documents_route_failure_action_disabled` with route key, failure class, action key, retry eligibility, actor, company id, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
