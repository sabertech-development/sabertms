# Carriers Completion Tasks

1. [ ] Add carrier commodity restrictions.
    - Store prohibited commodities, restricted commodities, handling notes, and required approvals.
    - Block or warn during carrier assignment.
    - Link commodity restrictions to customer and load requirements.
    - Audit commodity restriction decisions.

2. [ ] Add carrier hazmat profile.
    - Track hazmat capability, certification documents, expiration dates, insurance requirements, driver restrictions, and permitted classes.
    - Prevent hazmat assignment when requirements are missing or expired.
    - Surface hazmat readiness in directory and inspector.
    - Audit hazmat profile changes.

3. [ ] Add carrier factoring and payment profile.
    - Track factoring company, remittance profile, payment method, payment terms, quick pay eligibility, payment hold state, and verification state.
    - Permission-gate payment and banking fields.
    - Link payment profile to accounting workflows.
    - Audit payment profile changes.

4. [ ] Add carrier remittance and banking verification.
    - Verify remittance address, bank account reference, factoring assignment, and payment contact.
    - Require approval before payment profile activation.
    - Surface verification blockers.
    - Audit verification actions.

5. [ ] Add carrier fraud and risk screening.
    - Track fraud screening provider, screening status, risk score, risk reason, reviewed by, reviewed at, and resolution.
    - Prevent assignment when fraud screening blocks carrier use.
    - Permission-gate sensitive risk details.
    - Audit screening and override actions.

6. [ ] Add carrier identity verification.
    - Verify MC/DOT identity, authority identity, contact identity, remittance identity, and document consistency.
    - Surface mismatches as onboarding blockers.
    - Require approval for identity mismatch override.
    - Audit identity verification.

7. [ ] Add carrier onboarding checklist templates.
    - Create checklist templates by carrier type, equipment type, compliance profile, and risk level.
    - Apply template tasks during carrier onboarding.
    - Track checklist completion and owner.
    - Audit checklist template changes.

8. [ ] Add carrier communication templates.
    - Store templates for onboarding packet requests, insurance requests, tracking updates, compliance corrections, rate requests, and load assignment messages.
    - Support approval before template activation.
    - Redact restricted merge fields by permission.
    - Audit template changes.

9. [ ] Add carrier notification rules.
    - Support notifications for insurance expiring, compliance hold, onboarding blocker, assignment eligibility failure, poor tracking, claim update, document request, and payment hold.
    - Route notifications by owner, compliance user, accounting user, or dispatcher.
    - Suppress duplicate active notifications.
    - Audit notification generation.

10. [ ] Add carrier API subscriptions.
    - Support carrier event subscriptions for onboarding, compliance, insurance, documents, assignments, tenders, tracking, claims, and payment profile updates.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

11. [ ] Add carrier webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

12. [ ] Add carrier integration contract tests.
    - Test carrier list, detail, compliance, insurance, onboarding, document, lane, performance, payment profile, and webhook payload contracts.
    - Validate version, required fields, redaction, duplicate handling, and failure response behavior.
    - Cover external verification provider failure cases.
    - Document contract fixtures.

13. [ ] Add carrier migration risk classification.
    - Classify carrier migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

14. [ ] Add carrier release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which carrier features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

15. [ ] Add carrier owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, compliance, accounting, claims, or carrier sales owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

16. [ ] Add carrier risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, fraud, payment, and data quality risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

17. [ ] Add carrier dependency labels.
    - Record dependencies between migrations, API routes, frontend views, compliance verification, insurance verification, payment profile, documents, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

18. [ ] Add carrier production signoff checklist.
    - Require engineering, operations, compliance, accounting, claims, carrier sales, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

19. [ ] Add carrier manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, contacts, compliance, insurance, documents, lanes, equipment, onboarding, performance, rates, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

20. [ ] Add carrier final definition of production ready.
    - Define the complete production-ready checklist for the Carriers tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, fraud/payment review, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

21. [ ] Add carrier data dictionary.
    - Define every carrier field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, payment, fraud, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

22. [ ] Add carrier observability dashboard.
    - Define where carrier metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, onboarding blockers, compliance holds, insurance holds, assignment failures, import failures, and export failures.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

23. [ ] Add carrier rollback validation checklist.
    - Verify previous application revision can read carrier routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify carrier list, detail, contacts, compliance, insurance, documents, lanes, onboarding, and performance routes after rollback.
    - Document rollback validation evidence.

24. [ ] Add carrier privacy and security review.
    - Review tax, banking, remittance, contact, fraud, claim, incident, risk-note, rate, and document fields.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

25. [ ] Add carrier operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

26. [ ] Add carrier training and support notes.
    - Document how operators use directory, filters, inspector, contacts, compliance, insurance, documents, lanes, onboarding, performance, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

27. [ ] Add carrier stale data review cycle.
    - Flag carriers whose profile, contacts, compliance, insurance, lanes, equipment, payment profile, or onboarding data has not been reviewed within policy.
    - Route stale data reviews to carrier owners.
    - Track review completion and next review date.
    - Audit review outcomes.

28. [ ] Add carrier data ownership labels.
    - Label each carrier section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

29. [ ] Add carrier test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover active, onboarding, blocked, compliance hold, insurance hold, do-not-use, preferred, poor tracking, hazmat, factoring, and fraud-review carriers.
    - Ensure fixtures never use real carrier, contact, banking, credential, or financial data.
    - Document fixture refresh process.

30. [ ] Consolidate overlapping Carrier tasks before implementation.
    - Review all Carrier tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, fraud/payment, compliance, and production-readiness requirements.
    - Renumber the task list after consolidation.
