# Loads Completion Tasks

1. [ ] Add refresh behavior.
    - Refresh table and inspector without clearing current context.
    - Mark stale sections when partial refresh fails.
    - Keep existing records visible during refresh.
    - Record refresh route impact in API documentation.

2. [ ] Add empty and no-results states.
    - Show true empty state only when backend returns no loads.
    - Show no-results state when filters hide available loads.
    - Offer clear filters action.
    - Do not render demo or placeholder rows.

3. [ ] Add loading states.
    - Distinguish initial load, refresh, pagination, inspector hydration, and STLoads sync loading.
    - Keep loading copy short.
    - Prevent loading states from resizing table columns.
    - Preserve accessibility labels.

4. [ ] Add error states.
    - Handle permission denied, offline, stale data, backend unavailable, partial failure, rate limited, and STLoads unavailable.
    - Keep error messages operator-safe.
    - Provide scoped retry actions.
    - Avoid full-screen failure when existing data can remain visible.

5. [ ] Add permission-aware UI.
    - Gate create, update, export, accounting, document upload, carrier assignment, and STLoads push controls.
    - Hide restricted data.
    - Disable restricted actions with clear reason where useful.
    - Add tests for permission-controlled rendering.

6. [ ] Add responsive loads layout.
    - Keep desktop table dense.
    - Use horizontal scroll for wide table content.
    - Convert inspector to a full-height sheet on narrow screens.
    - Keep command bar usable on tablet and mobile.

7. [ ] Add accessibility coverage.
    - Provide keyboard focus states.
    - Use accessible table semantics.
    - Provide labels for icon-only actions.
    - Meet contrast requirements in dark mode.

8. [ ] Add user preference persistence.
    - Persist column visibility, density, saved view, sort, filters, and inspector width per user.
    - Restore preferences from backend when available.
    - Fall back to local storage only when needed.
    - Provide reset to production defaults.

9. [ ] Add backend route documentation for loads UI.
    - Record every existing load route used by the UI in `apiroutes.md`.
    - Record every missing load route needed by the UI in `apiroutes.md`.
    - Include dashboard and loadboard route overlap where relevant.
    - Keep route docs updated as tasks complete.

10. [ ] Add frontend tests for loads UI contracts.
    - Test table columns, filters, sorting, selection, inspector sections, empty states, loading states, error states, permissions, and responsive classes.
    - Use real contract-shaped data only.
    - Avoid demo fixtures that imply production data.
    - Keep tests focused on operator behavior.

11. [ ] Add backend tests for loads route contracts.
    - Test list, detail, status update, create, events, documents, accounting, tracking, and STLoads handoff contracts.
    - Test tenant scoping.
    - Test permission failures.
    - Test safe error responses.

12. [ ] Add loads production readiness checklist.
    - Verify no placeholder data.
    - Verify auth and permissions.
    - Verify route docs.
    - Verify migrations and rollback.
    - Verify Code Engine smoke test paths before deploy.

13. [ ] Add loads tenant isolation enforcement.
    - Scope every load query and mutation by company.
    - Reject cross-company load access.
    - Prevent null-company bypass.
    - Add backend tests for cross-company read and write attempts.

14. [ ] Add load lifecycle state machine.
    - Define valid load statuses and transitions.
    - Reject invalid backend transitions.
    - Show only legal next actions in the UI.
    - Add tests for allowed and rejected transitions.

15. [ ] Add load lifecycle required-field rules.
    - Require stage-specific fields before tender, dispatch, delivery, close, and billing.
    - Validate pickup and delivery timing.
    - Validate carrier assignment before dispatch.
    - Validate required documents before close or billing.

16. [ ] Add load bulk operations.
    - Support bulk status update.
    - Support bulk owner assignment.
    - Support bulk export.
    - Support bulk STLoads push or withdraw only when safe.
    - Show partial success and per-load failure details.

17. [ ] Add load concurrency control.
    - Use version or updated-at guards on mutations.
    - Reject stale writes.
    - Show updated-by-another-user conflict state.
    - Let operators refresh without losing current context.

18. [ ] Add before-and-after load audit logging.
    - Audit every mutation.
    - Record actor, company, route, operation, correlation ID, before state, and after state.
    - Redact sensitive values.
    - Add audit tests for create, update, bulk, export, and STLoads actions.

19. [ ] Add load export audit and controls.
    - Audit every export.
    - Enforce export permission.
    - Enforce row count and rate limits.
    - Prevent restricted fields from leaking into exports.

