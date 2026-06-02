# Enterprise Production Operations Tasks

1. [ ] Add incident response runbook.
   - Document diagnosis, owner escalation, rollback, smoke tests, and customer-safe status language.
   - Cover Code Engine, database, STLoads, EDI, tracking, document, and auth incidents.
   - Link relevant routes and dashboards.
   - Add tests or docs checks for runbook coverage.

2. [ ] Add production smoke tests.
   - Cover login, dashboard, loads, tasks, load boards, tracking, EDI tenders, documents, document templates, customers, carriers, shippers, locations, and assets.
   - Verify no placeholder data for normal accounts.
   - Verify demo pack isolation for `info@xyzxpressltd.com`.
   - Add a repeatable smoke-test script.

3. [ ] Add browser support and accessibility gates.
   - Define supported desktop and mobile browser matrix.
   - Target keyboard access, focus visibility, contrast, reduced motion, and screen-reader labels.
   - Keep dense operations tables usable on narrow screens.
   - Add tests or documented manual checks for each workflow.

4. [ ] Add performance budgets.
   - Set API latency, initial render, refresh, export, search, and bulk-action budgets.
   - Add realistic row-count targets.
   - Track regression thresholds.
   - Add tests or load-test docs for production volumes.

5. [ ] Add disaster recovery validation.
   - Define backup, restore, RTO, RPO, migration rollback, and smoke verification.
   - Validate that audit and exception history restore correctly.
   - Document manual recovery steps.
   - Add tests or docs checks for recovery coverage.
