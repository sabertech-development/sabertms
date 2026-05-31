# Tracking Dependency Map

Tracking v1 depends on these production surfaces:

| Dependency | Owner | Blocks v1 | Implementation label | Degradation policy | Route review trigger |
| --- | --- | --- | --- | --- | --- |
| Loads | backend | yes | `depends on: loads` | Block tracking reads and writes when company-scoped load access is unavailable. | Review when load route contracts, load ownership, or company-scope behavior changes. |
| Tasks | backend/frontend | no | `depends on: tasks` | Show tracking without automated follow-up task creation when tasks are unavailable. | Review when tracking exception workflow ownership or task creation routes change. |
| Documents | backend/frontend | no | `depends on: documents` | Show tracking without document evidence links when documents are unavailable. | Review when POD, BOL, signature, photo, or document attachment routes change. |
| Load Boards | backend | yes | `depends on: loadboards` | Block STLoads visibility reconciliation when loadboard state is unavailable. | Review when STLoads handoff, sync, status, or loadboard ownership routes change. |
| Auth | middleware | yes | `depends on: auth` | Block all tracking access when session, company scope, CSRF, or permission policy is unavailable. | Review when auth middleware, session shape, company scope, or permission names change. |
| Notifications | backend | no | `depends on: notifications` | Record customer/carrier update intent without pretending delivery succeeded. | Review when notification queue, template, subscriber, or delivery status routes change. |
| Customer Updates | backend | yes | `depends on: customer-updates` | Block customer-facing sends when visibility rules or redaction policy is unavailable. | Review when customer visibility, redaction, template, or portal delivery routes change. |
| Provider Integrations | backend | yes | `depends on: provider-integrations` | Fall back to manual tracking while marking provider automation unavailable. | Review when provider config, health, webhook, outbox, GPS, ELD, or telematics routes change. |
| Database Migrations | database | yes | `depends on: tracking-migrations` | Block route enablement until required tables, indexes, and constraints are migrated. | Review when tracking tables, indexes, constraints, retention, or rollback scripts change. |
| Map Services | frontend/backend | no | `depends on: map-services` | Show list and event history without synthetic map geometry when maps are unavailable. | Review when map provider, geofence, route geometry, weather, traffic, or road-closure routes change. |

Release blockers:

- Auth, load scope, provider configuration, customer visibility, privacy, and database migrations are v1 blockers.
- STLoads remains the loadboard of record for loadboard publication state.
- Map services, task automation, document automation, and notification delivery can degrade without blocking core tracking when routes return safe empty or unavailable states.
- Any dependency, route contract, or workflow ownership change must update `apiroutes.md`, this document, and the backend `tracking_dependency_contracts` test.
