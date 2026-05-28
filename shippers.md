# Shippers Completion Tasks

1. [ ] Add shipper create workflow.
    - Create `POST /api/shippers`.
    - Require shipper name, status, shipper type, owner, primary contact, and at least one pickup location or approved pending setup state.
    - Validate duplicate shipper names within company scope.
    - Write audit evidence for create.

2. [ ] Add shipper edit workflow.
    - Create `PATCH /api/shippers/:id`.
    - Support controlled updates to profile, status, owner, linked customers, pickup instructions, contacts, locations, and notes.
    - Reject cross-company edits.
    - Audit every changed field.

3. [ ] Add shipper status controls.
    - Support active, inactive, blocked, onboarding, needs review, archived, and restored states.
    - Require reason for blocked, needs review, and archived states.
    - Prevent new pickup use when shipper is blocked.
    - Audit status changes.

4. [ ] Add shipper type classification.
    - Support customer shipper, third-party shipper, warehouse, manufacturer, distributor, port/terminal shipper, cross-dock shipper, and other types.
    - Link type to pickup rules, access rules, and document requirements.
    - Show type labels consistently.
    - Add tests for type mapping.

5. [ ] Add linked customer support.
    - Link shippers to one or more customers.
    - Support customer-specific shipper rules.
    - Prevent cross-company customer links.
    - Audit customer-shipper links.

6. [ ] Add pickup locations.
    - Create `GET /api/shippers/:id/locations`.
    - Create `POST /api/shippers/:id/locations`.
    - Support default pickup facility, alternate pickup facilities, yard/spot instructions, geofence state, appointment state, and data quality state.
    - Link pickup locations to the Locations tab.

7. [ ] Add pickup location edit workflow.
    - Create `PATCH /api/shippers/:id/locations/:location_id`.
    - Validate linked location, default state, active state, instructions, and appointment settings.
    - Prevent duplicate default pickup location unless policy permits.
    - Audit pickup location changes.

8. [ ] Add shipping contacts.
    - Create `GET /api/shippers/:id/contacts`.
    - Create `POST /api/shippers/:id/contacts`.
    - Support shipping office, appointment desk, warehouse supervisor, guard shack, after-hours, escalation, and billing/admin contacts.
    - Support preferred communication method, inactive, and do-not-contact flags.

9. [ ] Add shipping contact edit workflow.
    - Create `PATCH /api/shippers/:id/contacts/:contact_id`.
    - Validate email, phone, preferred method, role, active state, and do-not-contact state.
    - Permission-gate sensitive contact fields.
    - Audit contact changes.

10. [ ] Add pickup rules.
    - Create `GET /api/shippers/:id/pickup-rules`.
    - Create `PUT /api/shippers/:id/pickup-rules`.
    - Support appointment required, FCFS allowed, pickup window rules, early pickup allowed, late pickup handling, reschedule rules, cutoff time, check-in requirements, pickup number required, PO/reference required, driver ID required, seal requirements, scale requirements, and lumper/pallet rules.
    - Audit pickup rule changes.

11. [ ] Add appointment rules.
    - Support appointment method, appointment contact, scheduling lead time, confirmation number requirements, scheduling portal URL, credentials reference, and appointment failure handling.
    - Store credential references only, not raw credentials.
    - Surface missing appointment setup blockers.
    - Audit appointment rule changes.

12. [ ] Add dock and access rules.
    - Create `GET /api/shippers/:id/access-rules`.
    - Create `PUT /api/shippers/:id/access-rules`.
    - Support dock count, dock hours, trailer drop, overnight parking, PPE, gate/security instructions, truck entrance, no-idling rules, hazmat restrictions, reefer plug-in, load securement requirements, and driver amenities.
    - Audit access rule changes.

13. [ ] Add restricted facility instructions.
    - Store gate code, security instructions, restricted routing notes, and sensitive dock instructions as permission-gated fields.
    - Redact restricted instructions in list, inspector, export, and audit.
    - Require reason for editing restricted instructions.
    - Add redaction tests.

14. [ ] Add commodity rules.
    - Create `GET /api/shippers/:id/commodity-rules`.
    - Create `PUT /api/shippers/:id/commodity-rules`.
    - Support common commodities, restricted commodities, hazmat state, temperature requirements, packaging type, pallet exchange rules, high-value freight rules, food-grade requirements, seal rules, and weight verification.
    - Audit commodity rule changes.

15. [ ] Add packaging rules.
    - Store palletized, floor-loaded, slip sheet, crate, drum, tote, roll, loose, and custom packaging profiles.
    - Link packaging rules to equipment and document requirements.
    - Surface packaging conflicts in New Load.
    - Audit packaging changes.

