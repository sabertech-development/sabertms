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

Remaining completion batch plan:
- Batch 06 - Documents evidence, page operations, sharing, ingestion, retention, failure matrix, export, visual, accessibility, smoke, and final gate: tasks 337-348.
- Batch 07 - Documents extended governance, stale-source, correction, custody, visibility, quarantine, duplicate, expiry, packet, signed URL, data quality, and per-type gates: tasks 349-360.
- Batch 08 - Doc Templates core surface, detail, editor, variables, source contracts, versioning, approval, and test render: tasks 361-368.
- Batch 09 - Doc Templates validation, permissions, scoping, selection, lineage, rollback review, analytics, and import/export: tasks 369-376.
- Batch 10 - Doc Templates duplicate, legal, localization, failure matrix, visual, accessibility, smoke, and final production gate: tasks 377-384.
- Batch 11 - Doc Templates advanced clause, conditional, signature, compare, dependency, deprecation, migration, performance, data quality, and per-type gates: tasks 385-394.
- Batch 12 - LTL mounted core API completion and route contract: tasks 395-403.
- Batch 13 - LTL permissions, real deployed smoke, quote lifecycle, and pickup execution: tasks 404-407.
- Batch 14 - LTL provider credentials, tender dispatch, retry recovery, tracking, status, and document ingestion: tasks 408-411.
- Batch 15 - LTL accounting/provider edge completion for accessorials, billing, invoices, disputes, rebills, POD/OS&D, and reweigh/reclass: tasks 412-418.
- Batch 16 - LTL liability, notifications, margin redaction, data quality, financial closeout, and scope-freeze gate: tasks 419-423.

Batch completion rules:
- Complete every task in a batch fully; do not leave partially implemented route contracts, placeholder UI, mocked-only behavior, or undocumented APIs.
- Update `apiroutes.md` immediately after each task that adds, removes, or changes an API route, browser route, permission dependency, smoke route, or route contract.
- Remove completed tasks from this file as they are completed, and update or delete the matching batch line when all tasks in that batch are gone.
- Do not run full cargo build/check/test until all remaining batches are completed. Use focused non-cargo validation as needed while implementing, then run the final cargo sweep once the remainder of this file is complete.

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

395. [ ] Add mounted LTL rating API.
    - Implement and mount `POST /api/ltl/orders/rates` behind `ltl.orders.rate`, tenant scope, CSRF, idempotency, stable validation errors, and audit logging.
    - Support quoting by order or normalized shipment payload, return carrier/service/rate/expiration/accessorial evidence, and persist selected rating evidence to LTL rating state or manual quote state as appropriate.
    - Wire the LTL frontend rating workflow to the mounted API with loading, empty, denied, invalid, unavailable, and retry-safe states instead of contract-only helpers.
    - Add focused backend and frontend tests for valid rating, invalid payload, permission denial, tenant isolation, idempotency replay/conflict, no-provider state, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

396. [ ] Add mounted LTL cancellation API.
    - Implement and mount `POST /api/ltl/orders/:order_id/cancel` behind `ltl.orders.cancel`, tenant scope, CSRF, idempotency, stable validation errors, and audit logging.
    - Enforce cancellation stage rules for before tender, after tender, after pickup request, and after pickup, including required carrier notification, tender id, pickup confirmation, return/disposition evidence, actor, reason, timestamp, and correlation id.
    - Update order status, lifecycle state, tender state, pickup or appointment state, billing blockers, and operator-facing detail state consistently after cancellation.
    - Add focused backend and frontend tests for each cancellation stage, missing evidence, terminal status, permission denial, tenant isolation, idempotency replay/conflict, audit event, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

