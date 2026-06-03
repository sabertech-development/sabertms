# Customers Completion Tasks

1. [ ] Add customer activity history.
    - Create `GET /api/customers/:id/activity`.
    - Show profile changes, status changes, contact changes, billing changes, service rule changes, document rule changes, tender rule changes, and user actions.
    - Support filtering by activity type.
    - Keep sensitive values redacted.

2. [ ] Add customer audit events.
    - Persist audit events for all customer mutations.
    - Include actor, company, route, operation, customer id, field changes, idempotency key, correlation id, and timestamp.
    - Redact sensitive values.
    - Add tests for audit creation.

3. [ ] Add customer notes.
    - Support internal notes and customer-facing notes.
    - Permission-gate customer-facing and sensitive notes.
    - Link notes to Tasks and Loads when applicable.
    - Audit note creation and edits.

4. [ ] Add customer tasks integration.
    - Link customer records to open tasks.
    - Support create task from customer inspector.
    - Prevent duplicate active tasks for the same customer condition.
    - Show task count in the directory table.

5. [ ] Add customer load history.
    - Show recent loads for the selected customer.
    - Link to `/loads/:id`.
    - Support status and date filters.
    - Keep the list company-scoped.

6. [ ] Add customer tender history.
    - Show recent tenders for the selected customer.
    - Link to EDI / Tenders.
    - Show accepted, rejected, expired, failed, and pending states.
    - Surface tender SLA misses.

7. [ ] Add customer document history.
    - Show documents linked to the selected customer.
    - Link to Documents.
    - Show required, missing, pending scan, rejected, approved, and expired states.
    - Permission-gate sensitive document names.

8. [ ] Add customer invoice history.
    - Show recent invoices and payment state when permissioned.
    - Link to accounting surfaces when available.
    - Hide AR and invoice fields from users without permission.
    - Surface disputed invoice state.

9. [ ] Add customer risk flags.
    - Calculate risk from credit hold, missing setup, missing documents, failed EDI/API, tender failures, service SLA misses, and blocked status.
    - Show risk flags in table and inspector.
    - Keep risk labels operator-facing.
    - Add tests for risk mapping.

10. [ ] Add customer setup completeness.
    - Track required profile, contact, billing, document, service, tender, and location setup fields.
    - Show incomplete setup blockers.
    - Link each blocker to its correction section.
    - Prevent production workflows when required setup is missing.

11. [ ] Add customer onboarding view.
    - Show customers in onboarding state.
    - Show remaining setup blockers.
    - Support owner assignment and due date.
    - Link onboarding blockers to Tasks.

12. [ ] Add customer duplicate detection.
    - Detect duplicate legal name, DBA name, billing address, and external identifiers within company scope.
    - Provide merge review workflow.
    - Do not auto-merge records.
    - Audit duplicate review actions.

13. [ ] Add customer merge workflow.
    - Create controlled merge route.
    - Require admin permission.
    - Show affected loads, tenders, documents, invoices, tasks, contacts, locations, and audit records before merge.
    - Write irreversible merge audit evidence.

14. [ ] Add customer import validation.
    - Create `POST /api/customers/import/validate`.
    - Validate CSV columns, required fields, duplicate records, invalid contacts, invalid addresses, and invalid billing rules.
    - Return row-level errors.
    - Do not write records during validation.

15. [ ] Add customer import execution.
    - Create `POST /api/customers/import`.
    - Require prior validation token.
    - Support idempotency.
    - Audit import results.

16. [ ] Add customer export.
    - Create `GET /api/customers/export`.
    - Respect active filters and permissions.
    - Redact sensitive fields when permission is missing.
    - Audit export actions.

17. [ ] Add customer permissions.
    - Define read, create, update, delete, contact, billing, credit, rate, document, service rule, EDI/API, export, merge, and admin permissions.
    - Enforce permissions in backend routes.
    - Enforce permissions in frontend controls.
    - Add permission tests.

18. [ ] Add tenant isolation tests.
    - Verify customers are scoped by company.
    - Reject cross-company profile, contact, location, billing, document, service, tender, and contract access.
    - Verify search and export remain company-scoped.
    - Add negative tests for guessed ids.

