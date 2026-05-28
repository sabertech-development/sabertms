# Locations Completion Tasks

1. [ ] Build the Locations tab shell.
    - Add the `/locations` browser route.
    - Use the authenticated Saber TMS app layout and left navigation.
    - Render loading, empty, error, and permission-denied states.
    - Do not render demo or placeholder location records.

2. [ ] Build the location directory table.
    - Show location name, location type, status, address, city, state, ZIP, timezone, primary contact, linked customer, linked carrier, appointment required, hours status, dock restrictions, geofence status, last load, open loads, risk flags, and owner.
    - Keep the table compact and horizontally scrollable.
    - Preserve selected location state in the URL.
    - Add tests for row mapping.

3. [ ] Add location directory filters.
    - Support location type, status, state, region, customer, carrier, appointment required, missing hours, missing geocode, geofence missing, blocked, needs review, and owner filters.
    - Persist filters in the URL.
    - Clear individual filters without resetting the full view.
    - Add tests for filter route state.

4. [ ] Add location sorting and pagination.
    - Support stable sort keys for name, type, status, city, state, timezone, last load, open loads, owner, risk, and updated date.
    - Use bounded page sizes.
    - Preserve selected location across refresh and pagination.
    - Add tests for sort and cursor handling.

5. [ ] Add location profile inspector.
    - Show facility name, legal/entity name, location type, status, address, timezone, geocode state, geofence radius, primary contact, after-hours contact, linked customers, linked carriers, owner, notes, dispatch instructions, and audit summary.
    - Permission-gate precise coordinates and restricted instructions.
    - Link related loads, documents, tasks, customers, carriers, and audit history.
    - Avoid verbose explanatory text.

6. [ ] Add location create workflow.
    - Create `POST /api/locations`.
    - Require facility name, location type, status, address, city, state, postal code, country, and timezone or geocode lookup.
    - Validate duplicate locations within company scope.
    - Write audit evidence for create.

7. [ ] Add location edit workflow.
    - Create `PATCH /api/locations/:id`.
    - Support controlled updates to profile, status, address, timezone, contacts, instructions, owner, and links.
    - Reject cross-company edits.
    - Audit every changed field.

8. [ ] Add location status controls.
    - Support active, inactive, blocked, needs review, archived, and geocode review states.
    - Require reason for blocked, needs review, and archived states.
    - Prevent new operational use when location is blocked.
    - Audit status changes.

9. [ ] Add location type classification.
    - Support shipper, receiver, yard, terminal, port, rail ramp, warehouse, cross-dock, shop, customer facility, carrier facility, and other types.
    - Link type to appointment, access, geofence, and load workflow behavior.
    - Show type labels consistently.
    - Add tests for type mapping.

10. [ ] Add address validation.
    - Validate street, city, state, postal code, country, and address completeness.
    - Store normalized address and original entered address.
    - Flag invalid or incomplete addresses.
    - Add correction workflow for invalid addresses.

11. [ ] Add geocode lookup.
    - Store latitude, longitude, confidence, geocode source, and lookup timestamp.
    - Permission-gate precise coordinates.
    - Flag missing or low-confidence geocodes.
    - Audit geocode updates.

12. [ ] Add timezone lookup.
    - Derive timezone from geocode or validated address.
    - Allow manual timezone override with reason.
    - Flag invalid timezone.
    - Add tests for timezone handling.

13. [ ] Add duplicate location detection.
    - Detect duplicate normalized address, facility name, coordinates, linked customer, and linked carrier.
    - Provide merge review workflow.
    - Do not auto-merge records.
    - Audit duplicate review actions.

14. [ ] Add location merge workflow.
    - Create controlled merge route.
    - Require admin permission.
    - Show affected loads, customers, carriers, documents, tasks, geofence events, and audit records before merge.
    - Write irreversible merge audit evidence.

