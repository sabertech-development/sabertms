# Customer Communication Preferences

Customer communication preferences define how customer contacts receive operational notifications. Preferences are tenant-scoped by `company_name` and customer-scoped by `customer_id` in `customer_communication_preferences`.

Stored preference fields include:

- Contact link or contact label
- Preferred channel
- Notification rules
- Quiet hours
- Timezone
- Escalation path
- After-hours behavior
- Tracking customer update opt-in
- Tasks notification opt-in
- Inactive and do-not-contact flags
- Notes

`GET /api/customers/:id` includes `communication_preferences` for the customer inspector. `GET /api/customers/:id/communication-preferences` returns preferences for direct review. `PUT /api/customers/:id/communication-preferences` replaces the customer preference list with company scope, CSRF, idempotency, permission checks, stable validation errors, and audit evidence.

Preference selection respects inactive and do-not-contact flags by disabling Tracking customer updates and Tasks notifications for those contacts. Notification rules link preferences to Tracking customer updates and Tasks notifications while keeping after-hours behavior and escalation path explicit.

Every preference mutation writes `customer_communication_preferences_update` audit evidence with before and after snapshots, changed notification classes, actor, company, customer id, correlation id, and idempotency key. Rollback classification for `0173_customer_communication_preferences.sql` is recorded in `docs/migration-rollback-classification.md`.

This feature adds no IBM deployment route, external publication route, and no STLoads mutation path.
