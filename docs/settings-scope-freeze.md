# Settings Batch 1 Scope Freeze

Status: Batch 1 evidence complete. Settings is not enterprise production complete.

This document freezes the current Settings scope before replacing the scaffold. It records what exists today, what routes are already mounted, and what must be replaced before `/settings` can be treated as an enterprise tenant policy console.

## Route Inventory

Browser route:
- `/settings`

Backend route function:
- `admin_settings_routes`

API routes:
- `GET /api/admin/settings`
- `PATCH /api/admin/settings`
- `GET /api/admin/settings/audit`
- `GET /api/admin/settings/company-profile`
- `GET /api/admin/settings/business-rules`
- `GET /api/admin/settings/numbering`
- `GET /api/admin/settings/timezones`
- `GET /api/admin/settings/document-defaults`
- `GET /api/admin/settings/notification-preferences`
- `GET /api/admin/settings/feature-flags`

Durable storage:
- `admin_tenant_settings`
- `admin_tenant_settings_audit`

## Current Scaffold

The frontend implementation in `frontend/src/pages/settings.rs` is still a shared `FeaturePage`/`PageSpec` shell. It declares static tabs, generic table columns, static inspector labels, and `read_api_route: Some("/api/admin/settings")`, but it does not provide Settings-specific route-backed editors, section forms, audit timeline behavior, permission-aware field controls, stale-write handling, or downstream impact review.

## Existing Backend Controls

Implemented backend controls:
- Reads require `admin.settings.read`.
- Mutations require `admin.settings.write`.
- Mutations require authenticated session, company scope, `x-sabertms-csrf: admin.v1`, and `idempotency-key`.
- Existing durable sections are company profile, business rules, numbering, timezones, document defaults, notification preferences, and feature flags.
- Unsupported fields and sections fail closed with stable errors.
- Risky business rules, numbering, and feature flag changes require a reason.
- Audit rows preserve safe before/after values, changed fields, actor, reason, idempotency key, request hash, and company scope while redacting sensitive values.

Known backend gaps:
- `PATCH /api/admin/settings` increments `version`, but the request contract does not yet require an expected-version stale-write guard.
- Section-specific GET routes exist through `/:section`; section-specific PATCH routes do not exist.
- The backend contract does not yet cover operations, loads, calendars, compliance, finance, security/access, integrations, entitlement, or governance sections requested for the production Settings console.
- Downstream policy impact metadata, owner signoff state, approval state, and support-safe diagnostics are not yet complete for the broader production scope.

## Scaffold-Removal Matrix

| Area | Current State | Required Production State |
| --- | --- | --- |
| Page shell | Shared `FeaturePage` with static labels | Settings-specific workspace with header, summary strip, section navigation, editor, inspector, audit timeline, and safe action footer |
| Sections | Seven backend-supported sections only | Company, Operations, Loads, Numbering, Timezones and Calendars, Documents, Notifications, Compliance, Finance, Security and Access, Integrations, Features and Entitlements, Governance and Audit |
| Editors | No route-backed field editor in the Settings page | Route-backed forms with validation, permissions, effective values, source, owner, and downstream impact |
| Audit | Static inspector label only | Route-backed audit timeline and mutation evidence from `GET /api/admin/settings/audit` |
| Writes | Backend PATCH exists, frontend has no specific write workflow | CSRF, idempotency, reason, stale-write guard, validation display, conflict handling, and redacted audit preview |
| Errors | Backend has stable errors, frontend shell has generic states | Settings-specific denied, degraded, stale, conflict, invalid, unavailable, and support-safe diagnostics |
| Route docs | Existing route docs overstate frontend readiness | Route docs must separate implemented API controls from scaffolded browser behavior |

## Batch 1 Conclusion

Batch 1 completed the inventory and evidence only. It does not claim Settings is production complete. The next batch must replace the generic browser shell before any frontend readiness claim is valid.

## Batch 2 Workspace Shell Evidence

Status: Batch 2 evidence complete. Settings is still not enterprise production complete.

The browser route `/settings` now uses a Settings-specific workspace in `frontend/src/pages/settings.rs` instead of the generic page component. The workspace includes a module header, summary strip, section navigation, route-aware editor table, right inspector, safe submit footer, and collapsed support diagnostics.

