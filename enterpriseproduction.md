# Enterprise Production Operations Tasks

This file is planning scope for the Saber TMS Operations tab. Items are not implementation claims unless the repository already has matching code, migrations, tests, or route documentation proving them. Preserve company-scoped backend data, no demo rows in normal tenants, STLoads as the loadboard of record, authenticated Saber sessions, CSRF and idempotency on mutations, route permission checks, stable errors, and audit evidence.

Command Center scope is frozen as of 2026-06-12. The freeze evidence is `docs/command-center-scope-freeze.md`; Command Center feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, compliance, rollback, or live-stability classification.

Search scope is frozen as of 2026-06-13. The freeze evidence is `docs/search-scope-freeze.md`; Search feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, compliance, migration-checksum, rollback, or live-stability classification.

Dashboard scope is frozen as of 2026-06-16. The freeze evidence is `docs/dashboard-scope-freeze.md`; Dashboard feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, compliance, migration-checksum, rollback, visual-regression, accessibility, or live-stability classification.

Tasks scope is frozen as of 2026-06-16. The freeze evidence is `docs/tasks-scope-freeze.md`; Tasks feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, import, queue-workflow, compliance, migration-checksum, rollback, STLoads-safety, or live-stability classification.

Load Boards scope is frozen as of 2026-06-16. The freeze evidence is `docs/loadboards-scope-freeze.md`; Load Boards feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, webhook, provider-boundary, compliance, migration-checksum, rollback, STLoads-safety, visual-regression, accessibility, or live-stability classification.

Loads planning coverage note:
- Loads is complete at the planning level and should not receive more Loads planning tasks unless implementation exposes a concrete production gap.
- Covered areas: real route-backed lifecycle, detail page, stops, carrier assignment, rate confirmation, accessorials, exceptions, appointments, generated documents, bulk operations, conflict handling, visibility/redaction, financial readiness, tracking readiness, STLoads readiness, audit timeline, filters/search, export review, route failure matrix, visual contract, templates, draft recovery, amendments, cancellation, closeout, reference governance, commodity/equipment validation, customer/facility rules, messaging/notifications, claims/OS&D, retention/legal hold, analytics, import quality, customer portal contract, tablet check, and final production gate.
- Do not add duplicate Loads tasks for these items; continue by implementing existing Loads defects or adding only newly discovered defects.
- Loads scope is not frozen by the Load Boards freeze. Freeze Loads only through a separate Loads freeze decision after confirming the broader Loads module has no remaining route-backed production gaps.

281. [ ] Add EDI/Tenders v1 production surface.
    - Build route-backed views for Incoming, Pending Review, Accepted, Rejected, Response Issues, Failed, and Archived.
    - Ensure every view is company-scoped, partner-scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, partner isolation, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

282. [ ] Add EDI/Tenders detail route.
    - Add a reload-safe tender detail route with customer, partner, lane, stops, equipment, rates, references, deadlines, raw/sanitized message, generated load link, response state, and audit.
    - Handle missing tenders, restricted tenders, archived tenders, partner mismatch, parser gaps, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, section hydration, generated load link, missing tender, restricted tender, partner isolation, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

283. [ ] Add EDI/Tenders lifecycle.
    - Support received, parsed, pending review, accepted, rejected, expired, failed, reprocessed, load-created, archived, and held states with validated transitions.
    - Record actor, company, partner, message type, source message, reason, timestamp, idempotency key, and audit event for each mutation.
    - Add tests for lifecycle transitions, invalid transitions, stale state, duplicate response, parser failure, permissions, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

284. [ ] Add 204 tender intake.
    - Parse and validate tender load data, stops, contacts, references, equipment, commodity, rates, dates, appointment windows, and customer/partner rules.
    - Reject incomplete, unsafe, duplicate, malformed, or cross-company tender data with plain-English errors and preserved evidence.
    - Add tests for valid 204 intake, missing required data, malformed segments, duplicate tender, bad dates, partner mismatch, redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

285. [ ] Add 990 response workflow.
    - Support accept and reject responses with reason, deadline, partner rule, outbound message status, idempotency, and audit history.
    - Prevent duplicate, late, unauthorized, stale, or partner-invalid responses.
    - Add tests for accept, reject, late response, duplicate response, outbound failure, retry, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

286. [ ] Add 997 functional acknowledgment tracking.
    - Track accepted, partially accepted, rejected, missing, late, duplicate, and mismatched acknowledgments for inbound and outbound EDI messages.
    - Link acknowledgment state to tender detail, partner health, transport monitoring, tasks, and audit history.
    - Add tests for accepted 997, rejected 997, missing acknowledgment, late acknowledgment, duplicate acknowledgment, control mismatch, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

287. [ ] Add 824 application advice handling.
    - Capture partner-side rejection, validation issues, missing data, business-rule failures, and post-response issues from 824 application advice.
    - Route issues to pending review, response issue queue, tasks, partner diagnostics, and audit timeline.
    - Add tests for 824 intake, issue classification, linked tender update, task creation, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

288. [ ] Add EDI/Tenders partner contract profiles.
    - Support customer/partner-specific rules for required segments, accepted equipment codes, deadline windows, reject reasons, reference rules, mapping versions, and response requirements.
    - Enforce profiles during intake, review, accept, reject, reprocess, export, and generated load creation.
    - Add tests for profile matching, fallback rules, required segment enforcement, equipment code validation, deadline enforcement, permissions, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

