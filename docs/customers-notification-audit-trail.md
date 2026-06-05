# Customer Notification Audit Trail

Customer notification audit trail records tenant-scoped evidence for customer emails, portal messages, EDI notifications, SMS notices, and automated customer updates. Records live in `customer_notification_audit` from `backend/migrations/0191_customer_notification_audit.sql`.

`GET /api/customers/:id` includes `notification_audit`, and `GET /api/customers/:id/notifications` returns the same audit rows as a focused read route. Rows include channel, notification type, recipient label, delivery state, delivery state reason, state changed timestamp, changed-by actor, provider message id, correlation id, and links to loads, tenders, documents, invoices, tasks, and automation rules.

Message content is sensitive. Operators without `customers.notifications.read_content` or `customers.admin` receive `message_content: null` and `message_content_redacted: true`. Permissioned operators can inspect subject and content for delivery review.

Delivery state changes are preserved as audit evidence in the table before read routes return them. This feature does not add an IBM deployment route, external publication route, or STLoads mutation path.

Run `scripts/customers-notification-audit-trail-check.ps1` after changing notification storage, redaction, route docs, inspector rendering, or task tracking.
