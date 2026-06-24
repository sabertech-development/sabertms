# Support Production Freeze Evidence

This document is the Support production-freeze evidence source for Support Command Center, cases, diagnostics, tenant lookup, user/session support, workflow blockers, integration support, correction requests, legal/compliance support, feedback, runbooks, evidence, reporting, entitlements, access, incidents, customer health, billing, portal support, processing, automation, communications, training, taxonomy, retention, localization, deliverability, abuse, synthetic monitoring, BI, and final readiness. It records route inventory, scope, known blockers, and evidence still required before production freeze.

## Final Status Fields

- final_freeze_status: in_progress
- owner_signoff_status: blocked
- database_readiness_status: not_started
- compile_runtime_status: not_run_by_instruction
- route_inventory_status: evidence_complete_with_blockers
- write_surface_decision_status: blocked
- case_management_status: not_started
- diagnostics_status: not_started
- tenant_lookup_status: not_started
- session_support_status: not_started
- workflow_blocker_status: not_started
- integration_support_status: not_started
- correction_request_status: not_started
- legal_compliance_support_status: not_started
- feedback_bug_intake_status: not_started
- knowledge_base_runbook_status: not_started
- permission_redaction_status: in_progress
- audit_chain_of_custody_status: not_started
- secure_file_status: not_started
- sla_escalation_status: not_started
- customer_notification_status: not_started
- support_business_continuity_status: not_started
- support_reporting_status: not_started
- support_entitlement_status: not_started
- support_access_justification_status: not_started
- support_impersonation_consent_status: not_started
- support_region_boundary_status: not_started
- knowledge_quality_status: not_started
- problem_management_status: not_started
- major_incident_status: not_started
- release_change_awareness_status: not_started
- customer_health_status: not_started
- engineering_product_escalation_status: not_started
- safe_workaround_status: not_started
- support_satisfaction_qa_status: not_started
- workforce_management_status: not_started
- billing_refund_credit_request_status: not_started
- customer_facing_portal_status: not_started
- support_record_of_processing_status: not_started
- support_data_minimization_status: not_started
- support_evidence_immutability_status: not_started
- support_time_clock_integrity_status: not_started
- support_automation_governance_status: not_started
- support_ai_governance_status: not_started
- support_decommissioning_status: not_started
- support_executive_readiness_status: not_started
- support_customer_communications_archive_status: not_started
- support_training_certification_status: not_started
- support_taxonomy_status: not_started
- support_duplicate_merge_status: not_started
- support_retention_purge_status: not_started
- support_localization_status: not_started
- support_portal_accessibility_status: not_started
- support_deliverability_status: not_started
- support_abuse_spam_status: not_started
- support_synthetic_monitoring_status: not_started
- support_bi_contract_status: not_started
- accessibility_browser_status: not_started
- observability_status: not_started

## Scope Contract

Support includes internal support command-center, case, diagnostic, tenant/user, blocker, provider, correction, legal/compliance, feedback, runbook, evidence, report, entitlement, access, problem, incident, release, customer-health, escalation, workaround, QA, workforce, billing, portal, processing, automation, communications, decommissioning, training, executive readiness, taxonomy, retention, localization, deliverability, abuse, synthetic-monitoring, and BI surfaces. Batch 1 does not add a backend route, browser route, database migration, provider side effect, IBM deployment route, build step, compile step, commit, git push, or deploy. It records the current route inventory and known production-freeze blockers.

## Browser Route Inventory

The following Support browser routes are in freeze scope but are not currently registered as first-class frontend routes in `frontend/src/app.rs`:

