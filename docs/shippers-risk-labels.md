# Shippers Risk Labels

## Scope

Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk. Require extra verification for high-risk labels. Use labels in release blockers. Document risk acceptance.

Shipper risk labels are represented in the frontend by `ShipperRiskLabelPolicy` and `ShipperRiskLabel`, checked by `shipper_risk_label_policies`, listed by `shipper_risk_labels`, surfaced by `shipper_risk_label_rows`, validated by `shipper_risk_label_requires_extra_verification`, and verified by `shipper_risk_labels_contract_maps_high_risk_release_blockers_and_acceptance` plus `scripts/shippers-risk-labels-check.ps1`. This document is `docs/shippers-risk-labels.md`.

This risk labels pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_risk_label_supported_categories` | Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk. | `shipper_risk_label_missing` | `shipper_risk_label_supported_categories_reviewed` |
| `shipper_risk_label_task_classification` | Classify Shipper tasks before completion evidence is accepted. | `shipper_risk_label_missing` | `shipper_risk_label_task_classified` |
| `shipper_risk_label_high_risk_verification` | Require extra verification for high-risk labels. | `shipper_risk_label_high_risk_verification_missing` | `shipper_risk_label_high_risk_verified` |
| `shipper_risk_label_release_blockers` | Use labels in release blockers. | `shipper_risk_label_release_blocker_missing` | `shipper_risk_label_release_blocker_recorded` |
| `shipper_risk_label_acceptance` | Document risk acceptance with owner, route impact, compensating control, and revisit date. | `shipper_risk_label_acceptance_missing` | `shipper_risk_label_acceptance_documented` |
| `shipper_risk_label_route_impact` | Document route impact for every risk label. | `shipper_risk_label_route_impact_missing` | `shipper_risk_label_route_impact_documented` |

Required fields are `risk_key`, `risk_label`, `risk_category`, `severity`, `task_scope`, `route_scope`, `extra_verification`, `release_blocker_rule`, `risk_acceptance`, and `route_impact`.

## Required Labels

Required Shipper risk labels are `risk: security`, `risk: migration`, `risk: performance`, `risk: external dependency`, `risk: production deploy`, `risk: compliance`, `risk: pickup rules`, `risk: EDI/API mapping`, `risk: data quality`, and `risk: restricted instruction`.

## High-Risk Verification

Require extra verification for high-risk labels. High-risk Shipper labels include security, migration, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality when route impact is unsafe, and restricted instruction. Extra verification includes permission matrix checks, redaction checks, negative auth tests, migration manifest checks, rollback classification, tenant isolation proof, provider failure fixtures, sandbox tender fixture, cross-company mapping negative tests, post-deploy smoke, rollback readiness, restricted field negative tests, and audit log leak checks.

## Release Blockers

Use labels in release blockers. A high-risk label blocks release when required verification, route documentation, owner evidence, risk acceptance, route impact, smoke evidence, rollback evidence, or signoff is missing or stale.

## Risk Acceptance

Document risk acceptance before moving a risk to hardening or deferred scope. Acceptance must name accountable owner, accepted risk, affected routes, compensating control, verification evidence, expiration or revisit date, and production signoff state.

## Route Inventory

Browser route coverage includes `/shippers`.

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-risk-labels-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.

Local gate output is `Shippers risk labels contract passed.`