20. [ ] Add load retention policy.
    - Define retention rules for load records, load events, exports, audit rows, documents, and tracking data.
    - Support legal or regulatory retention holds.
    - Document cleanup behavior.
    - Add tests or docs covering retention expectations.

21. [ ] Add dedicated load events backend route.
    - Create stable load event response schema.
    - Sort events by backend timestamp.
    - Permission-filter sensitive events.
    - Record route in `apiroutes.md`.

22. [ ] Add load event timeline filters.
    - Filter timeline by status, assignment, document, tracking, accounting, STLoads, and user action events.
    - Keep filters compact.
    - Preserve selected timeline filter per user.
    - Add tests for filter behavior.

23. [ ] Add required document checklist workflow.
    - Configure required documents by load type or customer when supported.
    - Show missing and received documents.
    - Block close or billing when required documents are missing.
    - Add document readiness tests.

24. [ ] Add document upload and attachment workflow.
    - Upload or attach documents to loads.
    - Validate document type.
    - Allow remove or replace only when permitted.
    - Audit document changes.

25. [ ] Add tracking event ingestion.
    - Store load tracking events.
    - Support manual check-call entries.
    - Support external tracking event source when available.
    - Add route docs and backend tests.

26. [ ] Add stale tracking detection.
    - Define stale tracking thresholds.
    - Mark loads with missing or stale updates.
    - Show next expected tracking update.
    - Add tests for stale and current tracking states.

27. [ ] Add ETA and late-risk calculation.
    - Calculate pickup and delivery risk.
    - Surface late pickup and late delivery indicators.
    - Keep risk labels explainable.
    - Add tests for risk categories.

28. [ ] Add accounting readiness workflow.
    - Track rate, cost, margin, accessorials, billing state, invoice readiness, and accounting holds.
    - Hide financial fields without permission.
    - Block billing when required data is missing.
    - Add tests for accounting readiness.

29. [ ] Add carrier assignment workflow.
    - Assign carrier to load.
    - Reassign carrier with audit.
    - Show carrier compliance warnings.
    - Support tender, accept, and decline state when available.

30. [ ] Add carrier compliance checks.
    - Surface insurance, authority, safety, and blocked-carrier warnings when data exists.
    - Prevent unsafe dispatch actions when compliance fails.
    - Allow permitted override only with reason.
    - Audit override reason.

31. [ ] Add STLoads reconciliation workflow.
    - Track pushed, accepted, posted, failed, withdrawn, republished, and synced states.
    - Show last successful sync and last failure.
    - Link local load to STLoads remote record.
    - Add reconciliation tests.

32. [ ] Add STLoads withdraw and republish support.
    - Withdraw from STLoads when permitted and eligible.
    - Republish after eligible changes.
    - Use idempotency keys.
    - Audit every outbound request and result.

33. [ ] Add STLoads sync error queue.
    - List sync errors.
    - Show retryable and non-retryable states.
    - Provide retry and resolve actions when permitted.
    - Record routes in `apiroutes.md`.

34. [ ] Add STLoads webhook reconciliation.
    - Receive remote status changes.
    - Match webhook events to local loads.
    - Record inbound webhook audit.
    - Handle duplicate and out-of-order webhook events safely.

35. [ ] Add operational load alerts.
    - Alert on late pickup, late delivery, missing carrier, missing documents, stale tracking, failed STLoads push, and billing hold.
    - Keep alerts operator-facing and terse.
    - Make alerts actionable from the load row and inspector.
    - Add tests for alert categories.

36. [ ] Add load alert acknowledgement.
    - Allow permitted users to acknowledge alerts.
    - Preserve audit trail.
    - Keep acknowledged alerts visible in history.
    - Prevent acknowledgement from hiding unresolved blockers.

37. [ ] Add backend pagination for loads.
    - Use stable cursor pagination.
    - Support common filters and sort fields.
    - Return next cursor when more rows exist.
    - Add tests for stable pagination.

38. [ ] Add database indexes for loads queries.
    - Index company, status, owner, pickup, delivery, customer, carrier, updated timestamp, and STLoads state.
    - Add partial or expression indexes where useful.
    - Document query plan expectations.
    - Keep migrations idempotent.

39. [ ] Add frontend table virtualization.
    - Keep large load lists responsive.
    - Preserve keyboard selection.
    - Preserve row height stability.
    - Avoid scroll jumps during refresh.

40. [ ] Add loads performance budgets.
    - Define target response times for list, detail, refresh, export, and STLoads actions.
    - Define maximum expected row counts.
    - Add load testing documentation.
    - Record performance risks before production signoff.

