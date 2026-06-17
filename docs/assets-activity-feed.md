# Assets Activity Feed

Asset activity feed renders a bounded, audit-backed activity timeline in the selected Asset inspector. It uses existing Asset detail and event stream data; it adds no backend route, browser route, database migration, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

This activity feed contract is documented in `docs/assets-activity-feed.md`.

## Requirements

- Show recent asset activity in the inspector.
- Include actor, timestamp, action, source route, and linked record.
- Keep activity feed bounded.
- Add tests for activity ordering.

## Route Contract

| Route | Request fields | Response fields | Permissions | Stable errors | Audit requirements | Route dependencies |
| --- | --- | --- | --- | --- | --- | --- |
| `GET /api/assets/:id` | Asset id path parameter. | `AssetDetailResponse.event_stream` with `AssetEventStreamRecord` rows used by inspector `Activity` rows. | `assets.read` or documented read aliases. | `authentication_required`, `missing_company_scope`, `forbidden`, `database_unconfigured`, `not_found`, `asset_detail_query_failed`. | Read-only detail route does not create mutation audit rows. Activity rows are reconstructed from persisted `asset_audit_events` evidence already recorded by Asset write routes. | Same-company `assets`, `asset_audit_events`, `GET /api/assets/:id/events`, browser `/assets?selected_id={asset_id}`, and inspector `Activity`. |
| `GET /api/assets/:id/events` | Asset id path parameter, optional `category`, optional comma-separated `categories`, and optional `limit`. | `AssetEventStreamResponse` with `AssetEventStreamRecord` fields `actor_email`, `occurred_at`, `operation`, `route`, `linked_record_type`, and `linked_record_id`. | `assets.read` or documented read aliases. | `authentication_required`, `missing_company_scope`, `forbidden`, `database_unconfigured`, `not_found`, `asset_event_stream_category_invalid`, `asset_event_stream_query_failed`. | Event stream reads do not create mutation audit rows. Returned rows are sourced from `asset_audit_events` and redacted by the event stream contract. | Same-company `assets`, `asset_audit_events`, browser inspector `Event Stream`, and browser inspector `Activity`. |

## Inspector Contract

The `Activity` inspector section uses `asset_activity_detail_rows`, `asset_activity_ordered_events`, `asset_activity_feed_limit`, `asset_activity_action_label`, `asset_activity_actor`, and `asset_activity_linked_record`.

Rows are sorted newest first by timestamp and then by event id for deterministic ties. The feed is bounded by `ASSET_ACTIVITY_FEED_LIMIT` and the detail event-stream bound, whichever is smaller. Every visible row includes:

- timestamp from `AssetEventStreamRecord.occurred_at`
- action from `AssetEventStreamRecord.operation`
- actor from `AssetEventStreamRecord.actor_email` with `system` fallback
- source route from `AssetEventStreamRecord.route`
- linked record from `linked_record_type` and `linked_record_id`

The inspector does not invent placeholder activity. When no persisted Asset event exists, it shows `No activity`.

## Evidence

Production evidence must include:

- `GET /api/assets/:id` response with bounded `event_stream` rows.
- `GET /api/assets/:id/events` response for the same Asset.
- Inspector evidence showing `Activity` rows with actor, timestamp, action, source route, and linked record.
- Ordering evidence from `asset_activity_feed_orders_events_and_shows_route_actor_link`.
- Local gate evidence from `scripts/assets-activity-feed-check.ps1` before asset production signoff.

## Local Gate

Run `scripts/assets-activity-feed-check.ps1` before asset production signoff. The gate validates this document, `apiroutes.md`, `docs/assets-route-documentation.md`, `docs/assets-acceptance-criteria.md`, backend acceptance criteria, frontend Activity helpers, and the full Assets route inventory entry.
