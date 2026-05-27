# Load Boards Production Signoff Checklist

Document: `docs/loadboards-production-signoff-checklist.md`

Load Boards production signoff checklist records the required approvals before deployment. Release documentation must show the signoff status, owner, date, evidence, affected route families, accepted deferrals, and remaining risk for each required approval.

## Scope

This checklist applies to the `/load-boards` browser route, Load Boards read routes, STLoads health routes, handoff routes, webhook routes, sync error routes, export routes, bulk actions, middleware behavior, migrations, monitoring, Code Engine release evidence, and STLoads handoff boundary evidence.

## Engineering Signoff

Engineering signoff confirms:

- Tests or document coverage checks pass for frontend, backend, middleware, route contracts, STLoads handoff behavior, webhook behavior, sync error behavior, export behavior, bulk behavior, and Load Boards governance docs.
- Migrations are applied, tenant-safe, reversible where required, and verified against rollback or forward-fix notes.
- Route contracts are documented in `apiroutes.md`.
- Company scope, tenant isolation, permissions, CSRF, idempotency, rate limits, audit evidence, redaction, export controls, webhook controls, and STLoads boundary rules are verified for protected reads, exports, retries, resolutions, dismissals, webhooks, bulk actions, and handoff mutations.
- Rollback evidence covers database restore, Code Engine rollback, last known good image or revision, Load Boards route regression, Load Boards UI regression, STLoads handoff regression, webhook regression, export regression, and bulk action regression.
- No demo data, placeholder board rows, fake webhook events, fake health metrics, broken auth, cross-company leak, raw provider payload exposure, credential leak, or unsafe STLoads side effect remains.

## Operations Signoff

Operations signoff confirms:

- Code Engine revision, registry image, environment variables, secret manager references, runtime configuration, registry path, and rollback command path are correct.
- Secrets are not present in the repo, logs, screenshots, smoke output, exports, webhook evidence, diagnostics bundles, or release notes.
- Monitoring and alerts cover `/load-boards` availability, auth/session errors, load-board read failures, STLoads health failures, handoff failures, webhook failures, sync error queue growth, export failures, bulk failures, Code Engine failures, database connectivity, and provider outage state.
- Smoke tests pass before deployment for the Load Boards route surface.
- Rollback owner, rollback command path, last known good revision, escalation path, provider outage procedure, and emergency stop procedure are known.

## Security Signoff

Security signoff confirms:

- Permission policy is verified for read, export, financial, admin, support diagnostics, webhook, retry, resolve, dismiss, push, queue, withdraw, close, requeue, and bulk actions.
- Sensitive fields are redacted for normal operators, including raw provider payloads, credentials, tokens, cookies, authorization headers, API keys, SQL errors, stack traces, unrestricted internal ids, private notes, and restricted financial values.
- Audit evidence is sanitized and records route, operation, company, actor, correlation id, result, redacted filter or payload summary, and failure reason where applicable.
- Webhook, export, support diagnostics, and emergency controls do not expose cross-company data or raw STLoads internals.
- STLoads remains the load board of record and Saber TMS does not directly write STLoads database tables.

## Dispatcher Or Business Signoff

Dispatcher or business signoff confirms:

- Operators can use Load Boards workflows for board review, handoff status, queued posts, failed syncs, webhook issues, selected-record inspection, retry, resolve, dismiss, push, queue, withdraw, close, requeue, export, and bulk actions without demo data or hidden unsafe state.
- Normal operator copy is plain English and does not expose computer-speak, provider codes, stack traces, SQL details, or raw payloads.
- Degraded states for STLoads outage, backend unavailable, stale data, permission denied, validation failed, conflict, partial failure, and retry pending are understandable and preserve current context.
- Accepted deferrals are outside v1 production scope and do not hide authentication, company-scope, permission, redaction, audit, idempotency, CSRF, Code Engine, database, credential, or STLoads safety issues.
- Customer impact, dispatcher workflow impact, compliance impact, and remaining production risk are accepted before release.

## Required Evidence

- Passing focused tests or document coverage checks for all changed Load Boards behavior.
- Passing relevant broader frontend or backend tests when shared code changed.
- `git diff --check` passes for touched files before release packaging.
- Route contracts and governance-only no-route notes are current in `apiroutes.md`.
- `docs/loadboards-v1-production-scope.md`, `docs/loadboards-ready-done-standards.md`, `docs/loadboards-production-blockers.md`, and `docs/loadboards-acceptance-criteria.md` agree on the release route surface.
- Company scope, permission, CSRF, idempotency, rate-limit, audit, and redaction evidence is attached for every protected route family.
- Migration rollback or forward-fix evidence exists when database behavior changed.
- Smoke test evidence covers page load, health, handoffs, sync errors, webhook events, safe filtered read, export permission, credential redaction, company isolation, and no raw provider payload exposure.
- Rollback evidence names the last known good Code Engine revision, image tag or digest, rollback owner, and recovery command path.
- Secrets evidence records only secret source names or environment variable names, never secret values.
- Release documentation links the final signoff record and any accepted residual risk.

## Smoke Test Routes

```text
/load-boards
GET /api/auth/session
GET /api/loadboard/loads
GET /api/loadboard/stloads/health
GET /api/loadboard/stloads/handoffs
GET /api/loadboard/stloads/handoffs/:id
GET /api/loadboard/stloads/errors
GET /api/loadboard/stloads/events
GET /api/loadboard/loads/export
POST /api/loadboard/stloads/push?load_id={load_id}
POST /api/loadboard/stloads/queue?load_id={load_id}
POST /api/loadboard/stloads/withdraw?load_id={load_id}
POST /api/loadboard/stloads/close?load_id={load_id}
POST /api/loadboard/stloads/requeue?load_id={load_id}
POST /api/loadboard/stloads/errors/:id/retry
POST /api/loadboard/stloads/errors/:id/resolve
POST /api/loadboard/stloads/errors/:id/dismiss
POST /api/loadboard/stloads/webhooks/status
POST /api/loadboard/loads/bulk
```

## Release Rule

Do not deploy until engineering signoff, operations signoff, security signoff, and dispatcher or business signoff are recorded in release documentation. If any required signoff is missing, stale, lacks route evidence, or conflicts with an open production blocker, the Load Boards release remains blocked before deployment.

STLoads remains the load board of record. Load Boards production signoff may approve Saber TMS operator workflow readiness, but it must not authorize Saber TMS to directly write STLoads database tables or mutate STLoads board records outside explicit documented handoff routes.
