# Customer webhook delivery history

Customer webhook delivery history records delivery attempts for customer
webhook/API subscriptions. Records are stored in `customer_webhook_deliveries`
and surfaced as `webhook_deliveries` on the customer detail response.

`GET /api/customers/:id/webhook-deliveries` returns delivery attempts with
status, response code, retry count, failure reason, linked Task, payload hash,
redaction state, retry timing, and suppression evidence. Redact payloads unless permissioned
with `customers.webhooks.payload`; redacted payloads are marked
with `customer_webhook_delivery_payload_redacted`.

`POST /api/customers/:id/webhook-deliveries/:delivery_id/retry` marks a failed
or queued delivery for retry and increments retry count. `POST
/api/customers/:id/webhook-deliveries/:delivery_id/suppress` suppresses a
delivery with a required reason. Both routes require customer update permission,
CSRF, idempotency key, and audit evidence.

Link failed deliveries to Tasks through `task_id` so operators can follow up on
customer-impacting webhook failures. Retry and suppression controls write
`customer_webhook_delivery_retry` and `customer_webhook_delivery_suppressed`
audit events with delivery attempts, response code, retry count, failure reason,
task id, actor, reason, idempotency key, and correlation id.