41. [ ] Add CSRF protection for loads mutations.
    - Require CSRF header for create, update, bulk, document, assignment, accounting, and STLoads mutations.
    - Exempt safe reads.
    - Return safe machine-readable errors.
    - Add middleware tests.

42. [ ] Add loads route rate limits.
    - Rate limit reads, writes, exports, bulk actions, and STLoads actions separately.
    - Use user and company buckets.
    - Return retryable rate-limit errors.
    - Audit rate-limit events when useful.

43. [ ] Add loads permission policy.
    - Define permissions for read, create, update, assign carrier, view accounting, export, upload documents, push STLoads, admin, and override.
    - Enforce permissions in backend routes.
    - Reflect permissions in UI controls.
    - Add tests for every permission.

44. [ ] Add sensitive field redaction.
    - Redact credentials, tokens, internal notes, restricted financial data, and sensitive contact data from logs and unauthorized responses.
    - Redact sensitive values in audit filters.
    - Add tests for redaction.
    - Document redaction policy.

45. [ ] Add degraded STLoads state handling.
    - Keep Saber load data usable when STLoads is unavailable.
    - Mark STLoads-dependent sections as unavailable.
    - Provide retry action where useful.
    - Avoid blocking unrelated load actions.

46. [ ] Add database partial-failure handling.
    - Surface partial section failures without blanking usable load data.
    - Mark stale or unavailable sections.
    - Preserve selected load context.
    - Add tests for partial load detail failures.

47. [ ] Add structured loads logging.
    - Include route, operation, company, actor, load id, correlation ID, result, and duration.
    - Exclude sensitive values.
    - Use consistent event names.
    - Add tests for log/audit event construction where practical.

48. [ ] Add loads metrics.
    - Track query latency, mutation failures, export volume, STLoads failures, tracking stale counts, document blockers, and load alert counts.
    - Define metric names.
    - Document alert thresholds.
    - Link metrics to operations runbook.

49. [ ] Add loads monitoring alerts.
    - Alert on high error rate, slow queries, failed STLoads push spikes, failed exports, auth failures, and stale tracking spikes.
    - Assign owners.
    - Define severity.
    - Document response steps.

50. [ ] Add loads runbook.
    - Document common incidents and recovery actions.
    - Include STLoads outage, database issue, auth failure, export failure, and sync backlog.
    - Include rollback steps.
    - Include smoke test commands.

51. [ ] Add admin-configurable load requirements.
    - Configure required documents, reason codes, status labels where appropriate, and load action rules.
    - Permission-gate admin controls.
    - Audit configuration changes.
    - Avoid making core lifecycle rules ambiguous.

52. [ ] Add loads feature flags.
    - Gate risky workflows such as bulk STLoads actions, automated republish, and carrier compliance overrides.
    - Default risky flags off until verified.
    - Record flag state in release documentation.
    - Add tests for flag-gated behavior.

53. [ ] Add loads role management documentation.
    - Document dispatcher, accounting, admin, manager, and read-only role expectations.
    - Map roles to load permissions.
    - Record required backend permissions.
    - Keep roles aligned with UI controls.

54. [ ] Add loads CSV export.
    - Export current filtered load list.
    - Respect permission-gated fields.
    - Enforce export size limits.
    - Use safe filenames and CSV escaping.

55. [ ] Add loads import validation if bulk intake is required.
    - Validate load number, customer, stops, dates, rates, and required references.
    - Reject invalid rows with row-level errors.
    - Avoid creating partial unsafe loads.
    - Audit import attempts.

56. [ ] Add loads browser support matrix.
    - Define supported desktop and tablet browsers.
    - Verify table scrolling, inspector drawer, filters, and keyboard navigation.
    - Document unsupported browser behavior.
    - Add release checklist entry.

57. [ ] Add loads accessibility target.
    - Define WCAG target.
    - Verify contrast, focus order, keyboard navigation, table semantics, and screen-reader labels.
    - Track accessibility exceptions.
    - Require remediation before production when accessibility blocks core workflows.

58. [ ] Add loads rollback procedure.
    - Document rollback for frontend regression, backend route regression, migration failure, and STLoads sync failure.
    - Include last known good image.
    - Include database restore constraints.
    - Include post-rollback smoke tests.

59. [ ] Add loads acceptance criteria.
    - Define required workflows for v1 production.
    - Define required backend routes and tests.
    - Define required UI states.
    - Require business/dispatcher signoff.

60. [ ] Add load duplicate detection.
    - Prevent duplicate load numbers per company.
    - Detect likely duplicate tenders by customer, lane, pickup window, delivery window, and reference numbers.
    - Warn operators before creating likely duplicates.
    - Add backend tests for duplicate prevention.

