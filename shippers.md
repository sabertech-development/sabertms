# Shippers Completion Tasks

1. [ ] Add shipper data dictionary.
    - Define every shipper field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

2. [ ] Add shipper observability dashboard.
    - Define where shipper metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

3. [ ] Add shipper rollback validation checklist.
    - Verify previous application revision can read shipper routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback.
    - Document rollback validation evidence.

4. [ ] Add shipper privacy and security review.
    - Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

5. [ ] Add shipper operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

6. [ ] Add shipper training and support notes.
    - Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

7. [ ] Add shipper test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers.
    - Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data.
    - Document fixture refresh process.

8. [ ] Add shipper stale data review cycle.
    - Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy.
    - Route stale data reviews to shipper owners.
    - Track review completion and next review date.
    - Audit review outcomes.

9. [ ] Add shipper data ownership labels.
    - Label each shipper section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

10. [ ] Add shipper final definition of production ready.
    - Define the complete production-ready checklist for the Shippers tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

11. [ ] Consolidate overlapping Shipper tasks before implementation.
    - Review all Shipper tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements.
    - Renumber the task list after consolidation.
