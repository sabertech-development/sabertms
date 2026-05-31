# LTL Orders Completion Tasks

1. [ ] Add insurance and liability limits.
    - Show declared value, carrier liability, excess insurance, and claim exposure.
    - Require approval for high-value or underinsured shipments.
    - Preserve insurance decision history.

2. [ ] Add service calendar.
    - Support carrier holidays, blackout dates, terminal service days, and pickup cutoff times.
    - Use service calendar in ETA, rating, and pickup scheduling.
    - Add tests for holiday and cutoff behavior.

3. [ ] Add lane and service reliability analytics.
    - Track carrier service performance by lane, customer, terminal, and exception type.
    - Surface reliability in rate comparison.
    - Preserve source metrics and calculation date.

4. [ ] Add customer routing constraints.
    - Support customer-required carriers, service levels, accounts, labels, and documents.
    - Block incompatible tender choices unless override is permitted.
    - Audit routing constraint overrides.

5. [ ] Add carrier credential and account validation.
    - Validate account number, SCAC, API credentials, billing account, and tender capability.
    - Show credential health and last validation time.
    - Block tender when required credentials are invalid.

6. [ ] Add label format support.
    - Support 4x6, 8.5x11, pallet labels, carton labels, and carrier-specific label formats.
    - Preserve label metadata and generated document links.
    - Add tests for supported label formats.

7. [ ] Add EDI and API provider integration contracts.
    - Support 204, 990, 214, and 210 transactions where applicable.
    - Support API rating, pickup, tracking, document, and invoicing flows.
    - Record provider route contracts in apiroutes.md.

8. [ ] Add LTL inspector panel.
    - Show selected order summary, freight, rates, tracking, documents, billing, exceptions, claims, and audit.
    - Keep actions permission-gated.
    - Avoid placeholder text when no order is selected.

9. [ ] Add order lifecycle state machine.
    - Define valid transitions from draft to rated, tendered, pickup scheduled, picked up, in transit, delivered, billed, closed, and canceled.
    - Block invalid transitions.
    - Audit every lifecycle transition.

10. [ ] Add cancellation workflow.
    - Support cancellation before tender, after tender, after pickup request, and after pickup with different rules.
    - Require cancellation reason.
    - Audit cancellation and carrier notification.

11. [ ] Add accessorial evidence workflow.
    - Require proof for detention, liftgate, residential, inside delivery, appointment, storage, and sort and segregation.
    - Link proof documents and photos.
    - Block billing approval when required evidence is missing.

12. [ ] Add customer quote expiration.
    - Track quote valid-until time, re-rate requirement, customer approval, and expired quote handling.
    - Block tender or billing from expired quotes unless permitted.
    - Audit quote refresh and approval actions.

13. [ ] Add LTL release acceptance checklist.
    - Define production-ready acceptance criteria for the LTL Orders tab.
    - Include route docs, tests, permissions, migrations, rating, tendering, documents, tracking, billing, claims, audit, and smoke checks.
    - Block release until every acceptance item is verified.

14. [ ] Add LTL quote-to-order conversion.
    - Convert a customer quote into an LTL order without re-entering freight data.
    - Preserve quote id, quote version, customer approval, and selected service.
    - Audit conversion actions.

15. [ ] Add customer approval workflow.
    - Require customer approval for quote, carrier, service level, accessorials, or rebill when configured.
    - Store approver, approval time, approval method, and approval note.
    - Block tender or billing when required approval is missing.

16. [ ] Add spot quote and manual quote workflow.
    - Support manual carrier quotes when API or tariff rates are unavailable.
    - Capture carrier contact, quote amount, service level, expiration, and evidence.
    - Require permission and audit for manual quote use.

17. [ ] Add rate expiration re-rating.
    - Force re-rate when freight, pickup date, accessorials, carrier, or quote expiration changes.
    - Mark stale rates clearly.
    - Block tender from stale or expired rates unless permitted.

18. [ ] Add multi-piece label management.
    - Generate, regenerate, void, and reprint labels per handling unit.
    - Track label id, piece id, format, actor, and timestamp.
    - Audit label lifecycle actions.