19. [ ] Add customer database tables.
    - Create migrations for customers, customer contacts, customer locations, billing rules, document requirements, service rules, tender rules, contracts, notes, and audit events.
    - Include company scope on every table.
    - Add foreign keys where safe.
    - Add rollback notes.

20. [ ] Add customer indexes.
    - Index company, name, status, owner, credit status, updated date, EDI state, and risk state.
    - Add search indexes for name, DBA, contact, city, state, and external identifiers.
    - Document expected query plans.
    - Verify pagination performance.

21. [ ] Add backend customer list route.
    - Implement `GET /api/customers`.
    - Support filters, sorting, cursor pagination, and permission-aware fields.
    - Return stable response envelope.
    - Add route tests.

22. [ ] Add backend customer detail route.
    - Implement `GET /api/customers/:id`.
    - Hydrate profile, contacts, locations, billing rules, document requirements, service rules, tender rules, contracts, task summary, and risk summary.
    - Keep expensive sections bounded.
    - Add not-found and cross-company tests.

23. [ ] Add frontend API types.
    - Define customer list response, customer detail response, contact, location, billing, document, service, tender, contract, activity, and error types.
    - Default optional arrays to empty.
    - Keep nullable fields explicit.
    - Add deserialization tests.

24. [ ] Add frontend command bar.
    - Include search, status, owner, credit status, setup state, EDI/API state, document state, risk, sort, refresh, export, and new customer controls.
    - Keep controls compact.
    - Persist state in URL.
    - Disable controls when permission is missing.

25. [ ] Add customer inspector tabs.
    - Add Profile, Contacts, Locations, Billing, Documents, Service, Tenders, Contracts, Activity, and Audit sections.
    - Keep sections dense and scannable.
    - Avoid nested cards.
    - Preserve scroll position where practical.

26. [ ] Add customer error handling.
    - Use terse operator-facing errors.
    - Return stable machine error codes.
    - Include correlation id in backend responses.
    - Do not expose stack traces or secrets.

27. [ ] Add idempotency for customer mutations.
    - Require idempotency key for create, update, import, merge, contact, location, billing, service, tender, and document rule mutations.
    - Store request hash and response summary.
    - Prevent duplicate side effects.
    - Add replay tests.

28. [ ] Add CSRF protection for customer mutations.
    - Require `x-sabertms-csrf: customers.v1`.
    - Reject missing or invalid CSRF headers.
    - Document frontend header usage.
    - Add negative tests.

29. [ ] Add customer validation errors.
    - Define stable errors for missing name, invalid status, duplicate customer, invalid contact, invalid address, invalid billing rule, invalid service rule, invalid tender rule, invalid contract, permission denied, and cross-company forbidden.
    - Use the same errors in frontend validation where possible.
    - Avoid vague server failure messages.
    - Add tests for every validation error.

30. [ ] Add customer deletion policy.
    - Do not hard-delete customers with historical loads, tenders, invoices, documents, or tasks.
    - Support inactive/archive state instead.
    - Require admin permission for archive.
    - Audit archive and restore.

31. [ ] Add customer archive view.
    - Show archived customers only when requested.
    - Prevent archived customers from new operational workflows.
    - Keep historical links readable.
    - Add restore workflow.

32. [ ] Add customer data quality checks.
    - Detect missing billing contact, missing operations contact, invalid address, missing billing rules, missing document requirements, missing service rules, expired contract, credit hold without reason, EDI enabled without partner id, and duplicate names.
    - Show issues by customer and owner.
    - Link each issue to a correction section.
    - Add tests for issue generation.

33. [ ] Add customer monitoring metrics.
    - Emit list query latency, detail query latency, mutation failures, export row count, import failures, duplicate detections, and setup blockers.
    - Include route and company-safe labels.
    - Document thresholds.
    - Add log target names.

34. [ ] Add customer monitoring alerts.
    - Alert on high error rate, slow queries, failed imports, failed exports, duplicate spike, EDI/API setup failures, and cross-company access attempts.
    - Assign owner and severity.
    - Document response steps.
    - Add production blocker when alerts lack owners.