289. [ ] Add EDI/Tenders control number reconciliation.
    - Track ISA, GS, ST, interchange, group, transaction, partner, sequence, duplicate, missing, replay, and mismatch states.
    - Prevent unsafe processing of duplicate or out-of-sequence messages unless explicitly reprocessed with approval.
    - Add tests for duplicate control number, missing sequence, replay protection, mismatch detection, approved reprocess, partner isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

290. [ ] Add EDI/Tenders mapping version history.
    - Version mappings by partner, customer, message type, effective date, status, owner, test evidence, and rollback reference.
    - Preserve mapping version used for each parsed message and allow manager-approved rollback.
    - Add tests for mapping version selection, effective date handling, rollback, retired mapping denial, parser compatibility, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

291. [ ] Add tender-to-load conversion.
    - Convert accepted tenders into loads with source message evidence, customer rules, stops, references, equipment, rate data, documents, tracking readiness, and audit.
    - Prevent duplicate loads from duplicate tenders, duplicate responses, replayed messages, or browser retries.
    - Add tests for conversion, duplicate prevention, source evidence, missing data blockers, idempotency, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

292. [ ] Add EDI/Tenders expiration rules.
    - Auto-expire tenders by partner deadline, pickup window, customer rule, missing response, expired quote, or manager hold.
    - Show expiration timing and reason in list, detail, Dashboard, Command Center, Search, notifications, exports, and audit.
    - Add tests for expiration calculation, timezone handling, partner deadlines, customer rules, response blockers, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

293. [ ] Add EDI/Tenders reprocessing approval flow.
    - Require manager approval to reprocess production messages with reason, source payload, mapping version, before/after diff, expected outcome, and audit history.
    - Prevent unsafe reprocessing that would duplicate loads, duplicate responses, hide failures, or mutate archived evidence.
    - Add tests for approval request, approve, reject, reprocess after approval, blocked reprocess, diff capture, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

294. [ ] Add EDI/Tenders sandbox certification mode.
    - Support partner certification and test messages without creating production loads, production analytics, customer-visible notifications, or billing records.
    - Keep sandbox data clearly labeled, permissioned, isolated, purgeable, and excluded from production metrics.
    - Add tests for sandbox intake, sandbox accept/reject, production isolation, purge, permissions, and no production side effects.
    - Record every new or changed route in `apiroutes.md`.

295. [ ] Add EDI/Tenders message type separation.
    - Keep 204, 990, 997, 824, 214, invoice, and other EDI workflows separated by route, permission, parser, queue, diagnostics, and audit.
    - Prevent message-type confusion from routing a status update as a tender, a tender as an acknowledgment, or a test message as production.
    - Add tests for message type routing, wrong-type rejection, permission separation, parser separation, queue counts, and audit events.
    - Record every new or changed route in `apiroutes.md`.

296. [ ] Add EDI/Tenders transport monitoring.
    - Monitor SFTP, API, email, webhook, polling, outbound queue, retry queue, failed delivery, partner downtime, and credential health.
    - Show degraded state and safe retry guidance without exposing credentials or raw payloads to ordinary operators.
    - Add tests for transport health, failed inbound, failed outbound, retry behavior, credential redaction, provider outage, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

297. [ ] Add EDI/Tenders parser fuzz and negative tests.
    - Test malformed segments, missing required data, duplicate references, bad dates, bad control numbers, unsupported codes, oversize messages, and unexpected loops.
    - Ensure parser failures are safe, redacted, auditable, and never create partial unsafe loads.
    - Add tests for each malformed case, parser timeout, safe rejection, preserved evidence, redaction, and no accidental 500 responses.
    - Record every new or changed route in `apiroutes.md`.

298. [ ] Add EDI/Tenders redaction and raw message access.
    - Show normal users plain-English message summaries while restricting sanitized and raw payload access to permitted diagnostics users.
    - Redact credentials, contact data, rates where restricted, internal notes, partner secrets, and cross-company data from ordinary UI and exports.
    - Add tests for summary view, sanitized payload view, raw payload view, permission denial, export redaction, and audit access logging.
    - Record every new or changed route in `apiroutes.md`.

299. [ ] Clean EDI/Tenders operator language.
    - Replace raw segment names, enum labels, route names, `/api` text, SQL-like labels, and computer-speak with plain-English operator language outside diagnostics.
    - Keep technical segment details available only behind permissioned diagnostics and audit views.
    - Add tests or visual checks for visible copy in cards, tabs, tables, inspector, empty states, errors, exports, and action bars.
    - Record every new or changed route in `apiroutes.md`.

300. [ ] Add EDI/Tenders bulk actions.
    - Support bulk accept, reject, assign owner, reprocess request, archive, export, create task, retry outbound, and mark reviewed where permitted.
    - Require review of affected, skipped, blocked, stale, duplicate, expired, restricted, unsafe, and permission-denied records before applying changes.
    - Add tests for bulk preview, partial success, blocked rows, duplicate rows, expired rows, idempotency, permissions, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

301. [ ] Add EDI/Tenders route failure matrix.
    - Cover list, detail, intake, accept, reject, reprocess, acknowledgment, application advice, partner profiles, mapping versions, transport, diagnostics, bulk, export, and sandbox routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, parser failure, transport failure, server failure, unavailable, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

302. [ ] Add EDI/Tenders export controls.
    - Support CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, partner, visible columns, redaction, and route/audit references.
    - Prevent raw payloads, partner secrets, credentials, restricted rates, contacts, customer details, and cross-company records from exporting.
    - Add tests for CSV export, Excel export, PDF export, filter summaries, redaction, permissions, empty exports, and export audit.
    - Record every new or changed route in `apiroutes.md`.

