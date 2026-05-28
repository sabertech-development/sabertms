# Assets Completion Tasks

1. [ ] Build the Assets tab shell.
    - Add the `/assets` browser route.
    - Use the authenticated Saber TMS app layout and left navigation.
    - Render loading, empty, error, and permission-denied states.
    - Do not render demo or placeholder asset records.

2. [ ] Build the asset directory table.
    - Show unit number, asset type, status, current location, assigned driver, assigned carrier, terminal, current load, equipment type, VIN or serial, plate, compliance flags, maintenance due, last inspection, last movement, owner, and risk flags.
    - Keep the table compact and horizontally scrollable.
    - Preserve selected asset state in the URL.
    - Add tests for table row mapping.

3. [ ] Add asset directory filters.
    - Support asset type, status, equipment type, terminal, assigned state, maintenance due, expired compliance, reefer capable, hazmat capable, available now, out of service, and retired filters.
    - Persist filters in the URL.
    - Clear individual filters without resetting the full view.
    - Add tests for filter route state.

4. [ ] Add asset sorting and pagination.
    - Support stable sort keys for unit number, status, asset type, terminal, maintenance due, inspection date, last movement, owner, and updated date.
    - Use bounded page sizes.
    - Preserve selected asset across refresh and pagination.
    - Add tests for sort and cursor handling.

5. [ ] Add asset profile inspector.
    - Show unit number, VIN or serial, plate, plate state, make, model, year, asset type, equipment class, dimensions, weight capacity, capabilities, ownership type, owner, lessor, terminal, status, current load, current location, and notes.
    - Permission-gate sensitive ownership and cost fields.
    - Link related loads, documents, maintenance, compliance, tracking, assignments, and audit history.
    - Avoid verbose explanatory text.

6. [ ] Add asset create workflow.
    - Create `POST /api/assets`.
    - Require unit number, asset type, status, ownership type, equipment class, and terminal or owner.
    - Validate duplicate unit numbers within company scope.
    - Write audit evidence for create.

7. [ ] Add asset edit workflow.
    - Create `PATCH /api/assets/:id`.
    - Support controlled updates to profile, status, terminal, ownership, capabilities, notes, and assignment fields.
    - Reject cross-company edits.
    - Audit every changed field.

8. [ ] Add asset status controls.
    - Support available, assigned, in service, out of service, maintenance, retired, and compliance hold states.
    - Require reason for out-of-service, maintenance hold, compliance hold, and retired states.
    - Prevent assignment when status blocks dispatch.
    - Audit status changes.

9. [ ] Add asset equipment classification.
    - Support tractor, trailer, box truck, reefer, chassis, container, dolly, straight truck, sprinter, flatbed, tanker, and other classifications.
    - Store equipment type and operational capabilities.
    - Link classifications to New Load and Loads assignment.
    - Add tests for classification labels.

10. [ ] Add asset capability fields.
    - Track reefer, hazmat, liftgate, pallet jack, straps, e-track, team capable, temperature controlled, high value capable, and oversized capable flags.
    - Show capability badges in table and inspector.
    - Use capabilities in assignment validation.
    - Audit capability changes.

11. [ ] Add asset dimensions and capacity.
    - Store length, width, height, door dimensions, weight capacity, pallet capacity, volume capacity, and temperature range.
    - Validate impossible values.
    - Link dimensions to load compatibility checks.
    - Add tests for validation.

12. [ ] Add asset ownership model.
    - Support owned, leased, carrier-owned, customer-owned, rented, and unknown ownership types.
    - Store owner, lessor, lease start, lease end, and ownership notes.
    - Permission-gate ownership financial fields.
    - Audit ownership changes.

13. [ ] Add asset terminal and home base.
    - Store terminal, home base, yard, and operating region.
    - Filter assets by terminal and region.
    - Link terminal to availability and dispatch workflows.
    - Audit terminal changes.

14. [ ] Add asset availability model.
    - Track available now, available after, current load, next planned load, assigned driver, assigned carrier, out-of-service reason, maintenance hold, compliance hold, dispatch hold, location confidence, and last known location.
    - Show availability in table and inspector.
    - Link availability to Loads and New Load assignment.
    - Add tests for availability state.

15. [ ] Add asset assignment workflow.
    - Create `GET /api/assets/:id/assignments`.
    - Create `POST /api/assets/:id/assignments`.
    - Assign asset to load, driver, carrier, terminal, or yard.
    - Prevent assignment when status, maintenance, compliance, or capability blocks it.

16. [ ] Add asset assignment history.
    - Show historical load, driver, carrier, terminal, and yard assignments.
    - Include start time, end time, actor, reason, and status.
    - Link assignment records to Loads and Tracking.
    - Audit assignment changes.