15. [ ] Add location contacts.
    - Create `GET /api/locations/:id/contacts`.
    - Create `POST /api/locations/:id/contacts`.
    - Support shipping, receiving, appointment desk, guard shack, dock supervisor, after-hours, billing/admin, and escalation contacts.
    - Support preferred communication method, inactive, and do-not-contact flags.

16. [ ] Add location contact edit workflow.
    - Create `PATCH /api/locations/:id/contacts/:contact_id`.
    - Validate email, phone, preferred method, role, active state, and do-not-contact state.
    - Permission-gate sensitive contact fields.
    - Audit contact changes.

17. [ ] Add location hours.
    - Create `GET /api/locations/:id/hours`.
    - Create `PUT /api/locations/:id/hours`.
    - Support standard business hours, shipping hours, receiving hours, appointment hours, guard shack hours, lunch windows, weekends, holidays, blackout dates, and temporary closures.
    - Audit hours changes.

18. [ ] Add location calendar support.
    - Support location-specific holidays, temporary closures, blackout dates, and special operating windows.
    - Link calendars to appointment, detention, tracking, and tasks logic.
    - Validate overlapping or impossible calendar entries.
    - Add tests for calendar behavior.

19. [ ] Add appointment rules.
    - Create `GET /api/locations/:id/appointment-rules`.
    - Create `PUT /api/locations/:id/appointment-rules`.
    - Support appointment required, FCFS allowed, method, scheduling lead time, reschedule rules, late arrival rules, cutoff times, check-in requirements, confirmation number requirements, contact, and scheduling portal URL.
    - Audit appointment rule changes.

20. [ ] Add appointment credential reference handling.
    - Store credential references only, not raw credentials.
    - Permission-gate portal credential references.
    - Surface missing credential reference when scheduling requires it.
    - Audit credential reference changes.

21. [ ] Add dock and access rules.
    - Create `GET /api/locations/:id/access-rules`.
    - Create `PUT /api/locations/:id/access-rules`.
    - Support dock count, dock hours, trailer drop, overnight parking, driver restroom, lumper requirement, scale on site, pallet exchange, load locks, straps, PPE, truck route notes, hazmat restrictions, and reefer plug-in availability.
    - Audit access rule changes.

22. [ ] Add restricted access instructions.
    - Store gate code, security instructions, restricted routing notes, and sensitive facility instructions as permission-gated fields.
    - Redact restricted instructions in list, inspector, export, and audit.
    - Require reason for editing restricted instructions.
    - Add redaction tests.

23. [ ] Add location geofence.
    - Create `GET /api/locations/:id/geofence`.
    - Create `PUT /api/locations/:id/geofence`.
    - Support center latitude, center longitude, radius, confidence, enabled state, and source.
    - Validate impossible coordinates and radius.
    - Audit geofence changes.

24. [ ] Add geofence entry and exit events.
    - Track entry, exit, arrival candidate, departure candidate, yard arrival, yard departure, detention start candidate, and exception events.
    - Link events to loads and tracking.
    - Suppress duplicate events.
    - Add tests for event classification.

25. [ ] Add auto-arrival candidate support.
    - Use geofence and tracking data to propose arrival and departure candidates.
    - Require operator confirmation before mutation where policy requires it.
    - Link candidates to Tracking.
    - Audit confirmation or rejection.

26. [ ] Add detention support.
    - Use appointment windows, geofence events, and arrival/departure events to support detention start and end.
    - Surface detention risk and dwell time in location history.
    - Link detention to Loads and Accounting where applicable.
    - Add tests for detention timing.

27. [ ] Add linked customers.
    - Link locations to one or more customers.
    - Show customer-specific rules for each linked customer.
    - Prevent cross-company customer links.
    - Audit customer-location links.

28. [ ] Add linked carriers.
    - Link locations to one or more carriers.
    - Show carrier-specific terminal, yard, or shop relationships.
    - Prevent cross-company carrier links.
    - Audit carrier-location links.

