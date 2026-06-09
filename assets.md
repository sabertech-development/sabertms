1. [ ] Add parts inventory linkage.
    - Link maintenance issues and repair orders to parts inventory records.
    - Track requested, allocated, used, returned, and unavailable parts.
    - Surface parts blockers in maintenance.
    - Audit parts usage.

2. [ ] Add vendor and shop management linkage.
    - Link maintenance records to repair vendors and shops.
    - Track vendor contact, location, status, estimate, invoice, and performance.
    - Surface preferred vendors by terminal or asset type.
    - Audit vendor assignment changes.

3. [ ] Add warranty tracking.
    - Track warranty provider, coverage type, start date, expiration date, mileage or hour limits, claim number, and claim status.
    - Surface warranty eligibility on maintenance issues.
    - Link warranty documents.
    - Audit warranty changes.

4. [ ] Add lease lifecycle workflow.
    - Track lease start, lease end, lessor, return requirements, mileage limits, buyout option, renewal state, and return state.
    - Surface expiring leases.
    - Route lease renewal or return tasks.
    - Audit lease lifecycle changes.

5. [ ] Add lease buyout and return workflow.
    - Support buyout review, return inspection, return documents, final mileage, damage review, and approval.
    - Require approval before buyout or return completion.
    - Link decisions to documents and audit.
    - Prevent dispatch after completed return.

6. [ ] Add accounting asset linkage.
    - Store accounting asset id, depreciation group, cost center, acquisition date, disposal date, and financial owner.
    - Permission-gate accounting fields.
    - Link asset state to accounting exports where applicable.
    - Audit accounting linkage changes.

7. [ ] Add depreciation tracking.
    - Track depreciation method, useful life, salvage value, book value when permissioned, and depreciation status.
    - Redact financial values when permission is missing.
    - Link depreciation to asset retirement and disposal.
    - Add tests for redaction.

8. [ ] Add inspection checklist templates.
    - Create inspection templates by asset type, terminal, jurisdiction, or customer requirement.
    - Support required checklist items, pass/fail fields, photos, and notes.
    - Version checklist templates.
    - Audit template changes.

9. [ ] Add DVIR support.
    - Track driver vehicle inspection reports for pre-trip and post-trip.
    - Support defects, driver signature, mechanic review, repair certification, and release.
    - Put asset on hold for unresolved critical defects.
    - Audit DVIR lifecycle.

10. [ ] Add pre-trip inspection workflow.
    - Capture pre-trip checklist, driver, timestamp, odometer, defects, photos, and signature.
    - Block dispatch when required pre-trip inspection is missing or failed.
    - Link inspection to load assignment.
    - Audit pre-trip inspection actions.

11. [ ] Add post-trip inspection workflow.
    - Capture post-trip checklist, driver, timestamp, odometer, defects, photos, and signature.
    - Route reported defects to maintenance.
    - Link inspection to completed load assignment.
    - Audit post-trip inspection actions.

12. [ ] Add driver reported defects.
    - Allow drivers or operators to report defects against an asset.
    - Track severity, category, notes, photos, and asset hold recommendation.
    - Link defects to maintenance work orders.
    - Audit defect report changes.

13. [ ] Add mobile inspection flow.
    - Support mobile-friendly inspection forms for drivers and yard users.
    - Support offline-safe draft behavior where applicable.
    - Validate required photos and signatures.
    - Add mobile viewport tests.

14. [ ] Add telematics webhook intake.
    - Create webhook route for provider pings, location events, odometer events, reefer readings, alarms, and device health.
    - Validate provider signature or shared secret.
    - Deduplicate repeated events.
    - Audit webhook ingestion.

15. [ ] Add asset geofence events.
    - Track yard entry, yard exit, customer facility arrival, customer facility departure, shop arrival, and shop departure.
    - Link geofence events to availability, assignments, and tracking.
    - Suppress duplicate geofence events.
    - Add tests for geofence event classification.

