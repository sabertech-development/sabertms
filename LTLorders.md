# LTL Orders Completion Tasks

1. [ ] Add refused delivery workflow.
    - Capture refusal reason, disposition, return, redelivery, or claim path.
    - Require owner and next action.
    - Audit refusal and disposition decisions.

2. [ ] Add redelivery workflow.
    - Schedule redelivery with fees, appointment, approval, and customer notification.
    - Track redelivery attempts and outcome.
    - Audit redelivery charges and approvals.

3. [ ] Add storage charges workflow.
    - Track terminal storage start, end, charges, approval, and dispute state.
    - Require evidence for storage billing.
    - Link storage charges to billing readiness.

4. [ ] Add freeze and heat embargo handling.
    - Block incompatible shipments during weather or seasonal embargoes.
    - Show embargo source, effective dates, affected lanes, and exception path.
    - Audit embargo overrides.

5. [ ] Add LTL-specific KPIs.
    - Track on-time pickup, on-time delivery, claims ratio, reweigh rate, reclass rate, invoice variance, damage rate, and carrier scorecard.
    - Filter KPIs by customer, carrier, lane, terminal, and date range.
    - Preserve calculation date and source.

6. [ ] Add customer SLA rules.
    - Define SLA by customer, lane, service level, accessorials, and delivery requirement.
    - Apply SLA rules to saved views, alerts, and billing readiness.
    - Add tests for SLA classification.

7. [ ] Add carrier scorecard.
    - Score carriers by price, service, claims, invoice accuracy, exceptions, tracking quality, and responsiveness.
    - Surface scorecard data during carrier selection.
    - Preserve score calculation details.

8. [ ] Add LTL data import.
    - Import orders from CSV, API, or customer portal.
    - Validate imported customer, shipper, consignee, freight, accessorials, and references.
    - Route invalid imports to review.

9. [ ] Add LTL export and reporting.
    - Export order, rate, tracking, billing, exception, claims, and KPI data when permitted.
    - Enforce permissions and company scope.
    - Audit exports.

10. [ ] Add LTL observability.
    - Track rating failures, tender failures, pickup failures, stale tracking, invoice mismatch, and provider latency.
    - Emit structured logs for LTL operations.
    - Add alert thresholds for repeated failures.
