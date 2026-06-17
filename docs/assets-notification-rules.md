# Assets Notification Rules

Asset notification rules render bounded, deduped, audit-traceable notification evidence in the selected Asset inspector. The feature uses the existing `GET /api/assets/:id` detail payload and existing Asset subroutes; it adds no backend route, browser route, database migration, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

This notification rules contract is documented in `docs/assets-notification-rules.md`.

## Requirements

- Support notifications for maintenance due, compliance expiring, assignment conflict, telematics failure, inspection failure, damage report, theft status, and hold release.
- Route notifications by owner, terminal, asset type, and severity.
- Suppress duplicate active notifications.
- Audit notification generation.

## Route Contract

| Route | Request fields | Response fields | Permissions | Stable errors | Audit requirements | Route dependencies |
| --- | --- | --- | --- | --- | --- | --- |
| `GET /api/assets/:id` | Asset id path parameter. | `AssetDetailResponse.notifications` with `AssetNotificationRulesResponse`, `AssetNotificationRule`, `AssetNotificationCandidate`, `AssetNotificationAuditSummary`, `rules`, `active_notifications`, `owner_group`, `terminal`, `asset_type`, `severity`, `route_target`, `source_route`, `dedupe_key`, `suppressed_duplicate_count`, `bounded_by`, and `notification_route`. | `assets.read` or documented read aliases. | `authentication_required`, `missing_company_scope`, `forbidden`, `database_unconfigured`, `not_found`, `asset_detail_query_failed`. | Notification generation is read-side evaluation for the inspector and exposes `asset_notification_generation_evaluated` with active notification count and duplicate suppression count. Existing mutation routes continue writing durable Asset audit events. | Same-company `assets`, maintenance summary, compliance summary, tracking provider, telematics read model, risk flags, damage reports, incidents, security theft case, maintenance holds, compliance holds, dispatch hold, browser inspector `Notifications`, and the full Assets API route inventory. |

## Rule Coverage

The backend rule engine uses `asset_notification_rules_response`, `asset_notification_rules`, `asset_notification_candidates`, `asset_notification_candidate`, `asset_notification_deduped`, and `ASSET_DETAIL_NOTIFICATION_LIMIT`.

Rule event types are:

- `maintenance_due`
- `compliance_expiring`
- `assignment_conflict`
- `telematics_failure`
- `inspection_failure`
- `damage_report`
- `theft_status`
- `hold_release`

Each active notification includes routing keys for owner, terminal, asset type, and severity. The generated `route_target` points to Tasks with source, asset id, event type, owner, terminal, asset type, and severity query evidence. Duplicate active notifications are suppressed by `dedupe_key` before the inspector rows are bounded.

## Inspector Contract

The `Notifications` inspector section uses `asset_notification_detail_rows`.

Visible rows include:

- active notification count and `ASSET_DETAIL_NOTIFICATION_LIMIT` bound
- rule event type coverage
- duplicate suppression count
- notification route
- audit operation and source route
- active notification rows with owner, terminal, asset type, route target, source route, and reason

The inspector does not invent placeholder notifications. When no rule candidate is active, it shows `No active notifications`.

## Evidence

Production evidence must include:

- `GET /api/assets/:id` response with `notifications`.
- Inspector evidence showing the `Notifications` rows.
- Rule coverage for maintenance due, compliance expiring, assignment conflict, telematics failure, inspection failure, damage report, theft status, and hold release.
- Routing evidence for owner, terminal, asset type, and severity.
- Duplicate suppression evidence from `suppressed_duplicate_count`.
- Audit evidence from `asset_notification_generation_evaluated`.
- Contract evidence from `asset_notification_rules_contract_routes_dedupes_and_audits`.
- Local gate evidence from `scripts/assets-notification-rules-check.ps1` before asset production signoff.

## Local Gate

Run `scripts/assets-notification-rules-check.ps1` before asset production signoff. The gate validates this document, `apiroutes.md`, `docs/assets-route-documentation.md`, `docs/assets-acceptance-criteria.md`, backend acceptance criteria, frontend `Notifications` helpers, and the full Assets route inventory entry.
