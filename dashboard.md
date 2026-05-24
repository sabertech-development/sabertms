# Dashboard Completion Tasks

1. [ ] Add dashboard retention compliance.
    - Define retention for dashboard audit events, exports, activity rows, and health snapshots.
    - Align retention with company and regulatory requirements.
    - Add cleanup tasks or jobs where required.

2. [ ] Add dashboard disaster recovery validation.
    - Verify dashboard behavior after database restore or Code Engine rollback.
    - Verify preference and audit data recovery.
    - Document recovery gaps before production signoff.

3. [ ] Add dashboard task dependency labels.
    - Mark tasks that must happen before others.
    - Label API prerequisites before UI tasks.
    - Label migration prerequisites before route use.

4. [ ] Add dashboard owner labels.
    - Tag tasks by area: frontend, backend, middleware, database, docs, QA, and DevOps.
    - Assign an owner role for each production task.
    - Keep ownership visible in the task text or release tracker.

5. [ ] Add dashboard risk labels.
    - Tag high-risk tasks for migration, security, performance, production deploy, and external dependency risk.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated as implementation changes.

6. [ ] Add dashboard v1 production scope marker.
    - Mark which tasks are required for v1 production.
    - Mark later hardening and enhancement tasks separately.
    - Prevent non-v1 work from blocking the first production release unless it is a safety issue.

7. [ ] Add dashboard production blockers.
    - Block release on failed tests, missing route docs, unverified migrations, demo data, broken auth, cross-company leaks, or failed Code Engine smoke tests.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.

8. [ ] Add dashboard manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

9. [ ] Add dashboard production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require business or dispatcher signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.
