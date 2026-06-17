# EDI tender role matrix

This document defines which production roles can perform each EDI / Tenders action. It adds no runtime route. It records the role/action contract that backend routes enforce and `/edi` UI controls must mirror.

STLoads remains the loadboard of record. These roles authorize local Saber TMS EDI tender workflow, payload review, response handling, and local load creation intent only. They do not authorize EDI / Tenders to publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes.

## Roles

| Role | Purpose |
| --- | --- |
| dispatcher | Reviews tenders, requests help, accepts or rejects eligible tenders, and creates local load workflow when permitted. |
| supervisor | Handles exceptions, approvals, ownership, holds, escalations, and override review. |
| pricing | Reviews price, revenue, accessorial context, and rate readiness. |
| capacity | Reviews coverage, equipment, lane feasibility, and carrier readiness. |
| accounting | Views approved financial fields and export context when permitted. |
| integration_admin | Manages partner health, rules, replay, dead-letter records, and response recovery. |
| read_only | Views allowed operational tender rows without restricted payload, pricing, margin, or mutation controls. |
| admin | Full EDI tender administration inside Saber TMS with partner scope and company scope still enforced. |

## Role Action Matrix

| Action | Backend permission | dispatcher | supervisor | pricing | capacity | accounting | integration_admin | read_only | admin |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| view | `loads.tenders.read` | yes | yes | yes | yes | yes | yes | yes | yes |
| view raw payload | `loads.tenders.raw_payload` | no | approved only | no | no | no | yes | no | yes |
| view parsed payload | `loads.tenders.payload` | yes | yes | yes | yes | yes | yes | no | yes |
| view pricing | `loads.tenders.pricing` | approved only | yes | yes | no | yes | no | no | yes |
| view margin | `loads.tenders.margin` | no | approved only | approved only | no | yes | no | no | yes |
| accept | `loads.tenders.accept` | yes | yes | no | no | no | no | no | yes |
| reject | `loads.tenders.reject` | yes | yes | no | no | no | no | no | yes |
| hold | `loads.tenders.hold` | yes | yes | no | no | no | no | no | yes |
| assign | `loads.tenders.assign` | no | yes | no | no | no | no | no | yes |
| request pricing | `loads.tenders.pricing_review` | yes | yes | yes | no | yes | no | no | yes |
| request capacity | `loads.tenders.capacity_review` | yes | yes | no | yes | no | no | no | yes |
| resolve validation | `loads.tenders.validation_correction` | approved only | yes | no | no | no | yes | no | yes |
| resolve duplicate | `loads.tenders.duplicate_resolution` | approved only | yes | no | no | no | yes | no | yes |
| record acknowledgments | `loads.tenders.acknowledgments` | no | approved only | no | no | no | yes | no | yes |
| retry responses | `loads.tenders.retry` | no | yes | no | no | no | yes | no | yes |
| create loads | `loads.tenders.load_creation` | yes | yes | no | no | no | no | no | yes |
| manage rules | `loads.tenders.rules` | no | approved only | no | no | no | yes | no | yes |
| manage partners | `loads.tenders.partner_admin` | no | no | no | no | no | yes | no | yes |
| export | `loads.tenders.export` | approved only | yes | approved only | approved only | yes | approved only | no | yes |
| replay | `loads.tenders.admin` | no | no | no | no | no | yes | no | yes |
| manage dead-letter records | `loads.tenders.admin` | no | no | no | no | no | yes | no | yes |

Approved only means the role may receive the permission for a specific workflow, customer, partner, or incident, but the UI still hides the control until the backend permission is present in the session.

## Route Alignment

| Route | Required permission | Matrix action |
| --- | --- | --- |
| `GET /api/loadboard/loads/tenders` | `loads.tenders.read` | view |
| `GET /api/loadboard/loads/tenders/:tender_id` | `loads.tenders.read` | view |
| `GET /api/loadboard/loads/tenders/:tender_id/events` | `loads.tenders.read` | view |
| `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments` | `loads.tenders.read` | view |
| `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` | `loads.tenders.raw_payload` | view raw payload |
| `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` | `loads.tenders.payload` | view parsed payload |
| `GET /api/loadboard/loads/tenders/export` | `loads.tenders.export` | export |
| `GET /api/loadboard/loads/tenders/partners/health` | `loads.tenders.partner_admin` | manage partners |
| `POST /api/loadboard/loads/tenders/:tender_id/accept` | `loads.tenders.accept` | accept |
| `POST /api/loadboard/loads/tenders/:tender_id/reject` | `loads.tenders.reject` | reject |
| `POST /api/loadboard/loads/tenders/:tender_id/hold` | `loads.tenders.hold` | hold |
| `POST /api/loadboard/loads/tenders/:tender_id/owner` | `loads.tenders.assign` | assign |
| `POST /api/loadboard/loads/tenders/:tender_id/pricing-review` | `loads.tenders.pricing_review` | request pricing |
| `POST /api/loadboard/loads/tenders/:tender_id/capacity-review` | `loads.tenders.capacity_review` | request capacity |
| `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution` | `loads.tenders.validation_correction` | resolve validation |
| `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution` | `loads.tenders.duplicate_resolution` | resolve duplicate |
| `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments` | `loads.tenders.acknowledgments` | record acknowledgments |
| `POST /api/loadboard/loads/tenders/:tender_id/retry-response` | `loads.tenders.retry` | retry responses |
| `POST /api/loadboard/loads/tenders/:tender_id/create-load` | `loads.tenders.load_creation` | create loads |
| `POST /api/loadboard/loads/tenders/auto-reject-rules` | `loads.tenders.rules` | manage rules |
| `POST /api/loadboard/loads/tenders/:tender_id/replay` | `loads.tenders.admin` | replay |

## UI Contract

UI controls align with backend permission enforcement. The `/edi` page must hide or disable every restricted control unless the authenticated session includes the matching permission, admin permission, or documented compatibility permission. Restricted financial, margin, raw payload, parsed payload, export, partner admin, rule, replay, and dead-letter fields must not be rendered with placeholder or demo values.

## Test Coverage

Add permission test coverage for every role/action pair. Backend tests must verify each route maps to the expected permission token and that a user with only that token can pass the policy while a read-only user cannot pass protected mutations. Frontend tests must verify command visibility, disabled state, restricted table columns, inspector rows, action routes, export controls, payload rows, partner controls, rule controls, and admin-only replay or dead-letter controls for the role matrix.

This role matrix is production documentation. Any role change, route permission change, UI control change, or compatibility alias change must update this document and `apiroutes.md` before the EDI / Tenders tab is production-ready.
