# Tracking Operator Readiness

Tracking operator readiness is the production contract for the Tracking tab UI, operator workflows, route coverage, test coverage, monitoring, blockers, and business acceptance.

STLoads remains the loadboard of record. Saber TMS Tracking owns the operator console, tracking evidence, exception triage, customer communication evidence, and company-scoped audit trail. This document is production readiness coverage for `/tracking`; it must not rely on demo rows, placeholder locations, fake contacts, generated customer messages, or fabricated GPS points.

## Production Route References

Browser route:

- `/tracking`

Required reads:

- `GET /api/auth/session`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/tracking/dashboard`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/preferences`

Required writes:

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
- `PUT /api/loadboard/loads/preferences`

Mutation requirements: authenticated session, non-empty company scope, route permission, `x-sabertms-csrf: loads.v1` for browser-origin Tracking mutations, `idempotency-key`, `expected_updated_at`, stable validation errors, and route-owned audit evidence. Existing route docs also reference `loads.v1`; release must standardize browser Tracking mutations on `loads.v1` before production signoff.

## V1 Operator Console

The v1 Tracking console is a dense operator workspace, not a marketing or demo page. It must show active tracking work first, preserve filters in the URL, support saved views and user preferences, keep the selected row and inspector visible during refresh, and expose action links only when permissions allow them.

UI acceptance criteria:

- The first screen shows the Tracking command bar, saved views, active operations table, and right inspector shell without placeholder tracking rows.
- Built-in views include Active Tracking, Needs Update, Late Pickup Risk, Late Delivery Risk, No GPS, Check Call Due, In Transit, Delivered Today, Customer Escalations, and STLoads Visibility Issues.
- Filters cover load search, status, date range, customer, carrier, driver, owner, mode, pickup window, delivery window, last update age, ETA risk, GPS status, exception, temperature state, STLoads visibility, sort, row limit, cursor, and selected id.
- Empty, loading, no-results, permission, partial failure, stale conflict, and dependency-degraded states are separate table states and never create fake rows.
- Permission-restricted fields show operator-safe restricted text; precise location, contact details, customer notes, documents, sensitive audit, and admin actions remain hidden without permission.
- User preferences restore selected view, custom views, filters, column visibility, density, map collapse, selected row, and inspector width; reset returns to production defaults.

## Active Tracking Operations Table

The active table is the operator queue. Rows must be company scoped and backed by live loadboard/tracking data only.

Required row fields:

- load number, status, customer, origin, destination, pickup window, delivery window, carrier, driver or dispatch contact, owner, tracking state, exception state, current location, location freshness, GPS status, ETA, ETA confidence, route progress, carrier response, customer update state, STLoads state, closeout state, and last updated timestamp.

UI acceptance criteria:

- Rows sort by updated time, pickup time, delivery time, next check call, ETA, ETA confidence, exception, customer, carrier, owner, GPS status, and STLoads state where supported.
- Late, stale, missing GPS, open exception, customer escalation, failed STLoads visibility, and closeout-blocked rows are visually scannable without relying only on color.
- Horizontal scroll remains stable on narrow viewports; row selection does not reset filters or cursor.
- Data freshness is shown for the list and selected load; stale or delayed data is explicit and does not silently overwrite newer operator work.

## Exception-First Tracking Views

Tracking readiness requires operators to work exceptions before normal updates.

Required exception views:

- stale tracking
- check call due
- late pickup risk
- late delivery risk
- no GPS
- route deviation
- temperature exception
- driver unreachable
- carrier non-responsive
- customer escalation
- STLoads visibility issue
- detention or appointment risk
- closeout blocked

UI acceptance criteria:

- Each exception view has a deterministic backend filter or documented derivation.
- Bulk exception review can select multiple company-scoped rows, apply a common owner or queue, create follow-up tasks, suppress duplicate retry noise, or export an audit package without resolving exceptions blindly.
- Exception resolution requires reason, actor, timestamp, source evidence, and no unresolved blocker on the same load.
- Duplicate active escalations for the same exception key are blocked.

## Right Inspector

The right inspector is the source of truth for acting on one selected tracking record.