35. [ ] Add customer performance budgets.
    - Define p95 and p99 budgets for list, detail, filters, export, import validation, and mutations.
    - Document expected record volume.
    - Add query-plan verification.
    - Block release if budgets are not met.

36. [ ] Add customer browser support checks.
    - Verify table scrolling, inspector scrolling, forms, modals, filters, and exports in supported browsers.
    - Verify mobile remains usable.
    - Avoid overlapping text and controls.
    - Document unsupported browser behavior.

37. [ ] Add accessibility checks.
    - Target WCAG AA.
    - Ensure keyboard navigation for table, filters, inspector tabs, forms, and modals.
    - Add visible focus states.
    - Ensure labels and errors are screen-reader usable.

38. [ ] Add customer production runbook.
    - Document customer route failures, import failures, export failures, duplicate merge issues, credit hold issues, and EDI/API profile issues.
    - Include diagnosis steps.
    - Include rollback or forward-fix steps.
    - Include smoke checks.

39. [ ] Add customer post-deploy smoke test.
    - Verify authenticated session.
    - Verify customer list.
    - Verify customer detail.
    - Verify contacts and locations.
    - Verify permission-gated billing and credit fields.

40. [ ] Add customer release blockers.
    - Block release on failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, or failed smoke checks.
    - Document blockers in a production checklist.
    - Require signoff before deploy.
    - Keep blockers current as tasks are completed.

41. [ ] Add customer route documentation.
    - Record every implemented Customers browser route and API route in `apiroutes.md`.
    - Include request fields, response fields, permissions, stable errors, audit requirements, and route dependencies.
    - Update docs whenever routes change.
    - Treat missing route docs as a production blocker.

42. [ ] Add customer acceptance criteria.
    - Define done criteria for directory, profile, contacts, locations, billing, documents, service rules, tender rules, contracts, audit, permissions, import, export, and monitoring.
    - Keep criteria measurable.
    - Link criteria to tests.
    - Review before production release.

43. [ ] Add customer hierarchy support.
    - Support parent accounts, child accounts, divisions, bill-to customers, and shipper relationships.
    - Show hierarchy in the customer inspector.
    - Prevent circular parent-child relationships.
    - Add tests for hierarchy validation.

44. [ ] Add customer-specific load defaults.
    - Store default mode, equipment, commodity, temperature range, reference requirements, insurance requirements, and special instructions.
    - Apply defaults in New Load when a customer is selected.
    - Allow authorized users to override defaults.
    - Audit default changes.

45. [ ] Add customer portal access model.
    - Support customer portal users linked to customer records.
    - Define visible loads, documents, invoices, tenders, and tracking fields.
    - Permission-gate portal access by customer and user.
    - Audit portal user changes.

46. [ ] Add customer communication preferences.
    - Store per-contact notification rules, preferred channel, quiet hours, escalation path, and after-hours behavior.
    - Link preferences to Tracking customer updates and Tasks notifications.
    - Respect inactive and do-not-contact flags.
    - Add tests for preference selection.

47. [ ] Add customer compliance records.
    - Track W-9, customer contracts, insurance requirements, tax exemption documents, data retention requirements, and legal hold state.
    - Link compliance records to Documents.
    - Surface expired or missing compliance records.
    - Audit compliance changes.

48. [ ] Add customer scorecards.
    - Calculate on-time pickup, on-time delivery, tender acceptance, claim rate, billing dispute rate, margin, shipment volume, and service SLA performance.
    - Show scorecards in the customer inspector.
    - Permission-gate financial metrics.
    - Add tests for scorecard calculations.

49. [ ] Add customer claims workflow.
    - Link customer claims to customers, loads, documents, invoices, and tasks.
    - Track claim status, owner, amount, due date, cause, and resolution.
    - Permission-gate claim financial fields.
    - Audit claim updates.

50. [ ] Add customer invoice dispute workflow.
    - Link invoice disputes to customer records.
    - Track dispute reason, owner, amount, status, due date, and required documents.
    - Surface open disputes in the customer inspector.
    - Audit dispute actions.

51. [ ] Add customer service failure workflow.
    - Track service failures by customer, load, failure type, root cause, owner, and resolution.
    - Link failures to Tasks and scorecards.
    - Support customer-facing and internal notes.
    - Audit service failure updates.