Implemented shell sections:
- Company
- Operations
- Loads
- Numbering
- Timezones
- Documents
- Notifications
- Compliance
- Finance
- Security
- Integrations
- Features
- Governance

Implemented shell states:
- loading
- empty
- denied
- degraded
- stale
- validation-failed
- conflict
- unavailable

The shell keeps `GET /api/admin/settings` and `GET /api/admin/settings/audit` as code-level route contracts without rendering raw API URLs as operator copy. Unsupported sections are visible as blocked/unsupported work, not fake editable rows. Batch 2 does not add backend routes, database changes, compile/build steps, IBM deploys, commits, or pushes.

## Batch 3 Company Profile Evidence

Status: Batch 3 evidence complete. Settings still needs later batches before final production readiness.

The `/settings` workspace now renders a company profile form for legal company name, display name, DBA name, MC number, DOT number, tax identifier redaction state, main address, billing address, operations email, support email, remittance email, main phone, website, logo/branding reference, and default company timezone. Raw tax identifiers are not rendered; the UI carries only tax identifier redaction state.

The backend `company_profile` section now supports the same field set through existing routes: `GET /api/admin/settings/company-profile` for section reads and `PATCH /api/admin/settings` for version-guarded writes. Validation covers name length, email format, phone digit count, HTTP/HTTPS website URLs, MC/DOT formats, supported timezone values, address object shape, and tax redaction state. Legal identity fields require a reason and all Settings writes now require an expected-version guard. Stable validation and conflict markers are `admin_settings_invalid_company_profile`, `admin_settings_expected_version_required`, and `admin_settings_version_conflict`.

Audit and redaction remain route-owned by the existing settings mutation path. Tax identifier fields are treated as sensitive redaction candidates, and changed fields continue to be recorded in `admin_tenant_settings_audit`.

## Batch 4 Operating Defaults Evidence

Status: Batch 4 evidence complete. Settings still needs later load, numbering, timezone, document, notification, compliance, finance, security, integration, feature, governance, import/export, observability, database, browser, and final readiness batches.

The `/settings` workspace now renders an operating defaults form for default mode, equipment type, service level, currency, distance unit, weight unit, temperature unit, load priority, tender expiration window, appointment tolerance, detention/free-time policy reference, and accessorial policy reference. The UI shows downstream usage for load creation, rating, tenders, scheduling, documents, reporting, and command-center queues.

The backend adds an `operating_defaults` settings section. Reads are available through `GET /api/admin/settings/operating-defaults`, and writes use the existing guarded `PATCH /api/admin/settings` path with `section=operating_defaults`. Validation rejects unsupported modes, equipment types, service levels, currencies, distance units, weight units, temperature units, load priorities, invalid minute windows, and invalid policy references using `admin_settings_invalid_operating_defaults`. Operating defaults require a reason because they affect load creation defaults and downstream modules.

## Batch 5 Load And Dispatch Rules Evidence

Status: Batch 5 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders load and dispatch guardrails for customer-before-load, pickup/dropoff-before-rate, carrier-compliance-before-assignment, documents-before-close, dispatch-hold reason, credit-hold load blocking, duplicate load-number prevention, manual override policy, required references, cancellation reason policy, and late pickup/delivery escalation. The UI shows enforcement state, affected modules, safe override behavior, and high-impact audit preview.

The backend expands the existing `business_rules` section rather than adding a new route. Reads use `GET /api/admin/settings/business-rules`, and writes use `PATCH /api/admin/settings` with `section=business_rules`. Validation rejects non-boolean rule values, unsupported manual override policies, unsupported cancellation policies, unsupported required reference values, and invalid late escalation rules with `admin_settings_invalid_business_rule`. Because `business_rules` is high impact, mutations require reason, expected version, CSRF, idempotency, audit, and redaction. Downstream impact is recorded for loads, dispatch, rates, documents, and closeout.

## Batch 6 Numbering And Identifiers Evidence

Status: Batch 6 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Numbering and Identifier controls for load prefix/sequence, invoice prefix/sequence, carrier payment prefix/sequence, customer reference format, document packet naming rule, external identifier policy, manual number permission policy, and duplicate/stale number handling. The UI shows current value, next value preview, collision risk, and audit impact.

