Customer notification consent controls use `GET /api/customers/:id/notification-consents`
and `PUT /api/customers/:id/notification-consents`. Consent records are stored in
`customer_notification_consents` from
`backend/migrations/0228_customer_notification_consent_controls.sql`.

The route tracks consent for email, SMS, portal, EDI, and automated notifications.
Each row links to a customer contact, a
`communication_preference_id`, or both so consent follows the same communication
preferences used by customer notification workflows.

Writes replace the customer consent set and require customer update/admin
permission, CSRF `customers.v1`, and an `idempotency-key`. Validation rejects
missing contact/preference links, invalid channels, invalid consent state,
duplicate consent links, and oversized requests.

Notification send flows must call the consent guard before sending. Granted and
not-required states allow sending; missing, pending, or revoked consent returns
`customer_notification_consent_missing`,
`customer_notification_consent_required`, or
`customer_notification_consent_revoked` so callers can prevent sending.

Successful updates audit `customer_notification_consents_update` with before and
after states, email/SMS/portal/EDI/automated notification counts, linked
communication preferences, revoked state, prevent sending evidence, correlation
id, and idempotency key.
