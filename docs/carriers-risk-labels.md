# Carrier Risk Labels

## Scope

Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, fraud, payment, and data quality risk. Carrier risk labels are represented in the frontend by `CarrierRiskLabelPolicy` and `CarrierRiskLabel`, checked by `carrier_risk_label_policies`, surfaced by `carrier_risk_label_rows`, and verified by `scripts/carriers-risk-labels-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_risk_label_supported_categories` | Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, fraud, payment, and data quality risk. | `carrier_risk_label_missing` | `carrier_risk_label_supported_categories_reviewed` |
| `carrier_risk_label_task_classification` | Classify carrier tasks before completion evidence is accepted. | `carrier_risk_label_missing` | `carrier_risk_label_task_classified` |
| `carrier_risk_label_high_risk_verification` | Require extra verification for high-risk labels. | `carrier_risk_label_high_risk_verification_missing` | `carrier_risk_label_high_risk_verified` |
| `carrier_risk_label_release_blockers` | Use labels in release blockers. | `carrier_risk_label_release_blocker_missing` | `carrier_risk_label_release_blocker_recorded` |
| `carrier_risk_label_acceptance` | Document risk acceptance with owner, route impact, compensating control, and revisit date. | `carrier_risk_label_acceptance_missing` | `carrier_risk_label_acceptance_documented` |
| `carrier_risk_label_route_impact` | Document route impact for every risk label. | `carrier_risk_label_route_impact_missing` | `carrier_risk_label_route_impact_documented` |

## Required Labels

Required carrier risk labels are `risk: security`, `risk: migration`, `risk: performance`, `risk: external dependency`, `risk: production deploy`, `risk: compliance`, `risk: financial`, `risk: fraud`, `risk: payment`, and `risk: data quality`.

## High-Risk Verification

Require extra verification for high-risk labels. High-risk carrier labels include security, migration, external dependency, production deploy, compliance, financial, fraud, and payment. Extra verification includes permission matrix checks, redaction checks, negative auth tests, migration manifest checks, rollback classification, tenant isolation proof, provider failure fixtures, post-deploy smoke, rollback readiness, hold bypass negative tests, financial redaction, fraud override audit, and banking verification evidence.

## Release Blockers

Use labels in release blockers. A high-risk label blocks release when required verification, route documentation, owner evidence, risk acceptance, route impact, smoke evidence, rollback evidence, or signoff is missing or stale.

## Risk Acceptance

Document risk acceptance before moving a risk to hardening or deferred scope. Acceptance must name accountable owner, accepted risk, affected routes, compensating control, verification evidence, expiration or revisit date, and production signoff state.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-risk-labels-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