The backend expands the existing `numbering` section. Reads use `GET /api/admin/settings/numbering`, and writes use `PATCH /api/admin/settings` with `section=numbering`. Validation rejects invalid prefixes, non-positive sequence values, unsupported reference formats, unsupported packet naming rules, unsupported external identifier policies, unsupported manual number permission policies, and unsupported duplicate/stale number handling with `admin_settings_invalid_numbering`. Numbering remains a risky section, so sequence and policy changes require reason, expected version, CSRF, idempotency, audit, and redaction.

## Batch 7 Timezones Calendars And Date Policy Evidence

Status: Batch 7 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Timezones, Calendars, and Date Policy controls for default timezone, display timezone mode, appointment timezone policy, date format, time format, cutoff times, weekend calendar, holiday calendar, and scheduled action timestamp policy. The UI shows examples and affected workflows for appointments, scheduled actions, dispatch, billing, documents, exports, and audit evidence.

The backend expands the existing `timezones` section. Reads use `GET /api/admin/settings/timezones`, and writes use `PATCH /api/admin/settings` with `section=timezones`. Validation covers supported timezone IDs, display timezone modes, appointment timezone policy, date/time formats, cutoff minute ranges, weekend calendar days, holiday calendar rows, and scheduled action timestamp policy. Invalid calendar policy values return `admin_settings_invalid_calendar_policy`; invalid timezone IDs still return `admin_settings_invalid_timezone`.

## Batch 8 Document Defaults Evidence

Status: Batch 8 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Document Defaults controls for rate confirmation template, invoice template, BOL template, carrier packet template, customer packet template, default page size, signature requirements, required document checklist by load type, auto-generate packet policy, document retention class, and restricted document visibility defaults.

The backend expands the existing `document_defaults` section. Reads use `GET /api/admin/settings/document-defaults`, and writes use `PATCH /api/admin/settings` with `section=document_defaults`. Validation rejects invalid template references, page sizes, signature policies, required document checklist shape, packet generation policies, retention classes, and restricted document visibility defaults with `admin_settings_invalid_document_defaults`.

## Batch 9 Notification Preferences Evidence

Status: Batch 9 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Notification Preferences controls for reply-to email, load assignment notifications, carrier compliance alerts, customer status updates, late pickup/delivery alerts, missing document alerts, invoice/payment alerts, audit/export alerts, security/admin alerts, suppression windows, escalation owner defaults, and digest frequency. The UI shows channels, recipients, suppression/escalation policy, and preview-only states with no hidden test sends.

The backend expands the existing `notification_preferences` section. Reads use `GET /api/admin/settings/notification-preferences`, and writes use `PATCH /api/admin/settings` with `section=notification_preferences`. Validation rejects invalid reply-to email values, non-boolean channel toggles, invalid suppression windows, invalid escalation owner defaults, and unsupported digest frequencies with `admin_settings_invalid_notification_preferences`. No test notification send route is added.

## Batch 10 Compliance Defaults Evidence

Status: Batch 10 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Compliance Defaults controls for compliant-carrier-before-tender, insurance warning window, authority status warning rules, document retention defaults, legal hold behavior, purge-blocked default, restricted commodity policy, hazmat policy, audit retention policy reference, and evidence retention class. The UI shows compliance impact, blockers, restricted values, safe next actions, and approval/audit copy.

The backend adds a `compliance_defaults` settings section. Reads use `GET /api/admin/settings/compliance-defaults`, and writes use `PATCH /api/admin/settings` with `section=compliance_defaults`. Validation rejects invalid booleans, insurance warning windows, authority status rules, retention defaults, legal hold defaults, restricted commodity policy, hazmat policy, audit retention references, and evidence retention class with `admin_settings_invalid_compliance_defaults`. Compliance defaults fail closed and carry restricted-value redaction expectations.

## Batch 11 Finance Defaults Evidence

Status: Batch 11 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Finance Defaults controls for invoice terms, fuel surcharge policy reference, accessorial billing policy, margin visibility rule, cost visibility rule, credit hold policy, billing closeout requirements, settlement/payment approval defaults, currency/rounding policy, and tax/fee policy reference. Restricted cost and margin fields show redaction/permission copy instead of raw values.

The backend adds a `finance_defaults` settings section. Reads use `GET /api/admin/settings/finance-defaults`, and writes use `PATCH /api/admin/settings` with `section=finance_defaults`. Validation rejects invalid payment terms, visibility rules, credit-hold policies, billing closeout requirements, settlement approval defaults, currency/rounding policy, and policy references with `admin_settings_invalid_finance_defaults`.