397. [ ] Add mounted LTL billing handoff API.
    - Implement and mount `POST /api/ltl/orders/:order_id/billing-handoff` behind `ltl.orders.billing`, tenant scope, CSRF, idempotency, stable validation errors, and audit logging.
    - Require billing readiness checks for delivered or billable state, selected carrier, tender evidence, generated documents, POD or delivery evidence where required, no unresolved exception blockers, and no open claim blockers unless explicitly overridden by a permitted billing user.
    - Persist billing handoff state, handoff actor, handoff timestamp, blockers, override reason, and accounting correlation evidence for downstream invoice workflows.
    - Add focused backend and frontend tests for ready handoff, blocked handoff, override handoff, missing documents, open claim, unresolved exception, permission denial, tenant isolation, idempotency replay/conflict, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

398. [ ] Add mounted LTL claims and OS&D APIs.
    - Implement and mount `GET /api/ltl/orders/:order_id/claims`, `POST /api/ltl/orders/:order_id/claims`, `PATCH /api/ltl/orders/:order_id/claims/:claim_id`, and `POST /api/ltl/orders/:order_id/claims/:claim_id/documents` behind `ltl.orders.claims`, tenant scope, CSRF where mutating, idempotency where mutating, stable validation errors, and audit logging.
    - Support damage, shortage, loss, refusal, concealed damage, overage, delivery receipt linkage, document evidence, deadline tracking, claim status transitions, claim settlement fields, and billing blocker updates.
    - Hydrate the LTL detail claims section from the mounted API and remove any claims route that is only advertised but not functional.
    - Add focused backend and frontend tests for list, create, update, document attach, invalid source, invalid status, missing evidence, deadline required, billing blocker update, permission denial, tenant isolation, idempotency replay/conflict, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

399. [ ] Add mounted LTL exception workflow APIs.
    - Implement and mount `GET /api/ltl/orders/:order_id/exceptions`, `POST /api/ltl/orders/:order_id/exceptions`, `POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations`, and `POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution` behind `ltl.orders.exceptions`, tenant scope, CSRF where mutating, idempotency where mutating, stable validation errors, and audit logging.
    - Support pickup, terminal, delivery, appointment, weather, damaged freight, refused delivery, missing document, reweigh/reclass, and billing exception types with owner, reason, severity, due date, escalation, resolution, and lifecycle updates.
    - Hydrate the LTL detail exceptions section from the mounted API and remove any exceptions route that is only advertised but not functional.
    - Add focused backend and frontend tests for list, create, escalate, resolve, invalid type, missing owner, terminal exception state, billing blocker update, permission denial, tenant isolation, idempotency replay/conflict, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

400. [ ] Add mounted LTL export and saved-view APIs.
    - Implement and mount `GET /api/ltl/orders/export`, `GET /api/ltl/orders/saved-views`, `PUT /api/ltl/orders/saved-views`, `GET /api/ltl/orders/saved-views/:view_id`, and `DELETE /api/ltl/orders/saved-views/:view_id` behind `ltl.orders.export` or view permissions, tenant scope, stable validation errors, and audit logging.
    - Export only the filtered company-scoped LTL rows the user can view, apply redaction rules, preserve current filters/sort, support safe CSV or JSON output, and prevent raw API anchor dead ends in the UI.
    - Save, load, update, and delete LTL saved views for filters, sorts, visible columns, and queue tabs without cross-company leakage.
    - Add focused backend and frontend tests for export filters, redaction, empty export, permission denial, tenant isolation, saved-view CRUD, invalid view id, deleted view, UI download, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

401. [ ] Add mounted LTL bulk action, bulk export, and bulk print APIs.
    - Implement and mount `POST /api/ltl/orders/bulk`, `POST /api/ltl/orders/bulk/export`, and `POST /api/ltl/orders/bulk/print` behind the correct LTL permissions, tenant scope, CSRF, idempotency, stable validation errors, and audit logging.
    - Support preview and confirmed execution for permitted bulk status changes, assignment, labels, documents, export, print packet, and review-only actions with partial-failure reporting.
    - Replace any raw frontend bulk export or print anchors with mounted action handlers that show loading, denied, empty selection, partial failure, and retry-safe states.
    - Add focused backend and frontend tests for bulk preview, confirmed execution, empty selection, mixed permissions, partial failure, tenant isolation, idempotency replay/conflict, export output, print packet output, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