19. [ ] Add pallet and carton hierarchy.
    - Model pallets containing cartons or pieces.
    - Preserve piece counts, dimensions, weights, and labels at each level.
    - Validate totals against freight line items.

20. [ ] Add hazmat documentation.
    - Capture UN or NA number, packing group, hazard class, emergency contact, SDS, and hazmat documents.
    - Validate required hazmat fields before rating and tender.
    - Block incompatible carriers.

21. [ ] Add temperature protection workflow.
    - Support freeze protection, protect from heat, reefer, controlled temperature requirements, and seasonal rules.
    - Apply temperature rules to rating and carrier eligibility.
    - Audit temperature requirement changes.

22. [ ] Add high-value shipment controls.
    - Require approval, insurance review, eligible carrier selection, documentation, and audit for high-value shipments.
    - Show declared value and liability exposure.
    - Block tender when high-value controls are incomplete.

23. [ ] Add pickup manifest.
    - Build carrier pickup manifest for multiple LTL orders.
    - Include order, PRO, BOL, pieces, weight, shipper, consignee, and pickup instructions.
    - Audit manifest generation and release.

24. [ ] Add driver pickup signoff.
    - Capture pickup driver name, signature, time, and piece count.
    - Store signoff document or image.
    - Flag piece count discrepancies.

25. [ ] Add dock and warehouse workflow.
    - Track staged, ready for pickup, loaded, short loaded, and refused at dock states.
    - Capture dock location, handler, timestamp, and exception reason.
    - Link dock events to pickup and documents.

26. [ ] Add crossdock and pool distribution.
    - Support pool point, crossdock scan, outbound carrier, and final-mile handoff.
    - Preserve scan events and handoff documents.
    - Audit pool and crossdock changes.

27. [ ] Add final-mile handoff.
    - Track final-mile provider when different from linehaul LTL carrier.
    - Store handoff timestamp, provider reference, status, and proof.
    - Show final-mile tracking in the inspector.

28. [ ] Add partial delivery.
    - Support partial delivered state with remaining pieces, reason, and follow-up tracking.
    - Link partial delivery to OS&D and claims when applicable.
    - Notify customer when required.

29. [ ] Add refused delivery workflow.
    - Capture refusal reason, disposition, return, redelivery, or claim path.
    - Require owner and next action.
    - Audit refusal and disposition decisions.

30. [ ] Add redelivery workflow.
    - Schedule redelivery with fees, appointment, approval, and customer notification.
    - Track redelivery attempts and outcome.
    - Audit redelivery charges and approvals.

31. [ ] Add storage charges workflow.
    - Track terminal storage start, end, charges, approval, and dispute state.
    - Require evidence for storage billing.
    - Link storage charges to billing readiness.

32. [ ] Add freeze and heat embargo handling.
    - Block incompatible shipments during weather or seasonal embargoes.
    - Show embargo source, effective dates, affected lanes, and exception path.
    - Audit embargo overrides.

33. [ ] Add LTL-specific KPIs.
    - Track on-time pickup, on-time delivery, claims ratio, reweigh rate, reclass rate, invoice variance, damage rate, and carrier scorecard.
    - Filter KPIs by customer, carrier, lane, terminal, and date range.
    - Preserve calculation date and source.

34. [ ] Add customer SLA rules.
    - Define SLA by customer, lane, service level, accessorials, and delivery requirement.
    - Apply SLA rules to saved views, alerts, and billing readiness.
    - Add tests for SLA classification.

35. [ ] Add carrier scorecard.
    - Score carriers by price, service, claims, invoice accuracy, exceptions, tracking quality, and responsiveness.
    - Surface scorecard data during carrier selection.
    - Preserve score calculation details.

36. [ ] Add LTL data import.
    - Import orders from CSV, API, or customer portal.
    - Validate imported customer, shipper, consignee, freight, accessorials, and references.
    - Route invalid imports to review.

37. [ ] Add LTL export and reporting.
    - Export order, rate, tracking, billing, exception, claims, and KPI data when permitted.
    - Enforce permissions and company scope.
    - Audit exports.

38. [ ] Add LTL observability.
    - Track rating failures, tender failures, pickup failures, stale tracking, invoice mismatch, and provider latency.
    - Emit structured logs for LTL operations.
    - Add alert thresholds for repeated failures.