17. [ ] Add asset unassignment workflow.
    - Support removing an asset from a load, driver, carrier, or terminal assignment.
    - Require reason when assignment is active.
    - Preserve historical assignment record.
    - Audit unassignment actions.

18. [ ] Add maintenance summary.
    - Create `GET /api/assets/:id/maintenance`.
    - Show maintenance status, PM schedule, next service due, last service date, mileage, engine hours, open issues, repair orders, shop/vendor, estimated return to service, notes, and documents.
    - Surface maintenance due and overdue flags.
    - Link maintenance state to availability.

19. [ ] Add maintenance issue workflow.
    - Create `POST /api/assets/:id/maintenance`.
    - Support issue type, severity, reported by, reported at, description, vendor, estimated return, and hold state.
    - Put asset on maintenance hold when required.
    - Audit maintenance issue creation.

20. [ ] Add maintenance issue edit workflow.
    - Create `PATCH /api/assets/:id/maintenance/:maintenance_id`.
    - Support status, vendor, estimate, return-to-service date, notes, and hold clearance.
    - Require reason for closing or clearing a hold.
    - Audit maintenance issue updates.

21. [ ] Add preventive maintenance schedule.
    - Store interval by date, mileage, engine hours, or reefer hours.
    - Calculate due soon and overdue states.
    - Create task-ready maintenance reminders.
    - Add tests for schedule calculations.

22. [ ] Add maintenance documents.
    - Link repair orders, invoices, photos, inspection forms, and vendor documents to assets.
    - Use Documents scan and permission rules.
    - Show blocked document states.
    - Audit document links.

23. [ ] Add compliance summary.
    - Create `GET /api/assets/:id/compliance`.
    - Show registration, annual inspection, insurance, lease agreement, IFTA, permits, hazmat certs, reefer calibration, temperature validation, tire/brake inspection, DOT inspection history, and compliance hold reason.
    - Surface expired and expiring compliance.
    - Link compliance state to availability.

24. [ ] Add compliance update workflow.
    - Create `PUT /api/assets/:id/compliance`.
    - Validate dates, document links, certification types, and status.
    - Require reason for compliance hold.
    - Audit compliance changes.

25. [ ] Add compliance expiration alerts.
    - Calculate due soon and expired compliance states.
    - Route alerts to Tasks or responsible owner.
    - Suppress duplicates for active unresolved alerts.
    - Add tests for alert generation.

26. [ ] Add asset document library.
    - Create `GET /api/assets/:id/documents`.
    - Support registration, insurance, inspection, lease, maintenance invoice, repair order, photos, reefer cert, permit, accident document, and claim document types.
    - Link to Documents.
    - Permission-gate sensitive documents.

27. [ ] Add asset document upload workflow.
    - Create `POST /api/assets/:id/documents`.
    - Validate document type, file type, file size, linked asset, and company scope.
    - Require virus scan before release.
    - Audit upload metadata.

28. [ ] Add asset tracking provider profile.
    - Store GPS provider, device id, provider status, last sync, and signal health.
    - Redact provider secrets.
    - Link tracking provider to Tracking and Loads.
    - Audit provider changes.

29. [ ] Add asset telematics read model.
    - Show last ping, ping freshness, location, odometer, engine hours, reefer temperature, door sensor, fuel level, battery state, and provider health.
    - Permission-gate precise location.
    - Surface stale or failed provider states.
    - Add tests for freshness labels.

30. [ ] Add asset location history.
    - Store location timestamp, source, confidence, city, state, optional coordinates, and related load.
    - Show recent locations in inspector.
    - Permission-gate precise coordinates.
    - Audit manual location updates.

31. [ ] Add asset utilization summary.
    - Show loads completed, miles, empty miles, loaded miles, dwell time, maintenance downtime, utilization percentage, and last active date.
    - Permission-gate revenue, margin, and cost values.
    - Link utilization metrics to loads and maintenance records.
    - Add tests for utilization calculations.

32. [ ] Add asset cost visibility.
    - Track ownership cost, lease cost, maintenance cost, downtime cost, and operating cost where permissioned.
    - Redact cost fields for users without permission.
    - Link costs to utilization and profitability surfaces.
    - Audit cost changes.

33. [ ] Add asset load history.
    - Show loads assigned to the asset.
    - Include load number, customer, lane, pickup, delivery, status, and assignment dates.
    - Link to `/loads/:id`.
    - Keep history company-scoped.

34. [ ] Add asset inspection workflow.
    - Record inspection date, inspector, result, defects, documents, and next due date.
    - Put asset on hold when inspection fails.
    - Link inspection documents.
    - Audit inspection actions.