29. [ ] Add location load history.
    - Create `GET /api/locations/:id/load-history`.
    - Show recent pickup, delivery, yard, terminal, and shop load activity.
    - Include load number, customer, carrier, appointment, arrival, departure, dwell time, and status.
    - Link to `/loads/:id`.

30. [ ] Add location open loads view.
    - Show current open loads tied to the location.
    - Support pickup, delivery, yard, terminal, and appointment filters.
    - Link to Loads and Tracking.
    - Keep rows bounded.

31. [ ] Add location documents.
    - Link facility instructions, routing guides, security procedures, dock maps, appointment instructions, photos, permits, and custom documents.
    - Use Documents scan and permission rules.
    - Show blocked document states.
    - Audit document links.

32. [ ] Add location instruction management.
    - Support internal dispatch instructions and driver-facing instructions.
    - Permission-gate restricted instructions.
    - Link instructions to Loads and New Load.
    - Audit instruction changes.

33. [ ] Add location risk flags.
    - Calculate risk from missing geocode, invalid timezone, missing hours, appointment required without method, no contact, blocked status, duplicate candidate, high detention, frequent missed appointments, low address confidence, and missing restrictions.
    - Show risk flags in table and inspector.
    - Keep labels operator-facing.
    - Add tests for risk mapping.

34. [ ] Add location data quality checks.
    - Detect missing required fields, invalid address, invalid timezone, missing geocode, missing hours, duplicate candidate, missing appointment contact, missing access rules, and impossible coordinates.
    - Report issues by owner, customer, carrier, type, and region.
    - Link issues to correction workflows.
    - Add tests for issue generation.

35. [ ] Add location blocked workflow.
    - Mark location blocked with reason, owner, effective date, and optional expiration.
    - Prevent new operational use while blocked.
    - Allow authorized restore with reason.
    - Audit block and restore actions.

36. [ ] Add location needs-review workflow.
    - Mark locations as needs review from data quality checks, operator action, or stale review policy.
    - Route review tasks to owner.
    - Track review completion and next review date.
    - Audit review outcomes.

37. [ ] Add location archive workflow.
    - Archive locations without breaking historical loads.
    - Prevent archived locations from new operational use.
    - Support restore with reason.
    - Audit archive and restore.

38. [ ] Add location tasks integration.
    - Link location records to open tasks.
    - Support create task from location inspector.
    - Prevent duplicate active tasks for the same location condition.
    - Show task count in directory.

39. [ ] Add location import validation.
    - Create `POST /api/locations/import/validate`.
    - Validate CSV columns, required fields, duplicate locations, invalid addresses, invalid timezones, invalid contacts, invalid hours, invalid geofence, and invalid location type.
    - Return row-level errors.
    - Do not write records during validation.

40. [ ] Add location import execution.
    - Create `POST /api/locations/import`.
    - Require prior validation token.
    - Support idempotency.
    - Audit import results.

41. [ ] Add location export.
    - Create `GET /api/locations/export`.
    - Respect active filters and permissions.
    - Redact precise coordinates, restricted instructions, credential references, and sensitive contacts when permission is missing.
    - Audit export actions.

42. [ ] Add location permissions.
    - Define read, create, update, contact, hours, appointment, access, geofence, restricted instructions, export, merge, archive, and admin permissions.
    - Enforce permissions in backend routes.
    - Enforce permissions in frontend controls.
    - Add permission tests.

43. [ ] Add location tenant isolation tests.
    - Verify locations are scoped by company.
    - Reject cross-company profile, contact, hours, appointment, access, geofence, document, linked customer, linked carrier, and export access.
    - Verify guessed ids fail safely.
    - Add negative tests.

44. [ ] Add location database tables.
    - Create migrations for locations, contacts, hours, calendars, appointment rules, access rules, geofences, geofence events, linked customers, linked carriers, documents, notes, and audit events.
    - Include company scope on every table.
    - Add foreign keys where safe.
    - Add rollback notes.