303. [ ] Clean EDI/Tenders visual contract.
    - Make EDI/Tenders tabs, buttons, tables, filters, inspector, empty states, diagnostics, detail sections, and action bars match the production Saber visual contract.
    - Remove raw API labels, weak outlines, giant empty panels, clipped columns, overlapping labels, inconsistent buttons, and HTML-looking links.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

304. [ ] Add EDI/Tenders accessibility pass.
    - Verify keyboard tabs, filters, tables, detail route, accept/reject modals, reprocess approval, diagnostics, exports, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

305. [ ] Add EDI/Tenders post-deploy smoke.
    - Add deployed-app smoke coverage for loading EDI/Tenders, filtering views, opening detail, accept/reject, failed route, reprocess guard, acknowledgment display, exports, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

306. [ ] Add final EDI/Tenders production acceptance gate.
    - Require route documentation, permission tests, partner profiles, mapping evidence, parser negative tests, smoke coverage, export verification, visual checks, accessibility, no demo data, no raw API labels, rollback, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

307. [ ] Add EDI/Tenders duplicate tender business rules.
    - Distinguish duplicate tender ID, same load data, revised tender, canceled tender, replayed tender, and partner resend behavior.
    - Block unsafe duplicates while allowing valid revisions, cancellations, and approved reprocessing.
    - Add tests for duplicate tender ID, duplicate load data, valid revision, valid cancellation, replay protection, partner resend handling, and audit events.
    - Record every new or changed route in `apiroutes.md`.

308. [ ] Add EDI/Tenders tender revision workflow.
    - Support revised 204 updates before acceptance, after acceptance, and after load creation with changed rate, stops, equipment, references, dates, and customer rules.
    - Require review, diff display, downstream load impact, response impact, and audit history before applying risky revisions.
    - Add tests for pre-accept revision, post-accept revision, post-load revision, diff rendering, blocked revision, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

309. [ ] Add EDI/Tenders cancellation workflow.
    - Support partner tender cancellation before acceptance, after acceptance, and after load creation with safe downstream load, task, document, notification, and audit handling.
    - Prevent unsafe cancellation when dispatch, carrier assignment, billing, or customer rules require manager review.
    - Add tests for pre-accept cancellation, post-accept cancellation, post-load cancellation, blocked cancellation, notification routing, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

310. [ ] Add EDI/Tenders reject reason governance.
    - Maintain standardized reject reasons by partner, customer, tender type, deadline state, equipment, lane, rate, capacity, compliance, and business rule.
    - Enforce allowed reject reasons in UI, API, bulk actions, outbound 990 responses, exports, analytics, and audit.
    - Add tests for reason configuration, valid reason, invalid reason, partner-specific reason, bulk reject reason, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

311. [ ] Add EDI/Tenders deadline SLA timers.
    - Show visible tender response countdowns, due-soon warnings, overdue state, business-hours rules, partner deadlines, customer rules, and escalation before expiration.
    - Keep timers consistent across EDI/Tenders, Dashboard, Command Center, Search, Tasks, notifications, and exports.
    - Add tests for SLA calculation, timezone handling, business-hours rules, due-soon state, expiration, escalation, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

312. [ ] Add EDI/Tenders outbound queue retry policy.
    - Define retry schedule, max attempts, retryable errors, non-retryable errors, poison queue, manual retry approval, and failed outbound escalation.
    - Show safe retry guidance without leaking credentials, raw payloads, or partner secrets.
    - Add tests for retry schedule, max attempts, poison queue, manual retry approval, non-retryable failure, redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

313. [ ] Add EDI/Tenders partner credential rotation evidence.
    - Track SFTP/API/email/webhook credentials by partner with owner, last rotated, expiration, status, evidence, and audit history without exposing secret values.
    - Alert before expiration and block unsafe partner operations when credentials are expired or revoked.
    - Add tests for credential metadata, rotation evidence, expiration alert, expired credential behavior, secret redaction, permissions, and audit access logging.
    - Record every new or changed route in `apiroutes.md`.

314. [ ] Add EDI/Tenders data quality dashboard.
    - Surface missing references, bad mapping, stuck outbound, late acknowledgment, duplicate control numbers, missing partner profile, parser failures, expired tenders, and orphaned generated loads.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

315. [ ] Add EDI/Tenders partner health score.
    - Track acceptance rate, rejection rate, late acknowledgments, failed transmissions, mapping failures, reprocessing frequency, duplicate messages, SLA misses, and transport uptime.
    - Aggregate health without exposing restricted payloads, partner secrets, customer data, or cross-company data.
    - Add tests for health calculation, filters, redaction, tenant isolation, empty health state, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

316. [ ] Add EDI/Tenders customer-specific acceptance rules.
    - Support customer rules for auto-review, manual review, lane acceptance, equipment acceptance, rate tolerance, required references, blocked carriers, deadlines, and required documents.
    - Enforce rules during intake, review, accept, reject, conversion, revision, cancellation, exports, and customer-visible responses.
    - Add tests for rule matching, fallback rules, auto-review, manual review, blocked acceptance, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

317. [ ] Add EDI/Tenders financial variance review.
    - Compare accepted tender rate, generated load rate, carrier cost, customer billing rate, accessorials, and billed rate where permitted.
    - Flag variance beyond configured tolerance and route to manager review, billing hold, customer approval, or corrected load data.
    - Add tests for variance detection, tolerance matching, billing hold, manager review, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