16. [ ] Add shipper document requirements.
    - Create `GET /api/shippers/:id/document-requirements`.
    - Create `PUT /api/shippers/:id/document-requirements`.
    - Support pickup BOL, packing list, PO, pickup confirmation, scale ticket, temperature log, seal record, hazmat papers, and custom shipper documents.
    - Link requirements to Loads and Documents.

17. [ ] Add shipper documents.
    - Link facility instructions, routing guides, security procedures, dock maps, appointment instructions, photos, permits, and custom shipper documents.
    - Use Documents scan and permission rules.
    - Show blocked document states.
    - Audit document links.

18. [ ] Add load defaults.
    - Create `GET /api/shippers/:id/load-defaults`.
    - Create `PUT /api/shippers/:id/load-defaults`.
    - Support default origin, customer, commodity, equipment, mode, pickup contact, pickup instructions, required references, required documents, service rules, and customer update rules.
    - Apply defaults in New Load.

19. [ ] Add required reference rules.
    - Store required reference names, validation patterns, length rules, uniqueness rules, and effective dates.
    - Validate references in New Load and tender intake.
    - Return operator-facing validation errors.
    - Audit reference rule changes.

20. [ ] Add shipper geofence support.
    - Link shipper pickup locations to geofences.
    - Show geofence state and confidence.
    - Use geofence data for pickup arrival, departure, and detention support.
    - Audit manual geofence overrides.

21. [ ] Add pickup check-in workflow.
    - Track check-in time, check-out time, driver, load, appointment, guard shack status, dock assignment, and exceptions.
    - Link check-in/out to Tracking and detention.
    - Support manual correction with audit.
    - Add tests for check-in/out state.

22. [ ] Add pickup load history.
    - Show recent pickup loads for the selected shipper.
    - Include load number, customer, carrier, pickup appointment, arrival, departure, dwell time, and status.
    - Link to `/loads/:id`.
    - Keep history company-scoped.

23. [ ] Add open pickup loads view.
    - Show current open loads tied to the shipper.
    - Support appointment, status, carrier, customer, and pickup date filters.
    - Link to Loads and Tracking.
    - Keep rows bounded.

24. [ ] Add shipper performance summary.
    - Create `GET /api/shippers/:id/performance`.
    - Show pickups completed, on-time pickup rate, missed pickup rate, average dwell, detention frequency, reschedule frequency, document readiness, appointment reliability, load count trend, and issue count.
    - Permission-gate financial detention metrics.
    - Add tests for scorecard calculations.

25. [ ] Add detention analytics by shipper.
    - Calculate average dwell, detention frequency, detention cost when permissioned, and trend by shipper and pickup location.
    - Show analytics in the shipper inspector.
    - Link detention records to Loads and Accounting.
    - Permission-gate financial metrics.

26. [ ] Add missed pickup analytics.
    - Track missed pickup count, reason, carrier, customer, location, appointment state, and recovery action.
    - Link missed pickups to Tasks and Tracking.
    - Show missed pickup rate in directory and inspector.
    - Add tests for missed pickup classification.

27. [ ] Add shipper risk flags.
    - Calculate risk from blocked status, missing pickup location, missing contact, missing hours, appointment required without method, missing documents, high detention, missed pickups, duplicate candidate, and restricted commodity conflicts.
    - Show risk flags in table and inspector.
    - Keep labels operator-facing.
    - Add tests for risk mapping.

28. [ ] Add shipper data quality checks.
    - Detect missing required fields, invalid linked customer, missing pickup location, invalid contact, missing pickup rules, missing access rules, missing document requirements, duplicate candidate, and invalid load defaults.
    - Report issues by owner, customer, location, and status.
    - Link issues to correction workflows.
    - Add tests for issue generation.

29. [ ] Add blocked shipper workflow.
    - Mark shipper blocked with reason, owner, effective date, and optional expiration.
    - Prevent new pickup use while blocked.
    - Allow authorized restore with reason.
    - Audit block and restore actions.

30. [ ] Add needs-review workflow.
    - Mark shippers as needs review from data quality checks, operator action, stale review policy, or performance risk.
    - Route review tasks to owner.
    - Track review completion and next review date.
    - Audit review outcomes.

31. [ ] Add shipper archive workflow.
    - Archive shippers without breaking historical loads.
    - Prevent archived shippers from new operational use.
    - Support restore with reason.
    - Audit archive and restore.

32. [ ] Add shipper duplicate detection.
    - Detect duplicate legal name, DBA, linked customer, pickup location, contact, and external id within company scope.
    - Provide merge review workflow.
    - Do not auto-merge records.
    - Audit duplicate review actions.