35. [ ] Add out-of-service workflow.
    - Mark asset out of service with reason, owner, expected return, and blocker type.
    - Prevent dispatch assignment while out of service.
    - Show out-of-service banner in inspector.
    - Audit hold and release.

36. [ ] Add maintenance hold workflow.
    - Place asset on maintenance hold from maintenance issue, inspection failure, or manual action.
    - Require reason and owner.
    - Prevent assignment while hold is active.
    - Audit hold lifecycle.

37. [ ] Add compliance hold workflow.
    - Place asset on compliance hold from expired registration, inspection, insurance, permit, or manual action.
    - Require reason and owner.
    - Prevent assignment while hold is active.
    - Audit hold lifecycle.

38. [ ] Add dispatch hold workflow.
    - Place asset on dispatch hold for operational reasons.
    - Require reason, owner, and expected release.
    - Surface hold in Loads and assignment flows.
    - Audit hold lifecycle.

39. [ ] Add retire asset workflow.
    - Mark asset retired with reason, retired date, and owner.
    - Prevent retired assets from assignment.
    - Preserve historical loads, documents, maintenance, compliance, and audit.
    - Audit retirement.

40. [ ] Add restore retired asset workflow.
    - Restore retired asset only with admin permission.
    - Require reason and compliance readiness check.
    - Recalculate availability after restore.
    - Audit restore action.

41. [ ] Add asset risk flags.
    - Calculate risk from maintenance overdue, compliance expired, out-of-service status, stale tracking, assignment conflict, missing documents, and failed inspection.
    - Show risk flags in table and inspector.
    - Keep labels operator-facing.
    - Add tests for risk mapping.

42. [ ] Add asset setup completeness.
    - Track missing unit number, VIN/serial, plate, type, equipment class, ownership, terminal, compliance, and required documents.
    - Show setup blockers.
    - Link blockers to correction sections.
    - Prevent assignment when required setup is incomplete.

43. [ ] Add asset duplicate detection.
    - Detect duplicate unit number, VIN, serial, plate, and telematics device id within company scope.
    - Provide merge review workflow.
    - Do not auto-merge records.
    - Audit duplicate review actions.

44. [ ] Add asset import validation.
    - Create `POST /api/assets/import/validate`.
    - Validate CSV columns, required fields, duplicate unit numbers, invalid VINs, invalid plates, invalid dates, invalid capabilities, and invalid ownership.
    - Return row-level errors.
    - Do not write records during validation.

45. [ ] Add asset import execution.
    - Create `POST /api/assets/import`.
    - Require prior validation token.
    - Support idempotency.
    - Audit import results.

46. [ ] Add asset export.
    - Create `GET /api/assets/export`.
    - Respect active filters and permissions.
    - Redact cost, precise location, provider, and sensitive ownership fields when permission is missing.
    - Audit export actions.

47. [ ] Add asset permissions.
    - Define read, create, update, assign, maintenance, compliance, document, telematics, cost, export, retire, and admin permissions.
    - Enforce permissions in backend routes.
    - Enforce permissions in frontend controls.
    - Add permission tests.

48. [ ] Add asset tenant isolation tests.
    - Verify assets are scoped by company.
    - Reject cross-company profile, assignment, maintenance, compliance, document, telematics, and export access.
    - Verify guessed ids fail safely.
    - Add negative tests.

49. [ ] Add asset database tables.
    - Create migrations for assets, asset assignments, asset maintenance, asset compliance, asset documents, asset locations, asset telematics, asset holds, asset inspections, asset imports, and asset audit events.
    - Include company scope on every table.
    - Add foreign keys where safe.
    - Add rollback notes.

50. [ ] Add asset indexes.
    - Index company, unit number, VIN, serial, plate, status, type, terminal, owner, updated date, maintenance due, compliance due, and current load.
    - Add search indexes for unit, VIN, plate, terminal, carrier, driver, and location.
    - Document expected query plans.
    - Verify pagination performance.

51. [ ] Add backend asset list route.
    - Implement `GET /api/assets`.
    - Support filters, sorting, cursor pagination, and permission-aware fields.
    - Return stable response envelope.
    - Add route tests.

52. [ ] Add backend asset detail route.
    - Implement `GET /api/assets/:id`.
    - Hydrate profile, availability, assignments, maintenance, compliance, documents, telematics, utilization, load history, risk summary, and audit summary.
    - Keep expensive sections bounded.
    - Add not-found and cross-company tests.

53. [ ] Add frontend asset API types.
    - Define asset list response, asset detail response, assignment, maintenance, compliance, document, telematics, utilization, location, hold, inspection, and error types.
    - Default optional arrays to empty.
    - Keep nullable fields explicit.
    - Add deserialization tests.

