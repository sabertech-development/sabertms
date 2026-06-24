# Support Production Freeze

This file tracks the remaining enterprise Support production-freeze work across Support Command Center, cases, diagnostics, tenant lookup, user/session support, workflow blocker explanations, integration support, correction requests, legal/compliance support, product feedback, runbooks, evidence, secure files, SLA, reporting, and production handoff. Complete batches in order. Each batch is complete only when frontend, backend, middleware/permissions, route docs, evidence docs, and targeted checks for that batch are done together.

Rules:
- Remove each completed batch from this file only after implementation and targeted verification pass.
- Record every browser route and backend API route touched, added, changed, or confirmed in `apiroutes.md` in the same batch.
- Run only targeted checks for the batch. Do not run full builds, full test suites, `cargo check`, `cargo compile`, `npm build`, deploy, commit, or push unless explicitly approved.
- Do not add fake/demo support cases, tenants, users, provider events, diagnostic rows, evidence rows, attachments, incidents, or runbook records.
- Preserve tenant boundaries, authenticated session requirements, route permissions, CSRF, idempotency, audit evidence, stable redacted errors, restricted redaction, rate limits, chain of custody, and support-safe diagnostics.
- Follow the current enterprise UI/UX hierarchy: dark enterprise UI, compact summaries, route-backed tables, filters, right inspector, confirmation modals for high-risk actions, collapsed support details, no raw/debug copy, no overlap.

## Definition Of Done

Every Support batch is done only when:

- The selected batch is implemented or explicitly documented as intentionally unsupported.
- All touched, added, changed, or confirmed browser/API routes are recorded in `apiroutes.md`.
- Evidence is recorded in the Support freeze evidence artifact.
- Targeted checks for that batch pass or a blocker is documented with owner/remediation.
- No fake/demo support records are added.
- Tenant boundaries, permissions, CSRF, idempotency, audit, redaction, stable errors, rate limits, evidence custody, and support-safe diagnostics are preserved.
- The completed batch is removed from `support.md`.

## Do Not Build Yet

Do not implement undecided Support writes until the `Support Write Surface Decision Matrix` marks the surface as `implement_now`.

For undecided, future, unsupported, policy-blocked, provider-dependent, legal-dependent, or security-dependent writes:

- Keep browser actions disabled or support-safe.
- Return stable unavailable/unsupported errors from backend routes if a route exists.
- Do not create partial write behavior, fake data, hidden mutations, provider side effects, tenant side effects, permission side effects, legal/compliance side effects, or cross-module sync side effects.
- Document the decision, route impact, owner, and future trigger in Support freeze evidence and `apiroutes.md`.

## Route Documentation Rule

Every batch must update `apiroutes.md` with:

- Browser routes touched, added, changed, or confirmed.
- Backend API routes touched, added, changed, or confirmed.
- Mutation requirements: permission, CSRF, idempotency, stale-write guard, audit, rate limit, reason, approval where required, and redaction.
- Support requirements: tenant scope, case scope, support role, diagnostic scope, evidence custody, file scan state, impersonation/break-glass limits, remediation limits, and stable denied behavior.
- Export/file requirements: permission, row caps, generated timestamp, export/file id or audit reference, redaction, chain of custody, retention, skipped rows where applicable, and empty-export behavior.
- No-route-impact statement when a batch changes only docs, scripts, source checks, or evidence.

## Evidence Artifact Naming

Use these artifacts unless a batch explicitly documents a different owner-approved path:

- Support freeze evidence: `docs/support-scope-freeze.md`
- Support route/evidence checker: `scripts\support-freeze-evidence-check.ps1`
- Support database readiness checker: `scripts\support-db-readiness-check.ps1`
- Support security boundary checker: `scripts\support-security-boundary-check.ps1`
- Support observability checker: `scripts\support-observability-freeze-check.ps1`
- Support browser smoke evidence: `e2e/support_visual_smoke.spec.ts`
- Support authenticated lifecycle smoke: `e2e/support_authenticated_lifecycle.spec.ts`

## Final Production Readiness Status Fields

Support final evidence must record:

- `final_freeze_status`
- `owner_signoff_status`
- `database_readiness_status`
- `compile_runtime_status`
- `route_inventory_status`
- `write_surface_decision_status`
- `case_management_status`
- `diagnostics_status`
- `tenant_lookup_status`
- `session_support_status`
- `workflow_blocker_status`
- `integration_support_status`
- `correction_request_status`
- `legal_compliance_support_status`
- `feedback_bug_intake_status`
- `knowledge_base_runbook_status`
- `permission_redaction_status`
- `audit_chain_of_custody_status`
- `secure_file_status`
- `sla_escalation_status`
- `customer_notification_status`
- `support_business_continuity_status`
- `support_reporting_status`
- `support_entitlement_status`
- `support_access_justification_status`
- `support_impersonation_consent_status`
- `support_region_boundary_status`
- `knowledge_quality_status`
- `problem_management_status`
- `major_incident_status`
- `release_change_awareness_status`
- `customer_health_status`
- `engineering_product_escalation_status`
- `safe_workaround_status`
- `support_satisfaction_qa_status`
- `workforce_management_status`
- `billing_refund_credit_request_status`
- `customer_facing_portal_status`
- `support_record_of_processing_status`
- `support_data_minimization_status`
- `support_evidence_immutability_status`
- `support_time_clock_integrity_status`
- `support_automation_governance_status`
- `support_ai_governance_status`
- `support_decommissioning_status`
- `support_executive_readiness_status`
- `support_customer_communications_archive_status`
- `support_training_certification_status`
- `support_taxonomy_status`
- `support_duplicate_merge_status`
- `support_retention_purge_status`
- `support_localization_status`
- `support_portal_accessibility_status`
- `support_deliverability_status`
- `support_abuse_spam_status`
- `support_synthetic_monitoring_status`
- `support_bi_contract_status`
- `accessibility_browser_status`
- `observability_status`

## Scope

Browser routes:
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

Primary API route families:
- `GET /api/support`
- `GET /api/support/cases`
- `GET /api/support/diagnostics`
- `GET /api/support/tenants`
- `GET /api/support/users`

Related route families must be documented when touched or confirmed:
- support cases, case notes, case attachments, case timeline, escalations, severity changes, ownership changes, resolution/reopen, diagnostics, tenant lookup, user/session support, MFA/passkey support, login failures, session revoke, impersonation, break-glass, blocker explanations, integration support, webhook retry/suppression, dead-letter replay, data correction requests, legal hold/purge request support, evidence requests, feedback/bug intake, knowledge base, runbooks, evidence exports, support reporting, customer notifications, secure files, chain of custody, and support business continuity routes
- support entitlement, access justification, impersonation consent, region boundary, knowledge quality, problem management, major incident, release/change awareness, customer health, engineering/product escalation, safe workaround, satisfaction/QA, workforce management, billing/refund/credit intake, and customer-facing support portal routes
- support record-of-processing, data minimization, evidence immutability, time/clock integrity, automation governance, AI governance, communications archive, decommissioning/offboarding, executive readiness, and training/certification routes
- support taxonomy, duplicate/merge, retention/purge, translation/localization, portal accessibility, outbound deliverability, abuse/spam handling, synthetic monitoring, and BI/data warehouse contract routes
- Dashboard, Operations, Search, Network, Finance, Accounting, IFTA, Documents, Compliance, Admin, Reporting, Notifications, Messages, Contact Log, Portal, Integrations, and Audit routes when Support evidence references or controls them

## Support Module Map

