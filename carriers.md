# Carriers Completion Tasks

1. [ ] Add carrier create workflow.
    - Create `POST /api/carriers`.
    - Require legal name, carrier status, owner, carrier type, dispatch contact, and either MC number, DOT number, or approved exemption.
    - Validate duplicate MC, DOT, SCAC, and carrier name within company scope.
    - Write audit evidence for create.

2. [ ] Add carrier edit workflow.
    - Create `PATCH /api/carriers/:id`.
    - Support controlled updates to profile, status, owner, contacts, remittance fields, operating regions, equipment, and notes.
    - Reject cross-company carrier edits.
    - Audit every changed field.

3. [ ] Add carrier status controls.
    - Support active, onboarding, inactive, blocked, compliance hold, insurance hold, do-not-use, and archived states.
    - Require reason for blocked, compliance hold, insurance hold, do-not-use, and archived states.
    - Prevent carrier assignment when status blocks dispatch.
    - Audit status changes.

4. [ ] Add carrier type classification.
    - Support motor carrier, drayage, intermodal, parcel, courier, broker partner, fleet partner, and other types.
    - Link carrier type to compliance requirements.
    - Link carrier type to assignment eligibility.
    - Add tests for carrier type labels.

5. [ ] Add carrier contacts.
    - Create `GET /api/carriers/:id/contacts`.
    - Create `POST /api/carriers/:id/contacts`.
    - Support dispatch, after-hours dispatch, tracking, billing, claims, safety, compliance, and executive escalation contacts.
    - Support preferred communication method, inactive, and do-not-contact flags.

6. [ ] Add carrier contact edit workflow.
    - Create `PATCH /api/carriers/:id/contacts/:contact_id`.
    - Validate email, phone, preferred method, role, active state, and do-not-contact state.
    - Permission-gate sensitive contact fields.
    - Audit contact changes.

7. [ ] Add carrier compliance summary.
    - Create `GET /api/carriers/:id/compliance`.
    - Show authority status, safety rating, FMCSA snapshot date, insurance expiration, cargo insurance, auto liability, general liability, W-9, carrier agreement, hazmat certification, customer-specific requirements, and compliance hold reason.
    - Surface expired, missing, and blocked compliance.
    - Link compliance state to assignment eligibility.

8. [ ] Add carrier compliance update workflow.
    - Create `PUT /api/carriers/:id/compliance`.
    - Validate authority state, safety rating, insurance dates, document links, and certification types.
    - Require reason for compliance hold.
    - Audit compliance changes.

9. [ ] Add carrier insurance verification.
    - Track cargo, auto liability, general liability, workers comp when applicable, policy numbers, insurer, expiration, coverage amount, and certificate document.
    - Surface expired and expiring insurance.
    - Put carrier on insurance hold when required.
    - Audit insurance verification.

10. [ ] Add FMCSA authority verification.
    - Store authority status, snapshot date, operating status, safety rating, out-of-service indicators, and verification source.
    - Surface verification failures.
    - Add manual override workflow with reason.
    - Audit authority checks and overrides.

11. [ ] Add carrier packet workflow.
    - Track packet sent, packet completed, W-9 received, insurance verified, authority verified, agreement signed, compliance approved, payment setup complete, tracking setup complete, and owner assigned.
    - Show onboarding progress in the inspector.
    - Link packet documents.
    - Audit packet state changes.

12. [ ] Add carrier documents.
    - Create `GET /api/carriers/:id/documents`.
    - Support carrier packet, W-9, insurance cert, operating authority, carrier agreement, hazmat cert, safety docs, banking/remittance docs, claims docs, and custom documents.
    - Link to Documents.
    - Permission-gate sensitive documents.

13. [ ] Add carrier document upload workflow.
    - Create `POST /api/carriers/:id/documents`.
    - Validate document type, file type, file size, linked carrier, and company scope.
    - Require virus scan before release.
    - Audit upload metadata.

14. [ ] Add carrier lanes.
    - Create `GET /api/carriers/:id/lanes`.
    - Create `POST /api/carriers/:id/lanes`.
    - Support preferred lanes, blocked lanes, operating regions, terminal locations, pricing notes, service restrictions, and seasonal notes.
    - Link lanes to Loads and carrier assignment.

15. [ ] Add carrier lane edit workflow.
    - Create `PATCH /api/carriers/:id/lanes/:lane_id`.
    - Validate origin, destination, region, lane type, active state, and restriction state.
    - Prevent assignment on blocked lanes unless overridden by permissioned user.
    - Audit lane changes.