402. [ ] Reconcile LTL route contract, frontend actions, and API documentation.
    - Compare every `/api/ltl` route advertised in `apiroutes.md`, frontend route helpers, frontend permission gates, detail section routes, and the backend router.
    - Either implement and mount each production route or explicitly mark it planned and remove it from live UI actions, live detail hydration links, and operator workflows.
    - Add an automated LTL route contract test that fails when a live frontend action or advertised detail route points to an unmounted backend route.
    - Add focused tests for route documentation consistency, frontend action consistency, no raw API dead links, no live unmounted LTL routes, and no missing `apiroutes.md` entries for mounted LTL APIs.
    - Record every new or changed route in `apiroutes.md`.

403. [ ] Add final LTL production acceptance gate.
    - Require mounted route evidence, permission tests, tenant isolation tests, idempotency tests, audit tests, frontend failure states, route documentation, no demo data leakage, no raw API dead ends, claims evidence, exception evidence, rating evidence, billing handoff evidence, bulk/export evidence, visual checks, accessibility checks, and smoke evidence.
    - Block LTL scope freeze when any live UI action, detail section, permission gate, or documented production route is missing backend support or focused tests.
    - Run focused backend/frontend tests for each LTL production task and one full LTL backend/frontend test sweep before marking the gate complete.
    - Add tests for acceptance-gate pass, missing route evidence, stale `apiroutes.md`, unmounted frontend route, missing permission test, missing smoke evidence, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

404. [ ] Add LTL role permission provisioning.
    - Seed all production LTL permissions into role permissions, including view, create, edit, replay, rate, select carrier, tender, appointments, documents, tracking, billing, claims, exceptions, customer visibility, notifications, import, export, audit, admin, provider operations, accounting audit, dispute management, and closeout.
    - Map the permissions to operator, dispatcher, accounting, claims, admin, integration, and read-only roles without granting unsafe mutation rights to read-only users.
    - Add migration rollback notes, permission documentation, route permission matrix evidence, and UI hidden-action behavior for each role.
    - Add focused backend and frontend tests for every LTL permission, role assignment, denied route, hidden action, cross-company isolation, admin override, and no accidental legacy permission escalation.
    - Record every new or changed route or permission dependency in `apiroutes.md`.

405. [ ] Add real deployed LTL smoke coverage.
    - Replace or supplement mocked `**/api/**` browser smoke with an authenticated deployed smoke mode that exercises the real IBM backend routes without starting a local web server.
    - Cover `/ltl-orders`, `/ltl-orders/new`, detail load, rating, tender, pickup, tracking, documents, billing handoff, claims, exceptions, export, bulk, provider health, invoice audit, disputes, closeout, and acceptance gate behavior.
    - Redact credentials, cookies, tokens, private notes, rates where restricted, provider payloads, customer billing data, and audit internals from smoke logs, traces, screenshots, and artifacts.
    - Add tests for smoke success, missing credentials, auth rejection, route failure, stale route docs, unmounted backend route, bad response status, UI blank screen, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

406. [ ] Add full LTL quote lifecycle APIs.
    - Implement and mount quote request, compare, select, expire, reject, requote, audit, and convert routes for LTL orders and standalone LTL quotes.
    - Enforce customer tariff rules, provider availability, rate visibility, margin redaction, quote expiration, guaranteed service, volume quote, dimensional rating, linear-feet rating, lane reliability, customer approval, CSRF, idempotency, tenant scope, stable errors, and audit logging.
    - Persist quote lifecycle evidence and prevent expired, rejected, cross-company, provider-failed, or customer-unapproved quotes from tendering or conversion.
    - Add focused backend and frontend tests for every quote state transition, provider failure, expiration, rerate, permission denial, tenant isolation, idempotency replay/conflict, redaction, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