33. [ ] Add shipper merge workflow.
    - Create controlled merge route.
    - Require admin permission.
    - Show affected loads, customers, locations, contacts, documents, tasks, rules, defaults, and audit records before merge.
    - Write irreversible merge audit evidence.

34. [ ] Add shipper tasks integration.
    - Link shipper records to open tasks.
    - Support create task from shipper inspector.
    - Prevent duplicate active tasks for the same shipper condition.
    - Show task count in directory.

35. [ ] Add shipper import validation.
    - Create `POST /api/shippers/import/validate`.
    - Validate CSV columns, required fields, duplicate shippers, invalid linked customers, invalid locations, invalid contacts, invalid pickup rules, invalid access rules, and invalid load defaults.
    - Return row-level errors.
    - Do not write records during validation.

36. [ ] Add shipper import execution.
    - Create `POST /api/shippers/import`.
    - Require prior validation token.
    - Support idempotency.
    - Audit import results.

37. [ ] Add shipper export.
    - Create `GET /api/shippers/export`.
    - Respect active filters and permissions.
    - Redact restricted instructions, sensitive contacts, credential references, and internal notes when permission is missing.
    - Audit export actions.

38. [ ] Add shipper permissions.
    - Define read, create, update, contact, pickup rule, access rule, commodity rule, document requirement, load default, restricted instruction, export, merge, archive, and admin permissions.
    - Enforce permissions in backend routes.
    - Enforce permissions in frontend controls.
    - Add permission tests.

39. [ ] Add shipper tenant isolation tests.
    - Verify shippers are scoped by company.
    - Reject cross-company profile, contact, location, customer link, pickup rule, access rule, commodity rule, document requirement, load default, and export access.
    - Verify guessed ids fail safely.
    - Add negative tests.

40. [ ] Add shipper database tables.
    - Create migrations for shippers, shipper contacts, shipper locations, pickup rules, access rules, commodity rules, document requirements, load defaults, notes, performance snapshots, and audit events.
    - Include company scope on every table.
    - Add foreign keys where safe.
    - Add rollback notes.

41. [ ] Add shipper indexes.
    - Index company, shipper name, status, type, linked customer, default pickup location, owner, appointment required, last pickup, updated date, and risk state.
    - Add search indexes for legal name, DBA, contact, location, customer, commodity, and external id.
    - Document expected query plans.
    - Verify pagination performance.

42. [ ] Add backend shipper list route.
    - Implement `GET /api/shippers`.
    - Support filters, sorting, cursor pagination, and permission-aware fields.
    - Return stable response envelope.
    - Add route tests.

43. [ ] Add backend shipper detail route.
    - Implement `GET /api/shippers/:id`.
    - Hydrate profile, contacts, locations, pickup rules, access rules, commodity rules, document requirements, load defaults, pickup history, performance, risk summary, and audit summary.
    - Keep expensive sections bounded.
    - Add not-found and cross-company tests.

44. [ ] Add frontend shipper API types.
    - Define shipper list response, shipper detail response, contact, location, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, activity, and error types.
    - Default optional arrays to empty.
    - Keep nullable fields explicit.
    - Add deserialization tests.

45. [ ] Add shipper command bar.
    - Include search, status, customer, pickup location, appointment required, missing hours, missing documents, blocked, needs review, detention risk, owner, risk, sort, refresh, export, and new shipper controls.
    - Keep controls compact.
    - Persist state in URL.
    - Disable controls when permission is missing.

46. [ ] Add shipper inspector sections.
    - Add Profile, Customers, Pickup Locations, Contacts, Pickup Rules, Appointments, Access, Commodities, Documents, Load Defaults, Pickup History, Performance, Tasks, Activity, and Audit sections.
    - Keep sections dense and scannable.
    - Avoid nested cards.
    - Preserve scroll position where practical.

47. [ ] Add shipper error handling.
    - Use terse operator-facing errors.
    - Return stable machine error codes.
    - Include correlation id in backend responses.
    - Do not expose stack traces or secrets.

48. [ ] Add idempotency for shipper mutations.
    - Require idempotency key for create, update, contact, location, pickup rule, access rule, commodity rule, document requirement, load default, block, archive, restore, import, merge, and export actions.
    - Store request hash and response summary.
    - Prevent duplicate side effects.
    - Add replay tests.

49. [ ] Add CSRF protection for shipper mutations.
    - Require `x-sabertms-csrf: shippers.v1`.
    - Reject missing or invalid CSRF headers.
    - Document frontend header usage.
    - Add negative tests.

