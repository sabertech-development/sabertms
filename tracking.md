# Tracking Completion Tasks

1. [ ] Add tracking ownership rules.
    - Define default ownership by dispatcher, tracking team, account owner, night shift, exception queue, or company rule.
    - Reassign ownership when load status, shift, customer escalation, or exception state changes.
    - Show current owner and ownership source in the table and inspector.
    - Audit ownership assignment and reassignment.

2. [ ] Add customer-specific tracking requirements.
    - Support customer rules for check-call frequency, milestone updates, temperature logs, POD timing, escalation behavior, and customer notification timing.
    - Apply customer rules to saved views, SLA timers, alerts, and closeout validation.
    - Show active customer tracking requirements in the inspector.
    - Add tests for customer rule enforcement.

3. [ ] Add carrier-specific tracking requirements.
    - Track each carrier's preferred and allowed tracking methods such as manual update, portal update, ELD, GPS provider, driver phone, email, EDI, or webhook.
    - Apply carrier rules to update requests and tracking source expectations.
    - Show carrier tracking method constraints in the inspector.
    - Add tests for carrier method selection and restricted method rejection.

4. [ ] Add ETA confidence explanation.
    - Explain low ETA confidence using stale GPS, manual update, provider outage, conflicting sources, missing appointment, bad geofence, or insufficient event history.
    - Show confidence reasons in operator-facing language.
    - Include confidence reasons in customer-visible updates only when permitted.
    - Add tests for ETA confidence reason mapping.

5. [ ] Add duplicate tracking detection.
    - Detect duplicate active tracking records for the same load, carrier event, driver update, GPS provider event, EDI 214, webhook event, or STLoads event.
    - Prevent duplicate records from changing the active tracking state twice.
    - Surface duplicate conflicts for review.
    - Add idempotency and duplicate suppression tests.

6. [ ] Add out-of-sequence event handling.
    - Detect delivered before pickup departure, arrival after departure, POD before delivery, GPS jumps backward, impossible mileage, and stop sequence mismatch.
    - Preserve invalid or conflicting events in history without allowing them to corrupt the active state.
    - Show out-of-sequence issues in the inspector.
    - Add tests for invalid event ordering.

7. [ ] Add weather, traffic, and road-closure context.
    - Support weather, traffic, and road-closure signals as optional context for ETA risk and late-reason explanation.
    - Keep third-party context separate from authoritative tracking events.
    - Show context only when available and relevant.
    - Add tests for degraded or unavailable context providers.

8. [ ] Add tracking hold and do-not-contact controls.
    - Support load, customer, carrier, or driver flags for no automated updates, no driver contact, no customer update, or supervisor approval required.
    - Enforce hold rules across manual actions, automation, exports, and notifications.
    - Show hold state clearly in the inspector.
    - Audit hold creation, update, and removal.

9. [ ] Add supervisor override queue.
    - Route risky manual corrections, closeout waivers, customer-visible corrections, bulk actions, and restricted updates into a supervisor review queue.
    - Require approval, rejection, or requested changes.
    - Record approver, timestamp, reason, and affected fields.
    - Add tests for override permission and state transitions.

10. [ ] Add tracking billing handoff.
    - Send detention, layover, truck ordered not used, missed appointment, lumper delay, facility delay, and other accessorial evidence toward accounting workflows.
    - Include tracking timeline, timestamps, reason codes, documents, and audit references.
    - Prevent unauthorized billing handoff creation.
    - Add tests for evidence package creation and accounting handoff permissions.

11. [ ] Add customer portal tracking visibility contract.
    - Define which tracking fields customers may eventually see.
    - Define which internal notes, precise coordinates, contact details, cost data, audit fields, and override details must never be exposed.
    - Align customer portal responses, exports, and notifications with the same visibility contract.
    - Add tests for customer visibility field allowlists and denylists.

12. [ ] Add tracking historical analytics.
    - Track late reasons, stale update frequency, carrier responsiveness, customer escalation volume, provider uptime, facility dwell, detention frequency, and closeout quality.
    - Aggregate analytics without exposing restricted personal or customer data.
    - Support analytics by customer, carrier, lane, facility, provider, team, and date range where permitted.
    - Add tests for analytics filters and tenant isolation.