318. [ ] Add EDI/Tenders incident mode.
    - Allow partner-scoped or system-scoped pause of intake, parsing, outbound responses, auto-conversion, retries, and reprocessing during bad mappings, bad credentials, bad transport, or partner incidents.
    - Show operators what is paused and why while preserving safe read-only access and manual review.
    - Add tests for incident mode enable, disable, scoped pause, suppressed automation, safe manual actions, permissions, observability, and audit events.
    - Record every new or changed route in `apiroutes.md`.

319. [ ] Add EDI/Tenders customer-safe notification preview.
    - Preview outbound customer-facing tender updates, accept/reject summaries, delay notices, cancellation notices, and issue notifications before sending where configured.
    - Show exactly what the customer will see and redact raw segments, provider payloads, partner secrets, internal notes, margin, private contacts, and audit internals.
    - Add tests for preview rendering, approval/send workflow, redaction, notification suppression, failed delivery, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

320. [ ] Add Documents v1 production surface.
    - Build route-backed views for Inbox, Needs Review, Missing, Expiring, Rejected, Approved, Billing Ready, Compliance Ready, Claims, and Archived.
    - Ensure every view is company-scoped, source-record scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

321. [ ] Add Documents detail route.
    - Add a reload-safe document detail route with preview, metadata, linked records, versions, notes, tags, classification, matching state, storage state, permissions, and audit.
    - Handle missing documents, restricted documents, archived documents, unsafe documents, deleted source records, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, preview hydration, linked records, missing document, restricted document, unsafe document, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

322. [ ] Add Documents storage contract.
    - Store immutable originals, safe derived files, checksum, content type, file size, storage key, retention state, restore state, and audit evidence.
    - Prevent mutation or deletion of originals outside approved retention, purge, or legal-hold workflows.
    - Add tests for immutable original storage, checksum validation, derived file creation, size limits, content type validation, restore, retention, and audit events.
    - Record every new or changed route in `apiroutes.md`.

323. [ ] Add Documents upload intake.
    - Validate uploads with file type, size, checksum, duplicate detection, unsafe or virus scan state, source record, uploader, and external source capture.
    - Keep unsafe, rejected, duplicate, and pending-scan documents visible only through safe states.
    - Add tests for valid upload, invalid type, oversize file, duplicate file, unsafe scan, external source capture, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

324. [ ] Add Documents generated document workflow.
    - Generate BOL, labels, rate confirmation, invoice packet, POD checklist, claim packet, compliance packet, pickup documents, and customer-required documents from source data.
    - Store generated documents with template, version, actor, timestamp, source data snapshot, export/download route, and audit evidence.
    - Add tests for each generated type, missing data blockers, source snapshot, versioning, redaction, download/export, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

325. [ ] Add Documents classification.
    - Support automatic and manual classification for BOL, POD, rate confirmation, invoice, W9, insurance, authority, claim evidence, compliance document, label, photo evidence, and other configured types.
    - Track classifier, confidence, review state, override reason, source record, and audit history.
    - Add tests for auto classification, manual classification, low confidence, override reason, invalid class, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

326. [ ] Add Documents OCR and text extraction.
    - Extract text with confidence, page references, searchable fields, retry state, failure state, redaction state, and extraction audit.
    - Index extracted text only where permissions and redaction rules allow it.
    - Add tests for extraction success, extraction failure, retry, confidence display, search indexing, redaction, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

327. [ ] Add Documents matching.
    - Match documents to loads, LTL orders, carriers, customers, shippers, locations, claims, invoices, tasks, and EDI/Tenders where permitted.
    - Use references, extracted text, source metadata, uploaded context, sender, document type, and date ranges to propose matches.
    - Add tests for matching to each source type, no-match state, multi-match state, permission redaction, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

328. [ ] Add Documents matching confidence and conflict resolution.
    - Show match confidence and require manual resolution when a document could match multiple records or conflicts with existing document state.
    - Preserve rejected matches, selected match, reason, reviewer, timestamp, and audit evidence.
    - Add tests for high-confidence auto-match, low-confidence review, conflict resolution, rejected match, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

329. [ ] Add Documents versioning.
    - Support revisions, corrected copies, voided versions, superseded versions, generated-source snapshots, version notes, and restore behavior.
    - Preserve immutable original evidence while making the active version clear to operators.
    - Add tests for new version, corrected version, voided version, superseded version, restore, active version display, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

330. [ ] Add Documents annotations and notes.
    - Support internal notes, review notes, pinned issues, field-level comments, page annotations, resolution notes, and redaction-safe comment visibility.
    - Keep notes separated by internal, customer-visible, carrier-visible, billing, compliance, and claims visibility where configured.
    - Add tests for note creation, annotation creation, pinned issues, visibility redaction, edit history, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

331. [ ] Add Documents request workflow.
    - Request POD, rate confirmation, invoice, claim evidence, compliance documents, customer documents, carrier documents, and internal review from the correct party.
    - Track requested party, channel, due time, template, linked source record, reminder state, received state, and audit history.
    - Add tests for request creation, required fields, recipient permissions, source linkage, received state, cancellation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

332. [ ] Add Documents request reminders.
    - Support reminder schedules, escalation, owner assignment, failed reminder state, notification audit, quiet hours where configured, and suppression rules.
    - Prevent duplicate reminder noise and preserve failed delivery evidence.
    - Add tests for reminder schedule, escalation, suppression, failed reminder, retry behavior, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

