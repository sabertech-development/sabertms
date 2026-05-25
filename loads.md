# Loads Completion Tasks

1. [ ] Add admin-configurable load requirements.
    - Configure required documents, reason codes, status labels where appropriate, and load action rules.
    - Permission-gate admin controls.
    - Audit configuration changes.
    - Avoid making core lifecycle rules ambiguous.

2. [ ] Add loads feature flags.
    - Gate risky workflows such as bulk STLoads actions, automated republish, and carrier compliance overrides.
    - Default risky flags off until verified.
    - Record flag state in release documentation.
    - Add tests for flag-gated behavior.

3. [ ] Add loads role management documentation.
    - Document dispatcher, accounting, admin, manager, and read-only role expectations.
    - Map roles to load permissions.
    - Record required backend permissions.
    - Keep roles aligned with UI controls.

4. [ ] Add loads CSV export.
    - Export current filtered load list.
    - Respect permission-gated fields.
    - Enforce export size limits.
    - Use safe filenames and CSV escaping.

5. [ ] Add loads import validation if bulk intake is required.
    - Validate load number, customer, stops, dates, rates, and required references.
    - Reject invalid rows with row-level errors.
    - Avoid creating partial unsafe loads.
    - Audit import attempts.

6. [ ] Add loads browser support matrix.
    - Define supported desktop and tablet browsers.
    - Verify table scrolling, inspector drawer, filters, and keyboard navigation.
    - Document unsupported browser behavior.
    - Add release checklist entry.

7. [ ] Add loads accessibility target.
    - Define WCAG target.
    - Verify contrast, focus order, keyboard navigation, table semantics, and screen-reader labels.
    - Track accessibility exceptions.
    - Require remediation before production when accessibility blocks core workflows.

8. [ ] Add loads rollback procedure.
    - Document rollback for frontend regression, backend route regression, migration failure, and STLoads sync failure.
    - Include last known good image.
    - Include database restore constraints.
    - Include post-rollback smoke tests.

9. [ ] Add loads acceptance criteria.
    - Define required workflows for v1 production.
    - Define required backend routes and tests.
    - Define required UI states.
    - Require business/dispatcher signoff.

10. [ ] Add load duplicate detection.
    - Prevent duplicate load numbers per company.
    - Detect likely duplicate tenders by customer, lane, pickup window, delivery window, and reference numbers.
    - Warn operators before creating likely duplicates.
    - Add backend tests for duplicate prevention.

11. [ ] Add load reference numbers.
    - Support PO, BOL, PRO, customer reference, pickup number, delivery number, and custom references.
    - Make references searchable.
    - Make references filterable.
    - Show references in load detail and inspector.

12. [ ] Add accessorial workflow.
    - Support detention, layover, TONU, lumper, extra stop, fuel, and miscellaneous accessorials.
    - Track requested, approved, rejected, and billed states.
    - Reflect accessorials in accounting readiness and margin.
    - Audit accessorial changes.

13. [ ] Add rate confirmation workflow.
    - Generate rate confirmation from load and carrier data.
    - Send or mark sent when permitted.
    - Track carrier acceptance.
    - Store signed or accepted confirmation with the load.
    - Require acceptance before dispatch when configured.

14. [ ] Add customer tender intake workflow.
    - Support manual tender intake.
    - Preserve source, customer, lane, dates, references, rate, and notes.
    - Convert accepted tender to load with audit.
    - Leave room for email, API, and EDI intake later.

15. [ ] Add load templates and recurring loads.
    - Save reusable lane, customer, stop, equipment, and reference patterns.
    - Create new loads from templates.
    - Support recurring load schedules when configured.
    - Audit template creation and changes.

16. [ ] Add load exception management.
    - Define exception reason codes.
    - Track owner, severity, due time, and resolution note.
    - Support escalation workflow.
    - Link exceptions to table severity and inspector timeline.

17. [ ] Add appointment scheduling workflow.
    - Track requested and confirmed appointment windows.
    - Track appointment confirmation state.
    - Support facility timezone display.
    - Mark missing or changed appointments.

18. [ ] Add load timezone handling.
    - Store backend timestamps in UTC.
    - Display pickup and delivery in facility local time.
    - Respect user display timezone where appropriate.
    - Add tests for date boundaries and timezone conversion.

19. [ ] Add equipment requirements.
    - Track van, reefer, flatbed, hazmat, team, temperature range, length, weight, and special requirements.
    - Surface equipment requirements in table and inspector.
    - Use requirements for carrier eligibility.
    - Validate required equipment before dispatch.

20. [ ] Add hazmat and compliance flags.
    - Track hazmat indicator and required compliance data.
    - Require hazmat documents when applicable.
    - Permission-gate overrides.
    - Audit override reasons.

21. [ ] Add customer and carrier contact selection.
    - Select load-specific customer contact.
    - Select load-specific carrier or driver contact.
    - Support after-hours contact where available.
    - Show contact history in the inspector.

22. [ ] Add load notes with visibility levels.
    - Support internal notes.
    - Support customer-visible notes.
    - Support carrier-visible notes.
    - Enforce redaction and permission rules.
    - Audit note creation and visibility changes.

23. [ ] Add load attachments beyond documents.
    - Support photos, POD images, receipts, claim files, and other categorized attachments.
    - Validate attachment type and size.
    - Permission-gate sensitive attachments.
    - Link attachments to timeline events.

24. [ ] Add claims and OS&D workflow.
    - Track shortage, overage, damage, refusal, and claim states.
    - Link claims to documents, photos, accounting holds, and customer/carrier contacts.
    - Track opened, investigating, resolved, and closed states.
    - Audit claim updates.

