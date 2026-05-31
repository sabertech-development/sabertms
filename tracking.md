# Tracking Completion Tasks

1. [ ] Add claims and disputes linkage.
    - Link late arrivals, temperature exceptions, detention events, missed appointments, POD timing, and customer update history to claims or disputes.
    - Preserve tracking evidence without allowing destructive edits.
    - Show related claim or dispute status in the tracking inspector.
    - Add tests for permission-gated claim and dispute visibility.

2. [ ] Add facility appointment rule handling.
    - Support facility-specific grace periods, cutoff rules, check-in rules, detention rules, holiday behavior, weekend behavior, and yard procedures.
    - Apply facility rules to ETA risk, detention risk, and appointment status.
    - Show active facility rule impact in the inspector.
    - Add tests for facility rule evaluation across time zones.

3. [ ] Add carrier tracking score impact.
    - Feed missed updates, stale GPS, late check calls, appointment misses, bad ETAs, and carrier non-response into carrier performance scoring.
    - Keep scoring inputs auditable.
    - Prevent unauthorized users from viewing restricted carrier score details.
    - Add tests for score event creation and duplicate suppression.

4. [ ] Add tracking escalation ladder.
    - Define escalation owners and timing for no update, no GPS, late pickup risk, late delivery risk, missed appointment, detention risk, and customer escalation.
    - Support escalation timing such as 30, 60, and 120 minutes where configured.
    - Show current escalation level in the table and inspector.
    - Audit escalation creation, reassignment, and resolution.

5. [ ] Separate internal and customer-visible tracking notes.
    - Store internal notes separately from customer-visible notes.
    - Prevent internal notes from leaking into customer updates, customer views, exports, emails, or logs.
    - Label note visibility clearly in the inspector.
    - Add tests for note redaction and export behavior.

6. [ ] Add tracking reason-code library.
    - Provide standardized reason codes for late pickup, late delivery, no GPS, carrier unreachable, weather, facility delay, breakdown, detention, customer-caused delay, route deviation, and manual correction.
    - Require reason codes on configured exception, ETA, milestone, and correction actions.
    - Allow company-specific reason code configuration.
    - Add validation tests for required reason-code actions.

7. [ ] Add tracking SLA timers.
    - Track how long exceptions remain unowned, unresolved, customer-unupdated, carrier-unanswered, or stale.
    - Show SLA state in saved views, table rows, and inspector.
    - Alert when SLA thresholds are exceeded.
    - Add tests for SLA timer state transitions.

8. [ ] Add tracking shift handoff board.
    - Provide a view of high-risk loads, open exceptions, pending customer updates, due check calls, late-risk loads, and unresolved escalations for the next operator or shift.
    - Require handoff notes for high-risk tracking records.
    - Show previous owner, next owner, and handoff timestamp.
    - Audit every shift handoff.

9. [ ] Add tracking closeout validation.
    - Prevent tracking closeout until required milestones, POD or document request state, final ETA consistency, open exceptions, and customer update obligations are resolved or waived.
    - Require waiver reason and permission when closeout checks are bypassed.
    - Show closeout blockers in plain English.
    - Add tests for closeout blocker and waiver behavior.

10. [ ] Add notification failure handling.
    - Track failed customer updates, carrier update requests, email sends, SMS sends, webhook sends, and provider notifications.
    - Provide retry, suppress, and escalate actions where permitted.
    - Show notification failure state in the table and inspector.
    - Audit failure handling actions.

11. [ ] Add bulk exception review.
    - Allow supervisors to review eligible stale tracking, no GPS, late-risk, customer escalation, and provider failure exceptions in batches.
    - Enforce permissions and maximum batch size.
    - Require reason or note for batch resolution where configured.
    - Audit each affected tracking record.

12. [ ] Add tracking data freshness banner.
    - Show a visible warning when GPS, webhook, EDI, STLoads, carrier portal, or database sync is degraded.
    - Explain the affected source and last successful update in operator-facing language.
    - Hide the banner when all sources recover.
    - Add tests for degraded and recovered source states.

13. [ ] Add tracking audit export package.
    - Export a selected load's tracking timeline, GPS pings, check calls, customer updates, exception history, documents, and audit trail as an evidence package.
    - Redact restricted fields by permission and company policy.
    - Audit every evidence package export.
    - Add tests for export contents and redaction.