333. [ ] Add Documents packages.
    - Build billing packet, claims packet, carrier packet, customer packet, compliance packet, load packet, and LTL packet workflows.
    - Track packet requirements, missing items, generated documents, uploaded documents, approval state, export state, and audit evidence.
    - Add tests for packet creation, missing items, approval, export, redaction, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

334. [ ] Add Documents billing handoff.
    - Route billing-ready document packets with missing document blockers, invoice hold, approval state, accessorial evidence, rate confirmation, POD, and audit references.
    - Prevent billing handoff until required documents and approvals are complete.
    - Add tests for billing packet readiness, missing document blocker, invoice hold, approval, handoff, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

335. [ ] Add Documents compliance handoff.
    - Support authority, insurance, W9, carrier compliance, customer compliance, location compliance, asset compliance, expiration alerts, and renewal evidence.
    - Link compliance documents to carriers, customers, locations, assets, loads, tasks, and audit history.
    - Add tests for compliance document linkage, expiration alert, renewal, blocked compliance, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

336. [ ] Add Documents claims packet readiness.
    - Build claims packets with OS&D photos, POD, BOL, inspection notes, carrier notices, customer evidence, deadlines, claim form, and audit references.
    - Block claim submission until required evidence is present or a manager override is approved.
    - Add tests for packet readiness, missing evidence blocker, deadline tracking, manager override, export, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

337. [ ] Add Documents photo evidence.
    - Support upload and capture of photos with metadata, source record, timestamp, optional location handling, redaction state, classification, and claim/accessorial linkage.
    - Prevent unauthorized exposure of location, private contacts, restricted customer data, or unsafe images.
    - Add tests for photo upload, metadata capture, location redaction, claim linkage, accessorial linkage, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

338. [ ] Add Documents split, merge, and page operations.
    - Support split PDFs, merge documents, rotate pages, reorder pages, remove pages, extract pages, and preserve immutable originals.
    - Require reason and audit history for destructive-looking page operations.
    - Add tests for split, merge, rotate, reorder, remove, extract, original preservation, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

339. [ ] Add Documents external share and portal publication.
    - Support permissioned customer and carrier sharing with expiration, revocation, recipient scope, watermarking where configured, download limits, and audit evidence.
    - Prevent sharing restricted documents, unsafe documents, internal-only notes, margin, private contacts, provider payloads, and cross-company data.
    - Add tests for share creation, revocation, expiration, download, watermarking, permission denial, redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

340. [ ] Add Documents email ingestion.
    - Support inbound document mailbox, attachment extraction, sender trust, spam/unsafe handling, source matching, duplicate detection, and ingestion audit.
    - Keep untrusted or unsafe inbound documents in safe review states.
    - Add tests for trusted sender, untrusted sender, attachment extraction, spam handling, unsafe attachment, source matching, duplicate detection, and audit events.
    - Record every new or changed route in `apiroutes.md`.

341. [ ] Add Documents webhook and subscription events.
    - Publish events for document created, uploaded, generated, classified, matched, approved, rejected, expired, published, requested, received, versioned, and archived.
    - Make events idempotent, tenant-scoped, redacted, correlated, retryable, and safe for downstream workflows.
    - Add tests for event payloads, idempotency, redaction, retry behavior, tenant isolation, and failure handling.
    - Record every new or changed route in `apiroutes.md`.

342. [ ] Add Documents retention, legal hold, purge, and restore.
    - Support archive, purge, restore, retention schedules, legal hold blockers, evidence preservation, purge approvals, and audit history.
    - Block destructive actions when legal hold, claim, billing retention, compliance retention, or customer policy requires preservation.
    - Add tests for retention, archive, restore, purge approval, legal hold denial, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

343. [ ] Add Documents route failure matrix.
    - Cover list, detail, upload, download, preview, generate, classify, match, resolve, annotate, request, package, share, import, export, archive, purge, and restore routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, unsafe file, scan pending, server failure, unavailable, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

344. [ ] Add Documents export and download controls.
    - Support secure download, CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, visible columns, redaction, watermarking where configured, filename rules, and route/audit references.
    - Prevent restricted documents, unsafe documents, private contacts, margin, provider payloads, internal notes, and cross-company records from exporting or downloading.
    - Add tests for secure download, CSV export, Excel export, PDF export, filename rules, watermarking, redaction, permissions, empty exports, and export audit.
    - Record every new or changed route in `apiroutes.md`.

345. [ ] Clean Documents visual contract.
    - Make Documents views, preview panel, upload area, detail sections, package panels, request panels, matching panels, and action bars match the production Saber visual contract.
    - Remove raw API labels, weak outlines, giant empty boxes, clipped columns, overlapping labels, inconsistent buttons, and HTML-looking links.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, preview density, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

346. [ ] Add Documents accessibility pass.
    - Verify keyboard preview, page controls, upload, annotations, matching, requests, packages, modals, exports, download controls, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

347. [ ] Add Documents post-deploy smoke.
    - Add deployed-app smoke coverage for loading Documents, filtering views, opening detail, preview, upload, generate, download, request, package, matching, export, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

348. [ ] Add final Documents production acceptance gate.
    - Require route documentation, permission tests, storage evidence, scan states, retention/legal hold behavior, generated documents, package readiness, export verification, visual checks, accessibility, no demo data, no raw API labels, rollback, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