| Module | Browser Routes | Primary API Family | Owns Writes | Reads From |
| --- | --- | --- | --- | --- |
| Support Command Center | `/support`, `/support/command-center` | `/api/support` | support status, ownership queues, SLA queues, escalation views | cases, tenants, diagnostics, providers, audit |
| Cases | `/support/cases`, `/support/cases/:case_id` | `/api/support/cases` | case lifecycle, severity, owner, notes, timeline, resolution, reopen | tenants, users, modules, attachments, audit |
| Diagnostics | `/support/diagnostics` | `/api/support/diagnostics` | diagnostic reads, rechecks where supported, safe explanations | route health, providers, jobs, auth, audit |
| Tenant/User Support | `/support/tenants`, `/support/users` | `/api/support/tenants`, `/api/support/users` | tenant lookup, user/session support, session revoke handoff, login support | auth, admin, security, audit |
| Workflow Blockers | `/support/blockers` | documented route family only | blocker explanations, safe remediation routing, escalation | all product modules |
| Integration Support | `/support/integrations` | documented route family only | retry/replay requests, suppression review, provider escalation | integrations, jobs, providers, audit |
| Correction Requests | `/support/corrections` | documented route family only | correction intake, triage, approval handoff, resolution tracking | network, finance, documents, admin, audit |
| Legal/Compliance Support | `/support/legal-compliance` | documented route family only | evidence requests, legal hold/purge support, compliance escalation | compliance, documents, audit, admin |
| Feedback/Bug Intake | `/support/feedback` | documented route family only | feature requests, bug reports, reproduction details, priority | users, routes, screenshots/files, product |
| Runbooks/Knowledge Base | `/support/runbooks` | documented route family only | SOPs, playbooks, known issues, customer-safe articles | support, admin, product, incidents |
| Evidence And Reports | `/support/evidence`, `/support/reports` | documented route family only | evidence custody, support exports, SLA reports, workload reports | cases, audit, files, diagnostics |
| Entitlements And Access | `/support/entitlements`, `/support/access` | documented route family only | support contract coverage, access justification, impersonation consent, region boundaries | tenants, admin, security, audit |
| Problems And Incidents | `/support/problems`, `/support/incidents` | documented route family only | recurring issues, known errors, major incidents, war room, postmortems | cases, providers, bugs, incidents |
| Release And Customer Health | `/support/releases`, `/support/customer-health` | documented route family only | release awareness, customer health signals, regression risks | admin, releases, telemetry, cases |
| Escalations And Workarounds | `/support/escalations`, `/support/workarounds` | documented route family only | engineering/product handoff, safe workaround catalog | cases, product, engineering, audit |
| Quality And Workforce | `/support/quality`, `/support/workforce` | documented route family only | CSAT, QA review, agent queues, skills, coverage, rota | cases, users, SLA, reports |
| Billing And Portal Support | `/support/billing`, `/support/portal` | documented route family only | billing/refund/credit intake, customer-facing support portal | finance, portal, notifications, cases |
| Processing And Automation | `/support/processing`, `/support/automation` | documented route family only | record of processing, minimization, automation/AI governance, time integrity | compliance, legal/privacy, audit, jobs |
| Communications And Training | `/support/communications`, `/support/training` | documented route family only | customer communications archive, training/certification | notifications, cases, users, audit |
| Offboarding And Executive Readiness | `/support/decommissioning`, `/support/executive-readiness` | documented route family only | decommissioning/offboarding, executive readiness summary | admin, tenants, evidence, owners |
| Taxonomy And Retention | `/support/taxonomy`, `/support/retention` | documented route family only | case taxonomy, duplicate/merge, retention, purge | cases, legal/privacy, audit |
| Global Portal And Messaging | `/support/localization`, `/support/deliverability`, `/support/abuse` | documented route family only | localization, portal accessibility, outbound deliverability, abuse/spam handling | portal, notifications, files, security |
| Monitoring And BI | `/support/synthetic-monitoring`, `/support/bi` | documented route family only | support synthetic monitoring, data warehouse/BI contracts | observability, reports, analytics |

## Support Status Model

Use these status values in Support evidence docs and release summaries:

- `not_started`: work is identified but no route/evidence pass has started.
- `in_progress`: implementation or evidence is underway.
- `blocked`: progress requires owner decision, security approval, compliance approval, legal approval, provider access, approved database target, policy decision, or explicitly approved compile/runtime check.
- `evidence_complete`: targeted evidence passed under the current constraints, but owner signoff is still pending.
- `owner_signed_off`: required support/security/compliance/legal/database/product owner has approved the evidence.
- `production_ready`: all required evidence, route docs, DB readiness, allowed runtime checks, and owner signoffs are complete.

## Support UI/UX Standards

Support routes must use a controlled enterprise support workspace pattern.

Required layout:
- Support module header with module status, data freshness, permission state, tenant/case scope, SLA state, escalation state, release blockers, and safe next action.
- Compact summary strip with route-backed counts, open cases, high severity cases, breached SLAs, provider failures, blocked workflows, failed diagnostics, open escalations, file quarantine count, and redaction state.
- Route-backed table with stable density, sticky headers where useful, controlled horizontal overflow, loading, empty, denied, degraded, and unavailable states.
- Saved views and filter chips for cases, diagnostics, tenants, users, blockers, corrections, feedback, runbooks, evidence, and reports where filtering is supported.
- Right inspector for selected case, tenant, user, route, blocker, provider, correction, legal/compliance request, feedback item, runbook, evidence artifact, or report with lifecycle, risk, relationships, audit, custody, support-safe details, and scoped safe next actions.
- Confirmation modals for high-risk actions with reason, impact, selected record, tenant/case scope, permission state, approval state, and audit reference where required.
- Collapsed diagnostics and support internals by default.
- No raw API URLs, SQL labels, stack traces, provider payloads, credentials, tokens, cookies, signed URLs, database URLs, Stripe secrets, IBM/Docker/deploy/commit/git push text, or unrestricted restricted values in visible UI.

High-risk actions:
- Session revoke, user lock/unlock handoff, impersonation, break-glass, provider retry/replay, queue retry, dead-letter replay, data correction request approval/apply handoff, legal hold/purge request, support evidence export, customer notification, incident escalation, diagnostic recheck, rebuild/retry request, workaround application, secure file download, quarantine release, and case closure with customer impact require confirmation and audit.

Accessibility:
- Keyboard navigation must reach filters, saved views, table rows, inspector actions, confirmations, exports, evidence, files, support details, and diagnostics.
- Focus states must be visible.
- Modals must trap focus and restore focus on close.
- Status, severity, risk, redaction, custody, and action buttons require screen-reader labels.
- Status must not rely on color alone.
- Reduced-motion preferences must be respected.

## Support Write Surface Decision Matrix

Use this matrix before implementing any missing write surface. Every row must be decided as `implement_now`, `intentionally_unsupported`, `future_release`, `blocked_by_policy_owner`, or `requires_external_provider`.

| Area | Write Surface | Decision | Required Evidence |
| --- | --- | --- | --- |
| Cases | create/update case | undecided | tenant scope, permission, audit, validation |
| Cases | severity/owner/status change | undecided | reason, audit, SLA impact |
| Cases | note create/edit/redact | undecided | redaction, permission, audit |
| Cases | attachment upload/download | undecided | scan, type/size limits, custody, audit |
| Cases | resolve/reopen | undecided | reason, customer impact, audit |
| Diagnostics | diagnostic recheck | undecided | support permission, rate limit, audit |
| Diagnostics | route health refresh | undecided | selected scope, stable redacted output |
| Tenant/User | session revoke handoff | undecided | security permission, reason, audit |
| Tenant/User | impersonation/break-glass | undecided | approval, time limit, audit |
| Blockers | blocker explanation/correction link | undecided | source route, redaction, audit |
| Integrations | provider retry/replay request | undecided | idempotency, payload redaction, audit |
| Integrations | webhook suppression/release | undecided | provider boundary, approval, audit |
| Integrations | dead-letter replay request | undecided | preview, row caps, partial failure, audit |
| Corrections | correction request intake | undecided | affected route, reason, owner, audit |
| Corrections | correction apply handoff | undecided | approval, route ownership, audit |
| Legal/Compliance | legal hold/purge support request | undecided | compliance approval, blocker evidence, audit |
| Legal/Compliance | evidence request/export | undecided | redaction, custody, retention, audit |
| Feedback | bug/feature intake | undecided | route, reproduction, files, audit |
| Runbooks | runbook update | undecided | owner, version, review, audit |
| Evidence | evidence export/download | undecided | permission, custody, retention, audit |
| Notifications | customer notification trigger | undecided | trigger, approval, template, audit |
| Reports | support report export | undecided | row caps, redaction, audit |
| Entitlements | support entitlement override/request | undecided | contract coverage, owner approval, audit |
| Access | support access justification | undecided | reason, case link, time window, audit |
| Access | impersonation consent | undecided | customer approval, scope, expiration, audit |
| Access | regional access exception | undecided | residency policy, approval, audit |
| Knowledge | article quality review | undecided | freshness, owner, review score, audit |
| Problems | known error/problem record | undecided | root cause, workaround, permanent fix owner |
| Incidents | major incident lifecycle | undecided | commander, timeline, comms, postmortem |
| Releases | support release/change awareness | undecided | release/change link, risk, known issues |
| Health | customer health signal review | undecided | risk score, owner, signal source, audit |
| Escalations | engineering/product handoff | undecided | reproduction, priority, owner, acceptance |
| Workarounds | workaround apply/remove | undecided | eligibility, expiration, approval, audit |
| Quality | CSAT/QA review | undecided | review owner, coaching loop, audit |
| Workforce | agent queue/coverage update | undecided | skills, rota, backup, audit |
| Billing | billing/refund/credit request | undecided | finance handoff, route-owned audit |
| Portal | customer portal case action | undecided | customer-visible state, notification, audit |
| Privacy | support record of processing | undecided | purpose, lawful basis, retention, subprocessors, regions |
| Privacy | support data minimization policy | undecided | role/case minimum fields, approval, audit |
| Evidence | support evidence immutability | undecided | tamper evidence, supersession, custody, audit |
| Time | support time/clock integrity | undecided | trusted timestamp, timezone, expiry, audit |
| Automation | support automation rule | undecided | trigger, scope, human approval, audit |
| Automation | support AI governance | undecided | provenance, confidence, redaction, human approval |
| Communications | customer communications archive | undecided | template, recipients, delivery state, audit |
| Decommissioning | support offboarding cleanup | undecided | tenant/provider/user cleanup, retention, final evidence |
| Training | support certification record | undecided | restricted data/legal/privacy/provider certification |
| Executive | support executive readiness summary | undecided | launch status, risks, signoffs, limitations |
| Taxonomy | support taxonomy update | undecided | category, root cause, owner, audit |
| Cases | duplicate/merge/link cases | undecided | merge preview, customer-visible behavior, audit |
| Retention | case retention/purge policy | undecided | window, blocker, legal hold, audit |
| Localization | translation/localization update | undecided | locale, timezone, customer-visible copy, audit |
| Portal | portal accessibility evidence | undecided | WCAG evidence, customer-visible routes |
| Messaging | outbound deliverability policy | undecided | bounce, suppression, unsubscribe, audit |
| Abuse | abuse/spam handling | undecided | blocked sender, attachment abuse, rate limit |
| Monitoring | support synthetic monitor | undecided | uptime check, alert owner, audit |
| BI | support BI/data warehouse contract | undecided | schema, redaction, retention, owner |