45. [ ] Add location indexes.
    - Index company, name, type, status, city, state, postal code, timezone, owner, customer link, carrier link, geocode state, and updated date.
    - Add search indexes for facility name, address, city, state, postal code, contact, customer, and carrier.
    - Document expected query plans.
    - Verify pagination performance.

46. [ ] Add backend location list route.
    - Implement `GET /api/locations`.
    - Support filters, sorting, cursor pagination, and permission-aware fields.
    - Return stable response envelope.
    - Add route tests.

47. [ ] Add backend location detail route.
    - Implement `GET /api/locations/:id`.
    - Hydrate profile, contacts, hours, calendars, appointment rules, access rules, geofence, linked customers, linked carriers, load history, documents, risk summary, and audit summary.
    - Keep expensive sections bounded.
    - Add not-found and cross-company tests.

48. [ ] Add frontend location API types.
    - Define location list response, location detail response, contact, hours, calendar, appointment rules, access rules, geofence, linked customer, linked carrier, document, load history, activity, and error types.
    - Default optional arrays to empty.
    - Keep nullable fields explicit.
    - Add deserialization tests.

49. [ ] Add location command bar.
    - Include search, type, status, state, region, customer, carrier, appointment required, missing hours, missing geocode, geofence missing, owner, risk, sort, refresh, export, and new location controls.
    - Keep controls compact.
    - Persist state in URL.
    - Disable controls when permission is missing.

50. [ ] Add location inspector sections.
    - Add Profile, Address, Contacts, Hours, Calendar, Appointments, Access, Geofence, Loads, Customers, Carriers, Documents, Tasks, Activity, and Audit sections.
    - Keep sections dense and scannable.
    - Avoid nested cards.
    - Preserve scroll position where practical.

51. [ ] Add location error handling.
    - Use terse operator-facing errors.
    - Return stable machine error codes.
    - Include correlation id in backend responses.
    - Do not expose stack traces or secrets.

52. [ ] Add idempotency for location mutations.
    - Require idempotency key for create, update, contact, hours, calendar, appointment, access, geofence, link, document, block, archive, restore, import, merge, and export actions.
    - Store request hash and response summary.
    - Prevent duplicate side effects.
    - Add replay tests.

53. [ ] Add CSRF protection for location mutations.
    - Require `x-sabertms-csrf: locations.v1`.
    - Reject missing or invalid CSRF headers.
    - Document frontend header usage.
    - Add negative tests.

54. [ ] Add location validation errors.
    - Define stable errors for missing name, invalid type, invalid status, invalid address, invalid timezone, duplicate location, invalid contact, invalid hours, invalid appointment rule, invalid access rule, invalid geofence, blocked location, permission denied, and cross-company forbidden.
    - Use the same errors in frontend validation where possible.
    - Avoid vague server failure messages.
    - Add tests for every validation error.

55. [ ] Add location audit events.
    - Persist audit events for all location mutations.
    - Include actor, company, route, operation, location id, field changes, idempotency key, correlation id, and timestamp.
    - Redact sensitive values.
    - Add tests for audit creation.

56. [ ] Add location monitoring metrics.
    - Emit list query latency, detail query latency, mutation failures, export row count, import failures, geocode failures, duplicate detections, blocked locations, and data quality issues.
    - Include route and company-safe labels.
    - Document thresholds.
    - Add log target names.

57. [ ] Add location monitoring alerts.
    - Alert on high error rate, slow queries, failed imports, failed exports, geocode failure spike, duplicate spike, blocked location spike, and cross-company access attempts.
    - Assign owner and severity.
    - Document response steps.
    - Add production blocker when alerts lack owners.

58. [ ] Add location performance budgets.
    - Define p95 and p99 budgets for list, detail, filters, geofence hydration, load history, export, import validation, and mutations.
    - Document expected record volume.
    - Add query-plan verification.
    - Block release if budgets are not met.