16. [ ] Add utilization forecasting.
    - Forecast asset availability from current load, planned load, maintenance schedule, reservations, and compliance expirations.
    - Show forecasted availability date.
    - Surface forecast blockers.
    - Add tests for forecast calculation.

17. [ ] Add asset replacement planning.
    - Track age, mileage, maintenance cost, downtime, utilization, lease expiration, and replacement recommendation.
    - Permission-gate financial recommendation values.
    - Link replacement recommendations to Tasks.
    - Audit planning decisions.

18. [ ] Add asset security and theft workflow.
    - Track stolen, suspected theft, recovered, police report, last known location, owner, and resolution.
    - Permission-gate sensitive security details.
    - Prevent dispatch while theft state is active.
    - Audit security status changes.

19. [ ] Add asset insurance claims.
    - Link insurance claims to accidents, damage, maintenance, documents, and accounting references.
    - Track claim number, carrier, amount when permissioned, status, owner, and resolution.
    - Permission-gate claim financial fields.
    - Audit claim updates.

20. [ ] Add regulatory jurisdiction rules.
    - Store jurisdiction requirements by asset type, operating region, permit type, inspection rule, and compliance document.
    - Evaluate jurisdiction blockers during assignment.
    - Surface missing permits or expired requirements.
    - Add tests for jurisdiction matching.

21. [ ] Add asset record locking behavior.
    - Detect concurrent edits to asset profile, assignments, maintenance, compliance, documents, telematics profile, and holds.
    - Warn operators before overwriting newer data.
    - Preserve both versions when conflicts occur.
    - Add concurrency tests.

22. [ ] Add asset stale data review cycle.
    - Flag assets whose profile, ownership, compliance, maintenance schedule, telematics profile, or terminal has not been reviewed within policy.
    - Route stale data review tasks to asset owners.
    - Track review completion and next review date.
    - Audit review outcomes.

23. [ ] Add asset data ownership labels.
    - Label each asset section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

24. [ ] Add asset API versioning.
    - Version asset API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

25. [ ] Add asset sandbox record policy.
    - Mark sandbox and test asset records explicitly.
    - Prevent sandbox assets from production loads, exports, assignments, maintenance, compliance, and telematics automations.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.

26. [ ] Add asset lifecycle state machine.
    - Define allowed transitions between available, assigned, in service, out of service, maintenance, compliance hold, dispatch hold, retired, and restored states.
    - Reject blocked transitions with stable errors.
    - Document transition side effects.
    - Add state machine tests.

27. [ ] Add asset approval workflows.
    - Require approval for retire, restore, assignment override, compliance override, maintenance release, and dispatch hold override.
    - Track approver, approval timestamp, reason, and rejection note.
    - Prevent unapproved changes from taking effect.
    - Audit approvals and rejections.

28. [ ] Add asset command/event boundary rules.
    - Define which actions are commands and which records are events.
    - Prevent command routes from fabricating read-model-only state.
    - Ensure events are append-only where required.
    - Document command and event ownership.

29. [ ] Add asset event stream.
    - Record assignment, status, maintenance, compliance, inspection, telematics, document, hold, reservation, damage, accident, and audit events.
    - Create `GET /api/assets/:id/events`.
    - Support event category filters.
    - Redact sensitive event payload fields.

30. [ ] Add asset activity feed.
    - Show recent asset activity in the inspector.
    - Include actor, timestamp, action, source route, and linked record.
    - Keep activity feed bounded.
    - Add tests for activity ordering.

31. [ ] Add asset notification rules.
    - Support notifications for maintenance due, compliance expiring, assignment conflict, telematics failure, inspection failure, damage report, theft status, and hold release.
    - Route notifications by owner, terminal, asset type, and severity.
    - Suppress duplicate active notifications.
    - Audit notification generation.

32. [ ] Add asset role matrix.
    - Define roles for dispatcher, maintenance, compliance, asset manager, finance, admin, driver, and read-only users.
    - Map each role to asset permissions.
    - Document restricted fields by role.
    - Add permission matrix tests.