Required inspector sections:

- summary and restricted fields
- appointments and stop timeline
- route progress, milestones, current location, GPS pings, and geofence state
- ETA history and confidence explanation
- documents, POD requirement, related tasks, claims, disputes, billing handoff, and closeout readiness
- check calls, carrier update requests, customer updates, customer escalations, and notification failures
- STLoads visibility issues, integration failures, audit events, and shift handoffs
- data quality issues and production blockers for the selected load
- permitted action links for milestone, ETA, GPS retry, check call, exception, customer update, task creation, and export

UI acceptance criteria:

- Selecting a row hydrates `GET /api/loadboard/loads/:id/tracking` and `GET /api/loadboard/loads/:id/tracking/events`.
- The inspector keeps prior context visible during scoped refresh or partial dependency failure.
- Disabled actions include the plain reason, such as missing permission, stale data, unresolved blocker, do-not-contact, legal hold, or dependency unavailable.

## Core Tracking Operator Actions

Production actions must be auditable and idempotent:

- enter check call and contact result
- request carrier update
- update ETA and ETA reason
- update current location and source
- retry GPS refresh or integration failure
- record pickup arrival, pickup departure, in-transit, delivery arrival, delivery departure, and closeout milestones
- create, escalate, suppress, update, and resolve tracking exceptions
- send or log customer update
- create tracking task
- link document, claim, dispute, or billing handoff evidence
- export tracking audit package

Acceptance criteria:

- Every mutation validates company ownership before write work.
- Every mutation writes audit evidence with actor, company, route, operation, load id, changed fields, idempotency key, expected timestamp, correlation id, and result.
- Stale writes return HTTP 409 `load_updated_by_another_user` with `current_updated_at` and `refresh_route`.
- Route-owned validation errors are stable and operator-safe.

## Appointment-Aware ETA And Risk

ETA risk must be appointment aware, not just distance based.

Acceptance criteria:

- Pickup and delivery appointment windows, appointment timezone, facility rule, current location age, ETA, ETA confidence, route progress, carrier response, weather/provider state where available, and manual override state are visible in the inspector.
- Late pickup risk is raised before pickup if ETA, missing location, failed check call, or carrier non-response threatens the pickup window.
- Late delivery risk is raised before delivery if ETA, route progress, stale location, missed stop, appointment risk, weather/provider state, or carrier non-response threatens the delivery window.
- ETA confidence explains the reasons operators can trust or distrust the ETA, including stale GPS, manual override, low-confidence source, missing check call, or appointment-window mismatch.
- Customer-visible ETA is separate from internal ETA and cannot expose restricted location, contact, or provider details.

## Tracking Source Visibility

Operators must know where each tracking fact came from.

Required source labels:

- GPS provider
- carrier portal
- STLoads visibility
- carrier dispatch
- driver check call
- customer portal
- EDI or API
- manual operator entry
- supervisor override
- generated system rule

Acceptance criteria:

- Location, ETA, milestone, exception, customer update, and closeout rows show source and timestamp.
- Low-confidence, stale, missing, suppressed, or provider-unavailable source states are explicit.
- Source labels are included in export evidence and audit events.

## Geofence And Milestone Tracking

Milestone tracking must enforce route order and stop context.

Acceptance criteria:

- Milestones support pickup arrival, pickup departure, in transit, delivery arrival, delivery departure, and closeout.
- Invalid sequence, impossible timestamp, unknown milestone, or event before prior milestone returns a stable validation error.
- Geofence arrival and departure can propose a milestone, but an operator or trusted integration must leave audit evidence before the load state changes.
- Route deviation uses current coordinates, source confidence, expected route points, and a configured mileage threshold; low confidence cannot silently create a route deviation exception.

## Customer Communication Workflow

Customer communication is a controlled workflow, not free-form broadcasting.

Acceptance criteria:

- Customer updates require recipient, channel, message summary or approved template, customer-visible ETA when relevant, delivery state, redaction pass, idempotency key, and audit evidence.
- Customer-specific update cadence, business hours, holidays, timezone, template requirements, and escalation contacts are enforced before send.
- Failed customer updates create notification failure evidence and remain retryable or suppressible with reason.
- Internal notes, raw provider payloads, precise coordinates, driver private contact data, and non-customer-visible ETA reasoning are redacted from customer-visible content.

