# Carrier Production Signoff Checklist

## Scope

Carrier production signoff checklist records the required approvals before production release. Release documentation must show signoff status, accountable owner, reviewed date, evidence packet, affected route families, unresolved blockers, accepted residual risk, and explicit approve or block decision for each required approval.

Carrier production signoff is represented in the frontend by `CarrierProductionSignoffPolicy` and `CarrierProductionSignoffChecklistItem`, checked by `carrier_production_signoff_policies`, surfaced by `carrier_production_signoff_rows`, and verified by `scripts/carriers-production-signoff-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_production_signoff_required_roles` | Require engineering, operations, compliance, accounting, claims, carrier sales, QA, and DevOps signoff where applicable. | `carrier_production_signoff_missing` | `carrier_production_signoff_roles_reviewed` |
| `carrier_production_signoff_evidence_packet` | Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, and rollback readiness. | `carrier_production_signoff_evidence_missing` | `carrier_production_signoff_evidence_recorded` |
| `carrier_production_signoff_evidence_store` | Store signoff evidence with owner, date, environment, route coverage, evidence links, blocker status, and accepted risk. | `carrier_production_signoff_store_missing` | `carrier_production_signoff_evidence_stored` |
| `carrier_production_signoff_release_block` | Block release when signoff is incomplete. | `carrier_production_signoff_incomplete` | `carrier_production_signoff_release_blocked` |
| `carrier_production_signoff_route_impact` | Document route impact for every production signoff role. | `carrier_production_signoff_route_impact_missing` | `carrier_production_signoff_route_impact_documented` |

## Required Signoffs

1. `engineering signoff`
   - Required for all carrier production releases and every carrier route, migration, source contract, or frontend workflow change.
   - Evidence includes tests, route docs, migrations, permissions, audit, rollback readiness, and source contract checks.
   - Blocks release when tests, route docs, migration safety, source contracts, permission coverage, audit evidence, or rollback readiness is missing.

2. `operations signoff`
   - Required when carrier directory, onboarding, assignment eligibility, import, export, tasks, communication history, duplicate review, or operational workflows change.
   - Evidence includes smoke checks, manual workflow evidence, monitoring, audit, route docs, and rollback readiness.
   - Blocks release when core carrier workflows, imports, exports, assignment eligibility, operational smoke checks, monitoring, or rollback escalation evidence is missing.

3. `compliance signoff`
   - Required when compliance, insurance, authority, identity, legal hold, fraud, approval, block, restore, document, or restricted evidence changes.
   - Evidence includes compliance verification, insurance verification, audit, permissions, route docs, rollback readiness, and risk acceptance.
   - Blocks release when compliance hold, insurance hold, authority, identity, legal hold, approval, block/restore, audit, or permission evidence is incomplete.

4. `accounting signoff`
   - Required when rates, payment profile, factoring, remittance, banking verification, financial redaction, claims amounts, export, or settlement readiness changes.
   - Evidence includes payment profile verification, rate evidence, financial redaction, permissions, audit, route docs, and rollback readiness.
   - Blocks release when financial values, payment profile, rates, factoring, remittance, claim amounts, export redaction, audit, or permission evidence is incomplete.

5. `claims signoff`
   - Required when claims, incidents, claim documents, claim tasks, carrier legal holds, financial claim fields, or claims audit behavior changes.
   - Evidence includes claims workflow evidence, document evidence, audit, permissions, route docs, and rollback readiness.
   - Blocks release when claim or incident fields, claim documents, restricted claim values, claim tasks, audit, permissions, or rollback evidence is incomplete.

6. `carrier sales signoff`
   - Required when carrier profile, contacts, lanes, preferred customer context, onboarding readiness, duplicate review, merge, or relationship workflows change.
   - Evidence includes workflow evidence, route docs, permissions, audit, smoke checks, and rollback readiness.
   - Blocks release when profile, contact, lane, relationship, duplicate review, merge, onboarding, audit, permission, or rollback evidence is incomplete.

7. `QA signoff`
   - Required for every carrier production release and every browser, API, import, export, permission, smoke, regression, manual QA, or route documentation change.
   - Evidence includes tests, manual QA, smoke checks, route docs, permissions, negative tests, and no demo data evidence.
   - Blocks release when tests, manual QA, smoke checks, permission negatives, route inventory, no-demo evidence, or unresolved defects are incomplete.

8. `DevOps signoff`
   - Required when deployment readiness, smoke checks, monitoring, alerting, rollback validation, runtime configuration, route latency, import/export volume, or production incident response changes.
   - Evidence includes smoke checks, monitoring, alert owners, rollback readiness, route docs, and runtime configuration evidence.
   - Blocks release when smoke checks, monitoring, alert ownership, rollback readiness, runtime configuration, or incident escalation evidence is incomplete.

## Evidence Store

Store signoff evidence in the release evidence packet. Each record must include signoff role, accountable owner, reviewed_at, environment, affected routes, command output or manual evidence, route documentation status, migration or rollback notes where applicable, smoke result, monitoring or alert evidence where applicable, audit and permission evidence, blocker disposition, accepted residual risk, and final decision.

## Release Rule

Block release when signoff is incomplete. A carrier release is not production ready when any applicable signoff is missing, stale, lacks route evidence, lacks rollback readiness, lacks monitoring evidence, lacks permission or audit evidence, lacks smoke or test evidence, or has unresolved blockers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-production-signoff-check.ps1` to verify the source contract, documentation contract, signoff roles, evidence categories, release blockers, and route inventory remain aligned.
