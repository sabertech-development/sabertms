# EDI tender v1 cut line

This document separates required production scope from later enterprise hardening for the first production release of the EDI / Tenders tab. It adds no runtime route. It classifies work against existing tender, task, document, load, export, and loadboard handoff routes.

STLoads remains the loadboard of record. The cut line may classify STLoads handoff readiness, but it must not authorize EDI / Tenders workflow to create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes.

## Scope Labels

Every EDI / Tenders item must carry one of these labels:

- `scope: v1` for work required in the first production release.
- `scope: v1 blocker` for work that blocks production release until complete or formally reclassified.
- `scope: hardening` for later enterprise hardening that improves resilience, coverage, governance, or operations without weakening v1.
- `scope: later` for non-v1 enhancements that do not block the first production release.

Keep the cut line visible during implementation and release planning. The tracker, route documentation, and release notes must show the scope label for unfinished EDI / Tenders work.

## Required Production Scope

Required production scope includes:

- Authenticated `/edi` access with company scope, partner scope, role permissions, CSRF on writes, idempotency on retryable writes, rate limits, and sanitized audit evidence.
- Tender list, detail, event, raw payload, parsed payload, export, partner health, and dashboard aggregate read contracts.
- Tender accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation resolution, response retry, load creation, rule, replay, and dead-letter ownership contracts.
- Redaction for raw payload, parsed payload, pricing, margin, notes, exports, logs, and audit values.
- Tenant isolation, trading partner isolation, stale write handling, duplicate handling, idempotency, and negative test coverage.
- Migration rollback, dependency mapping, runbook, monitoring, smoke tests, operator acceptance, and production signoff evidence.
- Local load creation through `POST /api/loadboard/loads/tenders/:tender_id/accept` with related load links and rollback evidence.
- Explicit STLoads separation through `POST /api/loadboard/stloads/push?load_id={load_id}` only after a local load exists and an operator performs the handoff.

No backend-owned route may be marked later when the v1 operator workflow reads it, mutates it, audits it, exports it, or depends on it for safe degraded behavior.

## V1 Blockers

`scope: v1 blocker` applies to:

- Broken authentication, company scope, partner scope, permission checks, CSRF, idempotency, concurrency, rate limits, or audit evidence.
- Cross-company or cross-partner data exposure.
- Missing route documentation or missing contract tests for an EDI tender route used by the UI.
- Demo tenders, placeholder payloads, fake rates, or fake partner rows in the production UI.
- Unsafe migrations, missing rollback notes, missing backup verification, or destructive migration behavior without approval.
- Missing redaction for payload, pricing, margin, export, logs, or audit values.
- Accept, reject, retry, export, rule, replay, or partner admin actions that bypass permissions.
- Any EDI workflow that mutates STLoads board state outside explicit loadboard-owned handoff routes.

## Approval Rule

A `scope: v1 blocker` item may move to `scope: hardening` or `scope: later` only with explicit approval before moving a blocker out of v1. Approval evidence must include:

- business owner approval
- engineering owner approval
- release owner approval
- route contract affected
- workflow ownership affected
- accepted production risk
- compensating control or manual procedure
- review date and reviewer

Approval must be recorded before release signoff. Unapproved blocker movement blocks production readiness.

## Hardening And Later Scope

Later enterprise hardening may include expanded partner analytics, advanced automation, richer exception dashboards, additional provider profiles, batch replay tooling, richer notification personalization, deeper browser-matrix testing, and extended historical analysis.

Hardening and later work must not hide unresolved v1 blockers. Excluded work must leave the v1 workflow usable, auditable, route-documented, test-covered, and honest about unavailable capabilities.

## Route Cut Line

| Route | Scope |
| --- | --- |
| `/edi` | `scope: v1` |
| `GET /api/loadboard/loads/tenders` | `scope: v1` |
| `GET /api/loadboard/loads/tenders/:tender_id` | `scope: v1` |
| `GET /api/loadboard/loads/tenders/:tender_id/events` | `scope: v1` |
| `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` | `scope: v1` |
| `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` | `scope: v1` |
| `GET /api/loadboard/loads/tenders/export` | `scope: v1` |
| `GET /api/loadboard/loads/tenders/partners/health` | `scope: v1` |
| `POST /api/loadboard/loads/tenders/:tender_id/accept` | `scope: v1 blocker` until load creation, audit, idempotency, concurrency, and rollback evidence are verified. |
| `POST /api/loadboard/loads/tenders/:tender_id/reject` | `scope: v1 blocker` until response, audit, idempotency, concurrency, and permission evidence are verified. |
| `POST /api/loadboard/loads/tenders/:tender_id/retry-response` | `scope: v1 blocker` until outbound response retry safety is verified. |
| `POST /api/loadboard/stloads/push?load_id={load_id}` | `scope: v1 blocker` only for explicit post-create loadboard handoff separation; EDI accept must not call it automatically. |

Re-review the cut line whenever a route contract or workflow ownership changes.