## Production API Coverage

Production API coverage is complete only when list, detail, events, dashboard, export, all mutation routes, preferences, unauthenticated denial, permission denial, validation failures, idempotency, CSRF, expected timestamp conflicts, rate limits, audit write failures, and company isolation are covered by tests or documented smoke evidence.

Smoke criteria:

- Authenticated `/tracking` opens and calls `GET /api/auth/session`.
- Authenticated reads return only current-company rows and include `contract_version: tracking.v1` where required.
- Unauthenticated reads and writes return `authentication_required`.
- Core actions for check call, ETA update, exception resolution, and GPS retry require CSRF and idempotency headers.
- Export returns CSV or JSON evidence without restricted fields, stack traces, secrets, demo rows, or cross-company rows.

## Claims, Disputes, And Billing Linkage

Tracking evidence must connect to downstream financial and service workflows.

Acceptance criteria:

- Claims and disputes can link tracking events, documents, GPS evidence, check calls, customer updates, and exception resolution evidence.
- Open claim, customer dispute, carrier dispute, billing dispute, legal hold, insurance review, document issue, security investigation, or unresolved STLoads reconciliation blocks destructive cleanup and may block closeout.
- Billing handoff shows detention, layover, lumper, accessorial proof, POD state, appointment miss reason, carrier/customer dispute state, and owner.
- Billing handoff cannot complete while required tracking evidence, POD, dispute disposition, or customer update evidence is missing.

## Facility Appointment Rules

Facilities can drive risk and SLA behavior.

Acceptance criteria:

- Facility profile rules include appointment required, timezone, check-in grace, free dwell minutes, detention grace, after-hours contact, appointment desk contact, holiday calendar, geofence radius, late arrival rule, and do-not-contact constraints.
- Appointment risk and detention timers use facility-local time.
- Facility rules are visible in the inspector and export package when they affect ETA, detention, missed appointment, or closeout.

## Carrier Tracking Score Impact

Carrier tracking behavior must feed carrier performance without hidden penalties.

Acceptance criteria:

- Carrier tracking score impact records late/missing updates, no GPS, failed GPS setup, driver unreachable, carrier non-responsive, false ETA, late appointment recovery, and successful proactive updates.
- Score-impact events link to the load, carrier, exception, source evidence, and resolution.
- Operators see when an action affects carrier tracking responsiveness before submission.
- Supervisor override can suppress a score event with reason and audit evidence.

## Escalation Ladder

Escalation must be explicit and time-bound.

Default ladder:

- Level 1: assigned tracking operator
- Level 2: shift lead or coverage queue
- Level 3: operations supervisor
- Level 4: customer success owner for customer-facing risk
- Level 5: carrier manager for carrier non-response
- Level 6: executive or incident owner for severe service failure, legal hold, security, or major customer exposure

Acceptance criteria:

- Escalation level, owner, reason, due time, related exception, customer visibility, and notification status are visible.
- Duplicate escalations for the same unresolved exception are blocked.
- Supervisor override queue captures overrides, suppressions, priority changes, and after-hours decisions.

## Internal Vs Customer-Visible Notes

Notes must be classified at creation.

Acceptance criteria:

- Internal note, customer-visible note, carrier-visible note, billing note, claim/dispute note, and audit-only note are distinct classifications.
- Customer-visible notes require redaction and approved recipients before send.
- Internal notes never appear in customer update exports or customer-facing content.
- Sensitive contact, precise location, rate, claim strategy, legal, security, or provider diagnostic data remains internal unless explicitly approved by role.

## Reason-Code Library

Reason codes must be stable enough for analytics and audit.

Required families:

- stale_tracking
- missing_gps
- gps_provider_unavailable
- late_pickup_risk
- late_delivery_risk
- appointment_missed
- appointment_rescheduled
- route_deviation
- detention_risk
- temperature_exception
- driver_unreachable
- carrier_non_responsive
- customer_escalation
- customer_update_failed
- stloads_visibility_issue
- document_missing
- pod_missing
- claim_or_dispute_hold
- billing_handoff_blocked
- supervisor_override
- do_not_contact
- hold
- data_correction