52. [ ] Add customer automation rules.
    - Support customer-specific rules for auto-created tasks, customer updates, load blocking, tender handling, document requirements, and escalation.
    - Require admin permission for automation changes.
    - Add dry-run validation before enabling automation.
    - Audit every automation rule change.

53. [ ] Add customer approval workflows.
    - Require approval for credit limit changes, payment term changes, rate changes, billing rule changes, merge, archive, and blocked status removal.
    - Track approver, approval timestamp, reason, and rejection notes.
    - Prevent unapproved changes from taking effect.
    - Audit approvals and rejections.

54. [ ] Add customer external identifiers.
    - Store accounting system id, EDI partner id, CRM id, STLoads id, portal id, and legacy import id.
    - Enforce uniqueness within company where required.
    - Show identifiers only to permissioned users.
    - Audit identifier changes.

55. [ ] Add customer privacy classification.
    - Classify customer fields as public, internal, sensitive, financial, contact, or credential-adjacent.
    - Enforce field-level redaction in list, detail, export, audit, and search.
    - Add tests for redaction behavior.
    - Document privacy rules.

56. [ ] Add customer export controls.
    - Redact restricted contact, financial, credit, rate, portal, and identifier fields when permission is missing.
    - Log export actor, filters, row count, fields included, and correlation id.
    - Block export when sensitive field controls fail.
    - Add export redaction tests.

57. [ ] Add customer bulk actions.
    - Support bulk owner assignment, status updates, archive, export, service rule updates, and document requirement updates.
    - Require preview before execution.
    - Block unsafe bulk changes when records have conflicting states.
    - Audit every affected customer id.

58. [ ] Add customer SLA calendars.
    - Support customer-level and location-level calendars.
    - Include timezone, business hours, weekends, holidays, quiet hours, and emergency contact windows.
    - Define inheritance from customer to location.
    - Link calendars to Tracking, Tasks, and tender SLAs.

59. [ ] Add customer legacy migration plan.
    - Map legacy customer fields to new customer tables.
    - Validate duplicate customers, missing contacts, missing locations, invalid billing rules, and invalid external ids.
    - Produce migration exception report.
    - Document rollback or forward-fix path.

60. [ ] Add customer route contract tests.
    - Test list, detail, create, edit, contacts, locations, billing, documents, service rules, tender rules, contracts, import, export, and audit routes.
    - Validate response envelopes and stable error codes.
    - Verify permission redaction.
    - Verify tenant isolation.

61. [ ] Add global Search integration for customers.
    - Include customers in the global Search tab.
    - Search by legal name, DBA, contact, city, state, external id, and account owner.
    - Permission-gate sensitive result fields.
    - Link search results to `/customers/:id`.

62. [ ] Add New Load customer reference integration.
    - Hydrate customer defaults, required references, billing rules, service rules, and credit state when creating a load.
    - Block or warn when customer setup prevents load creation.
    - Preserve customer-selected defaults in the load draft.
    - Add tests for New Load customer selection behavior.

63. [ ] Add customer performance dashboard.
    - Show volume, revenue visibility when permissioned, margin visibility when permissioned, service level, open issues, open tasks, disputes, claims, tender performance, and document compliance.
    - Keep dashboard widgets compact.
    - Link each metric to source records.
    - Add tests for permission-gated metrics.

64. [ ] Add customer notification audit trail.
    - Record customer emails, portal messages, EDI notifications, SMS notices, and automated customer updates.
    - Redact message content when permission is missing.
    - Link notifications to loads, tenders, documents, invoices, and tasks.
    - Audit delivery state changes.

65. [ ] Add customer disaster recovery validation.
    - Validate customer list, detail, contacts, locations, billing rules, document requirements, service rules, tender rules, contracts, notes, audit events, imports, and exports after restore.
    - Verify tenant isolation after restore.
    - Verify redaction after restore.
    - Document recovery gaps and signoff.

66. [ ] Add customer master data governance.
    - Define source of truth for customer master data.
    - Assign data steward and accountable owner fields.
    - Require approval for governed field changes.
    - Audit governance decisions.