59. [ ] Add location browser support checks.
    - Verify table scrolling, inspector scrolling, forms, modals, filters, and exports in supported browsers.
    - Verify mobile remains usable.
    - Avoid overlapping text and controls.
    - Document unsupported browser behavior.

60. [ ] Add location accessibility checks.
    - Target WCAG AA.
    - Ensure keyboard navigation for table, filters, inspector sections, forms, and modals.
    - Add visible focus states.
    - Ensure labels and errors are screen-reader usable.

61. [ ] Add location production runbook.
    - Document location route failures, geocode failures, address validation failures, import failures, export failures, duplicate merge issues, geofence issues, and data quality failures.
    - Include diagnosis steps.
    - Include rollback or forward-fix steps.
    - Include smoke checks.

62. [ ] Add location post-deploy smoke test.
    - Verify authenticated session.
    - Verify location list.
    - Verify location detail.
    - Verify contacts, hours, appointment rules, access rules, geofence, linked customers, linked carriers, and load history sections.
    - Verify permission-gated coordinates and restricted instructions.

63. [ ] Add location release blockers.
    - Block release on failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, invalid geocode behavior, or failed smoke checks.
    - Document blockers in a production checklist.
    - Require signoff before deploy.
    - Keep blockers current as tasks are completed.

64. [ ] Add location route documentation.
    - Record every implemented Locations browser route and API route in `apiroutes.md`.
    - Include request fields, response fields, permissions, stable errors, audit requirements, and route dependencies.
    - Update docs whenever routes change.
    - Treat missing route docs as a production blocker.

65. [ ] Add location acceptance criteria.
    - Define done criteria for directory, profile, address/geocode, contacts, hours, calendar, appointments, access, geofence, linked customers, linked carriers, documents, permissions, import, export, and monitoring.
    - Keep criteria measurable.
    - Link criteria to tests.
    - Review before production release.

66. [ ] Add location lifecycle state machine.
    - Define allowed transitions between active, inactive, blocked, needs review, archived, geocode review, and restored states.
    - Reject blocked transitions with stable errors.
    - Document transition side effects.
    - Add state machine tests.

67. [ ] Add location approval matrix.
    - Define approvers by location type, risk level, blocked state, restricted instructions, geofence override, and customer/carrier link changes.
    - Route approvals to the correct owner.
    - Prevent unauthorized approvals.
    - Audit approval matrix changes.

68. [ ] Add location master data governance.
    - Define source of truth for location master data.
    - Assign data steward and accountable owner fields.
    - Require approval for governed field changes.
    - Audit governance decisions.

69. [ ] Add field-level location change history.
    - Store previous value, new value, actor, timestamp, route, and reason for key location fields.
    - Redact sensitive previous and new values when permission is missing.
    - Show change history in the location inspector.
    - Add tests for change history redaction.

70. [ ] Add canonical location status and type glossary.
    - Define every machine status, machine type, and operator-facing label.
    - Include lifecycle, geocode, appointment, access, geofence, risk, and review states.
    - Document allowed transitions where applicable.
    - Add tests for label mapping.

71. [ ] Add location seed and reference data policy.
    - Define allowed location types, status codes, access rule codes, appointment method codes, risk codes, and review reason codes.
    - Separate production reference data from local test fixtures.
    - Prevent demo seed data from appearing in production.
    - Document reference data ownership.

72. [ ] Add location role matrix.
    - Define roles for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users.
    - Map each role to location permissions.
    - Document restricted fields by role.
    - Add permission matrix tests.

73. [ ] Add location data retention policy.
    - Define retention periods for profile, contacts, hours, calendars, appointment rules, access rules, geofence events, documents, links, notes, and audit.
    - Respect legal hold overrides.
    - Document purge eligibility.
    - Add tests for retention classification.