61. [ ] Add load reference numbers.
    - Support PO, BOL, PRO, customer reference, pickup number, delivery number, and custom references.
    - Make references searchable.
    - Make references filterable.
    - Show references in load detail and inspector.

62. [ ] Add accessorial workflow.
    - Support detention, layover, TONU, lumper, extra stop, fuel, and miscellaneous accessorials.
    - Track requested, approved, rejected, and billed states.
    - Reflect accessorials in accounting readiness and margin.
    - Audit accessorial changes.

63. [ ] Add rate confirmation workflow.
    - Generate rate confirmation from load and carrier data.
    - Send or mark sent when permitted.
    - Track carrier acceptance.
    - Store signed or accepted confirmation with the load.
    - Require acceptance before dispatch when configured.

64. [ ] Add customer tender intake workflow.
    - Support manual tender intake.
    - Preserve source, customer, lane, dates, references, rate, and notes.
    - Convert accepted tender to load with audit.
    - Leave room for email, API, and EDI intake later.

65. [ ] Add load templates and recurring loads.
    - Save reusable lane, customer, stop, equipment, and reference patterns.
    - Create new loads from templates.
    - Support recurring load schedules when configured.
    - Audit template creation and changes.

66. [ ] Add load exception management.
    - Define exception reason codes.
    - Track owner, severity, due time, and resolution note.
    - Support escalation workflow.
    - Link exceptions to table severity and inspector timeline.

67. [ ] Add appointment scheduling workflow.
    - Track requested and confirmed appointment windows.
    - Track appointment confirmation state.
    - Support facility timezone display.
    - Mark missing or changed appointments.

68. [ ] Add load timezone handling.
    - Store backend timestamps in UTC.
    - Display pickup and delivery in facility local time.
    - Respect user display timezone where appropriate.
    - Add tests for date boundaries and timezone conversion.

69. [ ] Add equipment requirements.
    - Track van, reefer, flatbed, hazmat, team, temperature range, length, weight, and special requirements.
    - Surface equipment requirements in table and inspector.
    - Use requirements for carrier eligibility.
    - Validate required equipment before dispatch.

70. [ ] Add hazmat and compliance flags.
    - Track hazmat indicator and required compliance data.
    - Require hazmat documents when applicable.
    - Permission-gate overrides.
    - Audit override reasons.

71. [ ] Add customer and carrier contact selection.
    - Select load-specific customer contact.
    - Select load-specific carrier or driver contact.
    - Support after-hours contact where available.
    - Show contact history in the inspector.

72. [ ] Add load notes with visibility levels.
    - Support internal notes.
    - Support customer-visible notes.
    - Support carrier-visible notes.
    - Enforce redaction and permission rules.
    - Audit note creation and visibility changes.

73. [ ] Add load attachments beyond documents.
    - Support photos, POD images, receipts, claim files, and other categorized attachments.
    - Validate attachment type and size.
    - Permission-gate sensitive attachments.
    - Link attachments to timeline events.

74. [ ] Add claims and OS&D workflow.
    - Track shortage, overage, damage, refusal, and claim states.
    - Link claims to documents, photos, accounting holds, and customer/carrier contacts.
    - Track opened, investigating, resolved, and closed states.
    - Audit claim updates.

75. [ ] Add load notifications.
    - Add in-app notifications for assigned load changes, exceptions, stale tracking, missing docs, and STLoads failures.
    - Support user notification preferences.
    - Prepare extension points for email or SMS when configured.
    - Respect quiet hours when notification channels support them.

76. [ ] Add service level tracking.
    - Track on-time pickup and delivery.
    - Track exception rate.
    - Track customer service metrics.
    - Surface service level state in load analytics and inspector.

77. [ ] Add load profitability view.
    - Show revenue, cost, margin, accessorials, projected profit, and actual profit.
    - Permission-gate profitability fields.
    - Include profitability in exports only when permitted.
    - Flag margin risk.

78. [ ] Add loads data quality rules.
    - Detect missing lane data, missing contact, invalid appointment, missing rate, stale carrier compliance, missing documents, and missing references.
    - Surface data quality issues in the UI.
    - Include data quality checks in admin health.
    - Add tests for data quality categories.

79. [ ] Add loads post-deploy smoke tests.
    - Define smoke checks for loads list, load detail, filters, create route, status update route, inspector hydration, export route, and STLoads push route.
    - Run smoke checks after Code Engine deployment.
    - Record expected authenticated and unauthenticated responses.
    - Document rollback trigger conditions.

