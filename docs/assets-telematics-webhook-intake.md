# Asset Telematics Webhook Intake

Asset telematics webhook intake is documented in `docs/assets-telematics-webhook-intake.md`, checked by `scripts/assets-telematics-webhook-intake-check.ps1`, stored in `asset_telematics_webhook_events`, and exposed on `POST /api/assets/telematics/webhooks/:provider`.

The route accepts provider pings, location events, odometer events, reefer readings, alarms, and device health callbacks from configured tracking providers. Requests carry company scope, provider event id, event type, asset id, unit number, device id, occurred timestamp, location, odometer, engine hours, reefer temperature, alarm metadata, device health, provider signature, shared secret, and a sanitized payload summary.

Webhook authentication validates either the provider signature or shared secret against the configured tracking provider webhook secret reference. Provider signature validation uses `asset_telematics_webhook_signature_valid`; shared secret validation uses the same configured secret reference. Requests without a valid provider signature or shared secret fail closed before persistence.

Deduplicate repeated events by the company, provider, and provider event id uniqueness policy in `asset_telematics_webhook_events`. A first-seen event records `asset_telematics_webhook_event_ingested`; a replayed provider event records `asset_telematics_webhook_duplicate_suppressed` and does not re-apply active telematics state. Webhook ingestion updates the existing telematics read model and location history when the payload identifies a same-company asset and includes matching event data.

Audit webhook ingestion through `asset_telematics_webhook_event_ingested`, `asset_telematics_webhook_duplicate_suppressed`, and `asset_telematics_webhook_audit_failed` evidence. Audit payloads include provider key, provider event id, event type, asset/device identifiers, signature/shared-secret validation state, duplicate state, and sanitized event summary; raw provider payloads, credentials, tokens, and secrets are not audit fields.

This telematics webhook intake adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