16. [ ] Add carrier capacity profile.
    - Track equipment count, available capacity, recurring capacity, seasonal capacity, preferred regions, and capacity notes.
    - Show capacity in directory and inspector.
    - Link capacity to Load assignment and Search.
    - Add tests for capacity labels.

17. [ ] Add carrier equipment profile.
    - Support dry van, reefer, flatbed, step deck, power only, box truck, sprinter, container/chassis, hazmat capable, team capable, liftgate, pallet jack, temperature-controlled, and high-value capable equipment.
    - Use equipment profile in assignment compatibility.
    - Show equipment tags compactly.
    - Audit equipment changes.

18. [ ] Add carrier assignment eligibility.
    - Evaluate status, compliance, insurance, authority, lane, equipment, customer rules, do-not-use, and blocked carrier state.
    - Surface assignment blockers in Loads and New Load.
    - Allow permissioned override only when policy permits.
    - Add tests for eligibility decisions.

19. [ ] Add carrier performance summary.
    - Create `GET /api/carriers/:id/performance`.
    - Show loads completed, on-time pickup, on-time delivery, tender acceptance, fall-off rate, tracking responsiveness, claims count, damage count, late paperwork, billing disputes, customer complaints, lane performance, and last used date.
    - Permission-gate financial or sensitive metrics.
    - Add tests for scorecard calculations.

20. [ ] Add carrier tracking responsiveness scoring.
    - Calculate responsiveness from check calls, GPS updates, ETA updates, customer update readiness, late responses, and failed contact attempts.
    - Show score in directory and inspector.
    - Link poor tracking to Tasks.
    - Add tests for scoring.

21. [ ] Add carrier claims and incidents.
    - Track claims, incidents, damage reports, accidents, service failures, owner, severity, amount when permissioned, status, and resolution.
    - Link claims and incidents to loads, documents, and tasks.
    - Permission-gate sensitive claim details.
    - Audit claim and incident updates.

22. [ ] Add carrier rate agreements.
    - Create `GET /api/carriers/:id/rates`.
    - Support rate confirmations, carrier agreements, contract lanes, spot quote history, accessorial agreements, fuel expectations, detention terms, layover terms, minimum charge rules, effective dates, and expiration dates.
    - Permission-gate rate fields.
    - Audit rate changes.

23. [ ] Add carrier onboarding view.
    - Create `GET /api/carriers/:id/onboarding`.
    - Show onboarding checklist, owner, due dates, blockers, documents, approvals, and readiness state.
    - Link onboarding blockers to Tasks.
    - Add tests for onboarding state.

24. [ ] Add carrier onboarding actions.
    - Create `POST /api/carriers/:id/onboarding/actions`.
    - Support send packet, mark packet received, verify insurance, verify authority, approve compliance, request correction, approve carrier, and reject carrier.
    - Require reason for rejection.
    - Audit onboarding actions.

25. [ ] Add carrier approval workflow.
    - Require approval before a carrier becomes active.
    - Track approver, approval timestamp, reason, and approval state.
    - Prevent load assignment until approval is complete.
    - Audit approval and rejection.

26. [ ] Add carrier block and do-not-use workflow.
    - Support blocked and do-not-use states with reason, owner, effective date, and optional expiration.
    - Prevent assignment while blocked.
    - Allow authorized restore with reason.
    - Audit block and restore.

27. [ ] Add carrier restore workflow.
    - Restore inactive, blocked, do-not-use, or compliance hold carriers only when policy permits.
    - Require reason and readiness check.
    - Recalculate assignment eligibility after restore.
    - Audit restore action.

28. [ ] Add carrier load history.
    - Show loads assigned to the carrier.
    - Include load number, customer, lane, pickup, delivery, status, rate visibility when permissioned, and assignment dates.
    - Link to `/loads/:id`.
    - Keep history company-scoped.

29. [ ] Add carrier tender history.
    - Show tenders sent to the carrier.
    - Include accepted, rejected, expired, failed, and pending states.
    - Surface tender response SLA misses.
    - Link to EDI / Tenders where applicable.

30. [ ] Add carrier communication history.
    - Show carrier update requests, check calls, emails, portal messages, SMS notices, and tracking events.
    - Redact message content when permission is missing.
    - Link communications to loads and tasks.
    - Audit communication state changes.