## Enterprise Support Controls

### Support Command Center

- Provide a unified Support overview for open cases, tenant health, route health, provider health, failed jobs, blocked workflows, SLA queues, escalations, incidents, file quarantine, and safe next actions.
- Rollups must be route-backed and must not use synthetic rows, hidden local counters, raw route names, provider payloads, or debug/internal errors.

### Ticket And Case Management

- Support must cover case lifecycle, severity, owner, customer impact, related tenant/user/load/document/payment/provider, notes, attachments, timeline, escalation, resolution, reopen, and customer notification state.
- Case actions must capture reason, audit reference, tenant/case scope, redaction state, and SLA impact where applicable.

### Support Diagnostics

- Diagnostics must show route health, permission state, last sync, provider status, failed API/job details, correlation IDs, degraded services, feature flag state, entitlement state, and safe remediation without raw payloads or secrets.
- Diagnostics must be permissioned, rate-limited where appropriate, collapsed by default, audited, and support-safe.

### Customer And Tenant Lookup

- Support lookup must show safe tenant profile, plan/entitlement state, active users, recent support-safe errors, blocked workflows, open cases, integration health, support owner, escalation path, and region/residency where permitted.
- Lookup must not expose hidden admin fields, secrets, private notes, unrestricted audit details, or unrelated tenant records.

### User Session Support

- Support must cover session state, MFA/passkey state, login failures, device/IP review, password reset handoff, session revoke handoff, impersonation policy, break-glass policy, and account lockout state.
- Session support actions require security/support permissions, reason, audit, redaction, and stable denied behavior.

### Workflow Blocker Explainer

- Support must explain why a load, invoice, document, carrier, customer, shipper, asset, location, IFTA period, admin action, portal action, search result, integration, or report cannot proceed.
- Blocker explanations must point to safe next action, owner, affected route, permission state, data readiness state, and escalation path without leaking restricted internals.

### Integration Support

- Support must cover provider health, webhook delivery, retry/suppression state, dead-letter queues, credential rotation state, degraded mode, safe replay controls, provider escalation, and support-safe diagnostics.
- Provider support must never expose credentials, raw payloads, tokens, cookies, provider secrets, SQL, stack traces, or unrestricted customer/private data.

### Data Correction Requests

- Support must provide customer-safe intake for bad data, duplicate records, missing links, wrong status, failed imports, bad geocode, document mismatch, financial mismatch, audit-safe correction path, and owner handoff.
- Corrections must be route-owned, audited, redacted, approval-gated where required, and blocked when unsafe or unsupported.

### Legal And Compliance Support

- Support must cover legal holds, purge blockers, document retention, evidence requests, restricted data policy, compliance escalations, litigation support, privacy requests, and regulatory audit support.
- Legal/compliance support must preserve retention, chain of custody, redaction, tenant boundaries, and owner approval.

### Product Feedback And Bug Intake

- Support must capture feature requests, bug reports, reproduction details, customer impact, screenshots/files, linked routes, priority, duplicate detection, workaround, owner, and resolution status.
- Bug intake files require secure file handling and must not expose restricted data without permission and custody.

### Knowledge Base And Runbooks

- Support must include internal SOPs, customer-safe help articles, escalation playbooks, known issues, rollback/runbook links, owner contacts, version history, review cadence, and retired article behavior.
- Runbook changes require owner review, audit, versioning, and route impact where applicable.

### Support Redaction Matrix

- Define what support can see by role, tenant, region, case type, evidence type, file type, legal/privacy state, and severity.
- Redaction must apply to UI, APIs, exports, screenshots, attachments, diagnostics, reports, notifications, and evidence.

### Support Permissions

- Define support read, support write, support diagnostics, support remediation, support export, support file access, support evidence review, support impersonation, support break-glass, support legal/compliance, and support admin permissions.
- Denied actions must fail closed with stable redacted errors and no hidden existence leaks.

### Case Audit Trail And Chain Of Custody

- Every case view, note, attachment, export, diagnostic lookup, escalation, remediation, impersonation, break-glass, evidence access, file download, and customer notification must be auditable where required.
- Support evidence, attachments, exports, screenshots, logs, and customer-provided files require chain of custody.

### Secure File Handling

- Uploaded support attachments, screenshots, evidence files, legal documents, exports, and runbook files require malware scan, file type restrictions, size limits, checksum/hash where supported, quarantine behavior, preview/download permissions, retention, and audit.
- File handling must preserve tenant boundaries and never expose signed URLs, storage keys, provider payloads, or unrestricted restricted data.

### SLA And Escalation

- Define first response, resolution target, severity, customer impact, owner, backup owner, escalation path, breach rules, pause/resume policy, customer notification rules, and closure criteria.
- SLA queues must be route-backed and observable.

### Customer Notification Governance

- Define when support must notify the customer about incidents, data issues, exports, access, corrections, degraded providers, security events, legal/privacy requests, and support remediation.
- Notifications need trigger, recipient, template owner, approval, evidence, audit, redaction, and suppression rules.

### Support Business Continuity

- Define what support can do if Admin, provider, search, audit, documents, notifications, file scan, or support itself is unavailable.
- Continuity plans must cover emergency escalation, manual evidence capture, legal hold/purge blocking, integration disablement, customer communication, and post-event review.

### Support Reporting

- Support reports must cover volume, SLA, escalations, top blockers, recurring defects, provider issues, customer health, support workload, incident trends, correction requests, file quarantine, evidence exports, and runbook usage.
- Reports need metric definitions, source routes, row caps, redaction, tenant boundaries, export controls, and stable degraded/empty states.

### Support Entitlement And Contract Coverage

- Support must show support level, support hours, response SLA, resolution target where contracted, named TAM/CSM, covered modules, excluded services, paid support state, trial support state, contract exceptions, renewal state, and support owner.
- Entitlement must drive support routing and expectations but must not bypass safety, tenant isolation, or backend permissions.
- Unsupported or unclear contract states must fail closed with stable support-safe guidance.

### Support Access Justification

- Support access to sensitive tenant, user, case, diagnostic, evidence, legal/privacy, file, or provider data requires reason, case link, support role, time window, and audit.
- Access justification must be rechecked for elevated views and must expire when the case, time window, or permission state no longer allows access.

### Support Impersonation Consent

- Impersonation, break-glass, screen-share-like access, or customer-session assistance requires customer consent where policy requires it.
- Consent must define requester, approver, scope, time limit, tenant/user, allowed actions, forbidden actions, audit, expiration, and revocation.

### Support Data Boundary By Region

- Support access must respect tenant data residency, support agent region, customer region, regulated data, provider region, legal/privacy holds, and cross-border restrictions.
- Regional exceptions require approval, reason, expiration, audit, and redaction.

### Support Knowledge Quality Governance

