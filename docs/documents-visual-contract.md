# Documents visual contract

Documents visual contract keeps the production Documents surface dense, stable, and operator-safe for dispatch, billing, compliance, claims, and customer service. The UI must use real route-backed document rows, consistent Saber production styling, and plain business language.

Route coverage:
- Browser route: `/documents`
- `GET /api/auth/session`
- `GET /api/documents`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `POST /api/documents`
- `POST /api/documents/generate`
- `POST /api/documents/email/ingest`
- `POST /api/documents/export`
- `POST /api/documents/packages`
- `POST /api/documents/packages/:package_id/download`
- `POST /api/documents/:id/download`
- `POST /api/documents/:id/share`
- `POST /api/documents/:id/split`
- `POST /api/documents/merge`
- `POST /api/documents/:id/page-operations`
- `GET /api/documents/:id/photo-metadata`
- `GET /api/documents/:id/photo-evidence`
- `GET /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`

Required visual surfaces:
- Documents library table uses stable row height, fixed table layout, clipped-overflow handling, safe horizontal scroll, visible selected row state, and the scan-first columns `Document`, `Type`, `Related Record`, `Customer / Carrier`, `Status`, `Source`, `Uploaded`, and `Next Action`.
- Empty Documents library state uses `No documents yet` with supporting copy for PODs, rate confirmations, BOLs, invoices, and supporting files, plus compact document-type chips inside the table surface.
- Empty Documents actions include route-safe `Upload` and `Clear filters` controls when applicable; `Upload` targets the focused upload panel and `Clear filters` returns to the unfiltered `/documents` route.
- Upload area stays compact, route-backed, and validation-focused without giant empty boxes or placeholder uploads; `.documents-focused-upload-panel` separates upload document, attach target, document type, file, and upload action from library search while `.documents-upload-support-details` keeps advanced metadata secondary.
- Preview panel shows available, unsupported, unsafe, scan-pending, and unavailable states without pretending file bytes exist.
- Detail sections for versions, notes, tags, classification, matching, retention, legal hold, photo metadata, photo evidence, page operations, packages, requests, and share controls keep consistent spacing and no nested card clutter.
- Package panels, request panels, matching panels, and action bars preserve one primary action, clear disabled states, and no overlapping labels.
- Export and download controls display secure state, redaction, watermark, actor, generated timestamp, and filename guidance without exposing raw signed URLs.

Required visual checks:
- Desktop, tablet, and narrow viewport checks for table density, filter wrapping, upload panel fit, preview frame size, inspector overflow, package panel fit, and action bar wrapping.
- Keyboard focus, hover, disabled, loading, selected, error, scan-pending, legal-hold, retention-blocked, no-results, and degraded states.
- No raw API text, no debug enum labels, no HTML-looking links, no clipped columns, no overlapping labels, no giant empty placeholders, no demo rows, and no hardcoded document records.
- Existing stable selectors include `.documents-page`, `.documents-library-layout`, `.documents-library-table`, `.documents-workspace-header`, `.documents-workspace-switcher`, `.documents-operational-worklist`, `.documents-empty-state`, `.documents-empty-state-types`, `.documents-empty-state-actions`, `.documents-compact-tabs`, `.documents-more-filters`, `.document-upload-panel`, `.documents-focused-upload-panel`, `.documents-upload-support-details`, `.document-review-panel`, `.document-preview-panel`, `.document-preview-frame`, `.document-download-panel`, `.document-text-panel`, `.document-expiration-panel`, `.document-retention-panel`, `.document-legal-hold-panel`, `.document-link-panel`, and `.document-version-panel`.

Audit evidence includes `documents_visual_contract_checked` when release validation captures route, viewport, surface, state, screenshot or log pointer, actor, timestamp, and unresolved issue summary. This is release documentation only and must not create production write traffic.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