54. [ ] Add asset command bar.
    - Include search, type, status, terminal, assigned state, maintenance, compliance, capability, risk, sort, refresh, export, and new asset controls.
    - Keep controls compact.
    - Persist state in URL.
    - Disable controls when permission is missing.

55. [ ] Add asset inspector sections.
    - Add Profile, Availability, Assignments, Maintenance, Compliance, Documents, Telematics, Utilization, Loads, Activity, and Audit sections.
    - Keep sections dense and scannable.
    - Avoid nested cards.
    - Preserve scroll position where practical.

56. [ ] Add asset error handling.
    - Use terse operator-facing errors.
    - Return stable machine error codes.
    - Include correlation id in backend responses.
    - Do not expose stack traces or secrets.

57. [ ] Add idempotency for asset mutations.
    - Require idempotency key for create, update, assignment, unassignment, maintenance, compliance, document upload, hold, retire, restore, import, and export actions.
    - Store request hash and response summary.
    - Prevent duplicate side effects.
    - Add replay tests.

58. [ ] Add CSRF protection for asset mutations.
    - Require `x-sabertms-csrf: assets.v1`.
    - Reject missing or invalid CSRF headers.
    - Document frontend header usage.
    - Add negative tests.

59. [ ] Add asset validation errors.
    - Define stable errors for missing unit number, duplicate unit number, invalid asset type, invalid status, invalid VIN, invalid plate, invalid assignment, maintenance hold, compliance hold, dispatch hold, retired asset, permission denied, and cross-company forbidden.
    - Use the same errors in frontend validation where possible.
    - Avoid vague server failure messages.
    - Add tests for every validation error.

60. [ ] Add asset audit events.
    - Persist audit events for all asset mutations.
    - Include actor, company, route, operation, asset id, field changes, idempotency key, correlation id, and timestamp.
    - Redact sensitive values.
    - Add tests for audit creation.

61. [ ] Add asset monitoring metrics.
    - Emit list query latency, detail query latency, mutation failures, export row count, import failures, assignment conflicts, maintenance holds, compliance holds, and telematics failures.
    - Include route and company-safe labels.
    - Document thresholds.
    - Add log target names.

62. [ ] Add asset monitoring alerts.
    - Alert on high error rate, slow queries, failed imports, failed exports, assignment conflict spikes, maintenance hold spikes, compliance hold spikes, expired compliance, and telematics failure spikes.
    - Assign owner and severity.
    - Document response steps.
    - Add production blocker when alerts lack owners.

63. [ ] Add asset performance budgets.
    - Define p95 and p99 budgets for list, detail, filters, assignment, export, import validation, maintenance, compliance, and telematics hydration.
    - Document expected record volume.
    - Add query-plan verification.
    - Block release if budgets are not met.

64. [ ] Add asset browser support checks.
    - Verify table scrolling, inspector scrolling, forms, modals, filters, and exports in supported browsers.
    - Verify mobile remains usable.
    - Avoid overlapping text and controls.
    - Document unsupported browser behavior.

65. [ ] Add asset accessibility checks.
    - Target WCAG AA.
    - Ensure keyboard navigation for table, filters, inspector sections, forms, and modals.
    - Add visible focus states.
    - Ensure labels and errors are screen-reader usable.

66. [ ] Add asset production runbook.
    - Document asset route failures, assignment conflicts, maintenance hold issues, compliance hold issues, import failures, export failures, and telematics failures.
    - Include diagnosis steps.
    - Include rollback or forward-fix steps.
    - Include smoke checks.

67. [ ] Add asset post-deploy smoke test.
    - Verify authenticated session.
    - Verify asset list.
    - Verify asset detail.
    - Verify assignments, maintenance, compliance, documents, and telematics sections.
    - Verify permission-gated cost and precise location fields.

68. [ ] Add asset release blockers.
    - Block release on failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, failed assignment validation, or failed smoke checks.
    - Document blockers in a production checklist.
    - Require signoff before deploy.
    - Keep blockers current as tasks are completed.

69. [ ] Add asset route documentation.
    - Record every implemented Assets browser route and API route in `apiroutes.md`.
    - Include request fields, response fields, permissions, stable errors, audit requirements, and route dependencies.
    - Update docs whenever routes change.
    - Treat missing route docs as a production blocker.

70. [ ] Add asset acceptance criteria.
    - Define done criteria for directory, profile, availability, assignment, maintenance, compliance, documents, telematics, utilization, permissions, import, export, and monitoring.
    - Keep criteria measurable.
    - Link criteria to tests.
    - Review before production release.

71. [ ] Add asset hierarchy support.
    - Support tractor-trailer pairing, container-chassis pairing, dolly relationships, and parent-child equipment records.
    - Prevent circular relationships.
    - Show linked assets in the inspector.
    - Audit hierarchy changes.

