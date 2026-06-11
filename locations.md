# Locations Completion Tasks

1. [ ] Add facility appointment scheduling integration.
    - Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state.
    - Link scheduling integration to Loads and Tracking.
    - Surface scheduling failures without exposing credentials.
    - Audit integration changes.

2. [ ] Add geocode provider integration contract tests.
    - Test geocode lookup request, geocode response, failure response, low-confidence response, and timezone response contracts.
    - Validate redaction, duplicate handling, retry behavior, and stable errors.
    - Cover provider outage behavior.
    - Document contract fixtures.

3. [ ] Add map and deep-link support.
    - Provide map links for permitted users.
    - Support address, coordinate, and geofence deep links.
    - Redact precise coordinate links when permission is missing.
    - Add tests for map link generation.

4. [ ] Add weather and risk overlay.
    - Show weather risk, road risk, closure risk, and facility disruption state where available.
    - Link risk overlay to Tracking and appointment planning.
    - Keep unavailable risk data from blocking core location use.
    - Add tests for risk labels.

5. [ ] Add detention analytics by facility.
    - Calculate average dwell, detention frequency, detention cost when permissioned, and trend by location.
    - Show analytics in the location inspector.
    - Link detention records to Loads and Accounting.
    - Permission-gate financial metrics.

6. [ ] Add appointment performance scorecard.
    - Track appointment kept rate, missed appointments, reschedules, late arrivals, early arrivals, no-shows, and average wait time.
    - Show scorecard by location.
    - Link poor performance to Tasks.
    - Add tests for scorecard calculations.

7. [ ] Add facility congestion and dwell model.
    - Estimate congestion from open appointments, dwell history, active loads, geofence occupancy, and recent delays.
    - Surface congestion risk in the directory and inspector.
    - Link congestion to appointment planning.
    - Add tests for congestion state.

8. [ ] Add location notification rules.
    - Support notifications for missing geocode, invalid hours, appointment rule missing, geofence failure, blocked status, detention spike, missed appointment spike, and needs-review state.
    - Route notifications by owner, customer operations, carrier operations, or dispatcher.
    - Suppress duplicate active notifications.
    - Audit notification generation.

9. [ ] Add location API subscriptions.
    - Support location event subscriptions for profile changes, hours changes, appointment rules, access rules, geofence events, check-in/out, blocked state, and data quality issues.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact subscription secrets.
    - Audit subscription changes.

10. [ ] Add location webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

11. [ ] Add location migration risk classification.
    - Classify location migrations as low, medium, or high risk.
    - Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path.
    - Require extra verification for high-risk migrations.
    - Document route impact.

12. [ ] Add location release phasing.
    - Define v1 required scope, v1 blockers, later hardening, and deferred scope.
    - Identify which location features must ship before production.
    - Link release phases to task numbers.
    - Review release phase before implementation batches.

13. [ ] Add location owner labels.
    - Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, customer operations, carrier operations, compliance, or yard owner.
    - Use owner labels for signoff.
    - Keep one accountable owner per production route.
    - Document owner changes.

14. [ ] Add location risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, geocode, geofence, yard, and data quality risk.
    - Require extra verification for high-risk labels.
    - Use labels in release blockers.
    - Document risk acceptance.

15. [ ] Add location dependency labels.
    - Record dependencies between migrations, API routes, frontend views, geocode provider, geofence events, documents, permissions, and monitoring.
    - Block tasks whose prerequisites are incomplete.
    - Use labels during implementation sequencing.
    - Keep dependency map current.

16. [ ] Add location production signoff checklist.
    - Require engineering, operations, customer operations, carrier operations, compliance, yard, QA, and DevOps signoff where applicable.
    - Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, geocode behavior, and rollback readiness.
    - Store signoff evidence.
    - Block release when signoff is incomplete.

17. [ ] Add location manual QA script.
    - Cover list, filters, sort, selection, inspector, create, edit, contacts, hours, appointment rules, access rules, geofence, linked customers, linked carriers, documents, import, export, and permissions.
    - Include negative tests for unauthorized fields and cross-company access.
    - Include mobile and desktop checks.
    - Document expected results.

18. [ ] Add location data dictionary.
    - Define every location field, data type, nullable state, source of truth, permission class, and owning route.
    - Include list, detail, contacts, hours, calendars, appointment rules, access rules, geofence, links, documents, load history, risk, and audit fields.
    - Keep machine values and operator-facing labels separate.
    - Treat missing dictionary entries as a documentation blocker.

19. [ ] Add location observability dashboard.
    - Define where location metrics, alerts, errors, and slow route signals are viewed.
    - Include list latency, detail latency, mutation failures, geocode failures, geofence failures, duplicate detections, import failures, and export failures.
    - Link dashboard panels to runbook sections.
    - Treat missing observability dashboard as a production blocker.

20. [ ] Add location rollback validation checklist.
    - Verify previous application revision can read location routes after rollback.
    - Verify migrations have rollback or forward-fix notes.
    - Verify location list, detail, contacts, hours, appointment, access, geofence, and load history routes after rollback.
    - Document rollback validation evidence.

21. [ ] Add location privacy and security review.
    - Review precise location, restricted instructions, gate/security fields, credential references, contacts, geofence events, and customer/carrier links.
    - Verify field-level redaction and export redaction.
    - Verify audit logs do not expose secrets or restricted values.
    - Require signoff before production release.

22. [ ] Add location operational acceptance criteria by role.
    - Define acceptance checks for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users.
    - Include allowed actions, restricted actions, and expected visible fields.
    - Link each role check to manual QA.
    - Require role-based signoff.

23. [ ] Add location training and support notes.
    - Document how operators use directory, filters, inspector, address validation, contacts, hours, appointment rules, access rules, geofence, linked records, import, and export.
    - Include common failure states and support escalation path.
    - Keep notes terse and production-focused.
    - Review notes before rollout.

24. [ ] Add location test fixture strategy.
    - Create realistic non-demo fixtures for local and automated tests.
    - Cover shipper, receiver, yard, terminal, port, rail ramp, warehouse, shop, blocked, missing geocode, geofence-enabled, and appointment-required locations.
    - Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data.
    - Document fixture refresh process.

25. [ ] Add location stale data review cycle.
    - Flag locations whose profile, contacts, hours, appointment rules, access rules, geofence, customer links, or carrier links have not been reviewed within policy.
    - Route stale data reviews to location owners.
    - Track review completion and next review date.
    - Audit review outcomes.

26. [ ] Add location data ownership labels.
    - Label each location section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

27. [ ] Add location final definition of production ready.
    - Define the complete production-ready checklist for the Locations tab.
    - Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, geocode behavior, privacy review, QA, signoff, and no demo data.
    - Block production release until every required item is complete.
    - Store final signoff evidence.

28. [ ] Consolidate overlapping Location tasks before implementation.
    - Review all Location tasks for duplicate or overlapping scope.
    - Merge repeated requirements without losing acceptance criteria.
    - Preserve route, permission, audit, testing, geocode, geofence, data quality, and production-readiness requirements.
    - Renumber the task list after consolidation.