74. [ ] Add location purge workflow.
    - Require admin permission and retention eligibility.
    - Preview affected records before purge.
    - Block purge when legal hold or active operational references exist.
    - Audit purge decisions.

75. [ ] Add location legal hold.
    - Support legal hold state, reason, owner, effective date, and release approval.
    - Block purge and destructive edits while legal hold is active.
    - Surface legal hold in the inspector.
    - Audit legal hold changes.

76. [ ] Add location API versioning.
    - Version location API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

77. [ ] Add location sandbox record policy.
    - Mark sandbox and test location records explicitly.
    - Prevent sandbox locations from production loads, exports, appointment automation, geofence automation, and customer notifications.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.

78. [ ] Add customer-specific location rules.
    - Store customer-specific appointment, access, document, geofence, detention, and instruction overrides.
    - Apply rules when the location is used for that customer.
    - Surface conflicts before load creation.
    - Audit customer-specific rule changes.

79. [ ] Add carrier-specific location rules.
    - Store carrier-specific check-in, access, yard, appointment, parking, and instruction rules.
    - Apply rules when the location is used with that carrier.
    - Surface conflicts before assignment.
    - Audit carrier-specific rule changes.

80. [ ] Add commodity and hazmat location restrictions.
    - Store prohibited commodities, restricted commodities, hazmat classes, handling requirements, and approval requirements.
    - Block or warn during New Load and assignment workflows.
    - Link restrictions to customer and carrier requirements.
    - Audit restriction decisions.

81. [ ] Add facility safety requirements.
    - Store PPE requirements, safety training requirements, check-in safety rules, dock safety notes, and incident escalation.
    - Show driver-facing safety requirements where permissioned.
    - Link safety requirements to load instructions.
    - Audit safety requirement changes.

82. [ ] Add facility security requirements.
    - Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact.
    - Permission-gate sensitive security fields.
    - Link security requirements to load instructions.
    - Audit security requirement changes.

83. [ ] Add facility check-in and check-out workflow.
    - Track check-in time, check-out time, driver, load, appointment, guard shack status, dock assignment, and exceptions.
    - Link check-in/out to Tracking and detention.
    - Support manual correction with audit.
    - Add tests for check-in/out state.

84. [ ] Add yard and terminal spot management.
    - Track yard zones, parking spots, dock doors, trailer positions, spot status, and yard move history.
    - Link spots to assets, loads, and geofence events.
    - Prevent conflicting spot assignments.
    - Audit spot changes.

85. [ ] Add port-specific location fields.
    - Store port code, terminal code, appointment system, cutoff rules, container rules, chassis rules, demurrage notes, and required credentials reference.
    - Link port fields to drayage and intermodal loads.
    - Permission-gate credential references.
    - Audit port field changes.

86. [ ] Add rail ramp-specific location fields.
    - Store ramp code, railroad, cutoff rules, grounding rules, chassis requirements, storage rules, and appointment method.
    - Link ramp fields to intermodal loads.
    - Surface ramp-specific blockers.
    - Audit rail ramp field changes.

87. [ ] Add facility appointment scheduling integration.
    - Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state.
    - Link scheduling integration to Loads and Tracking.
    - Surface scheduling failures without exposing credentials.
    - Audit integration changes.

88. [ ] Add geocode provider integration contract tests.
    - Test geocode lookup request, geocode response, failure response, low-confidence response, and timezone response contracts.
    - Validate redaction, duplicate handling, retry behavior, and stable errors.
    - Cover provider outage behavior.
    - Document contract fixtures.

89. [ ] Add map and deep-link support.
    - Provide map links for permitted users.
    - Support address, coordinate, and geofence deep links.
    - Redact precise coordinate links when permission is missing.
    - Add tests for map link generation.

90. [ ] Add weather and risk overlay.
    - Show weather risk, road risk, closure risk, and facility disruption state where available.
    - Link risk overlay to Tracking and appointment planning.
    - Keep unavailable risk data from blocking core location use.
    - Add tests for risk labels.

