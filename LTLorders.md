# LTL Orders Completion Tasks

1. [ ] Add document management.
    - Link BOL, POD, delivery receipt, invoice, claim documents, photos, and carrier documents.
    - Enforce document permissions and scan state.
    - Show missing required documents.

2. [ ] Add customer notifications.
    - Send customer updates for tendered, picked up, delayed, out for delivery, delivered, and exception states.
    - Use approved templates or controlled free text.
    - Audit every customer notification.

3. [ ] Add carrier communication.
    - Request pickup updates, tracking updates, document updates, and exception clarification.
    - Track request channel, recipient, timestamp, actor, and response state.
    - Rate-limit repeated requests.

4. [ ] Add billing readiness.
    - Verify POD, carrier invoice, quoted rate, accessorials, reweigh, reclass, and customer billing rules.
    - Show billing-ready, billing-hold, and missing-document states.
    - Block billing handoff when required data is missing.

5. [ ] Add reweigh and reclass workflow.
    - Capture carrier changes, evidence, approval, margin impact, and customer dispute state.
    - Require supporting documents for disputes.
    - Audit reweigh and reclass decisions.

6. [ ] Add claims workflow.
    - Start claim from damage, shortage, loss, or refusal.
    - Capture claim documents, photos, deadlines, liability, and status.
    - Link claims to the LTL order and carrier.

7. [ ] Add margin controls.
    - Show revenue, cost, accessorials, adjustments, expected margin, actual margin, and approval state.
    - Gate sensitive margin fields by permission.
    - Require approval for low or negative margin.

8. [ ] Add LTL permissions.
    - Gate view, create, edit, rate, tender, cancel, generate documents, approve billing, manage claims, export, and admin actions.
    - Enforce permissions in UI and backend contracts.
    - Add tests for permission gates.

9. [ ] Add audit trail.
    - Audit create, edit, rate, carrier selection, tender, schedule pickup, tracking update, exception, document, billing, claim, cancel, and delete actions.
    - Include actor, route, operation, order id, timestamp, and correlation id.
    - Redact sensitive values from audit output.

10. [ ] Add search and filters.
    - Search by order, load, customer, shipper, consignee, carrier, PRO, BOL, PO, date, status, exception, and billing state.
    - Preserve filter state in the URL.
    - Add tests for supported filters and invalid filters.

11. [ ] Add saved views.
    - Add views for Open, Needs Pickup, In Transit, Delivery Today, Exceptions, Missing POD, Billing Hold, Claims, and Completed.
    - Save user-specific view state.
    - Keep views free of demo data.

12. [ ] Add bulk actions.
    - Bulk assign owner, request tracking, export, print labels and BOL, update status, and archive where permitted.
    - Validate each selected order independently.
    - Report partial success and partial failure clearly.

13. [ ] Record LTL routes in apiroutes.md.
    - Document LTL order, rating, tender, document, pickup, tracking, exception, billing, claim, search, saved view, bulk action, and audit routes.
    - Include required permissions, request fields, response fields, stable errors, and audit requirements.
    - Keep route documentation current as tasks are completed.

14. [ ] Add LTL tests.
    - Add frontend, backend, middleware, permission, validation, route contract, rating, tendering, exception, billing, and audit tests.
    - Cover freight class, NMFC, accessorials, pickup scheduling, tracking, reweigh, reclass, and claims.
    - Keep tests free of placeholder data.

15. [ ] Add terminal and service center handling.
    - Track origin terminal, destination terminal, intermediate terminal, terminal arrival, terminal departure, terminal hold, transfer, and terminal exception states.
    - Preserve terminal event timestamps and source ids.
    - Show terminal history in the inspector.

16. [ ] Add interline carrier support.
    - Track interline carrier, handoff point, interline PRO/reference mapping, and liability.
    - Preserve handoff events and documents.
    - Audit interline carrier changes.

17. [ ] Add carrier tariff and rules engine.
    - Support tariff rules, deficit rating, minimum charges, FAK rules, class exceptions, and customer-specific pricing.
    - Store applied rule ids and explanations.
    - Add tests for tariff and exception cases.

18. [ ] Add dimensional weight and density calculator.
    - Calculate density, suggested class, cube, and dimensional factor.
    - Flag mismatches between entered class and calculated density.
    - Add tests for density boundaries.

19. [ ] Add linear feet calculation.
    - Capture linear feet from dimensions, pieces, and stackability.
    - Flag shipments that should be volume or partial truckload rated.
    - Show linear feet in rating and inspector views.

20. [ ] Add volume quote workflow.
    - Escalate large LTL shipments into volume quote or partial truckload workflow.
    - Capture quote request, provider response, expiration, and approval state.
    - Audit volume quote decisions.

21. [ ] Add guaranteed service.
    - Support guaranteed delivery, AM delivery, time-definite delivery, and service failure rules.
    - Apply guaranteed service cost and restrictions to rating.
    - Track service failure eligibility.

22. [ ] Add appointment management.
    - Schedule, reschedule, confirm, and cancel delivery appointments.
    - Track appointment contact, window, confirmation number, and missed appointment reason.
    - Audit appointment changes.

