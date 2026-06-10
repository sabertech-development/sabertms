# Carrier Migration Risk Classification

## Scope

Classify carrier migrations as low, medium, or high risk before route code depends on them. Carrier migration risk is represented in the frontend by `CarrierMigrationRiskPolicy` and `CarrierMigrationRiskProfile`, checked by `carrier_migration_risk_policies`, surfaced through `carrier_migration_risk_profile_rows`, and verified by `scripts/carriers-migration-risk-classification-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_migration_risk_classification` | Classify carrier migrations as low, medium, or high risk. | `carrier_migration_risk_classification_missing` | `carrier_migration_risk_classified` |
| `carrier_migration_destructive_change_review` | Identify destructive changes and require review before destructive carrier data or audit evidence can be affected. | `carrier_migration_destructive_change_unreviewed` | `carrier_migration_destructive_change_reviewed` |
| `carrier_migration_backfill_tenant_isolation` | Identify backfills and tenant isolation risk with row counts, company scope predicates, and idempotent rerun evidence. | `carrier_migration_tenant_isolation_unverified` | `carrier_migration_tenant_isolation_verified` |
| `carrier_migration_data_loss_review` | Identify data-loss risk for payment, remittance, compliance, insurance, document, claim, task, webhook, legal hold, and audit evidence. | `carrier_migration_data_loss_unreviewed` | `carrier_migration_data_loss_reviewed` |
| `carrier_migration_rollback_forward_fix_path` | Identify rollback or forward-fix path, compatible application revision, restore point when required, and post-fix smoke scope. | `carrier_migration_rollback_path_missing` | `carrier_migration_rollback_path_recorded` |
| `carrier_migration_high_risk_verification` | Require extra verification for high-risk migrations, including restored-copy rehearsal, tenant isolation proof, destructive review, data-loss review, route smoke, and owner signoff. | `carrier_migration_high_risk_verification_missing` | `carrier_migration_high_risk_verified` |
| `carrier_migration_route_impact` | Document route impact for every migration, including no-impact decisions. | `carrier_migration_route_impact_missing` | `carrier_migration_route_impact_documented` |

## Risk Levels

Low risk migrations are additive indexes, additive nullable columns, read-model-only helpers, or route documentation changes that do not backfill durable carrier rows and do not remove data. Medium risk migrations include company scope backfills, idempotent carrier detail section backfills, index changes that affect major list/detail routes, or non-destructive route compatibility work. High risk migrations include destructive changes, payment or remittance changes, compliance or legal evidence changes, duplicate merge cleanup, data-loss risk, cross-company tenant isolation risk, or any migration that blocks rollback without a tested forward-fix path.

## Migration Profiles

| Migration key | Risk | Backfill | Route impact |
| --- | --- | --- | --- |
| `carrier_additive_index` | low | no | `GET /api/carriers`, `GET /api/carriers/:id` |
| `carrier_company_scope_backfill` | medium | yes | `GET /api/carriers`, `GET /api/carriers/:id`, contacts, documents, tasks |
| `carrier_payment_profile_backfill` | high | yes | `PATCH /api/carriers/:id`, rates, export |
| `carrier_duplicate_merge_cleanup` | high | yes | duplicate candidates, duplicate review, merge, tasks, claims |

## Required Evidence

Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path before production readiness. Required fields include `risk_level`, `destructive_changes`, `backfill_required`, `tenant_isolation_risk`, `data_loss_risk`, `rollback_or_forward_fix_path`, `extra_verification`, and `route_impact`.

## High-Risk Verification

Require extra verification for high-risk migrations. Extra verification must include restored-copy rehearsal, route smoke, tenant isolation proof, row-count reconciliation, rollback classification check, migration manifest check, owner signoff, backup or restore-point identifier, route impact review, and redaction or permission smoke when payment, compliance, document, identity, fraud, task, claim, webhook, or audit data is affected.

## Route Impact

Document route impact for all carrier migrations. The route impact must name affected browser routes, API routes, permissions, redaction behavior, performance impact, audit impact, and rollback or forward-fix smoke scope. No-impact decisions must still name the reviewed carrier route family.

## Audit Requirements

Audit risk classification with `carrier_migration_risk_classified`, `carrier_migration_destructive_change_reviewed`, `carrier_migration_tenant_isolation_verified`, `carrier_migration_data_loss_reviewed`, `carrier_migration_rollback_path_recorded`, `carrier_migration_high_risk_verified`, and `carrier_migration_route_impact_documented`. Evidence must include actor, company, migration key, risk level, destructive changes, backfill state, tenant isolation risk, data-loss risk, rollback or forward-fix path, extra verification, route impact, stable errors, changed fields, and correlation id without credentials, tokens, raw SQL values, private payment details, restricted notes, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-migration-risk-classification-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
