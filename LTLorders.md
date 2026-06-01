# LTL Orders Completion Tasks

1. [ ] Add EDI and API provider integration contracts.
    - Support 204, 990, 214, and 210 transactions where applicable.
    - Support API rating, pickup, tracking, document, and invoicing flows.
    - Record provider route contracts in apiroutes.md.

2. [ ] Add LTL inspector panel.
    - Show selected order summary, freight, rates, tracking, documents, billing, exceptions, claims, and audit.
    - Keep actions permission-gated.
    - Avoid placeholder text when no order is selected.

3. [ ] Add order lifecycle state machine.
    - Define valid transitions from draft to rated, tendered, pickup scheduled, picked up, in transit, delivered, billed, closed, and canceled.
    - Block invalid transitions.
    - Audit every lifecycle transition.

4. [ ] Add cancellation workflow.
    - Support cancellation before tender, after tender, after pickup request, and after pickup with different rules.
    - Require cancellation reason.
    - Audit cancellation and carrier notification.

5. [ ] Add accessorial evidence workflow.
    - Require proof for detention, liftgate, residential, inside delivery, appointment, storage, and sort and segregation.
    - Link proof documents and photos.
    - Block billing approval when required evidence is missing.

6. [ ] Add customer quote expiration.
    - Track quote valid-until time, re-rate requirement, customer approval, and expired quote handling.
    - Block tender or billing from expired quotes unless permitted.
    - Audit quote refresh and approval actions.

7. [ ] Add LTL release acceptance checklist.
    - Define production-ready acceptance criteria for the LTL Orders tab.
    - Include route docs, tests, permissions, migrations, rating, tendering, documents, tracking, billing, claims, audit, and smoke checks.
    - Block release until every acceptance item is verified.

8. [ ] Add LTL quote-to-order conversion.
    - Convert a customer quote into an LTL order without re-entering freight data.
    - Preserve quote id, quote version, customer approval, and selected service.
    - Audit conversion actions.

9. [ ] Add customer approval workflow.
    - Require customer approval for quote, carrier, service level, accessorials, or rebill when configured.
    - Store approver, approval time, approval method, and approval note.
    - Block tender or billing when required approval is missing.

10. [ ] Add spot quote and manual quote workflow.
    - Support manual carrier quotes when API or tariff rates are unavailable.
    - Capture carrier contact, quote amount, service level, expiration, and evidence.
    - Require permission and audit for manual quote use.

11. [ ] Add rate expiration re-rating.
    - Force re-rate when freight, pickup date, accessorials, carrier, or quote expiration changes.
    - Mark stale rates clearly.
    - Block tender from stale or expired rates unless permitted.

12. [ ] Add multi-piece label management.
    - Generate, regenerate, void, and reprint labels per handling unit.
    - Track label id, piece id, format, actor, and timestamp.
    - Audit label lifecycle actions.

13. [ ] Add pallet and carton hierarchy.
    - Model pallets containing cartons or pieces.
    - Preserve piece counts, dimensions, weights, and labels at each level.
    - Validate totals against freight line items.

14. [ ] Add hazmat documentation.
    - Capture UN or NA number, packing group, hazard class, emergency contact, SDS, and hazmat documents.
    - Validate required hazmat fields before rating and tender.
    - Block incompatible carriers.

15. [ ] Add temperature protection workflow.
    - Support freeze protection, protect from heat, reefer, controlled temperature requirements, and seasonal rules.
    - Apply temperature rules to rating and carrier eligibility.
    - Audit temperature requirement changes.

16. [ ] Add high-value shipment controls.
    - Require approval, insurance review, eligible carrier selection, documentation, and audit for high-value shipments.
    - Show declared value and liability exposure.
    - Block tender when high-value controls are incomplete.

17. [ ] Add pickup manifest.
    - Build carrier pickup manifest for multiple LTL orders.
    - Include order, PRO, BOL, pieces, weight, shipper, consignee, and pickup instructions.
    - Audit manifest generation and release.

18. [ ] Add driver pickup signoff.
    - Capture pickup driver name, signature, time, and piece count.
    - Store signoff document or image.
    - Flag piece count discrepancies.

19. [ ] Add dock and warehouse workflow.
    - Track staged, ready for pickup, loaded, short loaded, and refused at dock states.
    - Capture dock location, handler, timestamp, and exception reason.
    - Link dock events to pickup and documents.

20. [ ] Add crossdock and pool distribution.
    - Support pool point, crossdock scan, outbound carrier, and final-mile handoff.
    - Preserve scan events and handoff documents.
    - Audit pool and crossdock changes.

21. [ ] Add final-mile handoff.
    - Track final-mile provider when different from linehaul LTL carrier.
    - Store handoff timestamp, provider reference, status, and proof.
    - Show final-mile tracking in the inspector.

22. [ ] Add partial delivery.
    - Support partial delivered state with remaining pieces, reason, and follow-up tracking.
    - Link partial delivery to OS&D and claims when applicable.
    - Notify customer when required.

23. [ ] Add refused delivery workflow.
    - Capture refusal reason, disposition, return, redelivery, or claim path.
    - Require owner and next action.
    - Audit refusal and disposition decisions.

24. [ ] Add redelivery workflow.
    - Schedule redelivery with fees, appointment, approval, and customer notification.
    - Track redelivery attempts and outcome.
    - Audit redelivery charges and approvals.

25. [ ] Add storage charges workflow.
    - Track terminal storage start, end, charges, approval, and dispute state.
    - Require evidence for storage billing.
    - Link storage charges to billing readiness.

26. [ ] Add freeze and heat embargo handling.
    - Block incompatible shipments during weather or seasonal embargoes.
    - Show embargo source, effective dates, affected lanes, and exception path.
    - Audit embargo overrides.

27. [ ] Add LTL-specific KPIs.
    - Track on-time pickup, on-time delivery, claims ratio, reweigh rate, reclass rate, invoice variance, damage rate, and carrier scorecard.
    - Filter KPIs by customer, carrier, lane, terminal, and date range.
    - Preserve calculation date and source.

28. [ ] Add customer SLA rules.
    - Define SLA by customer, lane, service level, accessorials, and delivery requirement.
    - Apply SLA rules to saved views, alerts, and billing readiness.
    - Add tests for SLA classification.

29. [ ] Add carrier scorecard.
    - Score carriers by price, service, claims, invoice accuracy, exceptions, tracking quality, and responsiveness.
    - Surface scorecard data during carrier selection.
    - Preserve score calculation details.

30. [ ] Add LTL data import.
    - Import orders from CSV, API, or customer portal.
    - Validate imported customer, shipper, consignee, freight, accessorials, and references.
    - Route invalid imports to review.

31. [ ] Add LTL export and reporting.
    - Export order, rate, tracking, billing, exception, claims, and KPI data when permitted.
    - Enforce permissions and company scope.
    - Audit exports.

32. [ ] Add LTL observability.
    - Track rating failures, tender failures, pickup failures, stale tracking, invoice mismatch, and provider latency.
    - Emit structured logs for LTL operations.
    - Add alert thresholds for repeated failures.