72. [ ] Add yard management.
    - Track yard, parking spot, check-in time, check-out time, yard move status, and yard notes.
    - Support moving assets between yard spots.
    - Link yard state to availability.
    - Audit yard moves.

73. [ ] Add asset reservations.
    - Reserve assets for future loads, customers, drivers, carriers, or maintenance windows.
    - Prevent conflicting reservations.
    - Show reservation state in the directory and inspector.
    - Audit reservation lifecycle.

74. [ ] Add asset compatibility rules.
    - Match assets against customer, commodity, lane, equipment, carrier, compliance, capability, and temperature requirements.
    - Surface compatibility blockers during assignment.
    - Allow permissioned override with reason when policy permits.
    - Add tests for compatibility decisions.

75. [ ] Add asset damage workflow.
    - Record damage reports, severity, location on asset, photos, reporter, date, owner, and repair requirement.
    - Link damage to maintenance, claims, and documents.
    - Put asset on hold when damage blocks dispatch.
    - Audit damage updates.

76. [ ] Add asset accident and incident workflow.
    - Track accident date, location, driver, load, police report, severity, injuries, tow state, claim linkage, and resolution.
    - Permission-gate sensitive incident details.
    - Link incident documents.
    - Audit incident updates.

77. [ ] Add fuel and energy tracking.
    - Track fuel level, fuel purchases, fuel card reference, energy charge events, cost when permissioned, and fuel efficiency.
    - Link fuel events to assets, drivers, loads, and invoices where available.
    - Permission-gate cost fields.
    - Add tests for fuel summary calculations.

78. [ ] Add reefer controls.
    - Store reefer setpoint, operating mode, fuel state, alarm state, temperature range, and command availability.
    - Permission-gate remote commands.
    - Audit setpoint and mode changes.
    - Surface command failures without exposing provider secrets.

79. [ ] Add reefer temperature history.
    - Store temperature readings, setpoint, source, timestamp, probe, and alarm state.
    - Show recent temperature history in the inspector.
    - Link temperature exceptions to Tracking and Tasks.
    - Add tests for temperature state labels.

80. [ ] Add reefer alarm history.
    - Track alarm code, severity, timestamp, cleared state, cleared by, and provider.
    - Route unresolved critical alarms to Tasks.
    - Link alarm records to maintenance issues.
    - Audit alarm clear actions.

81. [ ] Add reefer calibration workflow.
    - Track calibration date, expiration, certificate document, provider, and result.
    - Surface expiring and expired calibration.
    - Put asset on compliance hold when required.
    - Audit calibration updates.

82. [ ] Add tire component tracking.
    - Track tire position, serial, install date, tread depth, pressure, inspection date, and replacement state.
    - Surface tire defects and overdue inspections.
    - Link tire issues to maintenance.
    - Audit tire component changes.

83. [ ] Add brake component tracking.
    - Track brake inspection date, component state, defect state, repair date, and next due date.
    - Put asset on hold for critical brake defects.
    - Link brake records to inspection documents.
    - Audit brake updates.

84. [ ] Add parts inventory linkage.
    - Link maintenance issues and repair orders to parts inventory records.
    - Track requested, allocated, used, returned, and unavailable parts.
    - Surface parts blockers in maintenance.
    - Audit parts usage.

85. [ ] Add vendor and shop management linkage.
    - Link maintenance records to repair vendors and shops.
    - Track vendor contact, location, status, estimate, invoice, and performance.
    - Surface preferred vendors by terminal or asset type.
    - Audit vendor assignment changes.

86. [ ] Add warranty tracking.
    - Track warranty provider, coverage type, start date, expiration date, mileage or hour limits, claim number, and claim status.
    - Surface warranty eligibility on maintenance issues.
    - Link warranty documents.
    - Audit warranty changes.

87. [ ] Add lease lifecycle workflow.
    - Track lease start, lease end, lessor, return requirements, mileage limits, buyout option, renewal state, and return state.
    - Surface expiring leases.
    - Route lease renewal or return tasks.
    - Audit lease lifecycle changes.

88. [ ] Add lease buyout and return workflow.
    - Support buyout review, return inspection, return documents, final mileage, damage review, and approval.
    - Require approval before buyout or return completion.
    - Link decisions to documents and audit.
    - Prevent dispatch after completed return.

89. [ ] Add accounting asset linkage.
    - Store accounting asset id, depreciation group, cost center, acquisition date, disposal date, and financial owner.
    - Permission-gate accounting fields.
    - Link asset state to accounting exports where applicable.
    - Audit accounting linkage changes.