Acceptance criteria:

- Every exception, resolution, suppression, override, customer update failure, closeout block, and bulk action requires a reason code plus optional note.
- Deprecated reason codes remain readable in history and exports.

## SLA Timers

SLA timers must reflect customer, carrier, facility, and operational calendars.

Required timers:

- next check call due
- carrier update due
- customer update due
- pickup appointment risk
- delivery appointment risk
- stale tracking age
- GPS retry backoff
- customer notification retry
- exception escalation due
- detention/free-time timer
- closeout due
- shift handoff due

Acceptance criteria:

- Timers show due, due soon, overdue, paused, blocked, and satisfied states.
- Paused timers explain the blocker, such as hold, do-not-contact, provider outage, appointment reschedule pending, or supervisor review.
- SLA state appears in list rows, inspector, dashboard, export, and monitoring metrics.

## Shift Handoff Board

Shift handoff must keep tracking work from disappearing between operators.

Acceptance criteria:

- Handoff board shows open exceptions, overdue timers, customer escalations, failed notifications, appointment risks, closeout blockers, unresolved GPS/provider issues, and loads assigned to operators ending shift.
- Each handoff has outgoing owner, incoming owner or queue, priority, due time, summary, next action, customer visibility, and audit timestamp.
- Handoff completion requires the incoming owner or supervisor to acknowledge active blockers.

## Closeout Validation

Closeout must prove operational completion.

Acceptance criteria:

- Closeout is blocked until delivery milestone is complete, POD requirement is satisfied or waived by role, customer update state is satisfied, open tracking exceptions are resolved or approved, related required tasks are closed, and billing handoff requirements are complete.
- Closeout action records reason, actor, source evidence, documents, customer update state, billing handoff state, and audit event.
- Closeout failure tells the operator exactly which blocker remains.

## Notification Failure Handling

Notification failure handling must prevent retry storms and silent customer exposure.

Acceptance criteria:

- Failed customer updates, carrier update requests, provider callbacks, webhook deliveries, and integration retries show failure reason, attempt count, last attempted time, next retry time, owner, and suppression state.
- Retry requires permission, idempotency key, and current expected timestamp.
- Suppression requires reason code and preserves evidence.
- Broad resend is blocked until recipients, templates, redaction, and endpoint health are verified.

## Data Freshness Banner

The Tracking console must display freshness state for the list and selected load.

Required states:

- current
- stale
- delayed
- out of sync
- failed
- unknown
- provider unavailable

Acceptance criteria:

- Freshness banner explains the affected dependency and last successful update.
- Provider outage does not hide manually usable workflows.
- STLoads visibility drift is labeled separately from Saber tracking data freshness.

## Audit Export Package

Audit export is an operations and compliance artifact.

Acceptance criteria:

- Export supports filtered list, selected load, selected exception set, claim/dispute package, billing handoff package, and customer escalation package.
- Export includes route contract version, company, actor, filters, selected ids, timestamp, load summary, tracking events, milestones, source labels, check calls, customer updates, notification failures, exceptions, resolutions, handoffs, closeout state, linked documents, claims/disputes, billing handoff, and audit rows.
- Export excludes secrets, raw credentials, private notes outside requested scope, restricted contact/location fields without permission, stack traces, and demo data.
- Export action writes audit evidence and enforces row caps.

## Operator SOP Documentation

SOP readiness requires written, role-specific procedures.

The production SOP artifact is `docs/tracking-operator-sops.md`.

Required SOPs:

- start-of-shift queue review
- active tracking table use
- exception-first triage
- ETA update and confidence review
- check call entry
- GPS/provider outage fallback
- customer update send/log workflow
- carrier update request workflow
- appointment risk and detention workflow
- geofence/milestone correction workflow
- claims/disputes evidence package
- billing handoff
- closeout validation
- shift handoff
- supervisor override
- audit export
- incident escalation

Acceptance criteria:

- SOPs use production route names, plain operator language, role permissions, evidence requirements, and blockers.
- SOPs state that demo data and fabricated tracking events are prohibited.

## Ownership Rules

Every active tracking record must have one accountable owner or queue.

Acceptance criteria:

- Owner can be operator, shift queue, customer success queue, carrier manager queue, billing queue, supervisor queue, or system review queue.
- Ownership changes require reason, actor, timestamp, and audit evidence.
- Unassigned active exceptions, overdue timers, failed notifications, and closeout blockers are production blockers.

## Customer And Carrier Specific Requirements

Customer-specific tracking requirements and carrier-specific tracking requirements must be first-class production rules, not notes hidden in comments.

Tracking rules can vary by account and carrier, but must stay visible.

Acceptance criteria:

- Customer-specific rules cover update cadence, required milestones, customer-visible ETA format, appointment tolerance, escalation contacts, communication channel, holiday calendar, redaction requirements, and reporting package.
- Carrier-specific rules cover GPS enrollment, preferred tracking channel, dispatch contact, after-hours contact, tracking score impact, escalation path, do-not-contact contacts, and compliance hold behavior.
- Rule conflicts surface before an operator sends a customer update, contacts a blocked party, closes an exception, or closes out a load.

## Hold And Do-Not-Contact Controls

Hold and do-not-contact controls prevent unsafe outreach and data mutation.

Acceptance criteria:

- Load hold, customer hold, carrier hold, legal hold, billing hold, claim/dispute hold, and security hold are distinct states.
- Do-not-contact at customer, carrier, facility, and contact level blocks outbound communication and prompts the approved alternate path.
- Hold state can pause SLA timers but must show the paused reason and owner.
- Override requires supervisor permission, reason code, audit event, and customer-visible impact review.

## Supervisor Override Queue

Supervisor override is a controlled queue, not a hidden bypass.

Acceptance criteria:

- Queue includes closeout waivers, POD waivers, do-not-contact override requests, exception suppression, carrier score suppression, customer update redaction override, appointment rule override, billing handoff waiver, and stale conflict intervention.
- Each item shows requester, reason, affected load, customer/carrier impact, evidence, approval state, approver, timestamp, and expiration.
- Denied overrides preserve reason and keep the original blocker active.

## Historical Analytics

Historical analytics must use retained production data and reason codes.

Required analytics:

- stale tracking rate
- no GPS rate
- check-call adherence
- carrier response time
- customer update SLA adherence
- late pickup risk rate
- late delivery risk rate
- appointment miss recovery
- exception volume by reason
- exception resolution time
- notification failure rate
- closeout blocker rate
- carrier tracking score trend
- customer-specific tracking compliance
- operator queue throughput
- shift handoff aging
- claims/disputes tracking evidence correlation
- billing handoff completion time

Acceptance criteria:

- Analytics exclude demo rows and respect retention, legal hold, company scope, and redaction.
- Dashboard metrics link back to auditable route evidence or retained aggregate evidence.

## Performance Targets

Production targets:

- Tracking list p95 under 700 ms for default active view with limit 50.
- Tracking list p95 under 1200 ms for filtered exception views.
- Selected tracking detail p95 under 600 ms.
- Tracking events p95 under 700 ms for first page.
- Dashboard p95 under 1000 ms.
- Export starts within 2 seconds and completes within approved row cap or returns a clear cap error.
- Mutations p95 under 800 ms excluding third-party provider wait; provider retries must record queued/degraded state rather than blocking the operator console.
- UI first usable `/tracking` view under 3 seconds on supported production browser and network.
- No query may drop company predicates; broad filters must page, cap, or reject safely.

## Operator Acceptance Script