407. [ ] Add first-class LTL pickup execution APIs.
    - Implement and mount pickup request, confirm, dock-ready, missed pickup, reschedule, pickup documents, pickup exceptions, pickup manifest, pickup signoff, dock events, and appointment-linking routes.
    - Enforce facility rules, carrier rules, shipper availability, appointment windows, timezone correctness, dock readiness, missed pickup reasons, reschedule limits, CSRF, idempotency, tenant scope, stable errors, and audit logging.
    - Keep appointment, tender, tracking, documents, billing blockers, and customer visibility in sync after every pickup event.
    - Add focused backend and frontend tests for each pickup state, missed pickup, reschedule, manifest, signoff, dock exception, timezone display, permission denial, tenant isolation, idempotency replay/conflict, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

408. [ ] Add LTL provider credential, capability, and health governance.
    - Implement and mount provider credential, credential validation, provider capability, provider health, provider outage, provider maintenance window, and provider account mapping routes.
    - Store provider credentials only through approved secret handling, never expose secrets in API responses, logs, smoke artifacts, audit payloads, browser state, exports, or errors.
    - Validate provider supports rating, tendering, pickup, tracking, documents, labels, invoice, claims, and cancellation before enabling provider-backed actions.
    - Add focused backend and frontend tests for valid credentials, invalid credentials, missing credentials, provider outage, disabled capability, secret redaction, permission denial, tenant isolation, audit events, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

409. [ ] Add LTL provider EDI/API tender dispatch APIs.
    - Implement and mount provider EDI/API dispatch, tender send, tender acknowledge, tender reject, tender retry, tender cancel, tender timeout, and tender status reconciliation routes.
    - Support EDI 204/990-style flows, API tender flows, provider correlation ids, duplicate detection, timeout recovery, cancellation after dispatch, carrier rejection, manual fallback, CSRF, idempotency, tenant scope, stable errors, and audit logging.
    - Persist every provider request, response status, sanitized payload hash, retry attempt, timeout, and final tender state without leaking credentials or restricted provider payloads.
    - Add focused backend and frontend tests for accepted tender, rejected tender, duplicate ack, timeout, retry, cancellation, manual fallback, provider outage, permission denial, tenant isolation, idempotency replay/conflict, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

410. [ ] Add LTL provider retry queue and failure recovery.
    - Implement and mount provider retry queue, retry preview, retry execute, dead-letter, manual recovery, replay, and provider incident routes.
    - Classify provider failures as retryable, non-retryable, credential failure, validation failure, provider outage, duplicate, stale order, tenant mismatch, and manual recovery required.
    - Prevent unsafe duplicate tenders, duplicate pickup requests, duplicate labels, duplicate invoices, duplicate claims, and duplicate customer notifications during retries.
    - Add focused backend and frontend tests for retry classification, replay, dead-letter, manual recovery, duplicate prevention, stale route, permission denial, tenant isolation, audit events, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

411. [ ] Add LTL provider tracking, status, and document ingestion.
    - Implement and mount inbound provider event, polling, tracking sync, status reconciliation, document ingestion, label ingestion, POD ingestion, and provider webhook routes.
    - Normalize provider events into LTL tracking, appointment, tender, document, billing, exception, customer visibility, and audit state with duplicate detection and event ordering.
    - Reject cross-company provider events, unknown provider accounts, stale events, malformed payloads, unsafe attachments, and untrusted webhook signatures with stable errors.
    - Add focused backend and frontend tests for webhook validation, polling, duplicate events, out-of-order events, POD ingestion, label ingestion, document quarantine, permission denial, tenant isolation, audit events, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

412. [ ] Add LTL accessorial evidence and billing lifecycle.
    - Implement and mount accessorial list, create, approve, reject, dispute, evidence upload, provider evidence, customer-visible evidence, and billing handoff routes.
    - Support liftgate, residential, inside pickup, inside delivery, limited access, appointment, sort and segregate, detention, reweigh, reclass, redelivery, storage, notification, fuel, guaranteed service failure, and manual accessorials.
    - Enforce evidence requirements, approval rules, customer visibility redaction, provider payload redaction, billing blockers, CSRF, idempotency, tenant scope, stable errors, and audit logging.
    - Add focused backend and frontend tests for every accessorial state, missing evidence, dispute, customer redaction, billing handoff, permission denial, tenant isolation, idempotency replay/conflict, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

