# Settings Production Buildout

This file tracks the work required to turn `/settings` from a scaffolded Admin page into an enterprise-complete tenant/company operating policy console.

The current `/settings` surface must be treated as incomplete until each batch below has real frontend behavior, backend contracts, middleware/permissions, route docs, evidence, and targeted checks. Do not remove a batch from this file until it is implemented and verified.

## Rules

- Complete batches in order unless the user explicitly reprioritizes.
- Record every browser route and backend API route touched, added, changed, or confirmed in `apiroutes.md`.
- Run only targeted checks unless explicitly approved. Do not run full builds, full test suites, `cargo check`, `cargo compile`, `npm build`, deploy, commit, or push unless explicitly approved.
- Do not add fake/demo settings, tenants, users, providers, policies, audit rows, support records, or evidence rows.
- Do not mark scaffold, generic tables, static labels, or docs-only inventory as enterprise complete.
- Preserve tenant boundaries, authenticated sessions, company scope, route permissions, CSRF, idempotency, audit, stable redacted errors, restricted redaction, rate limits, and support-safe diagnostics.
- No raw API URLs, SQL labels, stack traces, provider payloads, credentials, tokens, cookies, signed URLs, database URLs, IBM/Docker/deploy/commit/git push text, or unrestricted restricted values in visible UI.

## Definition Of Done

Every Settings batch is complete only when:

- The selected Settings area is implemented or explicitly documented as intentionally unsupported with owner/remediation.
- Frontend controls are route-backed, permission-aware, validated, and accessible.
- Backend read/write contracts exist or unsupported routes fail closed with stable errors.
- Mutations require permission, CSRF, idempotency, stale-write guard where appropriate, reason where appropriate, audit, and redaction.
- Tenant/company scope is enforced server-side.
- Audit evidence records actor, company, route, operation, changed fields, reason, correlation id where available, idempotency key where required, before/after safe values, and redaction state.
- `apiroutes.md` records every browser/API route touched or confirmed.
- Targeted checks pass.
- The completed batch is removed from this file.

## Current Reality

The existing Settings page now has a Settings-specific workspace and expanded `/api/admin/settings` section contracts for the completed batches. It is still not final enterprise production complete because live database readiness, live browser/accessibility smoke, owner signoff, and final release evidence remain unresolved under the current no-build/no-runtime/no-live-DB instruction set.

## Browser Routes

- `/settings`
- `/admin/settings` if/when Admin-specific routing is added

## Existing API Routes To Confirm Or Replace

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

## Required Settings Sections

The production Settings workspace should be organized into these sections:

- Company
- Operations
- Loads
- Numbering
- Timezones and Calendars
- Documents
- Notifications
- Compliance
- Finance
- Security and Access
- Integrations
- Features and Entitlements
- Governance and Audit

Each section must show current value, source, effective value, owner, permission state, validation state, last updated timestamp, last updated actor, audit reference, approval state where required, safe next action, and downstream impact.

## Settings Batch 20 - Real Controls And Field Types

Goal: replace read-only policy text fields with enterprise-grade controls.

Requirements:
- Company, Operations, Loads, Numbering, Timezones, Documents, Notifications, Compliance, Finance, Security, Integrations, Features, and Governance use appropriate controls: text inputs only where free text is truly required; selects for option sets; toggles for binary policy; number inputs or steppers for numeric policy; timezone/calendar selectors; retention period controls; disabled-with-reason controls for unsupported or externally owned values.
- Controls expose permission state, validation state, source, effective value, downstream impact, and safe next action without raw route/debug copy.
- Restricted values remain redacted unless the user has the required permission.
- Unsupported and externally owned controls fail closed and explain the owner/remediation.
- Keyboard, focus, label, disabled, and error states are accessible.

Targeted checks:
- Add or update a Settings controls source checker.
- Run Settings section source checks affected by control conversion.
- Run `git diff --check -- settings.md apiroutes.md frontend/src/pages/settings.rs frontend/styles.css scripts`.

Completion criteria:
- The Settings editor behaves like a real admin settings console, not a read-only policy viewer.
- `apiroutes.md` records all confirmed/touched Settings routes.
- This batch is removed from `settings.md`.

## Settings Batch 29 - Final Settings Production Readiness

Goal: close Settings production confidence.

Requirements:
- All prior Settings batches removed.
- All Settings routes documented in `apiroutes.md`.
- Evidence document records final status, owner signoff, database readiness, compile/runtime status, route inventory, write surface decisions, security boundary, audit integrity, UI/UX status, accessibility status, observability, and support handoff.
- No unresolved Settings API, lifecycle, audit, redaction, support, database readiness, security, compliance, tenant, or data integrity blockers remain.

Targeted checks:
- Run Settings evidence checker.
- Run `git diff --check -- settings.md apiroutes.md docs scripts frontend/src/pages/settings.rs backend/src/api/admin_settings.rs backend/src/domain/settings.rs`.
- Run additional approved targeted checks only.

Completion criteria:
- Settings is route-backed, permissioned, audited, redacted, conflict-safe, supportable, verified, owner-signed, and honestly production-ready.
- This batch is removed from `settings.md`.

## Current Settings Release Blockers

- Live SELECT-only database readiness has not been run by instruction.
- Live browser smoke and viewport/accessibility verification have not been run by instruction.
- Compile/runtime evidence has not been run by instruction.
- Owner signoff is not recorded.
- Batch 20 real controls and field types remains open before final readiness.
- Batch 29 final production readiness remains open until the unresolved release evidence is approved, executed, and recorded.

## Production Caveats

- No Settings batch should be removed for documentation-only work unless the batch is explicitly a documentation/inventory batch and blockers are recorded.
- Settings must not become a dumping ground for unrelated Admin modules. Security, Integrations, Compliance, Finance, Documents, and Feature Flags may own their own specialized routes; Settings may reference their policies and defaults, but must not bypass their permissions or approval flows.
- Real business, operations, compliance/security, database, integration, support, and product owner signoff is required before Settings can be called enterprise production complete.
