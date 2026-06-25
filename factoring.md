# Factoring Enterprise Production Backlog

## Purpose

Bring `/factoring` from a scaffolded finance screen to a polished enterprise factoring and receivables funding control room. The first implementation pass must include UI/UX polish, backend factoring contracts, and middleware/policy controls together. Do not expose raw API copy, SQL, stack traces, tokens, credentials, route internals, provider payloads, unauthorized tenant data, restricted funding terms, bank/remittance details, internal notes, or raw factor responses.

## Completion Rules

- Complete tasks in order unless explicitly reprioritized.
- Remove a task only after implementation and targeted verification pass.
- Record every browser route and API route touched, added, changed, or confirmed in `apiroutes.md`.
- Use route-backed data only; no local-only business rows or fake factoring rows.
- Preserve tenant boundaries, authenticated session requirements, permissions, CSRF, idempotency, stale-write guards, audit, redaction, stable errors, rate limits, and support-safe diagnostics.
- Do not add tests or scripts to this backlog unless explicitly requested later.
- Do not run broad builds, full suites, deploys, commits, pushes, or IBM work unless explicitly approved.

## Current Known Surface

- Browser route: `/factoring`
- Current visible action: `Create Batch`
- Current intended workflow: eligibility queue, batch builder, submission, funding, rejection, payment, reserve release, exports, and factor sync/reconciliation.

## Tasks
