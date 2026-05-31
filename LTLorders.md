# LTL Orders Completion Tasks

1. [ ] Add guaranteed service.
    - Support guaranteed delivery, AM delivery, time-definite delivery, and service failure rules.
    - Apply guaranteed service cost and restrictions to rating.
    - Track service failure eligibility.

2. [ ] Add appointment management.
    - Schedule, reschedule, confirm, and cancel delivery appointments.
    - Track appointment contact, window, confirmation number, and missed appointment reason.
    - Audit appointment changes.

3. [ ] Add terminal hold and will-call.
    - Support terminal hold, customer pickup at terminal, and release authorization.
    - Track hold reason, authorized party, release time, and terminal contact.
    - Audit hold and release actions.

4. [ ] Add blind shipment controls.
    - Support blind shipper and blind consignee paperwork.
    - Enforce visibility rules for customer, carrier, consignee, and internal users.
    - Prevent restricted party data from appearing on external documents.

5. [ ] Add third-party billing.
    - Support prepaid, collect, and third-party billing.
    - Validate billing account, payer, and billing terms.
    - Audit billing term changes.

6. [ ] Add carrier invoice audit.
    - Compare carrier invoice against quote, tariff, reweigh, reclass, and approved accessorials.
    - Flag overcharges, missing documents, and unmatched invoices.
    - Store audit result and reason.

7. [ ] Add overcharge dispute workflow.
    - Create disputes for carrier invoice overcharges.
    - Capture evidence, dispute amount, reason, deadline, and status.
    - Link disputes to invoice and LTL order.

8. [ ] Add undercharge and customer rebill workflow.
    - Handle customer rebill when carrier cost changes after reweigh, reclass, or accessorials.
    - Require approval and customer-facing explanation.
    - Audit rebill decisions.

9. [ ] Add OS&D detail model.
    - Track overage, shortage, damage, concealed damage, refused freight, and lost freight separately.
    - Capture pieces affected, description, photos, documents, and liability notes.
    - Link OS&D records to claims when applicable.

10. [ ] Add delivery receipt parsing.
    - Capture signed, short, damaged, clear, refused, and exception delivery receipt states.
    - Extract signer, signature time, notation, and delivery condition.
    - Route unclear receipts to review.

11. [ ] Add commodity restrictions.
    - Validate carrier restrictions for hazmat, food grade, temperature, oversized, prohibited commodities, and high value shipments.
    - Block incompatible carrier selection.
    - Show restriction reason plainly.

12. [ ] Add insurance and liability limits.
    - Show declared value, carrier liability, excess insurance, and claim exposure.
    - Require approval for high-value or underinsured shipments.
    - Preserve insurance decision history.

13. [ ] Add service calendar.
    - Support carrier holidays, blackout dates, terminal service days, and pickup cutoff times.
    - Use service calendar in ETA, rating, and pickup scheduling.
    - Add tests for holiday and cutoff behavior.

14. [ ] Add lane and service reliability analytics.
    - Track carrier service performance by lane, customer, terminal, and exception type.
    - Surface reliability in rate comparison.
    - Preserve source metrics and calculation date.

15. [ ] Add customer routing constraints.
    - Support customer-required carriers, service levels, accounts, labels, and documents.
    - Block incompatible tender choices unless override is permitted.
    - Audit routing constraint overrides.

16. [ ] Add carrier credential and account validation.
    - Validate account number, SCAC, API credentials, billing account, and tender capability.
    - Show credential health and last validation time.
    - Block tender when required credentials are invalid.

17. [ ] Add label format support.
    - Support 4x6, 8.5x11, pallet labels, carton labels, and carrier-specific label formats.
    - Preserve label metadata and generated document links.
    - Add tests for supported label formats.

18. [ ] Add EDI and API provider integration contracts.
    - Support 204, 990, 214, and 210 transactions where applicable.
    - Support API rating, pickup, tracking, document, and invoicing flows.
    - Record provider route contracts in apiroutes.md.

19. [ ] Add LTL inspector panel.
    - Show selected order summary, freight, rates, tracking, documents, billing, exceptions, claims, and audit.
    - Keep actions permission-gated.
    - Avoid placeholder text when no order is selected.

20. [ ] Add order lifecycle state machine.
    - Define valid transitions from draft to rated, tendered, pickup scheduled, picked up, in transit, delivered, billed, closed, and canceled.
    - Block invalid transitions.
    - Audit every lifecycle transition.

21. [ ] Add cancellation workflow.
    - Support cancellation before tender, after tender, after pickup request, and after pickup with different rules.
    - Require cancellation reason.
    - Audit cancellation and carrier notification.

22. [ ] Add accessorial evidence workflow.
    - Require proof for detention, liftgate, residential, inside delivery, appointment, storage, and sort and segregation.
    - Link proof documents and photos.
    - Block billing approval when required evidence is missing.

23. [ ] Add customer quote expiration.
    - Track quote valid-until time, re-rate requirement, customer approval, and expired quote handling.
    - Block tender or billing from expired quotes unless permitted.
    - Audit quote refresh and approval actions.

24. [ ] Add LTL release acceptance checklist.
    - Define production-ready acceptance criteria for the LTL Orders tab.
    - Include route docs, tests, permissions, migrations, rating, tendering, documents, tracking, billing, claims, audit, and smoke checks.
    - Block release until every acceptance item is verified.

