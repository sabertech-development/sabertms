# Shippers Completion Tasks

1. [ ] Add shipper owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

2. [ ] Add shipper risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

3. [ ] Add shipper dependency labels.
    - Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

4. [ ] Add shipper production signoff checklist.
    - Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

5. [ ] Add shipper manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

6. [ ] Add shipper data dictionary.
    - Define every shipper field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

7. [ ] Add shipper observability dashboard.
    - Define where shipper metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

8. [ ] Add shipper rollback validation checklist.
    - Verify previous application revision can read shipper routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback.
    - Document rollback validation evidence.

9. [ ] Add shipper privacy and security review.
    - Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

10. [ ] Add shipper operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

11. [ ] Add shipper training and support notes.
    - Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

12. [ ] Add shipper test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers.
    - Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data.
    - Document fixture refresh process.

13. [ ] Add shipper stale data review cycle.
    - Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy.
    - Route stale data reviews to shipper owners.
    - Track review completion and next review date.
    - Audit review outcomes.

14. [ ] Add shipper data ownership labels.
    - Label each shipper section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

15. [ ] Add shipper final definition of production ready.
    - Define the complete production-ready checklist for the Shippers tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

16. [ ] Consolidate overlapping Shipper tasks before implementation.
    - Review all Shipper tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements.
    - Renumber the task list after consolidation.
