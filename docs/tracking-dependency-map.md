# Tracking Dependency Map

Tracking v1 depends on these production surfaces:

| Dependency | Owner | Blocks v1 | Route impact |
| --- | --- | --- | --- |
| Loads | backend | yes | All tracking routes require company-scoped load access. |
| Tasks | backend/frontend | no | Tracking exceptions and follow-up work can create tasks after v1. |
| Documents | backend/frontend | no | Mobile photos, signatures, BOL, POD, and rate confirmation evidence link by document id. |
| Load Boards | backend | yes | STLoads remains the loadboard of record. |
| Auth | middleware | yes | Every route requires authenticated company scope and permission policy. |
| Notifications | backend | no | Customer and carrier updates can queue notifications after core tracking writes. |
| Customer Updates | backend | yes | Customer-safe visibility policy applies before customer update payloads are accepted. |
| Provider Integrations | backend | yes | Provider configuration, health, webhooks, and outbox routes are required for production visibility. |
| Database Migrations | database | yes | Tracking indexes, providers, geofences, visibility, privacy, and outbox tables must be migrated. |
| Map Services | frontend/backend | no | Map display must not invent route geometry or fake location points. |

Release blockers:

- Auth, load scope, provider configuration, customer visibility, privacy, and database migrations are v1 blockers.
- STLoads remains the loadboard of record for loadboard publication state.
- Map services, task automation, document automation, and notification delivery can degrade without blocking core tracking when routes return safe empty or unavailable states.
- Any dependency change must update `apiroutes.md` and the backend `tracking_dependency_contracts` test.