80. [ ] Add loads API contract versioning.
    - Version load list, detail, event, document, accounting, tracking, and STLoads response contracts.
    - Preserve backward-compatible fields.
    - Document breaking-change rules.
    - Add contract tests for older supported responses.

81. [ ] Add idempotency for all loads writes.
    - Require idempotency keys for create load, update status, assign carrier, upload documents, accessorials, notes, claims, bulk actions, and STLoads actions.
    - Detect duplicate retries.
    - Reject conflicting retries.
    - Add backend tests for retry behavior.

82. [ ] Add command and event separation for loads.
    - Treat commands as mutation requests.
    - Treat events as recorded facts.
    - Prevent UI-only state from becoming source of truth.
    - Document command and event boundaries.

83. [ ] Add load reconciliation jobs.
    - Reconcile Saber loads against STLoads state.
    - Reconcile accounting readiness against invoice state.
    - Reconcile document readiness against actual documents.
    - Record reconciliation failures and retry behavior.

84. [ ] Add archive and closed load handling.
    - Keep closed loads searchable.
    - Separate active and archived load performance paths.
    - Keep archived loads out of default dispatcher workflow.
    - Preserve audit and retention requirements.

85. [ ] Add legal hold and litigation flag.
    - Mark loads, documents, notes, events, and exports under legal hold.
    - Prevent deletion or retention cleanup while held.
    - Permission-gate legal hold changes.
    - Audit every legal hold change.

86. [ ] Add loads sensitive data classification.
    - Classify contacts, driver data, notes, documents, financials, claims, and exports.
    - Use classification for redaction and permissions.
    - Use classification for export controls.
    - Document classification rules.

87. [ ] Add loads disaster recovery validation.
    - Restore database backup in a validation environment.
    - Verify load list, detail, events, documents, accounting, tracking, and STLoads state survive restore.
    - Verify Code Engine rollback.
    - Document recovery gaps before production signoff.

88. [ ] Add loads migration risk classification.
    - Classify each loads migration as low, medium, or high risk.
    - Define rollback or forward-fix path for each migration.
    - Identify tenant isolation and data-loss risks.
    - Require extra verification for high-risk migrations.

89. [ ] Add contract tests against STLoads.
    - Validate Saber push payload.
    - Validate STLoads response payload.
    - Validate webhook payloads.
    - Validate STLoads failure response handling.

90. [ ] Add multi-tab and multi-user behavior.
    - Handle the same user editing a load in two tabs.
    - Handle two users editing the same load.
    - Surface conflict and refresh behavior.
    - Add tests for stale update handling.

91. [ ] Add print and PDF outputs.
    - Generate load sheet when required.
    - Generate rate confirmation.
    - Generate BOL or POD packet when supported.
    - Permission-gate and audit generated outputs.

92. [ ] Add loads feature degradation policy.
    - Define behavior when accounting is unavailable.
    - Define behavior when STLoads is unavailable.
    - Define behavior when documents are unavailable.
    - Keep unaffected workflows usable.

93. [ ] Add loads release phasing.
    - Mark v1 required tasks.
    - Mark v1 blockers.
    - Mark later hardening tasks.
    - Define explicit cut scope for the first production release.

94. [ ] Add loads operational ownership labels.
    - Label tasks by frontend, backend, database, middleware, QA, DevOps, docs, and business ownership.
    - Assign one accountable owner role per task.
    - Keep ownership visible in the task text or release tracker.
    - Use owner labels during production signoff.

95. [ ] Add loads risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, and data quality risk where applicable.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated when implementation scope changes.
    - Use risk labels to determine release blockers.

96. [ ] Add loads dependency labels.
    - Mark backend and API prerequisites before UI tasks.
    - Mark migration prerequisites before route use.
    - Mark STLoads contract prerequisites before handoff workflows.
    - Mark route documentation prerequisites before production signoff.

97. [ ] Add loads definition of done.
    - Require tests for changed behavior.
    - Require `apiroutes.md` updates for route changes.
    - Require no placeholder or demo data.
    - Require auth, permission, tenant isolation, and smoke-check evidence.
    - Require accepted UX behavior on desktop and tablet.

98. [ ] Add loads production blockers.
    - Block release on failed tests, missing routes, broken auth, cross-company leak, failed STLoads sync, unverified migrations, missing rollback path, or failed Code Engine smoke checks.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.
    - Record blocker owner and risk label.

99. [ ] Add loads manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Prevent credentials from appearing in screenshots, logs, fixtures, or release notes.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

100. [ ] Add loads production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, tenant isolation, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require dispatcher or business signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.
