# Customer Segmentation

Customer segmentation is implemented as a tenant-scoped customer child resource backed by `backend/migrations/0203_customer_segments.sql`.

Supported segment types are `strategic`, `transactional`, `high_touch` (High touch), `enterprise`, `inactive`, `at_risk` (At risk), and `custom`. Custom segments require `custom_segment_name`. Each segment can link to customer service rules through `service_rule_ids`, customer automation rules through `automation_rule_ids`, and a route-backed saved view through `saved_view_key`.

Routes:

| Route | Purpose |
| --- | --- |
| `GET /api/customers?segment={segment}` | Filters the customer directory by stored segment membership. |
| `GET /api/customers?saved_view={saved_view}` | Applies supported segment-backed saved views such as `segment_strategic`, `segment_high_touch`, `segment_enterprise`, `segment_inactive`, and `segment_at_risk`. |
| `GET /api/customers/:id/segments` | Returns the customer's segment records for profile display. |
| `PUT /api/customers/:id/segments` | Replaces segment assignments, validates duplicates and rule-link limits, and audits before/after changes. |

`PUT /api/customers/:id/segments` requires customer update/admin permission, CSRF `customers.v1`, and `idempotency-key`. Stable validation errors include `missing_customer_segment_type`, `invalid_customer_segment_type`, `missing_customer_custom_segment_name`, `duplicate_customer_segment`, `too_many_customer_segments`, `too_many_customer_segment_rule_links`, and `invalid_customer_segment_saved_view`.

Segment changes audit `customer_segments_update` with before/after segment snapshots, changed fields, segment types, saved-view keys, service-rule link count, automation-rule link count, actor, company, customer id, correlation id, and idempotency key.

Verification:

- `powershell -ExecutionPolicy Bypass -File scripts/customers-segmentation-check.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/customers-route-documentation-check.ps1`

This adds no IBM deployment route, STLoads publication route, external customer mutation route, or build/deploy requirement.
