# Tracking Operator SOPs

These SOPs are for the Saber TMS `/tracking` workspace. STLoads remains the loadboard of record. Operators must use backend-returned tracking data only. Do not create demo tracking data, fabricate events, or paste credentials, tokens, private contact details, rates, costs, margins, provider payloads, or raw customer messages into notes.

SOP review signoff is required before Tracking production readiness signoff.

Core routes:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/milestones`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/retry`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/suppress`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/escalate`

## Stale Tracking

Steps:

1. Open `/tracking` and use the stale or needs-update view.
2. Select the load and verify last update time, owner, customer, carrier, appointment, and open tasks.
3. Request a carrier update or enter a check call before changing ETA.
4. Escalate when the stale state blocks pickup, delivery, customer update, or closeout.

Evidence:

- Latest tracking event, check call result, carrier update request, owner, and audit row.

Blockers:

- Missing company scope, missing permission, no owner, open customer escalation, or missing audit evidence.

## No GPS

Steps:

1. Open `/tracking` with the no-GPS filter.
2. Check provider state, last GPS ping, current location source, and carrier tracking method.
3. Use GPS retry only when retry is eligible; otherwise use check call or carrier update request.
4. Record manual location only with source, timestamp, reason, and confidence.

Evidence:

- GPS ping history, provider state, retry result, manual location source, and audit row.

Blockers:

- Provider outage without fallback note, precise coordinates without map permission, or retry without eligibility.

## Late Delivery Risk

Steps:

1. Select late-delivery loads from `/tracking`.
2. Compare appointment, ETA, route progress, current location freshness, check calls, and carrier response.
3. Update ETA with reason code when the ETA changed.
4. Send customer update only through the approved customer update workflow.

Evidence:

- ETA update, reason code, check call, route progress, customer update state, and audit row.

Blockers:

- Missing ETA reason, restricted customer content, unresolved customer escalation, or stale location evidence.

## Missed Appointment

Steps:

1. Select the load and verify appointment window, timezone, stop sequence, arrival, and departure status.
2. Record milestone correction only when the backend evidence supports it.
3. Create or update exception work for reschedule, detention, customer notice, or carrier follow-up.
4. Do not close tracking until appointment and document obligations are clear or waived.

Evidence:

- Appointment window, stop timeline, milestone event, exception state, customer update, and audit row.

Blockers:

- Unknown timezone, out-of-sequence milestone, missing waiver reason, or unowned exception.

## Detention Risk

Steps:

1. Review arrival time, appointment window, facility free time, detention grace, and departure status.
2. Confirm whether facility rules apply before changing risk state.
3. Link detention evidence to billing handoff only when permitted.
4. Keep customer-visible updates separate from billing or internal notes.

Evidence:

- Arrival/departure timestamps, facility rule impact, detention reason, document or photo evidence, and audit row.

Blockers:

- Missing arrival time, unresolved appointment dispute, restricted billing visibility, or missing evidence package.

## Customer Escalation

Steps:

1. Select customer escalation view and identify current level, owner, next action, and due time.
2. Review last customer update, approved template, channel, and redaction state.
3. Send or log customer update only when content is approved and safe.
4. Escalate to supervisor if the update is blocked, failed, or overdue.

Evidence:

- Escalation level, owner, customer update record, template evidence, delivery state, and audit row.

Blockers:

- Missing customer update permission, restricted content, failed delivery without retry/suppress decision, or missing owner.

## Route Deviation

Steps:

1. Review current location, route context, stop sequence, and source confidence.
2. Confirm whether the deviation comes from GPS, driver mobile, carrier portal, EDI, webhook, or manual update.
3. Preserve conflicting low-trust events instead of overwriting authoritative state.
4. Create exception, ETA update, or customer update only when supported by evidence.

Evidence:

- Source label, route timeline, location confidence, conflict evidence, reason code, and audit row.

Blockers:

- Low-trust source without corroboration, precise coordinate restriction, out-of-sequence stop state, or missing reason.

## Notification Failure

Steps:

1. Open the selected load inspector and review Notification Failures.
2. Identify failed customer update, carrier update request, email, SMS, webhook, or provider notification.
3. Retry only when eligible; suppress or escalate with a reason when retry is not appropriate.
4. Confirm customer-facing work is not duplicated before resending.

Evidence:

- Failure type, reason, retry count, action taken, actor, idempotency key, and audit row.

Blockers:

- Missing action reason, no retry eligibility, restricted customer content, duplicate send risk, or missing audit evidence.
