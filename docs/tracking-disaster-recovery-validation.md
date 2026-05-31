# Tracking disaster recovery validation

Tracking disaster recovery validation proves that Tracking data can be restored from backup without losing evidence, crossing tenant boundaries, or breaking operator workflows. Run restore validation before production readiness signoff and after any backup, migration, restore, retention, or database topology change that affects Tracking data.

## Targets

- RTO: 4 hours.
- RPO: 15 minutes.

RTO measures time from declared restore start to validated Tracking service readiness. RPO measures the maximum accepted data loss window for Tracking records, events, GPS pings, check calls, customer updates, exceptions, provider settings, geofences, attachments, document links, outbox rows, and audit logs.

## Restore validation scope

Restore validation must verify:

- tracking records and load rows in `loads`
- Tracking events in `load_events`
- GPS pings and GPS retry evidence
- check calls
- ETA changes
- location updates
- milestones
- customer updates
- exceptions and exception resolutions
- provider webhooks
- mobile events
- carrier portal events
- provider settings in `tracking_provider_configurations`
- geofences in `tracking_geofence_configurations`
- geofence events
- customer visibility rules in `tracking_customer_visibility_rules`
- privacy policies in `tracking_privacy_consent_policies`
- outbox rows in `tracking_outbox_events`
- attachments and document links referenced by tracking events
- export evidence
- audit logs in `search_audit_log`

## Tenant-boundary validation

Every restore validation run must verify tenant boundaries and company scope:

- restored rows remain tied to the original company
- no company can read another company's tracking detail, events, GPS evidence, provider settings, geofences, outbox rows, attachments, document links, or audit logs
- company-scoped indexes and route filters still match restored data
- cross-company smoke checks fail with permission denial or not found
- restored audit rows retain actor, company, route, operation, correlation id, result, and timestamp

## Procedure

1. Restore the approved backup into the target validation environment.
2. Record backup id, restore start time, restore finish time, source database, target database, tested commit, tested image, and operator.
3. Run row-count and checksum checks for each required table.
4. Run tenant-boundary checks for at least two companies.
5. Verify Tracking list, detail, events, dashboard, export, provider settings, geofences, outbox, customer visibility, privacy policy, and audit routes against restored data.
6. Verify attachments and document links referenced by tracking events resolve or fail with documented missing-object evidence.
7. Verify RTO is at or below 4 hours and RPO is at or below 15 minutes.
8. Write `TrackingDisasterRecoveryEvidence`.
9. Attach evidence to production readiness signoff.

## Evidence requirements

Each run records:

- evidence type: `TrackingDisasterRecoveryEvidence`
- backup id
- source database
- target database
- tested commit
- tested image
- operator
- restore started at
- restore completed at
- RTO hours
- RPO minutes
- table checks
- tenant-boundary checks
- route smoke checks
- attachment and document link checks
- audit log checks
- failures
- remediation owner
- restore_release_decision

## Release gate

Production readiness is blocked when restore evidence is missing, RTO cannot meet 4 hours, RPO cannot meet 15 minutes, restored tenant boundaries cannot be verified, route smoke checks fail, attachments or document links disappear without evidence, audit rows lose actor/company/route/operation/correlation/result/timestamp, or any required table cannot be validated.