- Runbooks and articles need review score, freshness, owner, last reviewed, last used, success rate, customer-safe/internal-only classification, retired article handling, customer feedback, and support feedback.
- Low-quality or stale knowledge must create owner-visible blockers and safe replacement guidance.

### Support Problem Management

- Support must identify recurring issues, root cause, known error records, workaround, permanent fix owner, linked incidents, linked bugs, linked cases, affected tenants/modules, trend evidence, and closure criteria.
- Problem records must not expose tenant-sensitive details across unrelated tenants.

### Support Major Incident Workflow

- Major incidents require incident commander, war room, communications owner, affected tenants, affected modules, status page/customer updates, timeline, mitigation, containment, recovery, postmortem, action items, owner signoff, and audit linkage.
- Major incident support views must preserve tenant privacy and restricted security details.

### Support Release And Change Awareness

- Support needs visibility into recent releases, admin changes, feature flag changes, provider changes, migrations, known regressions, rollout state, rollback state, and customer-impact risks.
- Release/change awareness must link to safe route docs, known issues, affected modules, and support runbooks.

### Support Customer Health Signals

- Support must surface risk score, adoption signals, unresolved blockers, repeat cases, failed workflows, provider degradation, billing/plan state, entitlement state, escalation risk, support owner, and safe next action.
- Health signals must be route-backed, redacted, and explainable.

### Support Escalation To Engineering And Product

- Escalation must include reproduction, redacted diagnostics, route links, priority, customer impact, SLA impact, owner, linked bug/feature, acceptance criteria, acceptance back from engineering/product, and customer communication status.
- Engineering handoff must not include raw secrets, provider payloads, restricted notes, or unrestricted customer files.

### Support Safe Workarounds

- Support must maintain an approved workaround catalog with eligibility, risk, expiration, customer notice, owner approval, rollback/removal, audit, and linked problem/incident/bug.
- Workarounds must be selected-record scoped and must not create hidden data drift.

### Support Satisfaction And QA

- Support must cover CSAT, internal QA review, case quality, response quality, closure quality, audit quality, SLA quality, coaching/training loop, QA owner, and trend reporting.
- QA views must redact customer/private data according to role and case scope.

### Support Workforce Management

- Support must cover agent queues, skills, coverage hours, handoff, out-of-office, backup owner, capacity, rota, escalation load, queue balance, and coverage gaps.
- Workforce state must not expose private employee data beyond role policy.

### Support Billing, Refund, And Credit Requests

- Support must intake billing disputes, refund requests, service credits, SLA credits, invoice issues, plan questions, and blocked payment states, then hand off to Finance with route-owned audit.
- Support must not directly mutate financial records unless an approved route and permission explicitly allows it.

### Customer-Facing Support Portal

- Support must define customer portal cases, customer-visible status, customer-safe comments, file uploads, notification preferences, case closure/reopen, satisfaction feedback, public knowledge base, and support entitlement display.
- Portal support must never expose internal-only notes, support diagnostics, provider payloads, audit internals, restricted fields, or unrelated tenant data.

### Support Record Of Processing

- Support must maintain an inventory of support data processed, purpose, lawful basis where applicable, retention, subprocessors, regions, viewer roles, data subject types, exports, deletion behavior, and evidence handling.
- Record of processing must cover cases, notes, files, diagnostics, evidence, communications, incidents, feedback, portal support, satisfaction/QA, automation outputs, and support reports.

### Support Data Minimization

- Support views must show the minimum necessary fields by support role, case type, tenant region, severity, legal/privacy state, and customer-visible state.
- Minimization must apply to tables, inspectors, diagnostics, exports, reports, files, evidence, notifications, portal comments, QA reviews, and executive summaries.
- Hidden fields must not leak through labels, filters, counts, tooltips, screenshots, files, logs, exports, or customer-facing portal views.

### Support Evidence Immutability

- Case evidence, incident evidence, support exports, customer files, legal/privacy evidence, diagnostic snapshots, signoffs, QA reviews, and executive readiness summaries need immutable or tamper-evident storage policy.
- Evidence immutability must define source, hash/signature where supported, generated time, owner, retention, custody, redaction state, and supersession/invalidation policy.

### Support Time And Clock Integrity

- SLA timers, access windows, consent expiry, evidence timestamps, custody events, incidents, scheduled escalations, customer notifications, and workaround expirations depend on trustworthy timestamps.
- Support must define trusted time source, timezone rules, timestamp display, generated-at fields, effective-at fields, expires-at fields, drift detection, and audit behavior.

### Support Automation Governance

- Automated support actions such as auto-routing, auto-escalation, auto-retry, auto-close, auto-suggested replies, auto-CSAT requests, auto-incident detection, auto-workaround suggestions, and auto-access expiry need explicit policy.
- Automation policy must define trigger, scope, confidence, human approval requirement, rollback, notification, audit, rate limits, and fail-closed behavior.

### Support AI Governance

- If AI summarizes cases, drafts replies, detects sentiment/risk, classifies severity, recommends actions, groups duplicates, proposes workaround, or suggests escalation, Support must record provenance, confidence, input redaction, output redaction, human approval, appeal/review path, and audit.
- AI must not execute high-risk support actions or expose restricted tenant data without approved policy and permissions.

### Support Decommissioning And Offboarding

- Support must define workspace cleanup when tenant, provider, user, service account, integration, portal account, runbook, or support entitlement is offboarded.
- Offboarding must cover open cases, evidence retention, legal hold preservation, communications archive, file retention/deletion, support access removal, customer-visible status, final evidence, and owner signoff.

### Support Executive Readiness Summary

- Support must produce a non-technical readiness summary with support launch status, top risks, blockers, owner signoffs, known limitations, support hours/coverage, incident posture, customer portal readiness, escalation readiness, and go/no-go recommendation.
- Executive summary must be redacted, evidence-linked, versioned, owner-approved, and unable to override blocking readiness evidence.

### Support Customer Communications Archive

- Support must keep an immutable/customer-safe record of notices sent, templates used, recipients, delivery status, delivery failures, approvals, suppression state, related case/incident, and audit.
- Communications archive must preserve tenant boundaries and must not expose internal-only notes, provider payloads, private diagnostics, or restricted fields.

### Support Training And Certification

- Support agents need certification evidence for restricted data, legal/privacy handling, break-glass, impersonation consent, incident handling, provider operations, secure files, customer communications, and support portal behavior.
- Training records must show role, certification, owner, expiry, renewal, blocked capability impact, and audit without exposing private employee data beyond role policy.

### Support Taxonomy

- Support must define standard categories and subcategories for case type, blocker type, root cause, product area, provider, severity, customer impact, resolution, workaround, incident, feedback, and escalation.
- Taxonomy must be route-backed, reportable, versioned, owner-reviewed, and safe for customer-visible mapping where applicable.

### Support Duplicate And Merge Policy

- Support must define duplicate cases, linked cases, parent/child cases, merge preview, survivor case, affected attachments/evidence, customer-visible merge behavior, audit, and unmerge/repair policy where supported.
- Case merges must preserve tenant boundaries, custody, SLA history, customer-visible comments, and legal/privacy blockers.

### Support Case Retention And Purge Detail

- Support must define retention windows, purge eligibility, closure retention, portal visibility after closure, legal hold interaction, evidence/file retention, communication archive retention, audit retention, and purge blockers.
- Purge or retention exceptions require approval, reason, audit, redaction, and stable blocked-state evidence.

### Support Translation And Localization

- Support must cover multilingual customer comments, translated knowledge base articles, timezone/locale display, region-specific support hours, localized notification templates, and customer-visible language readiness.
- Translations must preserve redaction, legal/privacy meaning, support-safe terminology, and audit.

### Support Portal Accessibility

- Customer-facing support portal pages require accessibility evidence separate from internal Support UI evidence.
- Accessibility coverage must include case creation, case detail, customer comments, file upload, notification preferences, closure/reopen, public knowledge base, status messages, keyboard navigation, focus, labels, and mobile behavior.

### Support Outbound Email/SMS Deliverability

- Support outbound messages require bounce handling, suppression, unsubscribe, delivery logs, template approval, recipient validation, retry policy, customer notification audit, and provider-degraded behavior.
- Deliverability diagnostics must not expose provider payloads, tokens, or customer-private message content unless permissioned.

### Support Abuse And Spam Handling

- Support must handle abusive tickets, spam cases, attachment abuse, blocked senders, rate limits, suspicious portal activity, repeated upload failures, harassment/escalation policy, and security handoff.
- Abuse handling must preserve evidence safely without exposing harmful or restricted content unnecessarily.

### Support Synthetic Monitoring