349. [ ] Add Documents template governance link.
    - Require every generated document to store the template id, template version, template approval state, source data snapshot, generation actor, and generation timestamp.
    - Show template lineage in detail, package, export, audit, and dispute views where permitted.
    - Add tests for template lineage capture, version capture, unapproved template blocking, source snapshot, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

350. [ ] Add Documents stale-source detection.
    - Detect when the linked load, LTL order, carrier, customer, shipper, location, claim, invoice, or source record changes after document generation or approval.
    - Mark affected documents as needs review, needs regeneration, stale, or superseded based on document type and business rules.
    - Add tests for source change detection, stale state, regeneration prompt, supersede behavior, permissions, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

351. [ ] Add Documents correction approval workflow.
    - Require manager-approved corrections for metadata, match, classification, generated output, visibility, packet inclusion, and source linkage when risk rules require it.
    - Capture reason, before/after values, evidence, reviewer, timestamp, downstream impact, and audit history.
    - Add tests for correction request, approval, rejection, required reason, downstream update, permission denial, and audit immutability.
    - Record every new or changed route in `apiroutes.md`.

352. [ ] Add Documents chain of custody.
    - Record who uploaded, generated, viewed, downloaded, shared, approved, rejected, classified, matched, corrected, archived, restored, purged, or exported each document and when.
    - Make custody records searchable and exportable only where permitted.
    - Add tests for custody event creation, view/download/share tracking, export tracking, permission redaction, tenant isolation, and audit immutability.
    - Record every new or changed route in `apiroutes.md`.

353. [ ] Add Documents customer and carrier visibility preview.
    - Preview exactly what customer-facing or carrier-facing users will see before publish, share, notification, or package export.
    - Highlight hidden fields, redacted pages, omitted notes, restricted documents, watermarking, expiration, and recipient scope.
    - Add tests for preview rendering, customer redaction, carrier redaction, restricted document blocking, share approval, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

354. [ ] Add Documents malware quarantine workflow.
    - Support quarantine, safe release, rejection, deletion request, scan retry, uploader notification, and security audit for unsafe or suspicious files.
    - Prevent preview, download, export, share, OCR, package inclusion, or matching while quarantined unless explicitly permitted for security review.
    - Add tests for quarantine state, release, rejection, scan retry, blocked actions, security permissions, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

355. [ ] Add Documents duplicate resolution workflow.
    - Support merge, link, supersede, reject, keep separate, and mark duplicate with reason, evidence, and audit history.
    - Preserve original files, versions, matches, notes, package references, and custody events during duplicate resolution.
    - Add tests for duplicate detection, merge, link, supersede, reject, original preservation, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

356. [ ] Add Documents expiration renewal workflow.
    - Support renewal owner, reminder schedule, replacement upload, approval, rejection, grace period, expired state, and compliance impact for insurance, authority, W9, licenses, contracts, and other expiring documents.
    - Link renewal state to carriers, customers, locations, assets, compliance holds, tasks, and notifications.
    - Add tests for renewal reminders, replacement upload, approval, rejection, expired state, compliance hold linkage, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

357. [ ] Add Documents packet PDF assembly rules.
    - Define packet ordering, cover page, table of contents, bookmarks, page numbers, watermarks, redaction, included document types, and missing-document placeholders.
    - Apply rules to billing packets, claims packets, compliance packets, customer packets, carrier packets, load packets, and LTL packets.
    - Add tests for packet order, cover page, bookmarks, watermarking, redaction, missing placeholders, export, and permissions.
    - Record every new or changed route in `apiroutes.md`.

358. [ ] Add Documents signed URL and session expiry policy.
    - Define temporary download/share link expiry, revocation, recipient scope, maximum downloads, audit tracking, and expired-link behavior when signed URLs are used.
    - Prevent reuse after revocation, expiration, permission changes, legal hold changes, quarantine, or record ownership changes.
    - Add tests for signed URL creation, expiry, revocation, permission change invalidation, download limit, audit tracking, and denied access.
    - Record every new or changed route in `apiroutes.md`.

359. [ ] Add Documents data quality dashboard.
    - Surface missing source, missing type, low OCR confidence, unmatched documents, duplicate documents, expired documents, failed scans, stale generated documents, missing package requirements, and broken external shares.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

360. [ ] Add Documents production acceptance gate by document type.
    - Define acceptance criteria for BOL, POD, rate confirmation, invoice packet, claim packet, compliance packet, carrier packet, customer packet, and LTL packet.
    - Require route documentation, generation/upload evidence, preview, redaction, export/download, package inclusion, permissions, retention, and smoke evidence per document type.
    - Add tests for each document-type gate, missing evidence, stale evidence, permission failure, route documentation mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

361. [ ] Add Doc Templates v1 production surface.
    - Build route-backed views for Active, Draft, Needs Review, Approved, Rejected, Disabled, and Archived templates.
    - Ensure every view is company-scoped, template-type scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

362. [ ] Add Doc Templates detail route.
    - Add a reload-safe template detail route with preview, fields, variables, version history, approval state, usage, scope, linked generated documents, and audit.
    - Handle missing templates, restricted templates, disabled templates, archived templates, invalid versions, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, preview hydration, version history, generated document links, missing template, restricted template, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

363. [ ] Add Doc Templates structured editor.
    - Build a structured editor for document sections, fields, variables, tables, terms, signatures, page layout, headers, footers, and conditional blocks.
    - Prevent unsupported markup, unsafe variables, broken conditions, and layout-breaking edits from being saved or published.
    - Add tests for section editing, variable insertion, table editing, signature blocks, invalid markup, broken conditions, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