90. [ ] Add depreciation tracking.
    - Track depreciation method, useful life, salvage value, book value when permissioned, and depreciation status.
    - Redact financial values when permission is missing.
    - Link depreciation to asset retirement and disposal.
    - Add tests for redaction.

91. [ ] Add inspection checklist templates.
    - Create inspection templates by asset type, terminal, jurisdiction, or customer requirement.
    - Support required checklist items, pass/fail fields, photos, and notes.
    - Version checklist templates.
    - Audit template changes.

92. [ ] Add DVIR support.
    - Track driver vehicle inspection reports for pre-trip and post-trip.
    - Support defects, driver signature, mechanic review, repair certification, and release.
    - Put asset on hold for unresolved critical defects.
    - Audit DVIR lifecycle.

93. [ ] Add pre-trip inspection workflow.
    - Capture pre-trip checklist, driver, timestamp, odometer, defects, photos, and signature.
    - Block dispatch when required pre-trip inspection is missing or failed.
    - Link inspection to load assignment.
    - Audit pre-trip inspection actions.

94. [ ] Add post-trip inspection workflow.
    - Capture post-trip checklist, driver, timestamp, odometer, defects, photos, and signature.
    - Route reported defects to maintenance.
    - Link inspection to completed load assignment.
    - Audit post-trip inspection actions.

95. [ ] Add driver reported defects.
    - Allow drivers or operators to report defects against an asset.
    - Track severity, category, notes, photos, and asset hold recommendation.
    - Link defects to maintenance work orders.
    - Audit defect report changes.

96. [ ] Add mobile inspection flow.
    - Support mobile-friendly inspection forms for drivers and yard users.
    - Support offline-safe draft behavior where applicable.
    - Validate required photos and signatures.
    - Add mobile viewport tests.

97. [ ] Add telematics webhook intake.
    - Create webhook route for provider pings, location events, odometer events, reefer readings, alarms, and device health.
    - Validate provider signature or shared secret.
    - Deduplicate repeated events.
    - Audit webhook ingestion.

98. [ ] Add asset geofence events.
    - Track yard entry, yard exit, customer facility arrival, customer facility departure, shop arrival, and shop departure.
    - Link geofence events to availability, assignments, and tracking.
    - Suppress duplicate geofence events.
    - Add tests for geofence event classification.

99. [ ] Add utilization forecasting.
    - Forecast asset availability from current load, planned load, maintenance schedule, reservations, and compliance expirations.
    - Show forecasted availability date.
    - Surface forecast blockers.
    - Add tests for forecast calculation.

100. [ ] Add asset replacement planning.
    - Track age, mileage, maintenance cost, downtime, utilization, lease expiration, and replacement recommendation.
    - Permission-gate financial recommendation values.
    - Link replacement recommendations to Tasks.
    - Audit planning decisions.

101. [ ] Add asset security and theft workflow.
    - Track stolen, suspected theft, recovered, police report, last known location, owner, and resolution.
    - Permission-gate sensitive security details.
    - Prevent dispatch while theft state is active.
    - Audit security status changes.

102. [ ] Add asset insurance claims.
    - Link insurance claims to accidents, damage, maintenance, documents, and accounting references.
    - Track claim number, carrier, amount when permissioned, status, owner, and resolution.
    - Permission-gate claim financial fields.
    - Audit claim updates.

103. [ ] Add regulatory jurisdiction rules.
    - Store jurisdiction requirements by asset type, operating region, permit type, inspection rule, and compliance document.
    - Evaluate jurisdiction blockers during assignment.
    - Surface missing permits or expired requirements.
    - Add tests for jurisdiction matching.

104. [ ] Add asset record locking behavior.
    - Detect concurrent edits to asset profile, assignments, maintenance, compliance, documents, telematics profile, and holds.
    - Warn operators before overwriting newer data.
    - Preserve both versions when conflicts occur.
    - Add concurrency tests.

105. [ ] Add asset stale data review cycle.
    - Flag assets whose profile, ownership, compliance, maintenance schedule, telematics profile, or terminal has not been reviewed within policy.
    - Route stale data review tasks to asset owners.
    - Track review completion and next review date.
    - Audit review outcomes.

106. [ ] Add asset data ownership labels.
    - Label each asset section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

107. [ ] Add asset API versioning.
    - Version asset API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

108. [ ] Add asset sandbox record policy.
    - Mark sandbox and test asset records explicitly.
    - Prevent sandbox assets from production loads, exports, assignments, maintenance, compliance, and telematics automations.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.

109. [ ] Add asset lifecycle state machine.
    - Define allowed transitions between available, assigned, in service, out of service, maintenance, compliance hold, dispatch hold, retired, and restored states.
    - Reject blocked transitions with stable errors.
    - Document transition side effects.
    - Add state machine tests.