25. [ ] Add load notifications.
    - Add in-app notifications for assigned load changes, exceptions, stale tracking, missing docs, and STLoads failures.
    - Support user notification preferences.
    - Prepare extension points for email or SMS when configured.
    - Respect quiet hours when notification channels support them.

26. [ ] Add service level tracking.
    - Track on-time pickup and delivery.
    - Track exception rate.
    - Track customer service metrics.
    - Surface service level state in load analytics and inspector.

27. [ ] Add load profitability view.
    - Show revenue, cost, margin, accessorials, projected profit, and actual profit.
    - Permission-gate profitability fields.
    - Include profitability in exports only when permitted.
    - Flag margin risk.

28. [ ] Add loads data quality rules.
    - Detect missing lane data, missing contact, invalid appointment, missing rate, stale carrier compliance, missing documents, and missing references.
    - Surface data quality issues in the UI.
    - Include data quality checks in admin health.
    - Add tests for data quality categories.

29. [ ] Add loads post-deploy smoke tests.
    - Define smoke checks for loads list, load detail, filters, create route, status update route, inspector hydration, export route, and STLoads push route.
    - Run smoke checks after Code Engine deployment.
    - Record expected authenticated and unauthenticated responses.
    - Document rollback trigger conditions.

30. [ ] Add loads API contract versioning.
    - Version load list, detail, event, document, accounting, tracking, and STLoads response contracts.
    - Preserve backward-compatible fields.
    - Document breaking-change rules.
    - Add contract tests for older supported responses.

31. [ ] Add idempotency for all loads writes.
    - Require idempotency keys for create load, update status, assign carrier, upload documents, accessorials, notes, claims, bulk actions, and STLoads actions.
    - Detect duplicate retries.
    - Reject conflicting retries.
    - Add backend tests for retry behavior.

32. [ ] Add command and event separation for loads.
    - Treat commands as mutation requests.
    - Treat events as recorded facts.
    - Prevent UI-only state from becoming source of truth.
    - Document command and event boundaries.

33. [ ] Add load reconciliation jobs.
    - Reconcile Saber loads against STLoads state.
    - Reconcile accounting readiness against invoice state.
    - Reconcile document readiness against actual documents.
    - Record reconciliation failures and retry behavior.

34. [ ] Add archive and closed load handling.
    - Keep closed loads searchable.
    - Separate active and archived load performance paths.
    - Keep archived loads out of default dispatcher workflow.
    - Preserve audit and retention requirements.

35. [ ] Add legal hold and litigation flag.
    - Mark loads, documents, notes, events, and exports under legal hold.
    - Prevent deletion or retention cleanup while held.
    - Permission-gate legal hold changes.
    - Audit every legal hold change.

36. [ ] Add loads sensitive data classification.
    - Classify contacts, driver data, notes, documents, financials, claims, and exports.
    - Use classification for redaction and permissions.
    - Use classification for export controls.
    - Document classification rules.

37. [ ] Add loads disaster recovery validation.
    - Restore database backup in a validation environment.
    - Verify load list, detail, events, documents, accounting, tracking, and STLoads state survive restore.
    - Verify Code Engine rollback.
    - Document recovery gaps before production signoff.

38. [ ] Add loads migration risk classification.
    - Classify each loads migration as low, medium, or high risk.
    - Define rollback or forward-fix path for each migration.
    - Identify tenant isolation and data-loss risks.
    - Require extra verification for high-risk migrations.

39. [ ] Add contract tests against STLoads.
    - Validate Saber push payload.
    - Validate STLoads response payload.
    - Validate webhook payloads.
    - Validate STLoads failure response handling.

40. [ ] Add multi-tab and multi-user behavior.
    - Handle the same user editing a load in two tabs.
    - Handle two users editing the same load.
    - Surface conflict and refresh behavior.
    - Add tests for stale update handling.

41. [ ] Add print and PDF outputs.
    - Generate load sheet when required.
    - Generate rate confirmation.
    - Generate BOL or POD packet when supported.
    - Permission-gate and audit generated outputs.

42. [ ] Add loads feature degradation policy.
    - Define behavior when accounting is unavailable.
    - Define behavior when STLoads is unavailable.
    - Define behavior when documents are unavailable.
    - Keep unaffected workflows usable.

43. [ ] Add loads release phasing.
    - Mark v1 required tasks.
    - Mark v1 blockers.
    - Mark later hardening tasks.
    - Define explicit cut scope for the first production release.

44. [ ] Add loads operational ownership labels.
    - Label tasks by frontend, backend, database, middleware, QA, DevOps, docs, and business ownership.
    - Assign one accountable owner role per task.
    - Keep ownership visible in the task text or release tracker.
    - Use owner labels during production signoff.

45. [ ] Add loads risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, and data quality risk where applicable.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated when implementation scope changes.
    - Use risk labels to determine release blockers.

46. [ ] Add loads dependency labels.
    - Mark backend and API prerequisites before UI tasks.
    - Mark migration prerequisites before route use.
    - Mark STLoads contract prerequisites before handoff workflows.
    - Mark route documentation prerequisites before production signoff.

47. [ ] Add loads definition of done.
    - Require tests for changed behavior.
    - Require `apiroutes.md` updates for route changes.
    - Require no placeholder or demo data.
    - Require auth, permission, tenant isolation, and smoke-check evidence.
    - Require accepted UX behavior on desktop and tablet.

48. [ ] Add loads production blockers.
    - Block release on failed tests, missing routes, broken auth, cross-company leak, failed STLoads sync, unverified migrations, missing rollback path, or failed Code Engine smoke checks.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.
    - Record blocker owner and risk label.

49. [ ] Add loads manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Prevent credentials from appearing in screenshots, logs, fixtures, or release notes.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

50. [ ] Add loads production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, tenant isolation, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require dispatcher or business signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.