50. [ ] Add shipper validation errors.
    - Define stable errors for missing name, invalid type, invalid status, duplicate shipper, invalid linked customer, invalid pickup location, invalid contact, invalid pickup rule, invalid access rule, invalid commodity rule, invalid document requirement, invalid load default, blocked shipper, permission denied, and cross-company forbidden.
    - Use the same errors in frontend validation where possible.
    - Avoid vague server failure messages.
    - Add tests for every validation error.

51. [ ] Add shipper audit events.
    - Persist audit events for all shipper mutations.
    - Include actor, company, route, operation, shipper id, field changes, idempotency key, correlation id, and timestamp.
    - Redact sensitive values.
    - Add tests for audit creation.

52. [ ] Add shipper monitoring metrics.
    - Emit list query latency, detail query latency, mutation failures, export row count, import failures, duplicate detections, blocked shippers, pickup rule blockers, and data quality issues.
    - Include route and company-safe labels.
    - Document thresholds.
    - Add log target names.

53. [ ] Add shipper monitoring alerts.
    - Alert on high error rate, slow queries, failed imports, failed exports, duplicate spike, blocked shipper spike, data quality issue spike, missed pickup spike, and cross-company access attempts.
    - Assign owner and severity.
    - Document response steps.
    - Add production blocker when alerts lack owners.

54. [ ] Add shipper performance budgets.
    - Define p95 and p99 budgets for list, detail, filters, pickup history, performance hydration, export, import validation, and mutations.
    - Document expected record volume.
    - Add query-plan verification.
    - Block release if budgets are not met.

55. [ ] Add shipper browser support checks.
    - Verify table scrolling, inspector scrolling, forms, modals, filters, and exports in supported browsers.
    - Verify mobile remains usable.
    - Avoid overlapping text and controls.
    - Document unsupported browser behavior.

56. [ ] Add shipper accessibility checks.
    - Target WCAG AA.
    - Ensure keyboard navigation for table, filters, inspector sections, forms, and modals.
    - Add visible focus states.
    - Ensure labels and errors are screen-reader usable.

57. [ ] Add shipper production runbook.
    - Document shipper route failures, pickup rule failures, data quality failures, import failures, export failures, duplicate merge issues, blocked shipper issues, and performance hydration failures.
    - Include diagnosis steps.
    - Include rollback or forward-fix steps.
    - Include smoke checks.

58. [ ] Add shipper post-deploy smoke test.
    - Verify authenticated session.
    - Verify shipper list.
    - Verify shipper detail.
    - Verify contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, pickup history, and performance sections.
    - Verify permission-gated restricted instructions and credential references.

59. [ ] Add shipper release blockers.
    - Block release on failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, invalid pickup rule behavior, or failed smoke checks.
    - Document blockers in a production checklist.
    - Require signoff before deploy.
    - Keep blockers current as tasks are completed.

60. [ ] Add shipper route documentation.
    - Record every implemented Shippers browser route and API route in `apiroutes.md`.
    - Include request fields, response fields, permissions, stable errors, audit requirements, and route dependencies.
    - Update docs whenever routes change.
    - Treat missing route docs as a production blocker.

61. [ ] Add shipper acceptance criteria.
    - Define done criteria for directory, profile, linked customers, pickup locations, contacts, pickup rules, appointments, access, commodity rules, documents, load defaults, pickup history, performance, permissions, import, export, and monitoring.
    - Keep criteria measurable.
    - Link criteria to tests.
    - Review before production release.

62. [ ] Add shipper lifecycle state machine.
    - Define allowed transitions between active, inactive, blocked, onboarding, needs review, archived, and restored states.
    - Reject blocked transitions with stable errors.
    - Document transition side effects.
    - Add state machine tests.

63. [ ] Add shipper approval matrix.
    - Define approvers by shipper type, risk level, blocked state, customer override, carrier restriction, restricted instructions, and pickup rule changes.
    - Route approvals to the correct owner.
    - Prevent unauthorized approvals.
    - Audit approval matrix changes.

64. [ ] Add shipper master data governance.
    - Define source of truth for shipper master data.
    - Assign data steward and accountable owner fields.
    - Require approval for governed field changes.
    - Audit governance decisions.

65. [ ] Add field-level shipper change history.
    - Store previous value, new value, actor, timestamp, route, and reason for key shipper fields.
    - Redact sensitive previous and new values when permission is missing.
    - Show change history in the shipper inspector.
    - Add tests for change history redaction.

66. [ ] Add canonical shipper status and type glossary.
    - Define every machine status, machine type, and operator-facing label.
    - Include lifecycle, pickup rule, access, document, commodity, review, and risk states.
    - Document allowed transitions where applicable.
    - Add tests for label mapping.