- Support portal and case submission flows need synthetic uptime checks, case creation checks where safe, file upload availability checks where safe, notification delivery checks where safe, alert owner, SLA impact, and incident linkage.
- Synthetic monitoring must not create fake/demo business cases in production unless explicitly isolated and excluded.

### Support Data Warehouse And BI Contract

- If Support metrics feed reporting, analytics, BI, or data warehouse surfaces, define schema, source routes, freshness, tenant boundaries, redaction, retention, metric owner, backfill behavior, and deprecation policy.
- BI outputs must not bypass support redaction, custody, retention, or customer visibility rules.

## Release Sequencing

Use this sequence when completing Support batches. Do not build later high-risk remediation before source permissions, audit, redaction, tenant/case scope, and route docs are established.

1. Foundation:
   - Route inventory, evidence shell, UI/UX standards, permissions, redaction, stable errors, audit, custody, and route docs.
2. Core support:
   - Command center, cases, diagnostics, tenant lookup, user/session support, and blocker explanations.
3. Operational support:
   - Integration support, correction requests, legal/compliance support, feedback/bug intake, runbooks, and knowledge base.
4. Customer and access governance:
   - Entitlement coverage, access justification, impersonation consent, region boundaries, customer-facing portal support, and customer health signals.
5. Operational maturity:
   - Problem management, major incidents, release/change awareness, engineering/product escalation, safe workarounds, satisfaction/QA, workforce management, and billing/refund/credit intake.
6. Safety controls:
   - Redaction, permissions, audit trail, chain of custody, secure files, SLA/escalation, customer notification, and business continuity.
7. Reporting and readiness:
   - Support reports, observability, DB readiness, runbooks, owner signoff, executive readiness, and production-ready status.
8. Final trust/compliance:
   - Record of processing, data minimization, evidence immutability, time integrity, automation/AI governance, communications archive, offboarding, and training/certification.
9. Final edge governance:
   - Taxonomy, duplicate/merge, retention/purge detail, localization, portal accessibility, outbound deliverability, abuse/spam handling, synthetic monitoring, and BI/data warehouse contracts.

## Production Freeze Batches

### Support Batch 1 - Route Inventory, Scope Contract, And Freeze Evidence Shell

Goal: establish the Support production-freeze source of truth before changing behavior.

Frontend:
- Confirm all Support browser routes are registered, reachable only under intended shell/permissions, and use the enterprise Support hierarchy.
- Identify route-backed UI surfaces, local-only controls, disabled controls, raw links, placeholder states, fake/demo risks, and raw/debug copy.

Backend:
- Inventory implemented Support API routes, route handlers, domain helpers, migrations, tests, scripts, and docs.
- Identify which write surfaces are implemented, stubbed, missing, or only documented.

Middleware/Permissions:
- Inventory current permissions and gaps for support read, write, diagnostics, remediation, export, file access, evidence review, impersonation, break-glass, legal/compliance, and support admin actions.
- Confirm authenticated session, company scope, support route permission, tenant/case scope, and stable denied behavior for every Support route.

Docs:
- Create or update Support freeze evidence with route inventory, API contract matrix, permission matrix, redaction matrix, audit/custody matrix, negative-path matrix, database readiness, observability, and owner signoff.
- Update `apiroutes.md` with all confirmed Support browser and API routes.

Targeted checks:
- Run targeted source/doc searches for Support route inventory.
- Run `git diff --check -- support.md apiroutes.md docs`.

Completion criteria:
- Support route inventory is documented.
- Freeze evidence document exists and names known blockers honestly.
- `apiroutes.md` records all confirmed Support routes.
- This batch is removed from `support.md`.

### Support Batch 2 - Support UI/UX Evidence And Accessibility Pass

Goal: prove Support routes follow the enterprise UI/UX hierarchy before deeper freeze work depends on them.

Frontend:
- Verify Support routes use the shared Support workspace pattern.
- Confirm compact headers, summary strips, route-backed tables, filters, saved views, right inspectors, scoped actions, confirmation modals, collapsed diagnostics, stable error states, custody labels, redaction labels, and no raw/debug copy.
- Confirm desktop, laptop, tablet, and narrow/mobile behavior has no incoherent overlap and preserves usable actions.
- Confirm accessibility for keyboard navigation, focus states, modal focus trap, screen-reader labels, color-independent status, and reduced motion.

Backend:
- Confirm UI state is route-backed or explicitly marked unavailable.
- Confirm denied/degraded/error states map to stable backend contracts and do not rely on fake/demo records.

Middleware/Permissions:
- Confirm redacted values and denied actions render consistently based on backend permissions.
- Confirm diagnostics remain collapsed and permissioned.

Docs:
- Update Support freeze evidence with UI/UX visual evidence, accessibility evidence, viewport coverage, runtime limitations, and unresolved blockers.
- Update `apiroutes.md` with every Support browser route and API route confirmed by the UI/UX pass.

Targeted checks:
- Run focused source checks or approved browser smoke for Support route UI patterns, responsive viewports, accessibility markers, no raw/debug copy, and route docs.
- Run `git diff --check` on touched frontend/docs files.

Completion criteria:
- Support UI/UX evidence is documented for all Support routes or blockers are explicitly owned.
- Route impact is recorded in `apiroutes.md`.
- This batch is removed from `support.md`.

### Support Batch 3 - Support Command Center And Case Management

Goal: freeze Support command center and case lifecycle.

Frontend:
- Confirm `/support`, `/support/command-center`, `/support/cases`, and `/support/cases/:case_id` show route-backed case queues, severity, owner, customer impact, related tenant/user/load/document/payment/provider, notes, attachments, timeline, escalation, resolution, reopen, SLA, and safe next actions.

Backend:
- Confirm command-center rollups, case create/update, severity/owner/status changes, notes, timeline, resolution/reopen, related records, SLA impact, and stable errors where supported.

Middleware/Permissions:
- Case routes require support permission, tenant/case scope, CSRF for mutations, idempotency where retryable, reason where required, audit, redaction, rate limits, and stable denied behavior.

Docs:
- Update Support freeze evidence with case lifecycle, command-center rollups, SLA, audit/custody, redaction, and owner signoff.
- Update `apiroutes.md` with all command-center and case routes touched or confirmed.

Targeted checks:
- Run focused checks for case permissions, tenant/case scope, notes redaction, timeline audit, SLA impact, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support command center and case management are route-backed, permissioned, audited, redacted, and documented.
- This batch is removed from `support.md`.

### Support Batch 4 - Diagnostics, Tenant Lookup, User Session Support, And Blocker Explainer

Goal: freeze support-safe diagnostics and user/tenant workflow explanation.

Frontend:
- Confirm `/support/diagnostics`, `/support/tenants`, `/support/users`, and `/support/blockers` show route health, permission state, last sync, provider status, correlation IDs, degraded services, feature flag/entitlement state, safe tenant profile, active users, login/session state, MFA/passkey state, workflow blockers, owner, escalation, and safe next actions.

Backend:
- Confirm diagnostics, route health, tenant lookup, user lookup, login failure/session state, blocker explanation, remediation routing, rate limits, and stable errors where supported.

Middleware/Permissions:
- Diagnostic, tenant lookup, user lookup, session support, and blocker routes require support/security permission as appropriate, tenant scope, audit, redaction, rate limits, and no hidden existence leaks.

Docs:
- Update Support freeze evidence with diagnostics matrix, tenant/user lookup matrix, session support policy, blocker explanation matrix, and owner signoff.
- Update `apiroutes.md` with every diagnostics, tenant, user, session, and blocker route touched or confirmed.

Targeted checks:
- Run focused checks for diagnostic redaction, tenant isolation, session support permissions, blocker stable errors, rate limits, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support diagnostics and blocker explanations are safe, useful, route-backed, and documented.
- This batch is removed from `support.md`.

### Support Batch 5 - Integration Support And Provider Operations

Goal: freeze support-safe integration/provider assistance.

Frontend:
- Confirm `/support/integrations` shows provider health, webhook delivery, retry/suppression state, dead-letter queues, credential rotation state, degraded mode, safe replay eligibility, provider escalation, and collapsed diagnostics.

Backend:
- Confirm provider health, webhook delivery history, retry/suppression, dead-letter preview/replay request, credential rotation state, provider degraded mode, safe replay controls, and stable errors where supported.

Middleware/Permissions:
- Integration support routes require support/integration permission, CSRF for mutations, idempotency where retryable, preview/row caps for replay, audit, payload redaction, tenant isolation, rate limits, and no credential/secret display.

Docs:
- Update Support freeze evidence with integration support matrix, provider boundary, webhook/queue policy, replay policy, redaction, and owner signoff.
- Update `apiroutes.md` with every Support integration/provider route touched or confirmed.

