# Asset Stale Data Review Cycle

Asset stale data review cycle is documented in `docs/assets-stale-data-review.md` and checked by `scripts/assets-stale-data-review-check.ps1`.

Implemented routes:

- `GET /api/assets/:id/stale-data-review`
- `PUT /api/assets/:id/stale-data-review`
- `GET /api/assets/:id`

The workflow stores tenant-scoped review state in `asset_stale_data_reviews`, surfaces `Stale Review` in the Asset inspector, and covers profile, ownership, compliance, maintenance schedule, telematics profile, and terminal data. Updates compare reviewed sections against the policy section list, flag stale sections, route stale data review tasks to the owner through `owner_task_route`, track review completion with `review_completed_at`, track the next review date with `next_review_due_at`, and audit review outcomes through `asset_stale_data_review_updated`.

Stable errors include `asset_stale_data_review_reason_required`, `asset_stale_data_review_sections_required`, `asset_stale_data_review_section_invalid`, `asset_stale_data_review_policy_required`, `asset_stale_data_review_policy_invalid`, `asset_stale_data_review_last_reviewed_invalid`, `asset_stale_data_review_completed_invalid`, `asset_stale_data_review_next_review_required`, `asset_stale_data_review_next_review_invalid`, `asset_stale_data_review_owner_required`, `asset_stale_data_review_status_invalid`, `asset_stale_data_review_completion_requires_all_sections`, `asset_stale_data_review_outcome_required`, `asset_stale_data_review_query_failed`, `asset_stale_data_review_update_failed`, and `asset_stale_data_review_audit_failed`.

This stale data review cycle adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