413. [ ] Add LTL third-party billing and customer billing controls.
    - Implement and mount third-party billing, billing validation, billing account approval, collect/prepaid override, customer billing rule, tax/surcharge, currency, and billing contact routes.
    - Validate bill-to account, customer authorization, carrier billing requirements, invoice recipient, remittance profile, tax jurisdiction, surcharge visibility, and restricted billing notes before handoff.
    - Prevent billing handoff when bill-to data is missing, unauthorized, expired, cross-company, invalid for carrier, or incompatible with customer contract.
    - Add focused backend and frontend tests for prepaid, collect, third-party, invalid account, customer override, restricted note redaction, permission denial, tenant isolation, audit events, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

414. [ ] Add LTL carrier invoice audit APIs.
    - Implement and mount carrier invoice intake, invoice match, invoice variance review, invoice approve, invoice reject, invoice dispute, invoice document link, and invoice audit export routes.
    - Compare carrier invoice charges against selected quote, tender, accessorials, fuel, reweigh/reclass, detention, storage, guaranteed service, and approved overrides.
    - Enforce variance thresholds, accounting permissions, manager approval, duplicate invoice detection, invoice lock state, tenant scope, stable errors, and audit logging.
    - Add focused backend and frontend tests for exact match, undercharge, overcharge, duplicate invoice, variance approval, variance rejection, dispute, document evidence, permission denial, tenant isolation, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

415. [ ] Add LTL overcharge dispute workflow.
    - Implement and mount overcharge dispute list, create, update, submit to carrier, carrier response, accept, deny, escalate, close, and document routes.
    - Link disputes to carrier invoice audit, selected quote, tender, accessorials, provider evidence, documents, customer rebill state, accounting hold, and audit history.
    - Enforce dispute deadlines, required evidence, carrier communication redaction, accounting permissions, CSRF, idempotency, tenant scope, stable errors, and audit logging.
    - Add focused backend and frontend tests for dispute creation, submission, carrier response, accepted dispute, denied dispute, escalation, missed deadline, missing evidence, permission denial, tenant isolation, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

416. [ ] Add LTL customer rebill and credit workflow.
    - Implement and mount customer rebill, rebill approval, rebill rejection, customer credit, customer dispute, invoice adjustment, and rebill export routes.
    - Link customer rebills to accessorial approvals, carrier invoice variance, reweigh/reclass decisions, overcharge disputes, delivery receipt findings, claims, and customer contract rules.
    - Enforce customer visibility, approval thresholds, margin redaction, customer notification controls, accounting permissions, CSRF, idempotency, tenant scope, stable errors, and audit logging.
    - Add focused backend and frontend tests for rebill creation, approval, rejection, credit, customer dispute, redaction, notification, permission denial, tenant isolation, idempotency replay/conflict, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

417. [ ] Add LTL delivery receipt, POD, and OS&D accounting controls.
    - Implement and mount delivery receipt, POD upload, POD provider ingestion, delivery receipt review, OS&D details, OS&D claim link, shortage, overage, damage, refusal, and concealed damage routes.
    - Tie POD and OS&D evidence to billing readiness, customer billing, carrier invoice audit, claims, disputes, customer visibility, document packets, and closeout.
    - Block unsafe billing, closeout, rebill, or claim settlement when POD or OS&D evidence is missing, contradictory, quarantined, or pending review.
    - Add focused backend and frontend tests for clear POD, damaged POD, shortage, refusal, concealed damage, missing POD, quarantined document, billing blocker, claim link, permission denial, tenant isolation, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

