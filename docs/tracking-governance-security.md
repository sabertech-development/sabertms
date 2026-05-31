# Tracking governance and security

This document is the production governance checklist for the Saber TMS Tracking tab. It covers operator, compliance, customer visibility, rollback, retention, privacy, correction, and release controls for real production data only. Demo loads, fake map points, placeholder ETAs, synthetic GPS pings, placeholder customer messages, and fabricated tracking records are not allowed.

STLoads remains the loadboard of record. Saber TMS owns operator workflow, tracking evidence, customer updates, visibility policy, and company-scoped audit trails.

## Route references

Implemented Tracking routes covered by this policy:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/milestones`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `PATCH /api/loadboard/loads/:id/tracking/exceptions/:exception_id`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/suppress`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/tracking/dashboard`

Planned or gated route contracts referenced by this policy:

- `GET /api/loadboard/loads/:id/tracking/map`
- `GET /api/loadboard/loads/tracking/provider-health`
- `GET/POST /api/loadboard/loads/tracking/geofences`
- `GET/PUT /api/loadboard/loads/tracking/customer-visibility-rules`
- `GET/PUT /api/loadboard/loads/tracking/privacy-policy`
- `POST /api/loadboard/loads/:id/tracking/geofence-events`
- `GET /api/loadboard/loads/:id/tracking/audit-export`

All mutation routes require authentication, company scope, CSRF, idempotency, permission enforcement, stale-write protection through `expected_updated_at` where applicable, and route-owned audit evidence before production signoff.

## Owner and risk labels

| Area | Primary owner | Secondary owner | Risk label | Release effect |
| --- | --- | --- | --- | --- |
| Migration rollback | Database owner | Release manager | `tracking.rollback.high` | Blocks production if rollback is untested or irreversible steps are not named. |
| Production readiness | Release manager | Operations owner | `tracking.release.blocker` | Blocks the Tracking tab until all signoffs are complete. |
| Customer visibility | Customer success owner | Compliance owner | `tracking.customer_visibility.high` | Blocks customer updates, exports, and portal exposure when rules are incomplete. |
| Privacy and consent | Compliance owner | Security owner | `tracking.privacy.high` | Blocks precise location, driver contact, and device data exposure when controls are incomplete. |
| Manual overrides | Operations owner | Compliance owner | `tracking.override.medium` | Blocks high-impact override actions without reason, permission, and audit controls. |
| Role matrix | Security owner | Product owner | `tracking.permissions.high` | Blocks production when UI controls and backend permissions do not match. |
| Deletion and retention | Compliance owner | Database owner | `tracking.retention.high` | Blocks destructive cleanup and deletion routes until policy and hold checks are enforced. |
| Disaster recovery | SRE owner | Database owner | `tracking.dr.high` | Blocks readiness if restore evidence is missing. |
| Legal hold | Compliance owner | Legal owner | `tracking.legal_hold.high` | Blocks purge, archive cleanup, destructive correction, and evidence stripping. |
| Map privacy | Security owner | Customer success owner | `tracking.map_privacy.high` | Blocks maps, exports, tooltips, URLs, and portal payloads that can leak precise coordinates. |
| Correction workflow | Operations owner | Compliance owner | `tracking.correction.medium` | Blocks corrections that overwrite history or bypass tenant and permission checks. |
| Notification templates | Customer success owner | Compliance owner | `tracking.notification.medium` | Blocks customer notifications when redaction, template approval, or delivery audit is missing. |
| Customer portal contract | Product owner | Security owner | `tracking.portal_visibility.high` | Blocks customer portal Tracking responses until the visibility contract is implemented and tested. |

## V1 cut line

V1 production scope is the operator console for real company-scoped tracking work:

- Required in v1: tracking list, saved views, filters, sorting, pagination, selected-row hydration, tracking detail, event history, check-call workflow, ETA update, manual location update, milestone update, exception create/update/resolve, carrier update request, GPS retry, customer update logging, export, dashboard counts, audit trail, permission gating, redaction, production smoke tests, rollback plan, retention policy, and readiness signoff.
- V1 blockers: missing company scope, missing permission tests, missing route documentation, missing audit evidence, fake map or ETA data, unresolved destructive migration risk, customer visibility leakage, map privacy leakage, legal hold bypass, deletion without approval, failed restore validation, and unowned production alerts.
- Post-v1 hardening: provider health dashboard, geofence configuration and detection, map route geometry, customer portal route, audit evidence package export, replay/backfill tooling, automated legal hold UI, proof-of-location trust scoring, advanced source conflict resolution, and provider cost controls unless operations explicitly promotes one to v1.
- Scope governance: moving a blocker out of v1 requires release manager, operations owner, compliance owner, and security owner approval recorded in release notes.

Acceptance criteria:

- Every Tracking task is labeled `v1`, `v1 blocker`, `hardening`, or `later`.
- No customer-facing or operator-facing Tracking screen uses demo data.
- V1 signoff includes the exact image, commit, migration set, smoke evidence, restore evidence, and known gaps.

## Migration rollback plan

Tracking migrations must be reversible in production terms. Before deployment, the migration owner must classify every migration as additive, backfill, index-only, constraint-changing, destructive, or irreversible.

Rollback requirements:

- Back up production before applying migrations that touch tracking tables, `load_events`, event payloads, GPS ping storage, check-call evidence, customer update evidence, exception state, notification links, provider settings, geofences, attachments, or audit rows.
- Verify down migrations or rollback scripts in a restored database copy before production deployment.
- For additive tables, columns, and indexes, rollback may disable code paths first and leave unused schema in place until the next reviewed cleanup window.
- For backfills, record the exact row set, source query, batch id, started/finished timestamps, actor, and reconciliation counts.
- For irreversible steps, require explicit written approval, a tested restore plan, and a feature flag or code rollback that keeps old data readable.
- Do not roll back application code across incompatible schema without database owner approval.
- Never remove audit rows, customer update evidence, GPS ping evidence, check-call evidence, or legal-hold evidence as part of emergency rollback.

Migration acceptance criteria:

- Rollback procedure is tested against a production-like restore.
- Migration verification confirms company scope, row counts, indexes, constraints, and tracking route health.
- Irreversible steps are named with owner, risk, mitigation, and signoff.
- Smoke checks cover list, detail, events, check-call, ETA, GPS retry, export, and dashboard routes after deploy and after rollback.

Blockers:

- Missing backup identifier or restore point.
- Migration writes cross-company rows.
- Migration changes evidence without preserving original values.
- Migration requires hard deletion of tracking evidence.
- Rollback cannot restore authenticated tracking reads.

## Production readiness review

Tracking is production ready only when release, operations, compliance, security, database, and customer success signoffs are complete.

Readiness checks:

- Browser route `/tracking` uses real backend data only.
- All implemented API routes are documented and covered by authenticated and unauthenticated smoke tests.
- Tenant isolation rejects cross-company list, detail, event, export, and mutation access.
- Backend permissions match the role/action matrix in this document.
- CSRF, idempotency, stale-write protection, audit evidence, and stable error responses are enforced for mutations.
- Exports, customer updates, portal-bound payloads, logs, URLs, tooltips, and map responses apply redaction rules.
- Observability emits `tracking.route` logs and `saber_tms.tracking.metrics` samples with owner thresholds.
- Rollback, disaster recovery, deletion, retention, legal hold, privacy, and customer visibility policies are signed off.
- The release has no open `tracking.release.blocker` or unaccepted `tracking.privacy.high` risk.

Signoff requirements:

- Release manager: v1 scope, deployment artifact, rollback plan, smoke evidence.
- Operations owner: operator workflows, manual override governance, correction workflow, escalation handling.
- Security owner: permissions, tenant isolation, map privacy, redaction, secret handling.
- Compliance owner: retention, deletion, audit, legal hold, privacy and consent.
- Customer success owner: sharing rules, notification templates, customer portal visibility contract.
- Database owner: migration safety, restore validation, data integrity.

## Customer visibility sharing rules

Customer-visible tracking data is an allowlist. Anything not explicitly allowed must be hidden, approximated, or redacted.

Allowed by default:

- Load reference values already visible to the customer.
- Pickup and delivery appointment windows for that customer load.
- Public milestone states: pickup arrived, pickup departed, delivery arrived, delivery departed, delivered, delayed, exception under review.
- ETA window and ETA confidence label when approved for the customer.
- City/state or geofence-level location when precise location is not approved.
- Customer-safe exception category and customer-safe update note.

Restricted by default:

- Driver phone, driver email, personal device identifiers, provider identifiers, raw GPS payloads, precise latitude/longitude, internal notes, financial data, carrier cost data, internal exception reason, internal escalation owner, audit metadata, other customer references, and STLoads operational credentials.

Customer update and export rules:

- `POST /api/loadboard/loads/:id/tracking/customer-updates` resolves the load customer, loads that customer's visibility rule, and rejects restricted fields before the tracking event is written.
- `GET /api/loadboard/loads/tracking/export` must apply the requester's role, customer policy, archive scope, and map privacy mode.
- Future customer portal responses must use the same policy engine as customer update and export responses.
- Customer-specific contracts may only reduce visibility unless compliance and customer success approve an explicit expansion.

Acceptance criteria:

- Tests prove restricted fields are absent for each customer policy profile.
- Customer updates include template id, policy id, actor, recipient, redaction profile, delivery state, and correlation id in audit evidence.
- Customer portal payloads never include internal exception details or precise coordinates unless policy explicitly allows them.

## Privacy and consent controls

Tracking may include personal data from drivers, contacts, carrier staff, device telemetry, call notes, and customer recipients. Access is role-based and policy-based.

Privacy controls:

- Display driver phone and email only to roles with contact permission and a legitimate operational need.
- Mask driver contact values by default in exports, customer updates, dashboard aggregates, and customer portal payloads.
- Store provider credentials only in approved secret storage; never log credentials or show them in provider health responses.
- Show precise coordinates only to roles and customer policies approved for precise location.
- Do not display personal device identifiers unless required for provider troubleshooting and allowed by security policy.
- Audit sensitive data reads when precise coordinates, driver contact data, raw provider payloads, export data, or customer recipient lists are accessed.
- Audit every privacy policy read as `tracking_privacy_policy_viewed` so access to collection, masking, consent, and retention controls is reviewable by company and correlation id.
- Honor customer, carrier, driver, regulatory, and company consent restrictions before collecting or displaying location data.

Consent blockers:

- Unknown driver consent state for precise GPS tracking.
- Provider payload includes personal data that lacks approved display and retention treatment.
- Map, tooltip, URL, export, notification, or log can leak precise coordinates to restricted users.

## Manual override governance

Manual override actions include ETA changes, location changes, milestone changes, exception state changes, GPS failure suppression, integration retry suppression, and customer-facing correction notes.

Governance rules:

- Require reason code and optional note for every manual override.
- Require `expected_updated_at` and idempotency key on mutation routes.
- Restrict high-impact overrides to supervisor, admin, or compliance-approved roles.
- Preserve original value, corrected value, actor, timestamp, reason code, route, idempotency key, and correlation id.
- Display `manual_override_state=approved`, override scope, actor id, actor email, and reason code in the inspector and event history.
- Report override frequency by user, company, carrier, customer, route, operation, reason code, and affected load.

High-impact overrides:

- Marking delivery complete.
- Changing customer-visible ETA after a late risk alert.
- Suppressing an integration failure.
- Correcting precise coordinates.
- Resolving a customer escalation.
- Changing an exception severity.

## Permission matrix

| Action | Permission | Dispatcher | Tracking specialist | Supervisor | Admin | Customer user | Carrier user |
| --- | --- | --- | --- | --- | --- | --- | --- |
| View tracking list/detail/events | `loads.tracking.read` | Yes | Yes | Yes | Yes | Portal only by contract | Portal only by contract |
| View precise map/location | `loads.tracking.map` | Policy | Policy | Yes | Yes | Policy/approx only | Policy/assigned only |
| View driver contact | `loads.tracking.contact` | Policy | Yes | Yes | Yes | No | Assigned contact only |
| Create check call | `loads.tracking.check_call` | Yes | Yes | Yes | Yes | No | Portal contract only |
| Update ETA | `loads.tracking.eta` | Yes | Yes | Yes | Yes | No | Portal contract only |
| Update location | `loads.tracking.location` | Limited/manual | Yes | Yes | Yes | No | Portal contract only |
| Mark milestones | `loads.tracking.milestone` | Limited | Yes | Yes | Yes | No | Portal contract only |
| Create/update exceptions | `loads.tracking.exception` | Limited | Yes | Yes | Yes | No | Portal contract only |
| Resolve exceptions | `loads.tracking.exception` | Limited | Yes | Yes | Yes | No | No unless contracted |
| Request carrier update | `loads.tracking` | Yes | Yes | Yes | Yes | No | No |
| Send customer update | `loads.tracking.customer_update` | Limited | Yes | Yes | Yes | No | No |
| Retry GPS/provider failure | `loads.tracking.retry` | No | Yes | Yes | Yes | No | No |
| Suppress integration failure | `loads.tracking.retry` plus supervisor policy | No | No | Yes | Yes | No | No |
| Export tracking data | `loads.tracking.export` | Limited/redacted | Yes/redacted | Yes | Yes | Portal export only | No |
| Manage provider settings | `loads.tracking.admin` | No | No | Limited | Yes | No | No |
| Manage geofences | `loads.tracking.admin` | No | No | Limited | Yes | No | No |
| Manage legal hold | `loads.tracking.legal_hold` | No | No | No | Limited | No | No |
| Perform destructive retention cleanup | compliance job approval | No | No | No | No direct route | No | No |

Acceptance criteria:

- UI controls are hidden or disabled when the backend would reject the action.
- Backend permission tests cover every role/action pair.
- Legacy compatibility permissions are documented and cannot grant customer-visible or destructive actions by accident.

## Role matrix documentation

The role matrix must be stored in production documentation, reviewed before each release that changes Tracking actions, and referenced by QA scripts. Any new Tracking route must declare the role, permission, audit operation, redaction profile, and customer visibility effect before implementation.

Blockers:

- A route has no permission mapping.
- A UI action can be displayed to a user who lacks the backend permission.
- A backend permission grants export, precise location, legal hold, or destructive cleanup without explicit review.

## Deletion policy

Tracking is evidence-first and non-destructive. Normal operator workflows must correct, cancel, suppress, archive, or supersede bad data instead of hard-deleting it.

Policy:

- No normal operator route may hard-delete tracking events, GPS pings, check calls, exceptions, customer updates, exports, attachments, provider settings, geofences, or audit rows.
- Hard deletion, if ever supported, must be a compliance-approved administrative workflow outside normal request handling.
- Legal hold, regulatory hold, open claim, customer dispute, carrier dispute, billing dispute, insurance review, security investigation, document issue, and unresolved STLoads reconciliation block deletion and destructive cleanup.
- Deletion decisions require actor, approver, reason, legal basis, affected records, dry-run result, batch id, timestamp, and post-run audit evidence.

Acceptance criteria:

- There is no implemented `DELETE /api/loadboard/loads/:id/tracking` normal operator route.
- Retention cleanup jobs prove company scope, terminal state, expired window, no hold, and audit write success.
- Suppression hides noisy integration failures without removing original failure evidence.

## Retention and non-destructive evidence policy

Retention follows `docs/tracking-retention-policy.md` and this stricter governance rule: tracking evidence remains available for audits, disputes, claims, and customer-visible proof until retention has expired and no hold applies.

Evidence that must be retained:

- Tracking state transitions.
- GPS pings and provider metadata.
- Check calls and contact outcomes.
- ETA changes and source/confidence data.
- Manual overrides and corrections.
- Exceptions and resolution notes.
- Customer update templates, recipients, delivery state, redaction profile, and message evidence.
- Export metadata and filters.
- Provider retry/suppression evidence.
- Legal hold state.
- Access and mutation audit rows.

Non-destructive correction is required when data is wrong. The system must preserve original and corrected facts and show both in audit history to authorized users.

## Disaster recovery validation

Disaster recovery validation must prove Tracking can be restored from backups without losing company scope, audit evidence, or customer visibility controls.

Validation scope:

- Tracking list, detail, event history, dashboard counts, and exports.
- GPS pings, check calls, customer updates, exceptions, provider settings, geofences, attachments, and audit logs.
- Permission and redaction behavior after restore.
- Legal hold, retention, archive scope, and correction evidence.
- Code Engine rollback target, image digest, environment configuration, secret references, and database restore point.

Targets:

- Recovery point objective: last successful database backup or stricter company requirement.
- Recovery time objective: documented by SRE before production signoff and validated in a restore exercise.

Acceptance criteria:

- Restore validation runs before production readiness signoff.
- Restored routes return company-scoped data only.
- Customer updates and exports remain redacted after restore.
- Restore evidence includes backup id, restore timestamp, validation environment, commands, route checks, gaps, owners, and signoff.

## Legal hold support

Legal hold prevents deletion, retention purge, destructive archive cleanup, coordinate aggregation, data anonymization, attachment removal, evidence stripping, and destructive correction for affected tracking records.

Hold triggers:

- Litigation, subpoena, audit, claim, insurance review, customer dispute, carrier dispute, billing dispute, security investigation, compliance review, document issue, or unresolved STLoads reconciliation.

Rules:

- Hold state is visible only to authorized compliance, legal, security, admin, and approved supervisor roles.
- Hold creation, update, release, and failed cleanup attempts require audit evidence.
- Holds must apply across Tracking events, GPS pings, customer updates, check calls, exceptions, exports, attachments, and related audit rows.
- Customer and carrier users must never receive internal legal hold details.

Acceptance criteria:

- Retention and deletion tests prove held records cannot be purged.
- Correction tests prove held records cannot be destructively rewritten.
- Export and portal tests prove hold details are redacted from unauthorized users.

## Map privacy mode

Map privacy mode controls location precision consistently across map, table, inspector, exports, customer updates, logs, URLs, and customer portal payloads.

Privacy modes:

- `precise`: exact permitted coordinates and timestamp for authorized internal users.
- `approximate`: city/state, lane segment, geofence label, or rounded coordinate precision for restricted users.
- `hidden`: no map point, no coordinate, and no location tooltip when policy forbids location display.

Rules:

- The planned `GET /api/loadboard/loads/:id/tracking/map` route must accept or derive a privacy mode and return only permitted precision.
- Current UI must not invent map points while the map route is planned.
- Tooltips, browser URLs, data attributes, logs, CSV exports, and notification payloads must not contain precise coordinates for restricted users.
- Customer portal responses default to `approximate` or `hidden` unless the customer contract allows precise location.

Acceptance criteria:

- Rendering tests prove restricted users cannot see exact coordinates.
- API tests prove precise fields are omitted, not merely hidden by CSS.
- Export and customer update tests prove coordinate redaction is applied before delivery.

## Correction workflow

Corrections fix bad tracking data without deleting or overwriting history.

Correction requirements:

- Authorized user only.
- Reason code required.
- Original value, corrected value, actor, timestamp, route, source, load id, company id, idempotency key, and correlation id preserved.
- Customer-visible corrections must use approved notification templates and redaction rules.
- Corrections cannot bypass tenant isolation, role permissions, legal hold, or retention restrictions.
- Inspector and event history must show correction state to authorized internal users.

Acceptance criteria:

- Bad GPS point, wrong ETA, wrong milestone, wrong exception, and wrong customer update correction paths are tested.
- Customer-facing corrections are logged as new events and do not erase the original customer update evidence.
- Concurrent corrections use stale-write protection and return stable conflict responses.

## Customer notification templates

Customer notification templates must be approved before production use. Free-form customer messages are restricted to approved roles and still pass through redaction.

Approved template categories:

- Late risk.
- ETA change.
- Delivered.
- Missed appointment.
- Exception update.
- Tracking restored.
- Carrier update requested.
- Manual correction issued.

Template requirements:

- Template id, version, owner, approved language, allowed variables, redaction profile, customer policy compatibility, channel, and delivery audit mapping.
- Variables must come from company-scoped backend data only.
- Restricted fields must be redacted before template rendering when possible and again before delivery.
- Delivery failures must be auditable and retryable without duplicating customer messages.

Acceptance criteria:

- `POST /api/loadboard/loads/:id/tracking/customer-updates` records template id/version, actor, recipients, policy id, redaction profile, delivery state, idempotency key, and correlation id.
- Customer-specific template rules are tested.
- Restricted fields are absent from rendered messages and delivery logs.

## Customer portal visibility contract

The customer portal contract is not implied by internal Tracking routes. Portal visibility must be explicitly implemented, documented, and tested before any customer can access Tracking payloads.

Portal contract rules:

- Customer user can access only loads assigned to that customer and company relationship.
- Portal payloads use customer visibility sharing rules, map privacy mode, notification template redaction, and retention/hold restrictions.
- Portal responses expose customer-safe status, ETA window, public milestones, customer-safe exceptions, and approved approximate location only.
- Portal responses must not expose internal notes, audit rows, driver contact, provider identifiers, raw coordinates unless explicitly contracted, financial fields, other customers, internal escalation owners, legal hold details, or raw STLoads state.
- Portal exports require a portal-specific redaction profile and separate audit operation.

Acceptance criteria:

- Cross-customer access fails.
- Portal payload schema is documented before implementation.
- Portal tests cover precise location denial, driver contact denial, internal exception denial, and archived/held record behavior.

## Redaction rules

Redaction must happen in backend responses, not only in the browser.

| Data class | Internal authorized | Internal restricted | Customer/portal | Export default | Logs |
| --- | --- | --- | --- | --- | --- |
| Driver phone/email | Visible by permission | Masked | Hidden unless contracted | Masked/hidden | Redacted |
| Precise latitude/longitude | Visible by permission | Approximate/hidden | Approximate/hidden unless contracted | Approximate/hidden | Redacted |
| Raw provider payload | Admin troubleshooting only | Hidden | Hidden | Hidden | Redacted |
| Internal exception note | Visible by permission | Hidden | Hidden | Hidden | Redacted |
| Customer-safe exception text | Visible | Visible | Visible by policy | Visible by policy | Sanitized |
| Financial/carrier cost data | Separate finance permission | Hidden | Hidden | Hidden | Redacted |
| Legal hold state | Compliance/legal/admin only | Hidden | Hidden | Hidden | Redacted |
| Audit actor metadata | Authorized audit roles | Hidden | Hidden | Metadata only when approved | Sanitized |
| Template rendered body | Authorized customer update roles | Masked by policy | Delivered content only | Audit metadata, not bulk body | Sanitized |

Blockers:

- Redaction is applied only in frontend code.
- Restricted fields are present in JSON, CSV, tooltips, URLs, logs, or customer messages.
- Redaction profile is not recorded in customer update or export audit evidence.

## Audit requirements

Every Tracking read or mutation with sensitive operational effect must be attributable. Mutation audit is mandatory; sensitive read audit is required for exports, precise map access, raw provider troubleshooting, legal hold access, and customer recipient access.

Minimum audit fields:

- Actor user id and role.
- Company id.
- Route and operation.
- Load id and related tracking event id.
- Customer, carrier, provider, exception, failure, or template id when applicable.
- Before and after values for mutations and corrections.
- Reason code and note when required.
- Permission evaluated.
- Redaction profile and customer policy id when customer-visible or exported.
- Idempotency key for mutations.
- Correlation id.
- Result, stable error code, and timestamp.

Audit blockers:

- Audit write failure on mutation.
- Missing company id or actor.
- Missing before/after value for correction or override.
- Customer update sent without template, policy, recipient, delivery, and redaction evidence.

## Role/action permissions

Implementation must keep route permission names stable:

- Read: `loads.tracking.read`.
- Contact: `loads.tracking.contact`.
- Generic tracking mutation or carrier update request: `loads.tracking`.
- Check call: `loads.tracking.check_call`.
- ETA: `loads.tracking.eta`.
- Location and GPS refresh: `loads.tracking.location`.
- Milestone: `loads.tracking.milestone`.
- Exception create/update/resolve: `loads.tracking.exception`.
- GPS or integration retry/suppress: `loads.tracking.retry`.
- Customer update: `loads.tracking.customer_update`.
- Export: `loads.tracking.export`.
- Map: `loads.tracking.map`.
- Admin/provider/geofence: `loads.tracking.admin`.
- Legal hold: `loads.tracking.legal_hold`.

Acceptance criteria:

- Each implemented route has a permission assertion in route-contract tests.
- Each action has a negative test for unauthorized role, cross-company load, stale write, missing CSRF, missing idempotency key, and invalid payload.
- Admin compatibility cannot bypass legal hold, customer visibility, or export redaction.

## Blockers summary

Production readiness is blocked by any of the following:

- Demo data, fake locations, fake ETAs, placeholder rows, or fabricated customer messages.
- Missing route documentation for implemented Tracking routes.
- Missing tenant isolation on reads, exports, mutations, or planned portal routes.
- Missing permission test for a role/action pair.
- Missing audit evidence for a mutation, export, customer update, correction, override, legal hold change, or destructive cleanup.
- Redaction leak in JSON, CSV, map, tooltip, URL, log, notification, or portal payload.
- Untested migration rollback or unnamed irreversible migration step.
- Restore validation gaps for tracking records, GPS pings, check calls, customer updates, exceptions, provider settings, geofences, attachments, or audit rows.
- Legal hold bypass.
- Hard deletion through normal operator workflow.
- Customer portal visibility contract not documented before customer exposure.

## Final production signoff checklist

Before declaring Tracking production ready:

- Release manager signs v1 cut line, deploy artifact, rollback evidence, and smoke evidence.
- Operations signs operator workflow, correction workflow, manual override governance, and acceptance script results.
- Security signs permissions, tenant isolation, map privacy, redaction, and secret handling.
- Compliance signs privacy, consent, deletion, retention, legal hold, audit, and customer notification templates.
- Customer success signs customer visibility rules, template language, and portal visibility contract.
- Database owner signs migration rollback, irreversible step review, backup id, restore validation, and data integrity checks.
- SRE signs monitoring, alert ownership, RTO/RPO evidence, and disaster recovery validation.

Tracking is not complete until signoff evidence is linked in release documentation with date, actor, environment, commit, image digest, migration set, smoke test output, restore validation output, accepted risks, and open post-v1 hardening items.
