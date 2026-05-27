# EDI tender production readiness review

EDI tender production readiness review is the final release gate for the EDI / Tenders tab. It adds no runtime route and cannot approve STLoads board mutations.

STLoads remains the loadboard of record. This review can approve local Saber TMS EDI tender workflow readiness only. It must not authorize EDI / Tenders to create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes.

## No Placeholder Data

Before release, verify no demo tenders, fake payloads, placeholder rates, or placeholder partner records appear in `/edi`, exports, inspector sections, saved views, smoke evidence, screenshots, logs, or acceptance artifacts.

Release is blocked by:

- demo tenders
- fake payloads
- placeholder rates
- placeholder partner records
- browser-invented rows
- unscoped company data
- unredacted raw payload or restricted financial fields

## Route Documentation

Verify all routes are documented in `apiroutes.md` and any supporting production document:

- `GET /api/auth/session`
- `/edi`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `GET /api/loadboard/loads/tenders/export`
- `GET /api/loadboard/loads/tenders/partners/health`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/hold`
- `POST /api/loadboard/loads/tenders/:tender_id/owner`
- `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`
- `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`
- `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`
- `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `POST /api/loadboard/loads/tenders/:tender_id/create-load`

## Required Evidence

Verify tests, smoke checks, tenant isolation, trading partner isolation, permissions, observability, and rollback are complete.

Required evidence includes:

- backend route contract tests for list, detail, events, payload, export, partner health, accept, reject, hold, assignment, pricing, capacity, duplicate, validation, retry, load creation, rule, replay, and dead-letter workflows
- frontend tests for table controls, inspector controls, action visibility, restricted payload, restricted pricing, restricted margin, empty state, loading state, error state, and no-placeholder behavior
- smoke checks for authenticated access, unauthenticated rejection, company scope, partner scope, route availability, export redaction, mutation denial, and audit evidence
- tenant isolation proof showing cross-company tender access returns no tender data
- trading partner isolation proof showing unauthorized partner rows and decisions are blocked
- permissions proof for read, raw payload, parsed payload, pricing, margin, accept, reject, hold, assign, pricing review, capacity review, duplicate resolution, validation correction, retry, load creation, rules, partner admin, export, replay, and admin/dead-letter controls
- observability evidence for structured logs, metrics, alert thresholds, alert owners, runbook anchors, and post-deploy monitoring
- rollback evidence for migrations, Code Engine revision rollback, database restore validation, load creation rollback, and recovery gaps

## Signoff

Require signoff before the EDI / Tenders tab is considered production ready.

The readiness review requires:

- engineering signoff: tests, route contracts, migrations, tenant isolation, trading partner isolation, permissions, rollback, and STLoads side-effect safety are verified
- operations signoff: operator workflow, saved views, response deadline queues, partner health, smoke checks, monitoring, and degraded-state procedures are verified
- dispatcher signoff: tender review, accept, reject, hold, assign, pricing review, capacity review, duplicate resolution, validation resolution, retry, load creation, export, and inspector workflows are usable without demo data
- business signoff: production risk, customer impact, accepted deferrals, release documentation, and final readiness decision are accepted

Each signoff must include owner, date, evidence links, affected route families, remaining risk, accepted deferrals, and explicit ready or blocked decision.

If any signoff is missing, stale, or lacks route evidence, the release is blocked.

## Blockers

The release remains blocked when any of the following are true:

- placeholder or demo data is visible
- all routes are not documented
- tests are stale, missing, or failing
- smoke checks are missing or failing
- tenant isolation or trading partner isolation evidence is missing
- permissions or restricted UI controls do not match backend enforcement
- observability, monitoring, alert owners, or runbook evidence is missing
- rollback, disaster recovery, or migration evidence is missing
- production signoff is missing
- any EDI / Tenders workflow mutates STLoads board records outside explicit loadboard-owned handoff routes