67. [ ] Add field-level customer change history.
    - Store previous value, new value, actor, timestamp, route, and reason for key customer fields.
    - Redact sensitive previous and new values when permission is missing.
    - Show change history in the customer inspector.
    - Add tests for change history redaction.

68. [ ] Add customer relationship roles.
    - Support broker rep, sales rep, operations owner, billing owner, escalation owner, and executive sponsor.
    - Show role ownership in the customer profile.
    - Route tasks and escalations to the correct role.
    - Audit role changes.

69. [ ] Add customer segmentation.
    - Support strategic, transactional, high-touch, enterprise, inactive, at-risk, and custom segments.
    - Allow segment-based filters and saved views.
    - Link segment to service rules and automation rules.
    - Audit segment changes.

70. [ ] Add customer-specific margin policy.
    - Store minimum margin, approval threshold, exception approver, and effective dates.
    - Permission-gate margin policy fields.
    - Link policy to New Load and pricing workflows.
    - Audit margin exceptions.

71. [ ] Add customer carrier insurance requirements.
    - Store insurance coverage requirements by customer.
    - Validate carrier compliance before assignment when required.
    - Surface insurance blockers in Loads.
    - Audit requirement changes.

72. [ ] Add customer-specific carrier compliance requirements.
    - Store carrier onboarding, safety, document, equipment, and certification requirements by customer.
    - Block carrier assignment when required compliance is missing.
    - Link blockers to carrier records and documents.
    - Audit compliance overrides.

73. [ ] Add customer onboarding checklist templates.
    - Create checklist templates by customer type or segment.
    - Apply template tasks during customer onboarding.
    - Track checklist completion and owner.
    - Audit checklist template changes.

74. [ ] Add customer offboarding workflow.
    - Support offboarding state, reason, owner, effective date, open load review, open invoice review, document retention review, and portal access removal.
    - Block offboarding when required open items remain.
    - Preserve historical records.
    - Audit offboarding actions.

75. [ ] Add customer communication templates.
    - Store customer-specific templates for tracking updates, tender responses, document requests, billing notices, and escalation notices.
    - Support approval before template activation.
    - Redact restricted merge fields by permission.
    - Audit template changes.

76. [ ] Add customer portal impersonation support.
    - Allow authorized admins to view portal experience as a customer user.
    - Require reason and elevated permission.
    - Log impersonation start, end, actor, target user, and correlation id.
    - Prevent impersonation from mutating customer data unless explicitly allowed.

77. [ ] Add customer API subscriptions.
    - Support customer webhook/API subscriptions for load updates, tracking updates, documents, invoices, and tender events.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact secrets and tokens.
    - Audit subscription changes.

78. [ ] Add customer webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

79. [ ] Add customer reference validation patterns.
    - Store required reference names, regex patterns, length rules, uniqueness rules, and effective dates.
    - Validate references in New Load and tender intake.
    - Return operator-facing validation errors.
    - Audit pattern changes.

80. [ ] Add facility appointment scheduling integration.
    - Store customer facility scheduling provider, credentials reference, scheduling rules, and enabled state.
    - Link appointment scheduling to Loads and Tracking.
    - Surface scheduling failures without exposing credentials.
    - Audit integration changes.

81. [ ] Add customer holiday calendar import.
    - Support calendar import for customer and location holidays.
    - Validate duplicate dates, invalid dates, timezone conflicts, and inactive calendars.
    - Preview changes before import.
    - Audit imported calendar changes.

82. [ ] Add customer data retention policy.
    - Define retention periods for profile, contacts, locations, documents, notes, audit, API events, and portal users.
    - Enforce legal hold overrides.
    - Document purge eligibility.
    - Add tests for retention policy classification.

83. [ ] Add customer purge workflow.
    - Require admin permission and retention eligibility.
    - Preview affected records before purge.
    - Block purge when legal hold or active operational references exist.
    - Audit purge decisions.

84. [ ] Add customer notification consent controls.
    - Track consent for email, SMS, portal, EDI, and automated notifications.
    - Link consent to contacts and communication preferences.
    - Prevent sending where consent is missing or revoked.
    - Audit consent changes.