364. [ ] Add Doc Templates variable registry.
    - Define allowed variables, source modules, data types, required or optional state, formatting rules, fallback behavior, redaction state, and display labels.
    - Prevent use of unknown, restricted, deprecated, or cross-company variables.
    - Add tests for valid variables, invalid variables, formatting, fallbacks, restricted variables, deprecated variables, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

365. [ ] Add Doc Templates data-source contracts.
    - Define data contracts for Loads, LTL Orders, Customers, Carriers, Shippers, Locations, Documents, Claims, Billing, Assets, and EDI/Tenders.
    - Validate required data before preview, publish, and document generation.
    - Add tests for each source contract, missing data blockers, type mismatches, redaction, tenant isolation, and generated document compatibility.
    - Record every new or changed route in `apiroutes.md`.

366. [ ] Add Doc Templates versioning.
    - Support draft, approved version, active version, superseded version, disabled version, archived version, rollback, version notes, and source diff.
    - Preserve version evidence on every generated document and block silent changes to active templates.
    - Add tests for new draft, approval version, activation, supersede, rollback, disabled version blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

367. [ ] Add Doc Templates approval workflow.
    - Support reviewer assignment, approval, rejection, requested changes, publish gate, change reason, effective date, and audit history.
    - Prevent unapproved templates from generating production documents unless a permitted sandbox/test render mode is used.
    - Add tests for approval request, approve, reject, requested changes, publish gate, unapproved template blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

368. [ ] Add Doc Templates test render.
    - Render previews using safe sample data or selected permitted source records without creating production documents.
    - Show missing variables, redacted values, page overflow, conditional sections, and layout warnings before publish.
    - Add tests for sample render, source-record render, missing variables, redaction, page overflow, layout warnings, permissions, and no production side effects.
    - Record every new or changed route in `apiroutes.md`.

369. [ ] Add Doc Templates validation.
    - Validate missing variables, invalid sections, unsupported fields, broken conditions, page overflow, invalid signatures, unsupported tables, and incompatible source contracts.
    - Block publish when validation errors remain and show plain-English fix guidance.
    - Add tests for each validation error, warning-only state, publish blocking, fix guidance, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

370. [ ] Add Doc Templates permissions.
    - Separate permissions for view, create, edit, approve, publish, disable, archive, use, test render, import, export, rollback, and view usage analytics.
    - Enforce permissions consistently across UI controls, routes, generation flows, imports, exports, and audits.
    - Add tests for each permission, hidden actions, denied routes, cross-company isolation, export redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

371. [ ] Add customer and carrier scoped Doc Templates.
    - Scope templates by customer, carrier, equipment, service type, commodity, document type, lane, compliance profile, and effective date.
    - Prevent incompatible or restricted templates from being selected during generation.
    - Add tests for customer scope, carrier scope, equipment scope, commodity scope, effective date, incompatible template blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

372. [ ] Add Doc Templates selection rules.
    - Automatically select the correct BOL, rate confirmation, label, invoice packet, claim packet, compliance packet, customer packet, carrier packet, and LTL packet template.
    - Explain selection reason and allow permitted override with reason and audit history.
    - Add tests for automatic selection, fallback selection, override, blocked override, missing template, permissions, and generated document lineage.
    - Record every new or changed route in `apiroutes.md`.

373. [ ] Add generated-document lineage for Doc Templates.
    - Ensure every generated document stores template id, template version, selected rule, source data snapshot, render actor, render timestamp, and render warnings.
    - Make lineage visible in generated document detail, package detail, exports, audit, and disputes where permitted.
    - Add tests for lineage capture, selected rule capture, source snapshot, render warnings, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

374. [ ] Add Doc Templates rollback impact review.
    - Show documents, active generation flows, customers, carriers, packets, and scheduled jobs affected by template rollback, disable, archive, or activation changes.
    - Require confirmation and reason for risky template changes.
    - Add tests for impact calculation, rollback review, disable review, archive review, confirmation, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

375. [ ] Add Doc Templates usage analytics.
    - Track usage count, generated document count, failures, stale templates, most-used templates, render errors, validation errors, override frequency, and approval cycle time.
    - Aggregate analytics without exposing restricted document content, customer data, carrier data, or cross-company data.
    - Add tests for analytics calculation, filters, empty analytics, redaction, tenant isolation, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

376. [ ] Add Doc Templates import and export.
    - Support safe template import and export with validation, version preservation, scope preservation, variable validation, no secrets, and rollback evidence.
    - Reject incompatible, unsafe, duplicate, unsupported, or cross-company imports with plain-English errors.
    - Add tests for valid import, invalid import, duplicate import, export, version preservation, secret rejection, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

377. [ ] Add Doc Templates duplicate detection.
    - Detect duplicate names, same document type and scope, conflicting active templates, duplicate variables, and conflicting selection rules.
    - Allow permitted merge, rename, disable, or keep separate decisions with reason and audit history.
    - Add tests for duplicate detection, conflict detection, merge, rename, disable, keep separate, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

378. [ ] Add Doc Templates legal and brand compliance.
    - Enforce approved logos, legal terms, required footer blocks, disclaimers, signature clauses, customer-specific legal language, and brand-safe formatting.
    - Block publish when required legal or brand blocks are missing or outdated.
    - Add tests for logo enforcement, legal terms enforcement, footer enforcement, customer legal language, publish blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