23. [ ] Add terminal hold and will-call.
    - Support terminal hold, customer pickup at terminal, and release authorization.
    - Track hold reason, authorized party, release time, and terminal contact.
    - Audit hold and release actions.

24. [ ] Add blind shipment controls.
    - Support blind shipper and blind consignee paperwork.
    - Enforce visibility rules for customer, carrier, consignee, and internal users.
    - Prevent restricted party data from appearing on external documents.

25. [ ] Add third-party billing.
    - Support prepaid, collect, and third-party billing.
    - Validate billing account, payer, and billing terms.
    - Audit billing term changes.

26. [ ] Add carrier invoice audit.
    - Compare carrier invoice against quote, tariff, reweigh, reclass, and approved accessorials.
    - Flag overcharges, missing documents, and unmatched invoices.
    - Store audit result and reason.

27. [ ] Add overcharge dispute workflow.
    - Create disputes for carrier invoice overcharges.
    - Capture evidence, dispute amount, reason, deadline, and status.
    - Link disputes to invoice and LTL order.

28. [ ] Add undercharge and customer rebill workflow.
    - Handle customer rebill when carrier cost changes after reweigh, reclass, or accessorials.
    - Require approval and customer-facing explanation.
    - Audit rebill decisions.

29. [ ] Add OS&D detail model.
    - Track overage, shortage, damage, concealed damage, refused freight, and lost freight separately.
    - Capture pieces affected, description, photos, documents, and liability notes.
    - Link OS&D records to claims when applicable.

30. [ ] Add delivery receipt parsing.
    - Capture signed, short, damaged, clear, refused, and exception delivery receipt states.
    - Extract signer, signature time, notation, and delivery condition.
    - Route unclear receipts to review.

31. [ ] Add commodity restrictions.
    - Validate carrier restrictions for hazmat, food grade, temperature, oversized, prohibited commodities, and high value shipments.
    - Block incompatible carrier selection.
    - Show restriction reason plainly.

32. [ ] Add insurance and liability limits.
    - Show declared value, carrier liability, excess insurance, and claim exposure.
    - Require approval for high-value or underinsured shipments.
    - Preserve insurance decision history.

33. [ ] Add service calendar.
    - Support carrier holidays, blackout dates, terminal service days, and pickup cutoff times.
    - Use service calendar in ETA, rating, and pickup scheduling.
    - Add tests for holiday and cutoff behavior.

34. [ ] Add lane and service reliability analytics.
    - Track carrier service performance by lane, customer, terminal, and exception type.
    - Surface reliability in rate comparison.
    - Preserve source metrics and calculation date.

35. [ ] Add customer routing constraints.
    - Support customer-required carriers, service levels, accounts, labels, and documents.
    - Block incompatible tender choices unless override is permitted.
    - Audit routing constraint overrides.

36. [ ] Add carrier credential and account validation.
    - Validate account number, SCAC, API credentials, billing account, and tender capability.
    - Show credential health and last validation time.
    - Block tender when required credentials are invalid.

37. [ ] Add label format support.
    - Support 4x6, 8.5x11, pallet labels, carton labels, and carrier-specific label formats.
    - Preserve label metadata and generated document links.
    - Add tests for supported label formats.

38. [ ] Add EDI and API provider integration contracts.
    - Support 204, 990, 214, and 210 transactions where applicable.
    - Support API rating, pickup, tracking, document, and invoicing flows.
    - Record provider route contracts in apiroutes.md.

39. [ ] Add LTL inspector panel.
    - Show selected order summary, freight, rates, tracking, documents, billing, exceptions, claims, and audit.
    - Keep actions permission-gated.
    - Avoid placeholder text when no order is selected.

40. [ ] Add order lifecycle state machine.
    - Define valid transitions from draft to rated, tendered, pickup scheduled, picked up, in transit, delivered, billed, closed, and canceled.
    - Block invalid transitions.
    - Audit every lifecycle transition.

41. [ ] Add cancellation workflow.
    - Support cancellation before tender, after tender, after pickup request, and after pickup with different rules.
    - Require cancellation reason.
    - Audit cancellation and carrier notification.

42. [ ] Add accessorial evidence workflow.
    - Require proof for detention, liftgate, residential, inside delivery, appointment, storage, and sort and segregation.
    - Link proof documents and photos.
    - Block billing approval when required evidence is missing.

43. [ ] Add customer quote expiration.
    - Track quote valid-until time, re-rate requirement, customer approval, and expired quote handling.
    - Block tender or billing from expired quotes unless permitted.
    - Audit quote refresh and approval actions.

44. [ ] Add LTL release acceptance checklist.
    - Define production-ready acceptance criteria for the LTL Orders tab.
    - Include route docs, tests, permissions, migrations, rating, tendering, documents, tracking, billing, claims, audit, and smoke checks.
    - Block release until every acceptance item is verified.

45. [ ] Add LTL quote-to-order conversion.
    - Convert a customer quote into an LTL order without re-entering freight data.
    - Preserve quote id, quote version, customer approval, and selected service.
    - Audit conversion actions.