85. [ ] Add customer security incident handling.
    - Track customer-specific security incidents, owner, severity, affected systems, status, and resolution.
    - Link incidents to portal users, API subscriptions, audit events, and tasks.
    - Permission-gate incident details.
    - Audit incident updates.

86. [ ] Add customer account health model.
    - Calculate health from credit state, service SLA, tender performance, claims, disputes, missing setup, communication failures, and volume trend.
    - Show health in table and inspector.
    - Link each health factor to source records.
    - Add tests for health scoring.

87. [ ] Add customer churn risk model.
    - Calculate at-risk state from declining volume, poor service, disputes, claims, failed tenders, and account inactivity.
    - Show at-risk reason in the inspector.
    - Link at-risk customers to account owner tasks.
    - Add tests for churn risk mapping.

88. [ ] Add customer lane profitability.
    - Show profitability by customer lane when permissioned.
    - Include volume, average margin, accessorial impact, claims, and dispute impact.
    - Link lane profitability to pricing and contract workflows.
    - Redact financial fields without permission.

89. [ ] Add customer lane history.
    - Track historical lanes by origin, destination, equipment, mode, volume, last shipment, and service performance.
    - Show lane history in the customer inspector.
    - Link lanes to Loads and Contracts.
    - Add filters by active and inactive lanes.

90. [ ] Add customer lane preferences.
    - Store preferred lanes, restricted lanes, preferred equipment, service expectations, and special instructions.
    - Apply lane preferences in New Load and tender workflows.
    - Surface conflicts before load creation.
    - Audit preference changes.

91. [ ] Add customer carrier preferences.
    - Store preferred carriers, backup carriers, and customer-specific carrier notes.
    - Surface preferences during carrier assignment.
    - Permission-gate sensitive carrier notes.
    - Audit carrier preference changes.

92. [ ] Add customer blocked carriers.
    - Store blocked carriers, reason, effective date, expiration date, and approver.
    - Prevent blocked carrier assignment for the customer.
    - Allow authorized override with reason when policy permits.
    - Audit block and override actions.

93. [ ] Add customer commodity profile.
    - Store common commodities, handling requirements, temperature requirements, hazmat state, value risk, and packaging notes.
    - Apply commodity defaults in New Load.
    - Link commodity profile to carrier compliance and document requirements.
    - Audit commodity profile changes.

94. [ ] Add customer restricted commodities.
    - Store prohibited commodities and restricted commodity handling rules.
    - Block or warn during New Load creation.
    - Require approval for restricted commodity overrides.
    - Audit restricted commodity decisions.

95. [ ] Add customer change approval matrix.
    - Define approvers by change type, customer segment, risk level, and field sensitivity.
    - Route approval requests to the correct owner.
    - Prevent unauthorized approvals.
    - Audit matrix changes and approvals.

96. [ ] Add customer operational playbook.
    - Store dispatch instructions, escalation rules, after-hours process, facility quirks, document process, billing process, and exception handling.
    - Show playbook in the customer inspector.
    - Permission-gate sensitive instructions.
    - Audit playbook changes.

97. [ ] Add customer knowledge base attachments.
    - Link SOPs, contracts, routing guides, onboarding docs, compliance docs, and customer instructions.
    - Permission-gate sensitive attachments.
    - Link attachments to Documents.
    - Audit attachment links.

98. [ ] Add customer record locking behavior.
    - Detect concurrent edits to customer profile, contacts, locations, billing rules, service rules, tender rules, and contracts.
    - Warn operators before overwriting newer data.
    - Preserve both versions when conflicts occur.
    - Add concurrency tests.

99. [ ] Add customer stale data review cycle.
    - Flag customers whose profile, contacts, billing rules, service rules, locations, or contracts have not been reviewed within policy.
    - Route stale data reviews to account owners.
    - Track review completion and next review date.
    - Audit review outcomes.

100. [ ] Add customer data ownership labels.
    - Label each customer section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

101. [ ] Add customer API versioning.
    - Version customer API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

102. [ ] Add customer sandbox record policy.
    - Mark sandbox and test customer records explicitly.
    - Prevent sandbox records from production loads, exports, invoices, tenders, and customer notifications.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.