379. [ ] Add Doc Templates localization and timezone formatting.
    - Support date, time, currency, unit, address, timezone, phone, and locale formatting by company, customer, shipment, and document type.
    - Prevent ambiguous appointment windows, wrong timezone display, wrong currency, and incorrect unit conversion.
    - Add tests for date formatting, timezone formatting, currency formatting, unit conversion, address formatting, locale fallback, and generated document output.
    - Record every new or changed route in `apiroutes.md`.

380. [ ] Add Doc Templates route failure matrix.
    - Cover list, detail, create, edit, validate, preview, test render, approve, publish, disable, archive, rollback, import, export, usage analytics, and selection routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, render failure, server failure, unavailable, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

381. [ ] Clean Doc Templates visual contract.
    - Make the template list, editor, preview panel, validation panel, version history, approval workflow, usage panel, and action bars match the production Saber visual contract.
    - Remove raw API labels, raw variable noise in normal UI, weak outlines, giant empty boxes, clipped columns, overlapping labels, inconsistent buttons, and HTML-looking links.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, editor density, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

382. [ ] Add Doc Templates accessibility pass.
    - Verify keyboard editor, preview, validation messages, approval modals, version history, import/export, rollback review, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic labels, and screen-reader-friendly validation messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

383. [ ] Add Doc Templates post-deploy smoke.
    - Add deployed-app smoke coverage for loading Doc Templates, filtering views, opening detail, creating draft, preview render, validation, approval, disable, export, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

384. [ ] Add final Doc Templates production acceptance gate.
    - Require route documentation, permission tests, render tests, validation evidence, approval evidence, generated-document lineage, legal/brand checks, rollback evidence, smoke coverage, visual checks, accessibility, no demo data, no raw API labels, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

385. [ ] Add Doc Templates clause library.
    - Support reusable legal, operational, customer, carrier, billing, claims, compliance, and signature clauses with owner, approval state, version, scope, and audit history.
    - Prevent unapproved, expired, restricted, or incompatible clauses from being inserted into production templates.
    - Add tests for clause creation, approval, versioning, insertion, restricted clause blocking, expired clause blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

386. [ ] Add Doc Templates conditional logic governance.
    - Define safe rules for when sections, clauses, fields, tables, signatures, and disclaimers show or hide based on source data.
    - Test conditions against safe sample data and selected source records before publish, with no silent failures allowed.
    - Add tests for valid conditions, invalid conditions, missing data, fallback behavior, publish blocking, permissions, and render output.
    - Record every new or changed route in `apiroutes.md`.

387. [ ] Add Doc Templates signature field governance.
    - Define signer roles, required signatures, optional signatures, signature date rules, signer labels, signature order, missing-signature blockers, and audit evidence.
    - Apply signature rules consistently to BOLs, rate confirmations, claim packets, compliance packets, customer packets, and carrier packets.
    - Add tests for required signatures, optional signatures, signature order, missing-signature blocker, date formatting, permissions, and generated document output.
    - Record every new or changed route in `apiroutes.md`.

388. [ ] Add Doc Templates preview compare.
    - Compare old vs new rendered output before publishing a new template version.
    - Highlight changed clauses, variables, redactions, page count, signatures, terms, layout, and generated document risk.
    - Add tests for render comparison, changed field detection, page count change, redaction change, approval blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

389. [ ] Add Doc Templates dependency map.
    - Show packets, customers, carriers, lanes, document types, workflows, generated documents, scheduled jobs, and selection rules that depend on a template.
    - Use dependency evidence for rollback, disable, deprecation, migration, and release review.
    - Add tests for dependency discovery, permission redaction, missing dependency handling, rollback review linkage, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

390. [ ] Add Doc Templates deprecation workflow.
    - Support deprecating templates without breaking existing generated documents, active workflows, packet generation, or audit lineage.
    - Track replacement template, effective date, reason, owner, affected workflows, and migration state.
    - Add tests for deprecation, replacement selection, active workflow preservation, generated document preservation, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

391. [ ] Add Doc Templates migration tool.
    - Move selected document generation workflows, selection rules, customer scopes, carrier scopes, and packet rules from an old template version to a new version safely.
    - Require preview, affected-record list, rollback plan, approval, and audit history before migration.
    - Add tests for migration preview, approved migration, rollback, partial failure, permission denial, and generated document lineage preservation.
    - Record every new or changed route in `apiroutes.md`.

392. [ ] Add Doc Templates render performance guard.
    - Prevent huge templates, broken loops, runaway conditions, excessive pages, unsupported assets, and slow renders from degrading production.
    - Enforce render timeouts, payload limits, page limits, asset limits, and safe failure states.
    - Add tests for render timeout, oversized template, loop prevention, page limit, asset limit, degraded state, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

393. [ ] Add Doc Templates data quality dashboard.
    - Surface missing approvals, invalid variables, stale legal terms, duplicate active templates, render failures, broken selection rules, deprecated template use, and missing lineage.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

394. [ ] Add Doc Templates per-template-type acceptance gates.
    - Define final acceptance gates for BOL, labels, rate confirmation, invoice packet, claim packet, compliance packet, customer packet, carrier packet, LTL packet, and custom customer documents.
    - Require render evidence, data-source contract evidence, validation evidence, approval evidence, lineage, redaction, export/download, accessibility, and route documentation per template type.
    - Add tests for each template-type gate, missing evidence, stale evidence, permission failure, route documentation mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.