Targeted checks:
- Run focused checks for provider redaction, webhook retry/suppression, dead-letter replay guards, credential state redaction, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Integration support is provider-safe, audited, redacted, and documented.
- This batch is removed from `support.md`.

### Support Batch 6 - Data Correction Requests And Legal/Compliance Support

Goal: freeze support intake for corrections and legal/compliance workflows.

Frontend:
- Confirm `/support/corrections` and `/support/legal-compliance` show correction intake, affected route, duplicate/missing/wrong-status/import/geocode/document/financial mismatch categories, legal holds, purge blockers, document retention, evidence requests, restricted data policy, compliance escalation, owner, approval state, and safe next actions.

Backend:
- Confirm correction request lifecycle, approval handoff, route ownership, legal hold/purge request support, evidence request support, retention blockers, compliance escalation, and stable errors where supported.

Middleware/Permissions:
- Correction/legal/compliance routes require support/compliance permission as appropriate, CSRF for mutations, idempotency where retryable, approval where required, reason, audit, tenant isolation, redaction, chain of custody, and stable denied behavior.

Docs:
- Update Support freeze evidence with correction matrix, legal/compliance support matrix, retention/legal hold/purge blockers, evidence request policy, and owner signoff.
- Update `apiroutes.md` with every correction, legal/compliance, evidence request, hold, purge, and retention route touched or confirmed.

Targeted checks:
- Run focused checks for correction ownership, approval gates, legal hold blockers, evidence custody, redaction, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support correction and legal/compliance workflows are controlled, redacted, audited, and documented.
- This batch is removed from `support.md`.

### Support Batch 7 - Feedback, Bug Intake, Knowledge Base, And Runbooks

Goal: freeze support intake and support knowledge workflows.

Frontend:
- Confirm `/support/feedback` and `/support/runbooks` show feature requests, bug reports, reproduction details, customer impact, screenshots/files, linked routes, priority, duplicate detection, workaround, owner, resolution status, internal SOPs, customer-safe help articles, escalation playbooks, known issues, rollback/runbook links, version history, and safe next actions.

Backend:
- Confirm feedback/bug intake lifecycle, duplicate detection where supported, file handling, runbook create/update/version/review/retire behavior, owner/review cadence, and stable errors.

Middleware/Permissions:
- Feedback and runbook routes require support/product permission as appropriate, CSRF for mutations, idempotency where retryable, audit, redaction, file scan state, tenant isolation, and stable denied behavior.

Docs:
- Update Support freeze evidence with feedback/bug intake matrix, runbook governance, article visibility policy, versioning/review, file handling, and owner signoff.
- Update `apiroutes.md` with every feedback, bug, runbook, article, file, and known-issue route touched or confirmed.

Targeted checks:
- Run focused checks for intake validation, file redaction/scan state, runbook versioning, article visibility, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Feedback, bug intake, knowledge base, and runbooks are route-backed, governed, redacted, and documented.
- This batch is removed from `support.md`.

### Support Batch 8 - Permissions, Redaction, Audit, Chain Of Custody, And Secure Files

Goal: freeze Support security and evidence/file handling.

Frontend:
- Confirm support role views, redaction labels, custody labels, file scan/quarantine/preview/download states, denied actions, and collapsed diagnostics render consistently.

Backend:
- Confirm support permission matrix, redaction matrix, audit trail, chain-of-custody, secure file scan/type/size/checksum/retention/quarantine contracts, evidence export/download, and stable errors.

Middleware/Permissions:
- Support evidence, files, diagnostics, exports, impersonation, break-glass, remediation, and legal/compliance actions require permission, tenant/case scope, audit, redaction, chain of custody, rate limits where applicable, and stable denied behavior.

Docs:
- Update Support freeze evidence with permission matrix, redaction matrix, audit/custody matrix, secure file handling policy, evidence retention, and owner signoff.
- Update `apiroutes.md` with every permission, redaction, audit, custody, evidence, file, export, download, preview, quarantine, and scan route touched or confirmed.

Targeted checks:
- Run focused checks for role redaction, custody audit, secure file handling, export/download controls, denied actions, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support permissions, redaction, audit, custody, and files are safe, documented, and production-ready.
- This batch is removed from `support.md`.

### Support Batch 9 - SLA, Escalation, Customer Notification, And Business Continuity

Goal: freeze Support operating rules for customer-impacting work.

Frontend:
- Confirm SLA, escalation, customer notification, and continuity surfaces show first response, resolution target, severity, customer impact, owner, backup owner, breach state, escalation path, notification trigger, recipient, approval, continuity mode, manual evidence capture, and safe next actions.

Backend:
- Confirm SLA timers, escalation rules, pause/resume, breach behavior, customer notification governance, notification suppression, support business continuity, emergency escalation, manual evidence capture, and stable errors.

Middleware/Permissions:
- SLA, escalation, notification, and continuity routes require support/admin/product/security permission as appropriate, CSRF for mutations, idempotency where retryable, reason, audit, tenant isolation, redaction, and approval where required.

Docs:
- Update Support freeze evidence with SLA matrix, escalation matrix, customer notification matrix, business continuity matrix, and owner signoff.
- Update `apiroutes.md` with every SLA, escalation, notification, continuity, emergency action, and customer communication route touched or confirmed.

Targeted checks:
- Run focused checks for SLA timers, escalation permissions, notification redaction, continuity fail-closed behavior, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support SLA, escalation, customer notification, and continuity are route-backed, audited, redacted, and owner-approved.
- This batch is removed from `support.md`.

### Support Batch 10 - Entitlements, Access Justification, Impersonation Consent, Region Boundaries, And Customer Health

Goal: freeze support access governance and customer health context.

Frontend:
- Confirm `/support/entitlements`, `/support/access`, and `/support/customer-health` show support level, support hours, response SLA, named TAM/CSM, covered modules, excluded services, paid/trial support, contract exceptions, access reason, case link, time window, consent scope, regional access rules, risk score, adoption signals, repeat cases, failed workflows, billing/plan state, escalation risk, and safe next actions.

Backend:
- Confirm support entitlement/contract coverage, access justification lifecycle, access expiry, impersonation consent, region boundary policy, regional exception workflow, customer health signal contracts, and stable errors where supported.

Middleware/Permissions:
- Entitlement, access justification, impersonation consent, regional access, and customer health routes require support/security/admin permission as appropriate, tenant scope, case scope where required, reason, audit, redaction, approval where required, and stable denied behavior.

Docs:
- Update Support freeze evidence with entitlement matrix, access justification matrix, impersonation consent policy, region boundary matrix, customer health signal matrix, and owner signoff.
- Update `apiroutes.md` with every entitlement, access, consent, regional boundary, and customer health route touched or confirmed.

Targeted checks:
- Run focused checks for access reason enforcement, consent expiry, regional denial, entitlement unsupported states, customer health redaction, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support entitlement/access/customer-health controls are route-backed, audited, redacted, and fail closed.
- This batch is removed from `support.md`.

### Support Batch 11 - Problem Management, Major Incident Workflow, And Release/Change Awareness

Goal: freeze Support operating context for recurring issues, incidents, and releases.

Frontend:
- Confirm `/support/problems`, `/support/incidents`, and `/support/releases` show recurring issue detection, root cause, known error records, workaround, permanent fix owner, linked incidents/bugs/cases, trend evidence, incident commander, war room, communications owner, affected tenants/modules, status page/customer updates, timeline, mitigation, postmortem, action items, recent releases, admin changes, feature flags, provider changes, migrations, known regressions, rollback state, and safe next actions.

Backend:
- Confirm problem record lifecycle, known error records, incident lifecycle, war room/comms status, postmortem/action items, release/change awareness, known regression contracts, affected tenant/module mapping, and stable errors.

Middleware/Permissions:
- Problem, major incident, release/change awareness, and status-update routes require support/product/operations/security permission as appropriate, audit, tenant isolation, redaction, customer-notification policy, and stable denied behavior.

Docs:
- Update Support freeze evidence with problem management matrix, major incident matrix, release/change awareness matrix, customer communication policy, and owner signoff.
- Update `apiroutes.md` with every problem, incident, release/change, status page, postmortem, action item, known issue, and known regression route touched or confirmed.

Targeted checks:
- Run focused checks for tenant privacy, incident permissions, postmortem redaction, release/change linkage, known regression blockers, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support problem/incident/release awareness is route-backed, privacy-safe, audited, and documented.
- This batch is removed from `support.md`.

### Support Batch 12 - Engineering/Product Escalation, Safe Workarounds, Knowledge Quality, Satisfaction/QA, Workforce, Billing, And Portal Support

