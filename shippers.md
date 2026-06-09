# Shippers Completion Tasks

1. [ ] Add shipper legal hold.
    - Support legal hold state, reason, owner, effective date, and release approval.
    - Block purge and destructive edits while legal hold is active.
    - Surface legal hold in the inspector.
    - Audit legal hold changes.

2. [ ] Add shipper API versioning.
    - Version shipper API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

3. [ ] Add shipper sandbox record policy.
    - Mark sandbox and test shipper records explicitly.
    - Prevent sandbox shippers from production loads, exports, pickup automations, EDI/API mappings, and customer notifications.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.

4. [ ] Add customer-specific shipper overrides.
    - Store customer-specific pickup rules, access rules, document requirements, load defaults, notification preferences, and appointment behavior.
    - Apply overrides only for matching customer and shipper combinations.
    - Surface conflicts before load creation.
    - Audit customer-specific override changes.

5. [ ] Add carrier-specific shipper restrictions.
    - Store carrier-specific pickup restrictions, access limits, blocked carriers, preferred carriers, and appointment handling rules.
    - Evaluate restrictions during carrier assignment.
    - Surface blockers in Loads and New Load.
    - Audit carrier-specific restriction changes.

6. [ ] Add facility safety requirements.
    - Store PPE requirements, safety training requirements, check-in safety rules, dock safety notes, and incident escalation.
    - Show driver-facing safety requirements where permissioned.
    - Link safety requirements to pickup instructions.
    - Audit safety requirement changes.

7. [ ] Add facility security requirements.
    - Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact.
    - Permission-gate sensitive security fields.
    - Link security requirements to pickup instructions.
    - Audit security requirement changes.

8. [ ] Add pickup appointment scheduling integration.
    - Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state.
    - Link scheduling integration to New Load, Loads, and Tracking.
    - Surface scheduling failures without exposing credentials.
    - Audit integration changes.

9. [ ] Add EDI/API tender intake shipper mapping.
    - Map inbound tender shipper fields to known shipper records and pickup locations.
    - Detect unknown, ambiguous, or conflicting shipper mappings.
    - Route mapping failures to EDI / Tenders review.
    - Audit mapping decisions.

10. [ ] Add shipper API subscriptions.
    - Support shipper event subscriptions for profile changes, pickup rule changes, access rule changes, document requirement changes, load defaults, pickup events, and data quality issues.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

11. [ ] Add shipper webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

12. [ ] Add shipper migration risk classification.
    - Classify shipper migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

13. [ ] Add shipper release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which shipper features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

14. [ ] Add shipper owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

15. [ ] Add shipper risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

16. [ ] Add shipper dependency labels.
    - Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

17. [ ] Add shipper production signoff checklist.
    - Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

18. [ ] Add shipper manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

19. [ ] Add shipper data dictionary.
    - Define every shipper field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

20. [ ] Add shipper observability dashboard.
    - Define where shipper metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

21. [ ] Add shipper rollback validation checklist.
    - Verify previous application revision can read shipper routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback.
    - Document rollback validation evidence.

22. [ ] Add shipper privacy and security review.
    - Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

23. [ ] Add shipper operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

24. [ ] Add shipper training and support notes.
    - Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

25. [ ] Add shipper test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers.
    - Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data.
    - Document fixture refresh process.

26. [ ] Add shipper stale data review cycle.
    - Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy.
    - Route stale data reviews to shipper owners.
    - Track review completion and next review date.
    - Audit review outcomes.

27. [ ] Add shipper data ownership labels.
    - Label each shipper section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

28. [ ] Add shipper final definition of production ready.
    - Define the complete production-ready checklist for the Shippers tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

29. [ ] Consolidate overlapping Shipper tasks before implementation.
    - Review all Shipper tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements.
    - Renumber the task list after consolidation.