25. [ ] Add LTL quote-to-order conversion.
    - Convert a customer quote into an LTL order without re-entering freight data.
    - Preserve quote id, quote version, customer approval, and selected service.
    - Audit conversion actions.

26. [ ] Add customer approval workflow.
    - Require customer approval for quote, carrier, service level, accessorials, or rebill when configured.
    - Store approver, approval time, approval method, and approval note.
    - Block tender or billing when required approval is missing.

27. [ ] Add spot quote and manual quote workflow.
    - Support manual carrier quotes when API or tariff rates are unavailable.
    - Capture carrier contact, quote amount, service level, expiration, and evidence.
    - Require permission and audit for manual quote use.

28. [ ] Add rate expiration re-rating.
    - Force re-rate when freight, pickup date, accessorials, carrier, or quote expiration changes.
    - Mark stale rates clearly.
    - Block tender from stale or expired rates unless permitted.

29. [ ] Add multi-piece label management.
    - Generate, regenerate, void, and reprint labels per handling unit.
    - Track label id, piece id, format, actor, and timestamp.
    - Audit label lifecycle actions.

30. [ ] Add pallet and carton hierarchy.
    - Model pallets containing cartons or pieces.
    - Preserve piece counts, dimensions, weights, and labels at each level.
    - Validate totals against freight line items.

31. [ ] Add hazmat documentation.
    - Capture UN or NA number, packing group, hazard class, emergency contact, SDS, and hazmat documents.
    - Validate required hazmat fields before rating and tender.
    - Block incompatible carriers.

32. [ ] Add temperature protection workflow.
    - Support freeze protection, protect from heat, reefer, controlled temperature requirements, and seasonal rules.
    - Apply temperature rules to rating and carrier eligibility.
    - Audit temperature requirement changes.

33. [ ] Add high-value shipment controls.
    - Require approval, insurance review, eligible carrier selection, documentation, and audit for high-value shipments.
    - Show declared value and liability exposure.
    - Block tender when high-value controls are incomplete.

34. [ ] Add pickup manifest.
    - Build carrier pickup manifest for multiple LTL orders.
    - Include order, PRO, BOL, pieces, weight, shipper, consignee, and pickup instructions.
    - Audit manifest generation and release.

35. [ ] Add driver pickup signoff.
    - Capture pickup driver name, signature, time, and piece count.
    - Store signoff document or image.
    - Flag piece count discrepancies.

36. [ ] Add dock and warehouse workflow.
    - Track staged, ready for pickup, loaded, short loaded, and refused at dock states.
    - Capture dock location, handler, timestamp, and exception reason.
    - Link dock events to pickup and documents.

37. [ ] Add crossdock and pool distribution.
    - Support pool point, crossdock scan, outbound carrier, and final-mile handoff.
    - Preserve scan events and handoff documents.
    - Audit pool and crossdock changes.

38. [ ] Add final-mile handoff.
    - Track final-mile provider when different from linehaul LTL carrier.
    - Store handoff timestamp, provider reference, status, and proof.
    - Show final-mile tracking in the inspector.

39. [ ] Add partial delivery.
    - Support partial delivered state with remaining pieces, reason, and follow-up tracking.
    - Link partial delivery to OS&D and claims when applicable.
    - Notify customer when required.

40. [ ] Add refused delivery workflow.
    - Capture refusal reason, disposition, return, redelivery, or claim path.
    - Require owner and next action.
    - Audit refusal and disposition decisions.

41. [ ] Add redelivery workflow.
    - Schedule redelivery with fees, appointment, approval, and customer notification.
    - Track redelivery attempts and outcome.
    - Audit redelivery charges and approvals.

42. [ ] Add storage charges workflow.
    - Track terminal storage start, end, charges, approval, and dispute state.
    - Require evidence for storage billing.
    - Link storage charges to billing readiness.

43. [ ] Add freeze and heat embargo handling.
    - Block incompatible shipments during weather or seasonal embargoes.
    - Show embargo source, effective dates, affected lanes, and exception path.
    - Audit embargo overrides.

44. [ ] Add LTL-specific KPIs.
    - Track on-time pickup, on-time delivery, claims ratio, reweigh rate, reclass rate, invoice variance, damage rate, and carrier scorecard.
    - Filter KPIs by customer, carrier, lane, terminal, and date range.
    - Preserve calculation date and source.

45. [ ] Add customer SLA rules.
    - Define SLA by customer, lane, service level, accessorials, and delivery requirement.
    - Apply SLA rules to saved views, alerts, and billing readiness.
    - Add tests for SLA classification.

46. [ ] Add carrier scorecard.
    - Score carriers by price, service, claims, invoice accuracy, exceptions, tracking quality, and responsiveness.
    - Surface scorecard data during carrier selection.
    - Preserve score calculation details.

47. [ ] Add LTL data import.
    - Import orders from CSV, API, or customer portal.
    - Validate imported customer, shipper, consignee, freight, accessorials, and references.
    - Route invalid imports to review.

48. [ ] Add LTL export and reporting.
    - Export order, rate, tracking, billing, exception, claims, and KPI data when permitted.
    - Enforce permissions and company scope.
    - Audit exports.

49. [ ] Add LTL observability.
    - Track rating failures, tender failures, pickup failures, stale tracking, invoice mismatch, and provider latency.
    - Emit structured logs for LTL operations.
    - Add alert thresholds for repeated failures.