Goal: freeze Support handoffs, workforce quality, customer-facing support, and billing intake.

Frontend:
- Confirm `/support/escalations`, `/support/workarounds`, `/support/quality`, `/support/workforce`, `/support/billing`, and `/support/portal` show engineering/product handoff, reproduction, redacted diagnostics, priority, SLA impact, linked bug/feature, acceptance back, workaround catalog, eligibility, risk, expiration, QA/CSAT, case quality, coaching loop, agent queues, skills, coverage, rota, billing dispute/refund/service credit/SLA credit intake, finance handoff, customer-visible case status, customer-safe comments, portal file uploads, public knowledge base, and safe next actions.

Backend:
- Confirm escalation lifecycle, handoff/acceptance back, workaround apply/remove, workaround expiration, knowledge quality review, QA/CSAT, workforce queues/coverage, billing/refund/credit intake and finance handoff, customer-facing portal case lifecycle, customer-safe comments, portal file uploads, and stable errors.

Middleware/Permissions:
- Escalation, workaround, QA, workforce, billing intake, and portal support routes require support/product/finance/admin permission as appropriate, CSRF for mutations, idempotency where retryable, audit, tenant scope, redaction, file scan state, customer-visible-state safeguards, and stable denied behavior.

Docs:
- Update Support freeze evidence with engineering/product escalation matrix, workaround catalog policy, knowledge quality matrix, QA/CSAT matrix, workforce management matrix, billing/refund/credit intake matrix, customer-facing portal matrix, and owner signoff.
- Update `apiroutes.md` with every escalation, workaround, QA, workforce, billing, finance handoff, portal case, customer comment, portal upload, and public knowledge route touched or confirmed.

Targeted checks:
- Run focused checks for handoff redaction, workaround expiry/removal, QA privacy, workforce visibility, billing handoff audit, portal internal-note leakage, file scan state, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support escalations, workarounds, QA, workforce, billing intake, and portal support are governed, redacted, audited, and documented.
- This batch is removed from `support.md`.

### Support Batch 13 - Processing, Minimization, Evidence Immutability, Time Integrity, Automation, And AI Governance

Goal: freeze Support privacy/trust controls for data processing, evidence, time, and automation.

Frontend:
- Confirm `/support/processing` and `/support/automation` show record-of-processing inventory, data minimization state, immutable/tamper-evident evidence state, supersession history, trusted timestamp state, timezone/effective/expiry fields, automation triggers, AI/automation provenance, confidence, redaction state, human approval state, and safe next actions.

Backend:
- Confirm record-of-processing contracts, data minimization rules, evidence immutability policy, evidence supersession/invalidation, trusted time source, timezone rules, clock drift behavior, automation policy, AI governance, provenance/confidence/human approval contracts, and stable errors.

Middleware/Permissions:
- Processing, minimization, immutable evidence, time/clock, automation, and AI governance routes require support/security/compliance/legal/product permission as appropriate, audit, tenant isolation, redaction, custody where required, approval where required, and stable denied behavior.

Docs:
- Update Support freeze evidence with record-of-processing matrix, data minimization matrix, evidence immutability matrix, time/clock integrity policy, automation governance, AI governance, and owner signoff.
- Update `apiroutes.md` with every processing, minimization, evidence immutability, time/clock, automation, AI governance, and approval route touched or confirmed.

Targeted checks:
- Run focused checks for minimization leakage, evidence immutability, timestamp/expiry behavior, automation approval gates, AI provenance/redaction, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support processing, minimization, immutable evidence, time integrity, automation, and AI governance are controlled, redacted, audited, and documented.
- This batch is removed from `support.md`.

### Support Batch 14 - Communications Archive, Decommissioning, Executive Readiness, And Training Certification

Goal: freeze Support final communications, offboarding, leadership readiness, and agent certification.

Frontend:
- Confirm `/support/communications`, `/support/decommissioning`, `/support/executive-readiness`, and `/support/training` show customer notices, templates, recipients, delivery status, approvals, suppression state, related case/incident, offboarding checklist, evidence retention, support access removal, customer-visible status, final evidence, support launch status, top risks, blockers, owner signoffs, known limitations, support hours/coverage, go/no-go recommendation, agent certifications, expiry, renewal, and safe next actions.

Backend:
- Confirm communications archive contracts, delivery status, delivery failures, decommissioning/offboarding lifecycle, support evidence retention, final evidence, executive readiness summary, versioning, blocker gating, training/certification records, certification expiry/renewal, blocked capability impact, and stable errors.

Middleware/Permissions:
- Communications archive, decommissioning, executive readiness, and training routes require support/admin/security/compliance/product permission as appropriate, audit, tenant isolation, redaction, custody where required, approval where required, and stable denied behavior.

Docs:
- Update Support freeze evidence with communications archive matrix, decommissioning/offboarding checklist, executive readiness summary, training/certification matrix, blocker gating, and owner signoff.
- Update `apiroutes.md` with every communications archive, customer notice, decommissioning, offboarding, executive readiness, training, certification, and signoff route touched or confirmed.

Targeted checks:
- Run focused checks for customer communication redaction, archive custody, offboarding blockers, executive readiness blocker gating, certification expiry/capability blocking, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support communications archive, decommissioning, executive readiness, and training/certification are route-backed, redacted, gated, audited, and owner-approved.
- This batch is removed from `support.md`.

### Support Batch 15 - Taxonomy, Duplicate/Merge, Retention/Purge, Localization, Portal Accessibility, Deliverability, And Abuse Handling

Goal: freeze Support case semantics, customer-facing quality, messaging, and abuse controls.

Frontend:
- Confirm `/support/taxonomy`, `/support/retention`, `/support/localization`, `/support/deliverability`, and `/support/abuse` show case categories/subcategories, blocker/root-cause/product/provider/resolution taxonomy, duplicate/linked/parent-child case state, merge preview, customer-visible merge behavior, retention window, purge blockers, legal hold state, portal visibility after closure, translation/localization state, customer-facing portal accessibility evidence, bounce/suppression/unsubscribe/delivery logs, abuse/spam state, blocked senders, attachment abuse, rate limits, and safe next actions.

Backend:
- Confirm taxonomy contracts, duplicate/link/merge lifecycle, merge audit, retention/purge policy, legal hold blockers, localization/translation contracts, portal accessibility evidence records, outbound deliverability contracts, abuse/spam handling, blocked sender/rate-limit behavior, and stable errors.

Middleware/Permissions:
- Taxonomy, duplicate/merge, retention/purge, localization, deliverability, and abuse routes require support/admin/compliance/security permission as appropriate, CSRF for mutations, idempotency where retryable, audit, tenant isolation, redaction, custody where required, and stable denied behavior.

Docs:
- Update Support freeze evidence with taxonomy matrix, duplicate/merge policy, retention/purge matrix, localization matrix, portal accessibility evidence, deliverability matrix, abuse/spam policy, and owner signoff.
- Update `apiroutes.md` with every taxonomy, duplicate, merge, linked case, retention, purge, localization, accessibility, deliverability, abuse, blocked sender, and rate-limit route touched or confirmed.

Targeted checks:
- Run focused checks for taxonomy coverage, duplicate/merge audit, retention blockers, legal hold blockers, translation redaction, portal accessibility evidence, deliverability redaction, abuse rate limits, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support taxonomy, duplicate/merge, retention/purge, localization, accessibility, deliverability, and abuse controls are route-backed, redacted, audited, and documented.
- This batch is removed from `support.md`.

### Support Batch 16 - Synthetic Monitoring And BI/Data Warehouse Contracts

Goal: freeze Support monitoring and analytics contracts without creating fake production data.

Frontend:
- Confirm `/support/synthetic-monitoring` and `/support/bi` show support portal uptime, case submission check status, safe file upload check status, notification delivery check status, alert owner, SLA impact, incident linkage, support metric schemas, BI freshness, redaction state, retention, owner, and safe next actions.

Backend:
- Confirm synthetic monitor contracts, production-safe synthetic data isolation/exclusion, portal uptime checks, case submission checks where safe, file upload checks where safe, notification checks where safe, alert routing, incident linkage, BI/data warehouse schema, source routes, freshness, tenant boundaries, redaction, retention, backfill behavior, and deprecation policy.

Middleware/Permissions:
- Synthetic monitoring and BI routes require support/admin/observability/report permission as appropriate, audit, tenant isolation, redaction, fake/demo safeguards, row caps where applicable, and stable denied behavior.

