# Assets Damage Workflow

Asset damage workflow records damage reports with severity, location on asset, photos, reporter, reported date, owner, repair requirement, maintenance linkage, claim linkage, document linkage, lifecycle status, and dispatch-blocking state.

## Route Contract

- `GET /api/assets/:id` includes `damage_reports` for the selected Asset inspector.
- `GET /api/assets/:id/damage` returns active damage reports for the Asset.
- `POST /api/assets/:id/damage` creates a damage report.
- `PATCH /api/assets/:id/damage/:damage_id` updates lifecycle, links, repair requirement, and dispatch-blocking state.

## Damage Evidence

Damage reports are company scoped in `asset_damage_reports`. Supported severities are `minor`, `moderate`, `major`, and `critical`. Supported statuses are `open`, `in_repair`, `claim_pending`, `repaired`, and `closed`. A repair-required report must link to maintenance through `maintenance_issue_id`; claim-pending damage must link to a claim through `claim_id`; document and photo references are stored as operator-visible evidence links.

## Dispatch Hold

When active damage has `dispatch_blocking=true` and the status is `open`, `in_repair`, or `claim_pending`, the workflow sets the Asset on dispatch hold and marks it unavailable. This prevents damaged equipment from being assigned while maintenance, claims, and documents are still unresolved.

## Audit damage updates

Creates and updates audit `asset_damage_report_created` or `asset_damage_report_updated` with before and after damage snapshots, availability snapshots, dispatch hold state, changed fields, reason, actor, company scope, route, and correlation id. Audit failures return `asset_damage_audit_failed`.

## Local Gate

Run `scripts/assets-damage-workflow-check.ps1` before release signoff. The gate verifies route documentation, backend and frontend contract terms, migration coverage, dispatch hold behavior, maintenance and claim links, document/photo evidence, and audit damage updates.