- `/support`
- `/support/command-center`
- `/support/cases`
- `/support/cases/:case_id`
- `/support/diagnostics`
- `/support/tenants`
- `/support/tenants/:tenant_id`
- `/support/users`
- `/support/users/:user_id`
- `/support/blockers`
- `/support/integrations`
- `/support/corrections`
- `/support/legal-compliance`
- `/support/feedback`
- `/support/runbooks`
- `/support/evidence`
- `/support/reports`
- `/support/entitlements`
- `/support/access`
- `/support/problems`
- `/support/incidents`
- `/support/releases`
- `/support/customer-health`
- `/support/escalations`
- `/support/workarounds`
- `/support/quality`
- `/support/workforce`
- `/support/billing`
- `/support/portal`
- `/support/processing`
- `/support/automation`
- `/support/communications`
- `/support/decommissioning`
- `/support/training`
- `/support/executive-readiness`
- `/support/taxonomy`
- `/support/retention`
- `/support/localization`
- `/support/deliverability`
- `/support/abuse`
- `/support/synthetic-monitoring`
- `/support/bi`

Related support-adjacent browser routes currently registered in `frontend/src/app.rs`:

- `/help`
- `/contact-log`
- `/contact-log/:contact_id`
- `/tms` with the in-shell Starter support panel
- `/home` with the in-shell Starter support panel

## API Route Inventory

The following Support API families are in freeze scope but are not currently mounted as first-class backend API families in `backend/src/api/mod.rs`:

- `GET /api/support`
- `GET /api/support/cases`
- `GET /api/support/diagnostics`
- `GET /api/support/tenants`
- `GET /api/support/users`

The currently implemented support-adjacent backend API route is:

- `GET /api/starter-tms/support`

`GET /api/starter-tms/support` is implemented in `backend/src/api/starter_support.rs` and mounted through `.nest("/starter-tms", starter_support_routes())`. It requires an authenticated Saber session and non-empty company scope, returns contact instructions only, has `message_create_enabled=false`, and does not expose ticket, queue, attachment, diagnostic, provider payload, or mutation behavior.

## Write Surface Inventory

First-class Support writes are not implemented in Batch 1. The Support Write Surface Decision Matrix remains blocked because write decisions are still undecided for cases, diagnostics, tenant/user support, blockers, integrations, corrections, legal/compliance support, feedback, runbooks, evidence, notifications, reports, entitlements, access, incidents, workarounds, billing intake, portal support, automation, communications, taxonomy, retention, deliverability, abuse, synthetic monitoring, and BI.

The current `GET /api/starter-tms/support` route is read-only and intentionally contact-instructions-only.

## Permission Matrix

Confirmed:

- `GET /api/starter-tms/support` uses `require_user`.
- `GET /api/starter-tms/support` requires non-empty company scope.
- First-class Support route permissions are not frozen because first-class Support browser/API routes are not yet registered.

Known permission blockers:

- Support read, write, diagnostics, remediation, export, file access, evidence review, impersonation, break-glass, legal/compliance, and support admin permissions need final route ownership and owner signoff.
- Tenant scope, case scope, diagnostic scope, evidence custody, secure file scope, and stable denied behavior need route-specific evidence in later batches.

## Redaction Matrix

Support routes must never expose raw SQL, stack traces, provider payloads, credentials, tokens, cookies, signed URLs, database URLs, Stripe secrets, IBM/Docker/deploy/commit/git push text, unrestricted restricted values, private notes, restricted instructions, legal/privacy evidence, customer files, service account secrets, MFA/passkey secrets, precise support diagnostics, or raw audit before/after values.

Batch 1 confirms only that the current Starter support response is customer-safe contact instructions and not a first-class Support case/ticket store.

## Audit And Chain Of Custody Matrix

Batch 1 adds no write or export behavior. Later Support batches must prove audit, chain of custody, file scan state, immutable evidence, export custody, retention, skipped rows, generated timestamps, idempotency, and stable denied behavior for every route that mutates, exports, downloads, uploads, replays, rechecks, applies, notifies, impersonates, or closes a case.

## Negative-Path Matrix

Required stable negative paths for Support routes:

- unauthenticated session
- missing company scope
- permission denied
- tenant/case scope denied
- unsupported write surface
- CSRF missing or invalid on mutations
- idempotency missing or conflicting on retryable writes
- stale write/conflict
- file scan pending or failed
- custody denied
- region boundary denied
- impersonation consent missing
- break-glass approval missing
- provider unavailable
- audit write failure
- database unconfigured

Batch 1 confirms route inventory only. Later batches must add targeted evidence and preserve stable redacted errors.