## Batch 12 Security And Access Defaults Evidence

Status: Batch 12 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Security and Access Defaults as read-only Security Admin-owned policy references: session timeout, MFA requirement, password policy, support access, restricted field visibility, export permissions, audit export permissions, break-glass state, and IP/device policy. The UI shows disabled mutation states and stable denied behavior.

The backend adds a read-only `security_access_defaults` settings section. Reads use `GET /api/admin/settings/security-access-defaults`; attempted Settings writes fail validation with `admin_settings_security_write_unsupported` so Settings cannot bypass Security Admin.

## Batch 13 Integration Defaults Evidence

Status: Batch 13 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Integration Defaults controls for provider routing, STLoads target state, EDI/email/document-storage/tracking provider state, webhook retry defaults, provider degraded-mode behavior, and credential reference status. Credential state is shown only as redacted references or missing/rotation states.

The backend adds an `integration_defaults` settings section. Reads use `GET /api/admin/settings/integration-defaults`, and writes use `PATCH /api/admin/settings` with `section=integration_defaults`. Validation rejects unsupported provider states, degraded-mode behavior, retry defaults, credential reference status, and raw secrets/tokens/password/credential values with `admin_settings_invalid_integration_defaults`.

## Batch 14 Features Entitlements And Module Defaults Evidence

Status: Batch 14 evidence complete. Settings still needs later production-readiness batches.

The `/settings` workspace now renders Features, Entitlements, and Module Defaults controls for module availability, feature flag defaults, entitlement display state, kill-switch impact summary, module readiness state, and owner/approval state. The UI states that there are no hidden plan gates or frontend-only enablement.

The backend expands `feature_flags`. Reads use `GET /api/admin/settings/feature-flags`, and writes use `PATCH /api/admin/settings` with `section=feature_flags`. Validation rejects malformed module state objects, unsupported entitlement display states, unsupported kill-switch summaries, and non-boolean legacy feature toggles with `admin_settings_invalid_feature_defaults`.

## Batch 15 Governance Audit And Versioning Evidence

Status: Batch 15 evidence complete. Settings still needs later production-readiness batches.

Settings reads return version and updated timestamp, writes require expected version, and stale writes fail with `admin_settings_version_conflict`. Mutations return changed fields and audit id. Section audit timeline data is available through `GET /api/admin/settings/audit` and stores changed fields, actor, reason, correlation id, idempotency key, request hash, safe before/after values, and redaction state in `admin_tenant_settings_audit`.

The `/settings` workspace includes audit preview, stale/conflict states, last actor, audit reference, approval state, and diff preview language in section-level controls.

## Batch 16 Import Export And Evidence Controls

Status: Batch 16 evidence complete with no approved import/export mutation route added.

Settings export evidence is documented as controlled, redacted, actor/timestamp aware, and permission-bound. Import is documented as import dry-run only when approved, with validation token, idempotency, skipped-row evidence, and no partial hidden mutations. No export/import mutation route is added in this pass because no explicit approval was given for a new write surface.

## Batch 17 Observability Diagnostics And Support-Safe Errors

Status: Batch 17 evidence complete.

The `/settings` workspace keeps support-safe diagnostics collapsed by default. Backend settings errors are stable and correlation-safe, including validation failures, permission denials, stale conflicts, audit failures, idempotency conflicts, and redacted unavailable states.

## Batch 18 Database Readiness And Migration Evidence

Status: Batch 18 source evidence complete; live database readiness not run by instruction.

Migration evidence confirms `admin_tenant_settings`, `admin_tenant_settings_audit`, company scope, version, idempotency key, request hash, and role grants exist in source. SELECT-only readiness is documented as the approved future live check; it was not run because no live database approval was given and broad environment checks were out of scope.

## Batch 19 Browser Smoke Accessibility And Responsive Verification

Status: Batch 19 source-only accessibility evidence complete; browser smoke not run by instruction.

Source-only accessibility evidence confirms labelled regions, route shell classes, table overflow containment classes, right inspector, submit bar, disabled action states, list semantics, and no overlap source markers. Live browser smoke across desktop/laptop/tablet/mobile was not run because no dev server/build/browser run was approved.