14. [ ] Add tracking operator SOP documentation.
    - Document operator steps for stale tracking, no GPS, late delivery risk, missed appointment, detention risk, customer escalation, route deviation, and notification failure.
    - Keep SOPs short and action-oriented.
    - Link SOPs from production runbooks.
    - Require SOP review before tracking production readiness signoff.

15. [ ] Add tracking ownership rules.
    - Define default ownership by dispatcher, tracking team, account owner, night shift, exception queue, or company rule.
    - Reassign ownership when load status, shift, customer escalation, or exception state changes.
    - Show current owner and ownership source in the table and inspector.
    - Audit ownership assignment and reassignment.

16. [ ] Add customer-specific tracking requirements.
    - Support customer rules for check-call frequency, milestone updates, temperature logs, POD timing, escalation behavior, and customer notification timing.
    - Apply customer rules to saved views, SLA timers, alerts, and closeout validation.
    - Show active customer tracking requirements in the inspector.
    - Add tests for customer rule enforcement.

17. [ ] Add carrier-specific tracking requirements.
    - Track each carrier's preferred and allowed tracking methods such as manual update, portal update, ELD, GPS provider, driver phone, email, EDI, or webhook.
    - Apply carrier rules to update requests and tracking source expectations.
    - Show carrier tracking method constraints in the inspector.
    - Add tests for carrier method selection and restricted method rejection.

18. [ ] Add ETA confidence explanation.
    - Explain low ETA confidence using stale GPS, manual update, provider outage, conflicting sources, missing appointment, bad geofence, or insufficient event history.
    - Show confidence reasons in operator-facing language.
    - Include confidence reasons in customer-visible updates only when permitted.
    - Add tests for ETA confidence reason mapping.

19. [ ] Add duplicate tracking detection.
    - Detect duplicate active tracking records for the same load, carrier event, driver update, GPS provider event, EDI 214, webhook event, or STLoads event.
    - Prevent duplicate records from changing the active tracking state twice.
    - Surface duplicate conflicts for review.
    - Add idempotency and duplicate suppression tests.

20. [ ] Add out-of-sequence event handling.
    - Detect delivered before pickup departure, arrival after departure, POD before delivery, GPS jumps backward, impossible mileage, and stop sequence mismatch.
    - Preserve invalid or conflicting events in history without allowing them to corrupt the active state.
    - Show out-of-sequence issues in the inspector.
    - Add tests for invalid event ordering.

21. [ ] Add weather, traffic, and road-closure context.
    - Support weather, traffic, and road-closure signals as optional context for ETA risk and late-reason explanation.
    - Keep third-party context separate from authoritative tracking events.
    - Show context only when available and relevant.
    - Add tests for degraded or unavailable context providers.

22. [ ] Add tracking hold and do-not-contact controls.
    - Support load, customer, carrier, or driver flags for no automated updates, no driver contact, no customer update, or supervisor approval required.
    - Enforce hold rules across manual actions, automation, exports, and notifications.
    - Show hold state clearly in the inspector.
    - Audit hold creation, update, and removal.

23. [ ] Add supervisor override queue.
    - Route risky manual corrections, closeout waivers, customer-visible corrections, bulk actions, and restricted updates into a supervisor review queue.
    - Require approval, rejection, or requested changes.
    - Record approver, timestamp, reason, and affected fields.
    - Add tests for override permission and state transitions.

24. [ ] Add tracking billing handoff.
    - Send detention, layover, truck ordered not used, missed appointment, lumper delay, facility delay, and other accessorial evidence toward accounting workflows.
    - Include tracking timeline, timestamps, reason codes, documents, and audit references.
    - Prevent unauthorized billing handoff creation.
    - Add tests for evidence package creation and accounting handoff permissions.

25. [ ] Add customer portal tracking visibility contract.
    - Define which tracking fields customers may eventually see.
    - Define which internal notes, precise coordinates, contact details, cost data, audit fields, and override details must never be exposed.
    - Align customer portal responses, exports, and notifications with the same visibility contract.
    - Add tests for customer visibility field allowlists and denylists.

26. [ ] Add tracking historical analytics.
    - Track late reasons, stale update frequency, carrier responsiveness, customer escalation volume, provider uptime, facility dwell, detention frequency, and closeout quality.
    - Aggregate analytics without exposing restricted personal or customer data.
    - Support analytics by customer, carrier, lane, facility, provider, team, and date range where permitted.
    - Add tests for analytics filters and tenant isolation.