91. [ ] Add detention analytics by facility.
    - Calculate average dwell, detention frequency, detention cost when permissioned, and trend by location.
    - Show analytics in the location inspector.
    - Link detention records to Loads and Accounting.
    - Permission-gate financial metrics.

92. [ ] Add appointment performance scorecard.
    - Track appointment kept rate, missed appointments, reschedules, late arrivals, early arrivals, no-shows, and average wait time.
    - Show scorecard by location.
    - Link poor performance to Tasks.
    - Add tests for scorecard calculations.

93. [ ] Add facility congestion and dwell model.
    - Estimate congestion from open appointments, dwell history, active loads, geofence occupancy, and recent delays.
    - Surface congestion risk in the directory and inspector.
    - Link congestion to appointment planning.
    - Add tests for congestion state.

94. [ ] Add location notification rules.
    - Support notifications for missing geocode, invalid hours, appointment rule missing, geofence failure, blocked status, detention spike, missed appointment spike, and needs-review state.
    - Route notifications by owner, customer operations, carrier operations, or dispatcher.
    - Suppress duplicate active notifications.
    - Audit notification generation.

95. [ ] Add location API subscriptions.
    - Support location event subscriptions for profile changes, hours changes, appointment rules, access rules, geofence events, check-in/out, blocked state, and data quality issues.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

96. [ ] Add location webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

97. [ ] Add location migration risk classification.
    - Classify location migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

98. [ ] Add location release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which location features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

99. [ ] Add location owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, customer operations, carrier operations, compliance, or yard owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

100. [ ] Add location risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, geocode, geofence, yard, and data quality risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

101. [ ] Add location dependency labels.
    - Record dependencies between migrations, API routes, frontend views, geocode provider, geofence events, documents, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

102. [ ] Add location production signoff checklist.
    - Require engineering, operations, customer operations, carrier operations, compliance, yard, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, geocode behavior, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

103. [ ] Add location manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, contacts, hours, appointment rules, access rules, geofence, linked customers, linked carriers, documents, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

104. [ ] Add location data dictionary.
    - Define every location field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, hours, calendars, appointment rules, access rules, geofence, links, documents, load history, risk, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

105. [ ] Add location observability dashboard.
    - Define where location metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, geocode failures, geofence failures, duplicate detections, import failures, and export failures.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

106. [ ] Add location rollback validation checklist.
    - Verify previous application revision can read location routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify location list, detail, contacts, hours, appointment, access, geofence, and load history routes after rollback.
    - Document rollback validation evidence.

107. [ ] Add location privacy and security review.
    - Review precise location, restricted instructions, gate/security fields, credential references, contacts, geofence events, and customer/carrier links.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

108. [ ] Add location operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

109. [ ] Add location training and support notes.
    - Document how operators use directory, filters, inspector, address validation, contacts, hours, appointment rules, access rules, geofence, linked records, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

110. [ ] Add location test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover shipper, receiver, yard, terminal, port, rail ramp, warehouse, shop, blocked, missing geocode, geofence-enabled, and appointment-required locations.
    - Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data.
    - Document fixture refresh process.

111. [ ] Add location stale data review cycle.
    - Flag locations whose profile, contacts, hours, appointment rules, access rules, geofence, customer links, or carrier links have not been reviewed within policy.
    - Route stale data reviews to location owners.
    - Track review completion and next review date.
    - Audit review outcomes.

112. [ ] Add location data ownership labels.
    - Label each location section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

113. [ ] Add location final definition of production ready.
    - Define the complete production-ready checklist for the Locations tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, geocode behavior, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

114. [ ] Consolidate overlapping Location tasks before implementation.
    - Review all Location tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, geocode, geofence, data quality, and production-readiness requirements.
    - Renumber the task list after consolidation.
