# Assets API Versioning

Assets API Versioning defines `assets.v1` as the active Asset response contract. This pass exists to Version asset API response contracts, Document supported and deprecated fields, Preserve backward compatibility for active integrations, and Add contract tests for versioned responses without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

Document path: `docs/assets-api-versioning.md`.

Backend contract identifiers are `ASSET_API_CONTRACT_VERSION`, `AssetApiVersionContract`, `asset_api_version_contracts`, `asset_default_contract_version`, `contract_version`, `supported_fields`, `deprecated_fields`, `backward_compatibility`, and `stable_error`.

## Contract

Every version-aware Asset JSON response should include `contract_version: "assets.v1"` when emitted by list or detail routes, and CSV exports should include `x-sabertms-contract-version: assets.v1`. Existing active integrations may continue to omit `contract_version`; supported consumers must treat a missing value as `assets.v1` while v1 remains the only active Asset contract.

| Contract key | Route family | Supported fields | Deprecated fields | Compatibility rule | Stable error |
| --- | --- | --- | --- | --- | --- |
| `asset_list_response_v1` | `GET /api/assets` | `contract_version`, `assets`, filters, sort, pagination cursor compatibility, permission-redacted Asset row fields, risk/setup summaries, and additive Asset row fields. | None; legacy payloads may omit `contract_version` and contract metadata. | Missing `contract_version` defaults to `assets.v1`; unknown additive fields are ignored by supported clients. | `asset_contract_version_unsupported` |
| `asset_detail_response_v1` | `GET /api/assets/:id` | `contract_version`, profile, availability, hierarchy, yard, reservations, compatibility, damage, incidents, fuel/energy, reefer controls, components, parts, vendors including performance scorecards and `financial_metrics_restricted` redaction state, warranties, lease, finance, security, insurance, jurisdiction, permits, environmental compliance, stale review, ownership labels, record lock, lifecycle, approvals, command/event boundary, downtime, assignments, maintenance including SLA tracking fields, compliance, documents, tracking, telematics, location history, utilization, load history, risk summary, audit summary, and section limits. | Top-level profile aliases are not preferred; nested `profile` remains the canonical Asset detail envelope. | Legacy detail payloads without `contract_version` continue to hydrate through the `profile` envelope and default optional sections. | `asset_contract_version_unsupported` |
| `asset_export_response_v1` | `GET /api/assets/export` | `x-sabertms-contract-version`, CSV column allowlist, filters, selected ids, redaction state, generated timestamp, row count, and audit correlation. | Unversioned export metadata is deprecated but accepted while `assets.v1` is active. | CSV exports keep existing columns additive-only and surface `assets.v1` through metadata. | `asset_contract_version_missing` |
| `asset_section_response_v1` | Asset section GET routes | `contract_version` plus hierarchy, yard, reservations, compatibility, damage, incidents, fuel/energy, reefer, components, parts, vendors including vendor performance scorecard fields, warranties, lease, finance, security, claims, jurisdiction, permits, environmental compliance, stale review, ownership labels, record lock, lifecycle, approvals, command/event boundary, downtime, inspections, assignments, maintenance including `sla_policy_key`, `sla_due_at`, `sla_state`, `sla_due_soon`, `sla_overdue`, `sla_breached`, and `sla_task_route`, compliance, documents, tracking, geofence, location history, utilization, costs, and load history fields. | None; omitted optional section arrays default to empty collections. | Older section clients may omit optional arrays and contract metadata; frontend defaults preserve empty sections. | `asset_contract_version_unsupported` |
| `asset_mutation_response_v1` | Asset POST, PATCH, PUT, import, duplicate review, restore, inspection, document, assignment, maintenance, compliance, telematics, and workflow mutation routes | `contract_version`, Asset id, mutation state, refreshed Asset row, `updated_at`, changed fields, stable error, correlation id, idempotency key, and route-owned audit operation. | Unversioned mutation success envelopes are deprecated for new integrations. | Active integrations may keep reading existing top-level mutation fields while ignoring `contract_version`. | `asset_contract_version_missing` |
| `asset_legacy_compatibility_v1` | All Asset API routes | `contract_version` is additive and does not remove existing v1 fields without a new documented Asset contract. | Removed fields are not allowed inside `assets.v1`; deprecated fields must remain readable until a new contract version ships. | Missing `contract_version` is treated as `assets.v1` for active integrations. | `asset_contract_version_unsupported` |

Breaking changes require a new Asset contract version, updated route documentation, migration or backend notes when applicable, compatibility guidance, and contract tests before release. The static gate is `scripts/assets-api-versioning-check.ps1`.

## Route Coverage

Assets API versioning evidence covers browser routes `/assets`, `/assets?selected_id={asset_id}`, `/assets?mode=create`, `/assets?mode=import`, `/assets/:asset_id/assignments`, `/assets/:asset_id/maintenance`, `/assets/:asset_id/shop-appointments`, `/assets/:asset_id/compliance`, `/assets/:asset_id/documents`, `/assets/:asset_id/tracking-provider`, `/assets/:asset_id/telematics`, `/assets/:asset_id/location-history`, `/assets/:asset_id/audit`, `/assets/:asset_id/setup-completeness`, `/tracking?asset={unit_number}`, and `/loads?asset={unit_number}`.

Assets API versioning evidence covers every Asset API route listed in `docs/assets-route-documentation.md` and `apiroutes.md`; missing route coverage in either file is a release blocker.

## Local Gate

Run `scripts/assets-api-versioning-check.ps1` to verify the Asset API versioning contract, docs, default `assets.v1` behavior, stable errors, and route inventory.

Assets API versioning contract passed.