31. [ ] Add carrier tasks integration.
    - Link carrier records to open tasks.
    - Support create task from carrier inspector.
    - Prevent duplicate active tasks for the same carrier condition.
    - Show task count in directory.

32. [ ] Add carrier risk flags.
    - Calculate risk from compliance hold, insurance expired, blocked state, poor tracking, claims, incidents, fall-offs, late paperwork, billing disputes, and missing documents.
    - Show risk flags in table and inspector.
    - Keep labels operator-facing.
    - Add tests for risk mapping.

33. [ ] Add carrier setup completeness.
    - Track required profile, contact, insurance, authority, agreement, W-9, equipment, lane, payment, and tracking setup fields.
    - Show setup blockers.
    - Link blockers to correction sections.
    - Prevent assignment when required setup is incomplete.

34. [ ] Add carrier duplicate detection.
    - Detect duplicate MC number, DOT number, SCAC, legal name, DBA, remittance address, and tax id when permissioned.
    - Provide merge review workflow.
    - Do not auto-merge records.
    - Audit duplicate review actions.

35. [ ] Add carrier merge workflow.
    - Create controlled merge route.
    - Require admin permission.
    - Show affected loads, tenders, documents, tasks, contacts, lanes, compliance, performance, and audit records before merge.
    - Write irreversible merge audit evidence.

36. [ ] Add carrier import validation.
    - Create `POST /api/carriers/import/validate`.
    - Validate CSV columns, required fields, duplicate MC/DOT, invalid contacts, invalid insurance dates, invalid equipment, invalid lanes, and invalid status.
    - Return row-level errors.
    - Do not write records during validation.

37. [ ] Add carrier import execution.
    - Create `POST /api/carriers/import`.
    - Require prior validation token.
    - Support idempotency.
    - Audit import results.

38. [ ] Add carrier export.
    - Create `GET /api/carriers/export`.
    - Respect active filters and permissions.
    - Redact sensitive contact, remittance, tax, banking, rate, claim, and risk-note fields when permission is missing.
    - Audit export actions.

39. [ ] Add carrier permissions.
    - Define read, create, update, contact, compliance, insurance, document, lane, rate, performance, onboarding, approve, block, export, merge, and admin permissions.
    - Enforce permissions in backend routes.
    - Enforce permissions in frontend controls.
    - Add permission tests.

40. [ ] Add carrier tenant isolation tests.
    - Verify carriers are scoped by company.
    - Reject cross-company profile, contact, document, compliance, lane, performance, rate, onboarding, and export access.
    - Verify guessed ids fail safely.
    - Add negative tests.

41. [ ] Add carrier database tables.
    - Create migrations for carriers, carrier contacts, carrier compliance, carrier insurance, carrier documents, carrier lanes, carrier equipment, carrier performance snapshots, carrier onboarding, carrier rates, carrier notes, and carrier audit events.
    - Include company scope on every table.
    - Add foreign keys where safe.
    - Add rollback notes.

42. [ ] Add carrier indexes.
    - Index company, carrier name, MC number, DOT number, SCAC, status, owner, compliance status, insurance expiration, safety rating, updated date, and last load.
    - Add search indexes for legal name, DBA, contact, lane, region, equipment, MC, DOT, and SCAC.
    - Document expected query plans.
    - Verify pagination performance.

43. [ ] Add backend carrier list route.
    - Implement `GET /api/carriers`.
    - Support filters, sorting, cursor pagination, and permission-aware fields.
    - Return stable response envelope.
    - Add route tests.

44. [ ] Add backend carrier detail route.
    - Implement `GET /api/carriers/:id`.
    - Hydrate profile, contacts, documents, compliance, insurance, lanes, equipment, onboarding, performance, rates, tasks, risk summary, and audit summary.
    - Keep expensive sections bounded.
    - Add not-found and cross-company tests.

45. [ ] Add frontend carrier API types.
    - Define carrier list response, carrier detail response, contact, compliance, insurance, document, lane, equipment, performance, rate, onboarding, activity, and error types.
    - Default optional arrays to empty.
    - Keep nullable fields explicit.
    - Add deserialization tests.

46. [ ] Add carrier command bar.
    - Include search, status, compliance, insurance, equipment, lane, region, safety rating, owner, risk, sort, refresh, export, and new carrier controls.
    - Keep controls compact.
    - Persist state in URL.
    - Disable controls when permission is missing.

