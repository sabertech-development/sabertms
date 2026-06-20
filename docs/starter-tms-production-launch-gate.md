# Starter TMS Production Launch Gate

Starter TMS may be treated as production-ready only when this launch gate, the push incident runbook, the seed/data policy, the live smoke procedure, route docs, focused backend tests, focused frontend tests, and browser smoke checks are current.

## Final Starter Launch Checklist

- environment variables: Saber session, database, public base URL, Stripe, SAFER/FMCSA, Google Maps, STLoads, upload/storage, support email, observability, error monitoring, backups, and rollback variables are configured in the production environment.
- database migrations: all Starter TMS migrations, billing migrations, document metadata migrations, observability migrations, and load event/source-label dependencies are applied and checksum-verified.
- Stripe billing configuration: `STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET`, `STRIPE_STARTER_PRICE_ID`, checkout, portal, webhook, trial state, and Saber Launch tier mapping are configured without exposing Stripe secret or price id values to customers.
- SAFER/FMSCA broker validation configuration: SAFER/FMCSA access, broker authority lookup, MC number, DOT number, BOC-3, FMCSA profile confirmation, and KYC certification checks are configured before load creation is enabled.
- STLoads credentials: STLoads credentials and provider access are configured server-side only.
- STLoads production target: `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/` is the only accepted production target, and wrong, missing, local, staging, preview, demo, or ambiguous targets fail closed.
- email/support routing: production customer support routes to `development@sabertechlogistics.com`.
- file upload/scanning/storage configuration: Starter document metadata, upload limits, scan states, retention, storage references, and unavailable-state copy are configured without exposing provider payloads.
- observability: Starter workflow events cover guide viewed, readiness completed, rate saved, mileage estimated, load created, push queued, push posted, push failed, tracking viewed, document uploaded, packet exported, follow-up completed, support opened, and checkout started.
- error monitoring: backend stable errors, frontend unavailable states, customer-safe failure copy, and monitoring alerts are active for Starter reads and mutations.
- backups: database backups, observability retention, billing audit evidence, and Starter document metadata retention are confirmed.
- rollback: rollback owners, safe rollback trigger, Code Engine revision rollback, database rollback/no-rollback notes, billing rollback, STLoads push disablement, and post-rollback smoke tests are ready.

## Final Acceptance Criteria

This section is the final acceptance criteria for Saber Launch production-release review.

- backend Starter tests pass.
- frontend Starter tests pass.
- browser smoke passes on mobile and desktop.
- route docs are current in `apiroutes.md`.
- no forbidden internals appear in the `/tms` customer shell.
- payment/trial gate works for the 7 day trial and checkout handoff.
- push and document mutations are idempotent.
- support fallback is visible and routes to `development@sabertechlogistics.com`.
- STLoads target verification still rejects any target except the approved production URL.
- Starter launch gate checker passes locally.

## Production Release Status

Status: ready for production-release review after Batch 24 verification passes.

Do not mark Saber Launch generally available if any Batch 17-24 item is reintroduced, if the live smoke script fails, if the launch gate checker fails, or if a normal customer can see direct enterprise routes, provider internals, raw STLoads payloads, SQL, stack traces, Stripe internals, IBM, Docker, commit, git push, deployment, margin, cost, admin, or carrier-private details.