Docs:
- Update Support freeze evidence with synthetic monitoring matrix, fake/demo safeguard policy, BI/data warehouse contract, metric owner matrix, redaction/retention policy, and owner signoff.
- Update `apiroutes.md` with every synthetic monitoring, portal check, notification check, BI, data warehouse, reporting, metric, and export route touched or confirmed.

Targeted checks:
- Run focused checks for no production fake cases, synthetic monitor isolation, BI redaction, row caps, tenant isolation, retention, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support synthetic monitoring and BI contracts are production-safe, redacted, route-documented, and owner-approved.
- This batch is removed from `support.md`.

### Support Batch 17 - Support Reporting, Observability, Readiness, And Final Owner Signoff

Goal: close enterprise Support production confidence.

Frontend:
- Confirm `/support/reports` and final Support surfaces show support volume, SLA, escalations, top blockers, recurring defects, provider issues, customer health, support workload, incident trends, correction requests, file quarantine, evidence exports, runbook usage, DB readiness, observability, owner signoff, and safe next actions.

Backend:
- Add or update a SELECT-only Support readiness script.
- Check migration/table presence for cases, notes, attachments, evidence, diagnostics, SLA, escalations, corrections, legal/compliance support, feedback, runbooks, reports, idempotency, audit, custody, exports, role grants, file scan state, and redaction.
- Confirm no unresolved API, lifecycle, audit, redaction, support, database readiness, integration, legal/compliance, security, tenant, or data integrity blockers remain.
- If real observability is required, wire or confirm counters/timers for route health, case lifecycle, SLA breach, diagnostic failures, provider failures, file quarantine, evidence exports, permission denials, redaction decisions, idempotency conflicts, audit write failures, and support diagnostics.

Middleware/Permissions:
- Confirm final permission matrix, support diagnostics, rate limits, CSRF, idempotency, tenant isolation, stable errors, custody, and restricted redaction across all Support modules.

Docs:
- Update Support freeze evidence with final browser evidence, API evidence, DB readiness evidence, observability decision, negative-path evidence, integration evidence, legal/compliance evidence, support evidence, custody evidence, and owner signoffs.
- Update `apiroutes.md` with final Support route impact.
- Record exact commands/results for any explicitly approved compile/runtime checks.

Targeted checks:
- Run Support freeze evidence script if available.
- Run `git diff --check -- support.md apiroutes.md docs`.
- Run any additional explicitly approved targeted checks only.

Completion criteria:
- Support freeze evidence has final status and owner signoffs for support, operations, compliance/security, legal/privacy, database, integration, product, and business owners where required.
- All prior Support cleanup batches are removed.
- This batch is removed from `support.md`.

## Current Release Blockers

- Support route inventory and evidence shell are not yet complete.
- Support UI/UX evidence, responsive behavior, accessibility, and visual smoke are not yet complete.
- Support command center and case management evidence is not yet complete.
- Support diagnostics, tenant lookup, user session support, and blocker explainer evidence are not yet complete.
- Integration support and provider operations evidence is not yet complete.
- Data correction request and legal/compliance support evidence is not yet complete.
- Feedback, bug intake, knowledge base, and runbook evidence is not yet complete.
- Support permission, redaction, audit, chain-of-custody, and secure file evidence is not yet complete.
- SLA, escalation, customer notification, and business continuity evidence is not yet complete.
- Support entitlement/contract coverage, support hours, TAM/CSM ownership, covered/excluded services, paid/trial support, and contract exceptions are not yet complete.
- Support access justification, case-linked access, time-window enforcement, impersonation consent, and regional support boundaries are not yet complete.
- Support customer health signals, escalation risk, repeat-case signals, adoption signals, and billing/plan support context are not yet complete.
- Problem management, known error records, recurring issue detection, workaround linkage, permanent fix owner, and trend evidence are not yet complete.
- Major incident workflow, war room, comms owner, status updates, postmortem, and action item evidence are not yet complete.
- Release/change awareness for recent releases, admin changes, feature flags, provider changes, migrations, and regression risks is not yet complete.
- Engineering/product escalation handoff, acceptance back, linked bug/feature, redacted diagnostics, and SLA-impact evidence are not yet complete.
- Safe workaround catalog, eligibility, risk, expiration, customer notice, approval, audit, and removal evidence are not yet complete.
- Support satisfaction/QA, CSAT, case quality, response quality, closure quality, coaching loop, and QA privacy evidence are not yet complete.
- Support workforce management, agent queues, skills, coverage, handoffs, backup owners, capacity, rota, and escalation load are not yet complete.
- Support billing/refund/credit request intake and finance handoff are not yet complete.
- Customer-facing support portal, customer-visible status/comments, portal uploads, notification preferences, case closure/reopen, and public knowledge base evidence are not yet complete.
- Support record of processing and support data minimization by role/case type are not yet complete.
- Support evidence immutability, tamper-evidence, supersession history, and immutable storage policy are not yet complete.
- Support time/clock integrity for SLA, access windows, consent expiry, evidence, custody, incidents, and scheduled escalations is not yet complete.
- Support automation governance and AI governance, provenance, confidence, human approval, redaction, and audit evidence are not yet complete.
- Support decommissioning/offboarding for tenants, providers, users, service accounts, integrations, portal accounts, runbooks, and entitlements is not yet complete.
- Support executive readiness summary and final go/no-go evidence are not yet complete.
- Support customer communications archive, notices sent, templates, recipients, delivery status, and audit evidence are not yet complete.
- Support training/certification for restricted data, legal/privacy, break-glass, incidents, provider operations, secure files, and portal behavior is not yet complete.
- Support taxonomy, categories/subcategories, blocker types, root causes, product areas, provider labels, and resolution codes are not yet complete.
- Support duplicate/merge policy, linked cases, parent/child cases, merge audit, and customer-visible merge behavior are not yet complete.
- Support case retention/purge detail, retention windows, purge blockers, legal hold interaction, and customer portal visibility after closure are not yet complete.
- Support translation/localization, multilingual customer comments, translated KB articles, timezone/locale display, and localized templates are not yet complete.
- Support customer-facing portal accessibility evidence is not yet complete.
- Support outbound email/SMS deliverability, bounce handling, suppression, unsubscribe, delivery logs, and template approval are not yet complete.
- Support abuse/spam handling, abusive tickets, attachment abuse, blocked senders, rate limits, and security handoff are not yet complete.
- Support synthetic monitoring for portal/case submission/file upload/notification checks is not yet complete.
- Support data warehouse/BI contracts, schema, redaction, retention, ownership, and deprecation policy are not yet complete.
- Support reporting and analytics readiness is not yet complete.
- Support-wide database readiness and backfill evidence are not yet complete.
- Support observability decision is not yet recorded.
- Support, operations, compliance/security, legal/privacy, database, integration, product, and business owner signoffs are not yet recorded.

## Production Freeze Caveats

- No fake/demo support cases, tenants, users, provider events, diagnostic rows, evidence rows, attachments, incidents, files, reports, or runbook records.
- No raw SQL, stack traces, provider payloads, credentials, tokens, cookies, database URLs, signed URLs, storage keys, Stripe secrets, IBM/Docker/deploy/commit/git push text, or debug copy.
- No unrestricted private notes, restricted instructions, compliance documents, security events, audit before/after restricted values, provider diagnostics, tenant secrets, API keys, service account secrets, MFA/passkey secrets, legal/privacy evidence, customer-provided files, or support diagnostics leakage.
- No support route, case action, diagnostic action, evidence export, file download, provider replay, queue replay, correction request, legal hold/purge request, customer notification, impersonation, break-glass, session revoke, workaround, or support remediation without explicit route ownership, permission, audit, redaction, custody where required, and owner evidence.
- No support access without justification where required, no impersonation without approved consent where required, no region-boundary bypass, no internal-only note in customer portal, no unapproved workaround, no engineering handoff with raw restricted data, no billing mutation from Support without Finance-owned route, and no customer-facing support state that leaks internals.
- No undocumented support processing purpose, overexposed support field, mutable final evidence, untrusted timestamp, unapproved automation, ungoverned AI output, incomplete offboarding, executive go/no-go override of blocking evidence, unarchived customer communication, or uncertified restricted support action.
- No ambiguous support taxonomy, unsafe case merge, purge without retention/legal review, untranslated customer-visible regulated copy where required, inaccessible customer support portal, untracked outbound support message, unhandled attachment abuse, synthetic monitor that creates fake production business cases, or BI/reporting feed that bypasses support redaction.
- No hidden support capability leakage to normal customer sessions.
- No broad compile/build/full-suite test unless explicitly requested.
- Real support, operations, compliance/security, legal/privacy, database, integration, product, and business owner signoff is required before production freeze.