47. [ ] Add carrier inspector sections.
    - Add Profile, Contacts, Compliance, Insurance, Documents, Lanes, Equipment, Performance, Rates, Onboarding, Loads, Communications, Activity, and Audit sections.
    - Keep sections dense and scannable.
    - Avoid nested cards.
    - Preserve scroll position where practical.

48. [ ] Add carrier error handling.
    - Use terse operator-facing errors.
    - Return stable machine error codes.
    - Include correlation id in backend responses.
    - Do not expose stack traces or secrets.

49. [ ] Add idempotency for carrier mutations.
    - Require idempotency key for create, update, contact, document, compliance, insurance, lane, rate, onboarding, approval, block, restore, import, merge, and export actions.
    - Store request hash and response summary.
    - Prevent duplicate side effects.
    - Add replay tests.

50. [ ] Add CSRF protection for carrier mutations.
    - Require `x-sabertms-csrf: carriers.v1`.
    - Reject missing or invalid CSRF headers.
    - Document frontend header usage.
    - Add negative tests.

51. [ ] Add carrier validation errors.
    - Define stable errors for missing carrier name, invalid status, duplicate MC, duplicate DOT, invalid contact, invalid compliance, invalid insurance, invalid lane, invalid equipment, blocked carrier, permission denied, and cross-company forbidden.
    - Use the same errors in frontend validation where possible.
    - Avoid vague server failure messages.
    - Add tests for every validation error.

52. [ ] Add carrier audit events.
    - Persist audit events for all carrier mutations.
    - Include actor, company, route, operation, carrier id, field changes, idempotency key, correlation id, and timestamp.
    - Redact sensitive values.
    - Add tests for audit creation.

53. [ ] Add carrier monitoring metrics.
    - Emit list query latency, detail query latency, mutation failures, export row count, import failures, onboarding blockers, compliance holds, insurance holds, and assignment eligibility failures.
    - Include route and company-safe labels.
    - Document thresholds.
    - Add log target names.

54. [ ] Add carrier monitoring alerts.
    - Alert on high error rate, slow queries, failed imports, failed exports, compliance hold spike, expired insurance spike, onboarding backlog, assignment eligibility failures, and cross-company access attempts.
    - Assign owner and severity.
    - Document response steps.
    - Add production blocker when alerts lack owners.

55. [ ] Add carrier performance budgets.
    - Define p95 and p99 budgets for list, detail, filters, export, import validation, compliance, onboarding, and performance hydration.
    - Document expected record volume.
    - Add query-plan verification.
    - Block release if budgets are not met.

56. [ ] Add carrier browser support checks.
    - Verify table scrolling, inspector scrolling, forms, modals, filters, and exports in supported browsers.
    - Verify mobile remains usable.
    - Avoid overlapping text and controls.
    - Document unsupported browser behavior.

57. [ ] Add carrier accessibility checks.
    - Target WCAG AA.
    - Ensure keyboard navigation for table, filters, inspector sections, forms, and modals.
    - Add visible focus states.
    - Ensure labels and errors are screen-reader usable.

58. [ ] Add carrier production runbook.
    - Document carrier route failures, onboarding failures, compliance hold issues, insurance hold issues, assignment eligibility failures, import failures, export failures, and performance hydration failures.
    - Include diagnosis steps.
    - Include rollback or forward-fix steps.
    - Include smoke checks.

59. [ ] Add carrier post-deploy smoke test.
    - Verify authenticated session.
    - Verify carrier list.
    - Verify carrier detail.
    - Verify contacts, compliance, insurance, documents, lanes, onboarding, and performance sections.
    - Verify permission-gated rate, tax, banking, and risk-note fields.

60. [ ] Add carrier release blockers.
    - Block release on failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, broken assignment eligibility, or failed smoke checks.
    - Document blockers in a production checklist.
    - Require signoff before deploy.
    - Keep blockers current as tasks are completed.

61. [ ] Add carrier route documentation.
    - Record every implemented Carriers browser route and API route in `apiroutes.md`.
    - Include request fields, response fields, permissions, stable errors, audit requirements, and route dependencies.
    - Update docs whenever routes change.
    - Treat missing route docs as a production blocker.

62. [ ] Add carrier acceptance criteria.
    - Define done criteria for directory, profile, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, permissions, import, export, and monitoring.
    - Keep criteria measurable.
    - Link criteria to tests.
    - Review before production release.

63. [ ] Add carrier lifecycle state machine.
    - Define allowed transitions between onboarding, active, inactive, blocked, compliance hold, insurance hold, do-not-use, archived, and restored states.
    - Reject blocked transitions with stable errors.
    - Document transition side effects.
    - Add state machine tests.