33. [ ] Add asset data retention policy.
    - Define retention periods for profile, assignments, maintenance, compliance, telematics, inspections, documents, incidents, events, and audit.
    - Respect legal hold overrides.
    - Document purge eligibility.
    - Add tests for retention classification.

34. [ ] Add asset purge workflow.
    - Require admin permission and retention eligibility.
    - Preview affected records before purge.
    - Block purge when legal hold or active operational references exist.
    - Audit purge decisions.

35. [ ] Add asset legal hold.
    - Support legal hold state, reason, owner, effective date, and release approval.
    - Block purge and destructive edits while legal hold is active.
    - Surface legal hold in the inspector.
    - Audit legal hold changes.

36. [ ] Add asset incident response runbook.
    - Document response steps for theft, accident, telematics outage, maintenance vendor failure, compliance expiration, assignment conflict, and data breach.
    - Include owner, severity, escalation, rollback, and smoke checks.
    - Link runbook to monitoring alerts.
    - Treat missing runbook as a release blocker.

37. [ ] Add vendor performance scorecards.
    - Track repair turnaround, estimate accuracy, repeat repairs, invoice disputes, compliance document quality, and service availability by vendor.
    - Show vendor performance on maintenance records.
    - Link poor performance to vendor review tasks.
    - Permission-gate financial metrics.

38. [ ] Add maintenance SLA tracking.
    - Define SLA by maintenance severity, asset type, terminal, and vendor.
    - Track due, due soon, overdue, and breached states.
    - Route overdue maintenance to Tasks.
    - Add tests for SLA calculations.

39. [ ] Add shop appointment scheduling.
    - Store shop appointment date, vendor, location, status, owner, and required work.
    - Link appointments to maintenance issues and asset availability.
    - Surface appointment conflicts.
    - Audit appointment changes.

40. [ ] Add downtime reason codes.
    - Define standard downtime reasons for maintenance, compliance, accident, damage, telematics, dispatch hold, yard hold, and unknown.
    - Require downtime reason when asset is unavailable.
    - Report downtime by reason.
    - Add validation tests.

41. [ ] Add utilization targets by asset type.
    - Store target utilization by asset type, terminal, ownership type, and operating region.
    - Compare actual utilization to target.
    - Surface underutilized assets.
    - Add tests for target comparison.

42. [ ] Add asset capacity planning.
    - Forecast asset needs by terminal, equipment type, customer demand, planned loads, maintenance downtime, and retirements.
    - Show surplus and shortage signals.
    - Link shortages to procurement or rental tasks.
    - Document forecast assumptions.

43. [ ] Add asset procurement workflow.
    - Track requested assets, type, quantity, reason, budget state, approval, vendor, expected delivery, and receiving status.
    - Link procurement to capacity planning.
    - Require approval before purchase commitment.
    - Audit procurement decisions.

44. [ ] Add asset disposal workflow.
    - Track disposal reason, method, approval, sale/scrap state, final documents, final mileage, and disposal date.
    - Prevent disposed assets from assignment.
    - Link disposal to accounting and legal hold checks.
    - Audit disposal actions.

45. [ ] Add asset title and lien tracking.
    - Store title status, title location, lienholder, lien release state, document links, and expiration where applicable.
    - Permission-gate title and lien details.
    - Surface title blockers for disposal or sale.
    - Audit title and lien changes.

46. [ ] Add asset permit routing by lane and state.
    - Evaluate required permits based on asset type, lane, state, jurisdiction, commodity, size, and weight.
    - Surface missing permit blockers during assignment.
    - Link permit documents to compliance.
    - Add tests for permit matching.

47. [ ] Add environmental compliance reporting.
    - Track emissions class, fuel type, clean-air restrictions, CARB or jurisdictional requirements, and reporting eligibility.
    - Surface environmental compliance blockers by region.
    - Permission-gate regulatory report exports.
    - Audit environmental compliance updates.