67. [ ] Add shipper seed and reference data policy.
    - Define allowed shipper types, status codes, pickup rule codes, access rule codes, commodity rule codes, document requirement codes, and review reason codes.
    - Separate production reference data from local test fixtures.
    - Prevent demo seed data from appearing in production.
    - Document reference data ownership.

68. [ ] Add shipper role matrix.
    - Define roles for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users.
    - Map each role to shipper permissions.
    - Document restricted fields by role.
    - Add permission matrix tests.

69. [ ] Add shipper data retention policy.
    - Define retention periods for profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, notes, and audit.
    - Respect legal hold overrides.
    - Document purge eligibility.
    - Add tests for retention classification.

70. [ ] Add shipper purge workflow.
    - Require admin permission and retention eligibility.
    - Preview affected records before purge.
    - Block purge when legal hold or active operational references exist.
    - Audit purge decisions.

71. [ ] Add shipper legal hold.
    - Support legal hold state, reason, owner, effective date, and release approval.
    - Block purge and destructive edits while legal hold is active.
    - Surface legal hold in the inspector.
    - Audit legal hold changes.

72. [ ] Add shipper API versioning.
    - Version shipper API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

73. [ ] Add shipper sandbox record policy.
    - Mark sandbox and test shipper records explicitly.
    - Prevent sandbox shippers from production loads, exports, pickup automations, EDI/API mappings, and customer notifications.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.

74. [ ] Add customer-specific shipper overrides.
    - Store customer-specific pickup rules, access rules, document requirements, load defaults, notification preferences, and appointment behavior.
    - Apply overrides only for matching customer and shipper combinations.
    - Surface conflicts before load creation.
    - Audit customer-specific override changes.

75. [ ] Add carrier-specific shipper restrictions.
    - Store carrier-specific pickup restrictions, access limits, blocked carriers, preferred carriers, and appointment handling rules.
    - Evaluate restrictions during carrier assignment.
    - Surface blockers in Loads and New Load.
    - Audit carrier-specific restriction changes.

76. [ ] Add facility safety requirements.
    - Store PPE requirements, safety training requirements, check-in safety rules, dock safety notes, and incident escalation.
    - Show driver-facing safety requirements where permissioned.
    - Link safety requirements to pickup instructions.
    - Audit safety requirement changes.

77. [ ] Add facility security requirements.
    - Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact.
    - Permission-gate sensitive security fields.
    - Link security requirements to pickup instructions.
    - Audit security requirement changes.

78. [ ] Add pickup appointment scheduling integration.
    - Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state.
    - Link scheduling integration to New Load, Loads, and Tracking.
    - Surface scheduling failures without exposing credentials.
    - Audit integration changes.

79. [ ] Add EDI/API tender intake shipper mapping.
    - Map inbound tender shipper fields to known shipper records and pickup locations.
    - Detect unknown, ambiguous, or conflicting shipper mappings.
    - Route mapping failures to EDI / Tenders review.
    - Audit mapping decisions.

80. [ ] Add shipper API subscriptions.
    - Support shipper event subscriptions for profile changes, pickup rule changes, access rule changes, document requirement changes, load defaults, pickup events, and data quality issues.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

81. [ ] Add shipper webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

82. [ ] Add shipper migration risk classification.
    - Classify shipper migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

83. [ ] Add shipper release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which shipper features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

84. [ ] Add shipper owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

85. [ ] Add shipper risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

86. [ ] Add shipper dependency labels.
    - Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

87. [ ] Add shipper production signoff checklist.
    - Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

88. [ ] Add shipper manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

89. [ ] Add shipper data dictionary.
    - Define every shipper field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

90. [ ] Add shipper observability dashboard.
    - Define where shipper metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

91. [ ] Add shipper rollback validation checklist.
    - Verify previous application revision can read shipper routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback.
    - Document rollback validation evidence.

92. [ ] Add shipper privacy and security review.
    - Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

93. [ ] Add shipper operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

94. [ ] Add shipper training and support notes.
    - Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

95. [ ] Add shipper test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers.
    - Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data.
    - Document fixture refresh process.

96. [ ] Add shipper stale data review cycle.
    - Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy.
    - Route stale data reviews to shipper owners.
    - Track review completion and next review date.
    - Audit review outcomes.

97. [ ] Add shipper data ownership labels.
    - Label each shipper section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

98. [ ] Add shipper final definition of production ready.
    - Define the complete production-ready checklist for the Shippers tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

99. [ ] Consolidate overlapping Shipper tasks before implementation.
    - Review all Shipper tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements.
    - Renumber the task list after consolidation.