64. [ ] Add carrier approval matrix.
    - Define approvers by carrier type, risk level, compliance state, insurance state, customer restriction, and payment profile state.
    - Route approvals to the correct owner.
    - Prevent unauthorized approvals.
    - Audit approval matrix changes.

65. [ ] Add carrier master data governance.
    - Define source of truth for carrier master data.
    - Assign data steward and accountable owner fields.
    - Require approval for governed field changes.
    - Audit governance decisions.

66. [ ] Add field-level carrier change history.
    - Store previous value, new value, actor, timestamp, route, and reason for key carrier fields.
    - Redact sensitive previous and new values when permission is missing.
    - Show change history in the carrier inspector.
    - Add tests for change history redaction.

67. [ ] Add carrier canonical status glossary.
    - Define every machine status and operator-facing label.
    - Include lifecycle, compliance, insurance, onboarding, payment, fraud, and assignment eligibility states.
    - Document allowed transitions where applicable.
    - Add tests for status label mapping.

68. [ ] Add carrier seed and reference data policy.
    - Define allowed carrier types, equipment codes, compliance codes, insurance codes, hold codes, onboarding steps, and risk codes.
    - Separate production reference data from local test fixtures.
    - Prevent demo seed data from appearing in production.
    - Document reference data ownership.

69. [ ] Add carrier role matrix.
    - Define roles for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users.
    - Map each role to carrier permissions.
    - Document restricted fields by role.
    - Add permission matrix tests.

70. [ ] Add carrier data retention policy.
    - Define retention periods for profile, contacts, compliance, insurance, documents, lanes, rates, onboarding, performance, payment, fraud screening, communications, and audit.
    - Respect legal hold overrides.
    - Document purge eligibility.
    - Add tests for retention classification.

71. [ ] Add carrier purge workflow.
    - Require admin permission and retention eligibility.
    - Preview affected records before purge.
    - Block purge when legal hold or active operational references exist.
    - Audit purge decisions.

72. [ ] Add carrier legal hold.
    - Support legal hold state, reason, owner, effective date, and release approval.
    - Block purge and destructive edits while legal hold is active.
    - Surface legal hold in the inspector.
    - Audit legal hold changes.

73. [ ] Add carrier API versioning.
    - Version carrier API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

74. [ ] Add carrier sandbox record policy.
    - Mark sandbox and test carrier records explicitly.
    - Prevent sandbox carriers from production loads, exports, assignments, compliance automations, payment workflows, and customer notifications.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.

75. [ ] Add carrier customer-specific restrictions.
    - Store customer-specific carrier restrictions, approval requirements, compliance requirements, and service rules.
    - Evaluate restrictions during carrier assignment.
    - Surface blockers in Loads and New Load.
    - Audit restriction changes.

76. [ ] Add carrier blocked customers.
    - Store blocked customers, reason, effective date, expiration date, and approver.
    - Prevent carrier assignment to blocked customers.
    - Allow authorized override with reason when policy permits.
    - Audit block and override actions.

77. [ ] Add carrier preferred customers.
    - Store preferred customers and customer-specific notes.
    - Surface preferences during carrier assignment.
    - Link preferences to lane and capacity planning.
    - Audit preference changes.

78. [ ] Add carrier commodity restrictions.
    - Store prohibited commodities, restricted commodities, handling notes, and required approvals.
    - Block or warn during carrier assignment.
    - Link commodity restrictions to customer and load requirements.
    - Audit commodity restriction decisions.

79. [ ] Add carrier hazmat profile.
    - Track hazmat capability, certification documents, expiration dates, insurance requirements, driver restrictions, and permitted classes.
    - Prevent hazmat assignment when requirements are missing or expired.
    - Surface hazmat readiness in directory and inspector.
    - Audit hazmat profile changes.

80. [ ] Add carrier factoring and payment profile.
    - Track factoring company, remittance profile, payment method, payment terms, quick pay eligibility, payment hold state, and verification state.
    - Permission-gate payment and banking fields.
    - Link payment profile to accounting workflows.
    - Audit payment profile changes.

81. [ ] Add carrier remittance and banking verification.
    - Verify remittance address, bank account reference, factoring assignment, and payment contact.
    - Require approval before payment profile activation.
    - Surface verification blockers.
    - Audit verification actions.