46. [ ] Add customer approval workflow.
    - Require customer approval for quote, carrier, service level, accessorials, or rebill when configured.
    - Store approver, approval time, approval method, and approval note.
    - Block tender or billing when required approval is missing.

47. [ ] Add spot quote and manual quote workflow.
    - Support manual carrier quotes when API or tariff rates are unavailable.
    - Capture carrier contact, quote amount, service level, expiration, and evidence.
    - Require permission and audit for manual quote use.

48. [ ] Add rate expiration re-rating.
    - Force re-rate when freight, pickup date, accessorials, carrier, or quote expiration changes.
    - Mark stale rates clearly.
    - Block tender from stale or expired rates unless permitted.

49. [ ] Add multi-piece label management.
    - Generate, regenerate, void, and reprint labels per handling unit.
    - Track label id, piece id, format, actor, and timestamp.
    - Audit label lifecycle actions.

50. [ ] Add pallet and carton hierarchy.
    - Model pallets containing cartons or pieces.
    - Preserve piece counts, dimensions, weights, and labels at each level.
    - Validate totals against freight line items.

51. [ ] Add hazmat documentation.
    - Capture UN or NA number, packing group, hazard class, emergency contact, SDS, and hazmat documents.
    - Validate required hazmat fields before rating and tender.
    - Block incompatible carriers.

52. [ ] Add temperature protection workflow.
    - Support freeze protection, protect from heat, reefer, controlled temperature requirements, and seasonal rules.
    - Apply temperature rules to rating and carrier eligibility.
    - Audit temperature requirement changes.

53. [ ] Add high-value shipment controls.
    - Require approval, insurance review, eligible carrier selection, documentation, and audit for high-value shipments.
    - Show declared value and liability exposure.
    - Block tender when high-value controls are incomplete.

54. [ ] Add pickup manifest.
    - Build carrier pickup manifest for multiple LTL orders.
    - Include order, PRO, BOL, pieces, weight, shipper, consignee, and pickup instructions.
    - Audit manifest generation and release.

55. [ ] Add driver pickup signoff.
    - Capture pickup driver name, signature, time, and piece count.
    - Store signoff document or image.
    - Flag piece count discrepancies.

56. [ ] Add dock and warehouse workflow.
    - Track staged, ready for pickup, loaded, short loaded, and refused at dock states.
    - Capture dock location, handler, timestamp, and exception reason.
    - Link dock events to pickup and documents.

57. [ ] Add crossdock and pool distribution.
    - Support pool point, crossdock scan, outbound carrier, and final-mile handoff.
    - Preserve scan events and handoff documents.
    - Audit pool and crossdock changes.

58. [ ] Add final-mile handoff.
    - Track final-mile provider when different from linehaul LTL carrier.
    - Store handoff timestamp, provider reference, status, and proof.
    - Show final-mile tracking in the inspector.

59. [ ] Add partial delivery.
    - Support partial delivered state with remaining pieces, reason, and follow-up tracking.
    - Link partial delivery to OS&D and claims when applicable.
    - Notify customer when required.

60. [ ] Add refused delivery workflow.
    - Capture refusal reason, disposition, return, redelivery, or claim path.
    - Require owner and next action.
    - Audit refusal and disposition decisions.

61. [ ] Add redelivery workflow.
    - Schedule redelivery with fees, appointment, approval, and customer notification.
    - Track redelivery attempts and outcome.
    - Audit redelivery charges and approvals.

62. [ ] Add storage charges workflow.
    - Track terminal storage start, end, charges, approval, and dispute state.
    - Require evidence for storage billing.
    - Link storage charges to billing readiness.

63. [ ] Add freeze and heat embargo handling.
    - Block incompatible shipments during weather or seasonal embargoes.
    - Show embargo source, effective dates, affected lanes, and exception path.
    - Audit embargo overrides.

64. [ ] Add LTL-specific KPIs.
    - Track on-time pickup, on-time delivery, claims ratio, reweigh rate, reclass rate, invoice variance, damage rate, and carrier scorecard.
    - Filter KPIs by customer, carrier, lane, terminal, and date range.
    - Preserve calculation date and source.

65. [ ] Add customer SLA rules.
    - Define SLA by customer, lane, service level, accessorials, and delivery requirement.
    - Apply SLA rules to saved views, alerts, and billing readiness.
    - Add tests for SLA classification.

66. [ ] Add carrier scorecard.
    - Score carriers by price, service, claims, invoice accuracy, exceptions, tracking quality, and responsiveness.
    - Surface scorecard data during carrier selection.
    - Preserve score calculation details.

67. [ ] Add LTL data import.
    - Import orders from CSV, API, or customer portal.
    - Validate imported customer, shipper, consignee, freight, accessorials, and references.
    - Route invalid imports to review.

68. [ ] Add LTL export and reporting.
    - Export order, rate, tracking, billing, exception, claims, and KPI data when permitted.
    - Enforce permissions and company scope.
    - Audit exports.

69. [ ] Add LTL observability.
    - Track rating failures, tender failures, pickup failures, stale tracking, invoice mismatch, and provider latency.
    - Emit structured logs for LTL operations.
    - Add alert thresholds for repeated failures.