1. Sign in as a production Tracking operator with `loads.tracking.read`.
2. Open `/tracking`; verify no demo rows and no cross-company rows are visible.
3. Open each built-in saved view and confirm filters, counts, and URL state update without losing table layout.
4. Search by a real load number, customer, carrier, and location; clear filters one at a time.
5. Select an active row and verify the right inspector hydrates summary, stops, ETA confidence, source labels, tasks, documents, audit events, and action permissions.
6. Enter a check call on a real test-approved production load; verify idempotency, audit event, table refresh, and event history.
7. Update ETA with a reason; verify ETA confidence explanation and customer-visible ETA separation.
8. Resolve or escalate a real open exception using the approved reason code; verify duplicate escalation is blocked.
9. Send or log a customer update only to an approved recipient; verify redaction, notification state, and audit evidence.
10. Retry a GPS or integration failure only where the provider state allows it; verify retry evidence and no retry storm.
11. Validate closeout blockers on a delivered load; confirm POD/customer update/task/billing blockers are explicit.
12. Export a selected audit package; verify contract version, filters, selected ids, audit evidence, and restricted-field exclusion.
13. Confirm shift handoff shows unresolved blockers and can be acknowledged by an incoming owner.

## Negative Test Script

1. Open `/tracking` while unauthenticated; expect sign-in or `authentication_required` and no payload.
2. Attempt each read route without company scope; expect denial and no rows.
3. Attempt a mutation without CSRF; expect stable rejection and no audit side effect except security logging.
4. Attempt a mutation without idempotency key; expect stable rejection and no duplicate work.
5. Submit a stale `expected_updated_at`; expect HTTP 409 `load_updated_by_another_user`.
6. Try to access another company's load id; expect not found or forbidden without existence leakage.
7. Submit invalid milestone sequence or impossible timestamp; expect route-owned validation error.
8. Send customer update with restricted internal note, raw provider payload, private contact, or unredacted precise location; expect `customer_update_redaction_required` or equivalent stable error.
9. Retry a suppressed or unavailable provider action without permission; expect denial.
10. Close out a load with open exception, missing POD, unresolved billing handoff, or failed customer update; expect blocker-specific rejection.
11. Bulk review rows across company boundaries or stale selected ids; expect rejection of unsafe rows.
12. Export beyond row cap or without export permission; expect cap or permission error and no restricted data.

## Post-Deploy Monitoring Checklist

Monitor for the first full operating shift and again after the first overnight handoff:

- `tracking_query_latency_ms` by list, detail, events, dashboard, and export route.
- `tracking_mutation_failures_total` by route and validation class.
- `tracking_stale_total`, `tracking_no_gps_total`, `tracking_late_risk_total`, `tracking_check_call_due_total`, and `tracking_customer_escalations_total`.
- `tracking_gps_retry_failures_total` and provider outage/degradation state.
- `tracking_export_failures_total` and export row-cap events.
- 401/403 rates on Tracking routes.
- 409 stale conflict rates and successful refresh recovery.
- audit write failure count.
- notification delivery failure and suppression count.
- STLoads visibility drift and reconciliation count.
- database locks, slow query plans, and Code Engine CPU/memory pressure.
- user reports for missing filters, hidden action permissions, redaction blocks, and customer update delivery issues.

## Production Blockers

Release is blocked if any of these remain true:

- `/tracking` uses demo rows, fake locations, placeholder contacts, or fabricated tracking events.
- Any read route can return cross-company data or omit company scope.
- Any mutation can write without auth, permission, CSRF, idempotency, expected timestamp, validation, or audit evidence.
- Tracking CSRF contract is inconsistent between frontend, docs, and backend without a documented compatibility bridge.
- Customer-visible content can include internal notes, restricted contact data, precise location without permission, raw provider payload, secrets, rates, legal/claim strategy, or stack traces.
- Exception views, active table, right inspector, and core operator actions are not usable from the v1 console.
- Data freshness, provider degradation, notification failure, and STLoads visibility drift are hidden or mislabeled.
- Closeout can complete with unresolved required exceptions, POD/customer update blockers, open required tasks, claim/dispute holds, or billing handoff blockers.
- Audit export omits route evidence, source labels, selected filters, or retention/hold-sensitive exclusions.
- Monitoring lacks owner, severity, threshold, route coverage, or response steps.
- Operator SOPs, escalation ladder, ownership rules, reason codes, SLA timers, shift handoff, hold/do-not-contact controls, supervisor override queue, billing handoff, carrier score impact, and historical analytics are undocumented or unowned.