## Database Readiness

Support database readiness is not started in Batch 1. Later evidence must check cases, notes, attachments, evidence, diagnostics, SLA, escalations, corrections, legal/compliance support, feedback, runbooks, reports, idempotency, audit, custody, exports, role grants, file scan state, redaction, duplicate records, orphan relationships, invalid states, expired access, and retention blockers.

## Observability

Support observability is not started in Batch 1. Later evidence must decide or confirm route health, case lifecycle, SLA breach, diagnostic failures, provider failures, file quarantine, evidence exports, permission denials, redaction decisions, idempotency conflicts, audit write failures, and support diagnostics counters/timers.

## Owner Signoff

Owner signoff is blocked. Required future signoffs include support, operations, compliance/security, legal/privacy, database, integration, product, and business owners.

## Batch 1 Evidence

- batch_1_status: evidence_complete_with_blockers
- batch_1_scope: route_inventory_scope_contract_and_freeze_evidence_shell
- batch_1_compile_runtime_status: not_run_by_instruction
- batch_1_browser_route_status: support_scope_routes_not_registered
- batch_1_api_route_status: first_class_support_api_routes_not_mounted
- batch_1_confirmed_api_route: `GET /api/starter-tms/support`
- batch_1_no_fake_data_status: no_fake_support_records_added
- batch_1_route_docs_status: apiroutes_updated

## Batch 2 UI/UX And Accessibility Evidence

- batch_2_status: evidence_complete_with_route_blockers
- batch_2_scope: support_ui_ux_evidence_and_accessibility_pass
- batch_2_compile_runtime_status: not_run_by_instruction
- batch_2_browser_smoke_status: not_run_by_instruction
- batch_2_viewport_coverage_status: source_verified_only
- batch_2_accessibility_status: source_verified_only
- batch_2_route_docs_status: apiroutes_updated
- batch_2_support_workspace_status: blocked_until_first_class_support_routes_exist

First-class Support browser routes remain unavailable because `/support`, `/support/command-center`, `/support/cases`, `/support/cases/:case_id`, `/support/diagnostics`, `/support/tenants`, `/support/tenants/:tenant_id`, `/support/users`, `/support/users/:user_id`, `/support/blockers`, `/support/integrations`, `/support/corrections`, `/support/legal-compliance`, `/support/feedback`, `/support/runbooks`, `/support/evidence`, `/support/reports`, `/support/entitlements`, `/support/access`, `/support/problems`, `/support/incidents`, `/support/releases`, `/support/customer-health`, `/support/escalations`, `/support/workarounds`, `/support/quality`, `/support/workforce`, `/support/billing`, `/support/portal`, `/support/processing`, `/support/automation`, `/support/communications`, `/support/decommissioning`, `/support/training`, `/support/executive-readiness`, `/support/taxonomy`, `/support/retention`, `/support/localization`, `/support/deliverability`, `/support/abuse`, `/support/synthetic-monitoring`, and `/support/bi` are not registered in `frontend/src/app.rs`.

The Support visual contract for every future first-class Support route requires the shared Support workspace pattern with compact headers, summary strips, route-backed tables, filters, saved views, right inspectors, scoped actions, confirmation modals, collapsed diagnostics, stable loading states, stable empty states, stable denied states, stable degraded states, stable unavailable states, custody labels, redaction labels, no raw/debug copy, no route-token copy, and no fake/demo Support records.

The Support responsive contract requires desktop, laptop, tablet, and narrow/mobile layouts to preserve readable headings, usable primary actions, keyboard-reachable filters, visible selected-row state, bounded table overflow, bounded inspector scroll, no incoherent overlap, no horizontal body blowout, and predictable left navigation rail behavior.

The Support accessibility contract requires keyboard navigation, visible focus states, focus order that follows visual order, modal focus trap, screen-reader labels, `aria-label` coverage for icon-only controls, color-independent status text, disabled-state explanations, accessible empty states, accessible denied states, reduced motion compatibility, and no hidden focus targets.