48. [ ] Add asset bulk actions.
    - Support bulk owner assignment, terminal update, status update, hold creation, export, compliance update, and maintenance reminder creation.
    - Require preview before execution.
    - Block unsafe bulk changes when records have conflicting states.
    - Audit every affected asset id.

49. [ ] Add asset bulk import redaction tests.
    - Verify imports never expose restricted cost, provider, precise location, title, lien, or incident fields to unauthorized users.
    - Verify row-level import errors redact sensitive values.
    - Add negative tests for permission bypass.
    - Treat redaction failure as release blocker.

50. [ ] Add asset bulk export redaction tests.
    - Verify exports redact cost, provider, precise location, title, lien, incident, claim, and accounting fields without permission.
    - Verify export audit records include filters, fields, row count, actor, and correlation id.
    - Add tests for each permission class.
    - Treat redaction failure as release blocker.

51. [ ] Add asset API subscriptions.
    - Support asset event subscriptions for assignment, maintenance, compliance, inspection, telematics, documents, holds, and incidents.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

52. [ ] Add asset integration contract tests.
    - Test telematics webhook payloads, assignment event payloads, maintenance event payloads, compliance event payloads, and export payloads.
    - Validate version, required fields, redaction, duplicate handling, and failure response behavior.
    - Cover external provider failure cases.
    - Document contract fixtures.

53. [ ] Add asset migration risk classification.
    - Classify asset migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

54. [ ] Add asset release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which asset features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

55. [ ] Add asset owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, maintenance, compliance, or finance owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

56. [ ] Add asset risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, telematics, and data quality risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

57. [ ] Add asset dependency labels.
    - Record dependencies between migrations, API routes, frontend views, documents, telematics, maintenance, compliance, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

58. [ ] Add asset production signoff checklist.
    - Require engineering, operations, maintenance, compliance, finance, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

59. [ ] Add asset manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, assignment, holds, maintenance, compliance, documents, telematics, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

60. [ ] Add asset data dictionary.
    - Define every asset field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, assignment, maintenance, compliance, document, telematics, utilization, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

61. [ ] Add asset canonical status glossary.
    - Define every machine status and operator-facing label.
    - Include asset status, hold status, maintenance status, compliance status, assignment status, telematics status, and inspection status.
    - Document allowed transitions where applicable.
    - Add tests for status label mapping.

62. [ ] Add asset seed and reference data policy.
    - Define allowed asset types, equipment classes, capability codes, hold codes, downtime codes, inspection result codes, and compliance document types.
    - Separate production reference data from local test fixtures.
    - Prevent demo seed data from appearing in production.
    - Document reference data ownership.

63. [ ] Add asset test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover owned, leased, carrier-owned, reefer, out-of-service, compliance hold, maintenance hold, assigned, retired, and telematics-enabled assets.
    - Ensure fixtures never use real customer, driver, carrier, credential, or financial data.
    - Document fixture refresh process.

64. [ ] Add asset observability dashboard.
    - Define where asset metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, assignment conflicts, maintenance holds, compliance holds, telematics failures, import failures, and export failures.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

65. [ ] Add asset rollback validation checklist.
    - Verify previous application revision can read asset routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify asset list, detail, assignment, maintenance, compliance, and document routes after rollback.
    - Document rollback validation evidence.

66. [ ] Add asset privacy and security review.
    - Review precise location, cost, ownership, title, lien, incident, claim, telematics provider, and document fields.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

67. [ ] Add asset operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, maintenance user, compliance user, asset manager, finance user, driver, admin, and read-only user.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

68. [ ] Add asset training and support notes.
    - Document how operators use directory, filters, inspector, assignments, holds, maintenance, compliance, documents, telematics, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

69. [ ] Add asset final definition of production ready.
    - Define the complete production-ready checklist for the Assets tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

70. [ ] Consolidate overlapping Assets tasks before implementation.
    - Review all Assets tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, and production-readiness requirements.
    - Renumber the task list after consolidation.