110. [ ] Add asset approval workflows.
    - Require approval for retire, restore, assignment override, compliance override, maintenance release, and dispatch hold override.
    - Track approver, approval timestamp, reason, and rejection note.
    - Prevent unapproved changes from taking effect.
    - Audit approvals and rejections.

111. [ ] Add asset command/event boundary rules.
    - Define which actions are commands and which records are events.
    - Prevent command routes from fabricating read-model-only state.
    - Ensure events are append-only where required.
    - Document command and event ownership.

112. [ ] Add asset event stream.
    - Record assignment, status, maintenance, compliance, inspection, telematics, document, hold, reservation, damage, accident, and audit events.
    - Create `GET /api/assets/:id/events`.
    - Support event category filters.
    - Redact sensitive event payload fields.

113. [ ] Add asset activity feed.
    - Show recent asset activity in the inspector.
    - Include actor, timestamp, action, source route, and linked record.
    - Keep activity feed bounded.
    - Add tests for activity ordering.

114. [ ] Add asset notification rules.
    - Support notifications for maintenance due, compliance expiring, assignment conflict, telematics failure, inspection failure, damage report, theft status, and hold release.
    - Route notifications by owner, terminal, asset type, and severity.
    - Suppress duplicate active notifications.
    - Audit notification generation.

115. [ ] Add asset role matrix.
    - Define roles for dispatcher, maintenance, compliance, asset manager, finance, admin, driver, and read-only users.
    - Map each role to asset permissions.
    - Document restricted fields by role.
    - Add permission matrix tests.

116. [ ] Add asset data retention policy.
    - Define retention periods for profile, assignments, maintenance, compliance, telematics, inspections, documents, incidents, events, and audit.
    - Respect legal hold overrides.
    - Document purge eligibility.
    - Add tests for retention classification.

117. [ ] Add asset purge workflow.
    - Require admin permission and retention eligibility.
    - Preview affected records before purge.
    - Block purge when legal hold or active operational references exist.
    - Audit purge decisions.

118. [ ] Add asset legal hold.
    - Support legal hold state, reason, owner, effective date, and release approval.
    - Block purge and destructive edits while legal hold is active.
    - Surface legal hold in the inspector.
    - Audit legal hold changes.

119. [ ] Add asset incident response runbook.
    - Document response steps for theft, accident, telematics outage, maintenance vendor failure, compliance expiration, assignment conflict, and data breach.
    - Include owner, severity, escalation, rollback, and smoke checks.
    - Link runbook to monitoring alerts.
    - Treat missing runbook as a release blocker.

120. [ ] Add vendor performance scorecards.
    - Track repair turnaround, estimate accuracy, repeat repairs, invoice disputes, compliance document quality, and service availability by vendor.
    - Show vendor performance on maintenance records.
    - Link poor performance to vendor review tasks.
    - Permission-gate financial metrics.

121. [ ] Add maintenance SLA tracking.
    - Define SLA by maintenance severity, asset type, terminal, and vendor.
    - Track due, due soon, overdue, and breached states.
    - Route overdue maintenance to Tasks.
    - Add tests for SLA calculations.

122. [ ] Add shop appointment scheduling.
    - Store shop appointment date, vendor, location, status, owner, and required work.
    - Link appointments to maintenance issues and asset availability.
    - Surface appointment conflicts.
    - Audit appointment changes.

123. [ ] Add downtime reason codes.
    - Define standard downtime reasons for maintenance, compliance, accident, damage, telematics, dispatch hold, yard hold, and unknown.
    - Require downtime reason when asset is unavailable.
    - Report downtime by reason.
    - Add validation tests.

124. [ ] Add utilization targets by asset type.
    - Store target utilization by asset type, terminal, ownership type, and operating region.
    - Compare actual utilization to target.
    - Surface underutilized assets.
    - Add tests for target comparison.

125. [ ] Add asset capacity planning.
    - Forecast asset needs by terminal, equipment type, customer demand, planned loads, maintenance downtime, and retirements.
    - Show surplus and shortage signals.
    - Link shortages to procurement or rental tasks.
    - Document forecast assumptions.

126. [ ] Add asset procurement workflow.
    - Track requested assets, type, quantity, reason, budget state, approval, vendor, expected delivery, and receiving status.
    - Link procurement to capacity planning.
    - Require approval before purchase commitment.
    - Audit procurement decisions.

127. [ ] Add asset disposal workflow.
    - Track disposal reason, method, approval, sale/scrap state, final documents, final mileage, and disposal date.
    - Prevent disposed assets from assignment.
    - Link disposal to accounting and legal hold checks.
    - Audit disposal actions.

