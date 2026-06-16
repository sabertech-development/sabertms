# Load Boards posting readiness

Document path: `docs/loadboards-posting-readiness.md`.

Load Boards posting readiness blocks unsafe public-board posts before an operator queues a handoff to STLoads. This adds no backend route; it hardens existing browser behavior and existing route contracts.

The readiness check covers carrier, customer, equipment, lane, rate, appointment, document, compliance, customer rule, facility rule, and visibility data. Any blocker prevents `POST /api/loadboard/stloads/push?load_id={load_id}` from being enabled for the row or from being included in bulk queue review. The operator sees plain-English readiness blockers and the safest next action, such as resolving carrier safety review, completing lane restrictions, reviewing documents, or having an authorized user review rate data.

Readiness refresh uses the existing load read route `GET /api/loadboard/loads?selected_id={load_id}&limit=1`. The refresh path rehydrates the selected load from the company-scoped read model before the operator retries posting. The selected-row inspector can continue to use `GET /api/loadboard/loads/:id/events?category=stloads` for STLoads event context, but readiness itself is derived from the load read model.

Permission redaction applies to readiness copy. This permission redaction means operators without financial visibility see rate blockers as authorized-review work, not raw rate, margin, or carrier-cost detail. Normal readiness surfaces do not show raw provider payloads, route names, SQL errors, stack traces, credentials, tokens, customer contract text, private notes, margin, carrier cost, or unrestricted contacts.

Audit event names for this workflow are `loadboard_posting_readiness_checked`, `loadboard_posting_readiness_blocked`, and `loadboard_posting_readiness_refreshed`. These events describe the operator-safe readiness decision and refresh action; posting side effects still remain on the existing STLoads handoff and `search_audit_log` evidence paths.

Blocked posting remains fail-closed. This blocked posting behavior means missing or unsafe readiness data disables direct posting and bulk posting. STLoads remains the load board of record.
