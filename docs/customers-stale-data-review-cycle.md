# Customer Stale Data Review Cycle

Customer stale data reviews use `GET /api/customers/:id/stale-data-reviews` and `PUT /api/customers/:id/stale-data-reviews`. Customer detail also returns `stale_data_reviews` so the inspector can show review status without a second request.

## Scope

The review cycle covers customer `profile`, `contacts`, `billing rules`, `service rules`, `locations`, and `contracts`. Each section can be flagged as stale data when the source record has changed after the last review, has never been reviewed, or has reached the next review date.

## Storage

`backend/migrations/0249_customer_stale_data_reviews.sql` creates `customer_stale_data_reviews` with tenant and customer scope, section and status constraints, required account owner routing, `last_reviewed_at`, `next_review_at`, review completion fields, source update evidence, and due-review indexes.

## API

`GET /api/customers/:id/stale-data-reviews` returns `stale_data_reviews` with the section, account owner route, review status, review completion, next review date, source updated date, stale data flag, and policy flags. Stable read failures return `customer_stale_data_reviews_query_failed`.

`PUT /api/customers/:id/stale-data-reviews` replaces the customer review set with validated rows. Requests must include a valid section, account owner user or group, valid date ordering, and no duplicate sections. Writes require customer update permission, CSRF `customers.v1`, idempotency, and audit review outcomes through `customer_stale_data_reviews_update`. Stable write failures include `customer_stale_data_reviews_update_failed`, `customer_stale_data_reviews_audit_failed`, `invalid_customer_stale_data_review_section`, `invalid_customer_stale_data_review_date`, `missing_customer_stale_data_review_owner`, `duplicate_customer_stale_data_review`, and `too_many_customer_stale_data_reviews`.

## Inspector

The `/customers/:customer_id` inspector adds `("stale-data-reviews", "Stale Reviews")`. The table shows profile, contacts, billing rules, service rules, locations, and contracts with account owner routing, review completion, next review date, stale data state, and policy flags.

## Audit And Rollback

The audit payload stores before and after review snapshots, account owner routing, sections, stale review counts, review completion, next review date, and policy flags. Rollback classification is compensating because production rollback must preserve stale review assignments, due dates, completion outcomes, and audit evidence before a forward fix.
