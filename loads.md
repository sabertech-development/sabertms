# Loads Completion Tasks

1. [ ] Add loads disaster recovery validation.
    - Restore database backup in a validation environment.
    - Verify load list, detail, events, documents, accounting, tracking, and STLoads state survive restore.
    - Verify Code Engine rollback.
    - Document recovery gaps before production signoff.

2. [ ] Add loads migration risk classification.
    - Classify each loads migration as low, medium, or high risk.
    - Define rollback or forward-fix path for each migration.
    - Identify tenant isolation and data-loss risks.
    - Require extra verification for high-risk migrations.

3. [ ] Add contract tests against STLoads.
    - Validate Saber push payload.
    - Validate STLoads response payload.
    - Validate webhook payloads.
    - Validate STLoads failure response handling.

4. [ ] Add multi-tab and multi-user behavior.
    - Handle the same user editing a load in two tabs.
    - Handle two users editing the same load.
    - Surface conflict and refresh behavior.
    - Add tests for stale update handling.

5. [ ] Add print and PDF outputs.
    - Generate load sheet when required.
    - Generate rate confirmation.
    - Generate BOL or POD packet when supported.
    - Permission-gate and audit generated outputs.

6. [ ] Add loads feature degradation policy.
    - Define behavior when accounting is unavailable.
    - Define behavior when STLoads is unavailable.
    - Define behavior when documents are unavailable.
    - Keep unaffected workflows usable.

7. [ ] Add loads release phasing.
    - Mark v1 required tasks.
    - Mark v1 blockers.
    - Mark later hardening tasks.
    - Define explicit cut scope for the first production release.

8. [ ] Add loads operational ownership labels.
    - Label tasks by frontend, backend, database, middleware, QA, DevOps, docs, and business ownership.
    - Assign one accountable owner role per task.
    - Keep ownership visible in the task text or release tracker.
    - Use owner labels during production signoff.

9. [ ] Add loads risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, and data quality risk where applicable.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated when implementation scope changes.
    - Use risk labels to determine release blockers.

10. [ ] Add loads dependency labels.
    - Mark backend and API prerequisites before UI tasks.
    - Mark migration prerequisites before route use.
    - Mark STLoads contract prerequisites before handoff workflows.
    - Mark route documentation prerequisites before production signoff.

11. [ ] Add loads definition of done.
    - Require tests for changed behavior.
    - Require `apiroutes.md` updates for route changes.
    - Require no placeholder or demo data.
    - Require auth, permission, tenant isolation, and smoke-check evidence.
    - Require accepted UX behavior on desktop and tablet.

12. [ ] Add loads production blockers.
    - Block release on failed tests, missing routes, broken auth, cross-company leak, failed STLoads sync, unverified migrations, missing rollback path, or failed Code Engine smoke checks.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.
    - Record blocker owner and risk label.

13. [ ] Add loads manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Prevent credentials from appearing in screenshots, logs, fixtures, or release notes.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

14. [ ] Add loads production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, tenant isolation, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require dispatcher or business signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.