128. [ ] Add asset title and lien tracking.
    - Store title status, title location, lienholder, lien release state, document links, and expiration where applicable.
    - Permission-gate title and lien details.
    - Surface title blockers for disposal or sale.
    - Audit title and lien changes.

129. [ ] Add asset permit routing by lane and state.
    - Evaluate required permits based on asset type, lane, state, jurisdiction, commodity, size, and weight.
    - Surface missing permit blockers during assignment.
    - Link permit documents to compliance.
    - Add tests for permit matching.

130. [ ] Add environmental compliance reporting.
    - Track emissions class, fuel type, clean-air restrictions, CARB or jurisdictional requirements, and reporting eligibility.
    - Surface environmental compliance blockers by region.
    - Permission-gate regulatory report exports.
    - Audit environmental compliance updates.

131. [ ] Add asset bulk actions.
    - Support bulk owner assignment, terminal update, status update, hold creation, export, compliance update, and maintenance reminder creation.
    - Require preview before execution.
    - Block unsafe bulk changes when records have conflicting states.
    - Audit every affected asset id.

132. [ ] Add asset bulk import redaction tests.
    - Verify imports never expose restricted cost, provider, precise location, title, lien, or incident fields to unauthorized users.
    - Verify row-level import errors redact sensitive values.
    - Add negative tests for permission bypass.
    - Treat redaction failure as release blocker.

133. [ ] Add asset bulk export redaction tests.
    - Verify exports redact cost, provider, precise location, title, lien, incident, claim, and accounting fields without permission.
    - Verify export audit records include filters, fields, row count, actor, and correlation id.
    - Add tests for each permission class.
    - Treat redaction failure as release blocker.

134. [ ] Add asset API subscriptions.
    - Support asset event subscriptions for assignment, maintenance, compliance, inspection, telematics, documents, holds, and incidents.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

135. [ ] Add asset integration contract tests.
    - Test telematics webhook payloads, assignment event payloads, maintenance event payloads, compliance event payloads, and export payloads.
    - Validate version, required fields, redaction, duplicate handling, and failure response behavior.
    - Cover external provider failure cases.
    - Document contract fixtures.

136. [ ] Add asset migration risk classification.
    - Classify asset migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

137. [ ] Add asset release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which asset features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

138. [ ] Add asset owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, maintenance, compliance, or finance owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

139. [ ] Add asset risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, telematics, and data quality risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

140. [ ] Add asset dependency labels.
    - Record dependencies between migrations, API routes, frontend views, documents, telematics, maintenance, compliance, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

141. [ ] Add asset production signoff checklist.
    - Require engineering, operations, maintenance, compliance, finance, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

142. [ ] Add asset manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, assignment, holds, maintenance, compliance, documents, telematics, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

143. [ ] Add asset data dictionary.
    - Define every asset field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, assignment, maintenance, compliance, document, telematics, utilization, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

144. [ ] Add asset canonical status glossary.
    - Define every machine status and operator-facing label.
    - Include asset status, hold status, maintenance status, compliance status, assignment status, telematics status, and inspection status.
    - Document allowed transitions where applicable.
    - Add tests for status label mapping.

145. [ ] Add asset seed and reference data policy.
    - Define allowed asset types, equipment classes, capability codes, hold codes, downtime codes, inspection result codes, and compliance document types.
    - Separate production reference data from local test fixtures.
    - Prevent demo seed data from appearing in production.
    - Document reference data ownership.

146. [ ] Add asset test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover owned, leased, carrier-owned, reefer, out-of-service, compliance hold, maintenance hold, assigned, retired, and telematics-enabled assets.
    - Ensure fixtures never use real customer, driver, carrier, credential, or financial data.
    - Document fixture refresh process.

147. [ ] Add asset observability dashboard.
    - Define where asset metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, assignment conflicts, maintenance holds, compliance holds, telematics failures, import failures, and export failures.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

148. [ ] Add asset rollback validation checklist.
    - Verify previous application revision can read asset routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify asset list, detail, assignment, maintenance, compliance, and document routes after rollback.
    - Document rollback validation evidence.

149. [ ] Add asset privacy and security review.
    - Review precise location, cost, ownership, title, lien, incident, claim, telematics provider, and document fields.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

150. [ ] Add asset operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, maintenance user, compliance user, asset manager, finance user, driver, admin, and read-only user.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

151. [ ] Add asset training and support notes.
    - Document how operators use directory, filters, inspector, assignments, holds, maintenance, compliance, documents, telematics, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

152. [ ] Add asset final definition of production ready.
    - Define the complete production-ready checklist for the Assets tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

153. [ ] Consolidate overlapping Assets tasks before implementation.
    - Review all Assets tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, and production-readiness requirements.
    - Renumber the task list after consolidation.