82. [ ] Add carrier fraud and risk screening.
    - Track fraud screening provider, screening status, risk score, risk reason, reviewed by, reviewed at, and resolution.
    - Prevent assignment when fraud screening blocks carrier use.
    - Permission-gate sensitive risk details.
    - Audit screening and override actions.

83. [ ] Add carrier identity verification.
    - Verify MC/DOT identity, authority identity, contact identity, remittance identity, and document consistency.
    - Surface mismatches as onboarding blockers.
    - Require approval for identity mismatch override.
    - Audit identity verification.

84. [ ] Add carrier onboarding checklist templates.
    - Create checklist templates by carrier type, equipment type, compliance profile, and risk level.
    - Apply template tasks during carrier onboarding.
    - Track checklist completion and owner.
    - Audit checklist template changes.

85. [ ] Add carrier communication templates.
    - Store templates for onboarding packet requests, insurance requests, tracking updates, compliance corrections, rate requests, and load assignment messages.
    - Support approval before template activation.
    - Redact restricted merge fields by permission.
    - Audit template changes.

86. [ ] Add carrier notification rules.
    - Support notifications for insurance expiring, compliance hold, onboarding blocker, assignment eligibility failure, poor tracking, claim update, document request, and payment hold.
    - Route notifications by owner, compliance user, accounting user, or dispatcher.
    - Suppress duplicate active notifications.
    - Audit notification generation.

87. [ ] Add carrier API subscriptions.
    - Support carrier event subscriptions for onboarding, compliance, insurance, documents, assignments, tenders, tracking, claims, and payment profile updates.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

88. [ ] Add carrier webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

89. [ ] Add carrier integration contract tests.
    - Test carrier list, detail, compliance, insurance, onboarding, document, lane, performance, payment profile, and webhook payload contracts.
    - Validate version, required fields, redaction, duplicate handling, and failure response behavior.
    - Cover external verification provider failure cases.
    - Document contract fixtures.

90. [ ] Add carrier migration risk classification.
    - Classify carrier migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

91. [ ] Add carrier release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which carrier features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

92. [ ] Add carrier owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, compliance, accounting, claims, or carrier sales owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

93. [ ] Add carrier risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, fraud, payment, and data quality risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

94. [ ] Add carrier dependency labels.
    - Record dependencies between migrations, API routes, frontend views, compliance verification, insurance verification, payment profile, documents, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

95. [ ] Add carrier production signoff checklist.
    - Require engineering, operations, compliance, accounting, claims, carrier sales, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

96. [ ] Add carrier manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, contacts, compliance, insurance, documents, lanes, equipment, onboarding, performance, rates, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

97. [ ] Add carrier final definition of production ready.
    - Define the complete production-ready checklist for the Carriers tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, fraud/payment review, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

98. [ ] Add carrier data dictionary.
    - Define every carrier field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, payment, fraud, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

99. [ ] Add carrier observability dashboard.
    - Define where carrier metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, onboarding blockers, compliance holds, insurance holds, assignment failures, import failures, and export failures.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

100. [ ] Add carrier rollback validation checklist.
    - Verify previous application revision can read carrier routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify carrier list, detail, contacts, compliance, insurance, documents, lanes, onboarding, and performance routes after rollback.
    - Document rollback validation evidence.

101. [ ] Add carrier privacy and security review.
    - Review tax, banking, remittance, contact, fraud, claim, incident, risk-note, rate, and document fields.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

102. [ ] Add carrier operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

103. [ ] Add carrier training and support notes.
    - Document how operators use directory, filters, inspector, contacts, compliance, insurance, documents, lanes, onboarding, performance, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

104. [ ] Add carrier stale data review cycle.
    - Flag carriers whose profile, contacts, compliance, insurance, lanes, equipment, payment profile, or onboarding data has not been reviewed within policy.
    - Route stale data reviews to carrier owners.
    - Track review completion and next review date.
    - Audit review outcomes.

105. [ ] Add carrier data ownership labels.
    - Label each carrier section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

106. [ ] Add carrier test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover active, onboarding, blocked, compliance hold, insurance hold, do-not-use, preferred, poor tracking, hazmat, factoring, and fraud-review carriers.
    - Ensure fixtures never use real carrier, contact, banking, credential, or financial data.
    - Document fixture refresh process.

107. [ ] Consolidate overlapping Carrier tasks before implementation.
    - Review all Carrier tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, fraud/payment, compliance, and production-readiness requirements.
    - Renumber the task list after consolidation.