The Support backend/UI-state contract requires route-backed state or an explicit unavailable state for tables, filters, saved views, inspectors, modals, diagnostic panels, denied actions, degraded providers, and errors. Denied, degraded, unavailable, empty, and error states must map to stable backend contracts and must not depend on fake/demo records.

The Support permission/redaction contract requires redacted values and denied actions to render consistently from backend permission decisions. Diagnostics must remain collapsed, permissioned, redacted, and free of raw provider payloads, credentials, tokens, cookies, stack traces, SQL, and debug-only route names.

Known Batch 2 blockers:

- First-class Support browser routes are not registered, so runtime visual viewport proof is blocked.
- First-class Support API families are not mounted, so full UI state hydration is blocked.
- Owner signoff is still blocked.
- Browser smoke and compile checks were not run by instruction.

## Batch 3 Command Center And Case Management Evidence

- batch_3_status: evidence_complete_with_route_blockers
- batch_3_scope: support_command_center_and_case_management
- batch_3_compile_runtime_status: not_run_by_instruction
- batch_3_route_backing_status: blocked_until_case_routes_exist
- batch_3_case_lifecycle_status: blocked_until_case_routes_exist
- batch_3_owner_signoff_status: pending
- batch_3_route_docs_status: apiroutes_updated

First-class command-center and case browser routes are freeze-scoped but not registered:

- `/support`
- `/support/command-center`
- `/support/cases`
- `/support/cases/:case_id`

First-class command-center and case API routes are freeze-scoped but not mounted:

- `GET /api/support`
- `GET /api/support/command-center`
- `GET /api/support/cases`
- `POST /api/support/cases`
- `GET /api/support/cases/:case_id`
- `PATCH /api/support/cases/:case_id`
- `POST /api/support/cases/:case_id/notes`
- `GET /api/support/cases/:case_id/timeline`
- `POST /api/support/cases/:case_id/escalations`
- `POST /api/support/cases/:case_id/resolve`
- `POST /api/support/cases/:case_id/reopen`

Required command-center evidence for later implementation:

- route-backed case queues
- severity rollups
- owner rollups
- customer impact rollups
- related tenant, user, load, document, payment, provider, and integration links
- SLA breach and at-risk counters
- stable empty, denied, degraded, and unavailable states
- support-safe next actions

Required case lifecycle evidence for later implementation:

- case create/update
- severity change
- owner assignment
- status change
- support notes
- redacted private notes
- attachments
- timeline audit
- escalation
- resolution
- reopen
- related records
- SLA impact
- stable validation errors
- stable conflict errors
- stable permission-denied errors

Required permission and audit contract for later implementation:

- support permission
- tenant scope
- case scope
- CSRF on mutations
- idempotency on retryable writes
- reason capture where required
- route-owned audit
- redaction decisions
- rate limits
- stable denied behavior
- no raw provider payloads
- no credentials, tokens, SQL, stack traces, or debug-only copy

Known Batch 3 blockers:

- `/support`, `/support/command-center`, `/support/cases`, and `/support/cases/:case_id` are not registered in `frontend/src/app.rs`.
- First-class Support command-center and case APIs are not mounted in `backend/src/api/mod.rs`.
- Case storage, attachment storage, timeline audit, SLA ownership, and route-owner signoff remain pending.

## Batch 4 Diagnostics, Tenant Lookup, User Session Support, And Blocker Evidence

- batch_4_status: evidence_complete_with_route_blockers
- batch_4_scope: diagnostics_tenant_lookup_user_session_support_and_blocker_explainer
- batch_4_compile_runtime_status: not_run_by_instruction
- batch_4_diagnostics_status: blocked_until_diagnostics_routes_exist
- batch_4_tenant_lookup_status: blocked_until_tenant_routes_exist
- batch_4_user_session_status: blocked_until_user_routes_exist
- batch_4_blocker_explainer_status: blocked_until_blocker_routes_exist
- batch_4_owner_signoff_status: pending
- batch_4_route_docs_status: apiroutes_updated

First-class diagnostics, tenant, user, and blocker browser routes are freeze-scoped but not registered:

- `/support/diagnostics`
- `/support/tenants`
- `/support/tenants/:tenant_id`
- `/support/users`
- `/support/users/:user_id`
- `/support/blockers`

First-class diagnostics, tenant, user, session, and blocker API routes are freeze-scoped but not mounted:

- `GET /api/support/diagnostics`
- `GET /api/support/diagnostics/routes`
- `GET /api/support/diagnostics/providers`
- `GET /api/support/tenants`
- `GET /api/support/tenants/:tenant_id`
- `GET /api/support/tenants/:tenant_id/entitlements`
- `GET /api/support/users`
- `GET /api/support/users/:user_id`
- `GET /api/support/users/:user_id/sessions`
- `GET /api/support/users/:user_id/mfa`
- `GET /api/support/blockers`
- `GET /api/support/blockers/:blocker_id`
- `POST /api/support/blockers/:blocker_id/escalate`

Required diagnostics evidence for later implementation:

- route health
- permission state
- last sync
- provider status
- correlation IDs
- degraded services
- feature flag state
- entitlement state
- collapsed diagnostic detail
- redacted raw payloads
- safe next actions

Required tenant and user evidence for later implementation:

- safe tenant profile
- tenant isolation
- active users
- login failure state
- session state
- MFA/passkey state
- no hidden existence leaks
- support/security permission boundaries
- redacted restricted attributes
- stable denied and not-found behavior

Required blocker evidence for later implementation:

- workflow blockers
- blocker owner
- remediation route
- escalation path
- customer-safe explanation
- internal-only explanation redaction
- rate limits
- audit
- stable unavailable behavior

Known Batch 4 blockers:

- Diagnostics, tenant, user, session, and blocker browser routes are not registered in `frontend/src/app.rs`.
- Diagnostics, tenant, user, session, and blocker APIs are not mounted in `backend/src/api/mod.rs`.
- Diagnostic data ownership, session-support policy, hidden-existence-leak review, and security owner signoff remain pending.

## Batch 5 Integration Support And Provider Operations Evidence

- batch_5_status: evidence_complete_with_route_blockers
- batch_5_scope: integration_support_and_provider_operations
- batch_5_compile_runtime_status: not_run_by_instruction
- batch_5_integration_support_status: blocked_until_integration_support_routes_exist
- batch_5_provider_operations_status: blocked_until_provider_operations_routes_exist
- batch_5_owner_signoff_status: pending
- batch_5_route_docs_status: apiroutes_updated

First-class integration support browser route is freeze-scoped but not registered:

- `/support/integrations`

First-class integration/provider API routes are freeze-scoped but not mounted:

- `GET /api/support/integrations`
- `GET /api/support/integrations/providers`
- `GET /api/support/integrations/:provider_id/health`
- `GET /api/support/integrations/:provider_id/webhooks`
- `GET /api/support/integrations/:provider_id/dead-letter`
- `POST /api/support/integrations/:provider_id/dead-letter/preview`
- `POST /api/support/integrations/:provider_id/dead-letter/replay-request`
- `GET /api/support/integrations/:provider_id/retry-suppression`
- `PATCH /api/support/integrations/:provider_id/retry-suppression`
- `GET /api/support/integrations/:provider_id/credential-rotation`
- `POST /api/support/integrations/:provider_id/escalate`

Required integration/provider evidence for later implementation:

- provider health
- webhook delivery history
- retry state
- suppression state
- dead-letter queue preview
- dead-letter replay request
- credential rotation state
- degraded mode
- safe replay eligibility
- provider escalation
- collapsed diagnostics
- preview row caps
- replay row caps
- payload redaction
- credential redaction
- tenant isolation
- rate limits
- stable provider-unavailable errors
- route-owned audit
- CSRF for mutations
- idempotency on retryable replay requests

Known Batch 5 blockers:

- `/support/integrations` is not registered in `frontend/src/app.rs`.
- First-class integration/provider Support APIs are not mounted in `backend/src/api/mod.rs`.
- Provider replay ownership, credential-rotation evidence, webhook/dead-letter storage, integration owner signoff, and safe replay policy remain pending.