418. [ ] Add LTL reweigh and reclass financial workflow.
    - Implement and mount reweigh/reclass packet, decision, dispute, carrier evidence, customer approval, billing impact, document packet, and export routes.
    - Calculate rating, quote, carrier invoice, customer rebill, claim, and margin impact for reweigh and reclass changes with explainable evidence.
    - Enforce evidence requirements, customer approval rules, dispute windows, accounting permissions, CSRF, idempotency, tenant scope, stable errors, and audit logging.
    - Add focused backend and frontend tests for reweigh approval, reclass approval, dispute, missing evidence, billing impact, customer rebill, claim interaction, permission denial, tenant isolation, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

419. [ ] Add LTL insurance, high-value, and liability controls.
    - Implement and mount insurance liability, high-value controls, approval, declared value, carrier liability, claim exposure, settlement approval, and restricted commodity routes.
    - Enforce high-value approval before rating, tendering, pickup, billing handoff, claim settlement, or closeout when customer, commodity, carrier, or value rules require it.
    - Redact restricted liability, insurance, commodity, claim settlement, and margin details from unauthorized users, exports, smoke artifacts, and customer-visible responses.
    - Add focused backend and frontend tests for high-value approval, missing approval blocker, carrier liability, claim settlement, redaction, permission denial, tenant isolation, audit events, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

420. [ ] Add LTL carrier communication and customer notification workflows.
    - Implement and mount carrier communication, carrier response, customer notification, customer notification preview, provider notification, notification retry, and notification audit routes.
    - Support tender, pickup, delay, exception, POD, claim, dispute, invoice variance, rebill, cancellation, and closeout notification templates with recipient scope and opt-out rules.
    - Prevent duplicate, unauthorized, unredacted, cross-company, stale, or provider-failed notifications from being sent without clear operator recovery.
    - Add focused backend and frontend tests for preview, send, retry, duplicate prevention, redaction, opt-out, provider failure, permission denial, tenant isolation, audit events, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

421. [ ] Add LTL margin controls and restricted financial redaction.
    - Implement and mount margin controls, margin approval, margin exception, restricted rate visibility, cost visibility, sell visibility, and financial export redaction routes.
    - Enforce role-based visibility for carrier cost, customer sell, margin, private tariffs, provider rates, negotiated discounts, dispute settlement, claim settlement, and invoice variance.
    - Block unsafe export, smoke output, audit payload, customer response, or UI render when restricted financial fields would leak.
    - Add focused backend and frontend tests for margin approval, restricted user redaction, accounting visibility, export redaction, audit redaction, provider payload redaction, permission denial, tenant isolation, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

422. [ ] Add LTL data quality dashboard for accounting and provider readiness.
    - Implement and mount LTL data quality, bulk review, remediation, provider readiness, accounting readiness, route mismatch, stale event, missing evidence, and release-blocker routes.
    - Surface missing provider credentials, provider outage, stale tender, stale tracking, missing POD, unresolved exception, open claim, missing invoice, invoice variance, missing bill-to, unapproved accessorial, reweigh/reclass dispute, overcharge dispute, missing route docs, and missing smoke evidence.
    - Provide safe remediation actions and bulk review for permitted users without hiding unresolved blockers.
    - Add focused backend and frontend tests for every data quality issue, remediation, false-positive suppression, bulk review, permission denial, tenant isolation, audit events, route documentation, UI success, and UI failure.
    - Record every new or changed route in `apiroutes.md`.

423. [ ] Add LTL financial closeout and scope-freeze gate.
    - Implement and mount closeout checklist, closeout execute, closeout manager override, closeout reopen, production acceptance, production signoff, and freeze-readiness routes.
    - Require completed rating, quote, tender, pickup, tracking, documents, POD, claims, exceptions, provider reconciliation, carrier invoice audit, disputes, rebills, billing handoff, closeout, route documentation, real deployed smoke, visual checks, accessibility, and owner signoff before freeze.
    - Block closeout and scope freeze when any accounting edge, provider edge, route contract, permission seed, smoke evidence, audit evidence, or frontend state is missing, stale, or inconsistent.
    - Add focused backend and frontend tests for closeout pass, closeout blocker, manager override, reopen, production acceptance pass, freeze blocker, missing provider evidence, missing accounting evidence, permission denial, tenant isolation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.
