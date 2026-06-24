# IFTA Remaining Production Cleanup

This document captures the remaining IFTA production release blockers after the IFTA Production Freeze batches were removed from `enterpriseproduction.md`. The backend/API route inventory, freeze evidence, first-viewport `/ifta` UI cleanup, visual smoke, authenticated lifecycle smoke, database-readiness blocker evidence, observability freeze decision, and final freeze status are now documented.

## What We Are Missing

- [ ] Provide approved `DATABASE_URL` and rerun `scripts\ifta-db-readiness-check.ps1` before final owner signoff.
- [ ] If production operations later requires live observability beyond the freeze decision, add targeted counters/timers for list/detail health, slow queries, failed exports, recalculation failures, closeout denials, evidence-source failures, permission denials, redaction decisions, stale-version conflicts, idempotency conflicts, and audit write failures.
- [ ] Run compile/runtime checks only if explicitly approved, since broad compile/build/test commands are currently forbidden.
- [ ] Keep `apiroutes.md` current if any future IFTA route changes are approved.
- [ ] Keep `docs/ifta-scope-freeze.md` current when DB readiness, compile/runtime checks, or owner signoff changes.
- [ ] Collect finance/compliance owner signoff before final production freeze.

## Execution Gap

The remaining gap is no longer cleanup batching or route documentation. The missing production-release work is:

- Resolve the blocked database-readiness target and rerun the IFTA readiness script.
- Run compile/runtime checks only if explicitly approved.
- Collect finance/compliance owner signoff.

## Fully Completable Remaining Batches

No IFTA cleanup batches remain in this file. Future work is release-owner action, not an unbatched implementation task: provide an approved database target, approve and run any required compile/runtime checks, and collect finance/compliance signoff.

## Current Gaps

### UI/UX Cleanup

- First-viewport visual proof is documented for 1440, 1280, 900, and 640 widths under the no-compile smoke path; authenticated runtime browser proof remains separate.

### Runtime And Verification Gaps

- Static/source checks were run, but no full Rust/frontend compile was run by instruction.
- Real browser screenshots were not retained as committed artifacts; the Batch 2 smoke documents measured browser evidence in `docs/ifta-scope-freeze.md`.
- Authenticated lifecycle evidence is documented through the Batch 3 no-compile browser smoke; full compiled app runtime proof remains blocked by instruction.
- Actual observability signal emission remains contract metadata for freeze; real metrics/dashboard plumbing is a future platform observability task if production operations later requires live counters/timers.
- `docs/ifta-scope-freeze.md` marks `owner_signoff_required`; a real finance/compliance owner still needs to sign off.

### Remaining Production Confidence Gaps

- Live observability emission remains optional beyond the documented freeze decision unless production operations requires actual counters, timers, dashboards, or alert hooks.
- Broad compile/runtime verification is still missing by instruction. Static checks do not prove Rust/Leptos compilation or browser runtime behavior.
- Database-readiness validation is blocked until an approved `DATABASE_URL` is provided; rerun `scripts\ifta-db-readiness-check.ps1` against that target before final signoff.
- Owner signoff is still missing. The freeze evidence requires finance/compliance approval before production freeze.

## Evidence And Route References

Evidence and route ownership now live in:

- `docs/ifta-scope-freeze.md` for final freeze status, browser evidence, E2E evidence, DB readiness evidence, observability decision, negative-path evidence, export evidence, and owner signoff status.
- `apiroutes.md` for every confirmed IFTA browser route and backend API route.
- `scripts\ifta-freeze-evidence-check.ps1`, `scripts\ifta-observability-freeze-check.ps1`, and `scripts\ifta-db-readiness-check.ps1` for targeted evidence checks.

Current IFTA route inventory:

- Browser route `/ifta` cleanup.
- Existing read route `GET /api/finance/ifta`.
- Existing detail route `GET /api/finance/ifta/periods/:period_id`.
- Existing create route `POST /api/finance/ifta/periods`.
- Existing amend route `PATCH /api/finance/ifta/periods/:period_id`.
- Existing versions route `GET /api/finance/ifta/periods/:period_id/versions`.
- Existing support route `GET /api/finance/ifta/periods/:period_id/support`.
- Existing evidence route `GET /api/finance/ifta/periods/:period_id/evidence`.
- Existing preview routes:
  - `GET /api/finance/ifta/periods/:period_id/recalculate/preview`
  - `GET /api/finance/ifta/periods/:period_id/close/preview`
- Existing filing/export routes:
  - `GET /api/finance/ifta/periods/:period_id/filing-package`
  - `GET /api/finance/ifta/periods/:period_id/export`
- Existing lifecycle mutation routes:
  - `POST /api/finance/ifta/periods/:period_id/recalculate`
  - `POST /api/finance/ifta/periods/:period_id/close`

## Production Freeze Caveats

- No fake/demo business rows.
- No raw SQL, stack traces, provider payloads, credentials, tokens, cookies, or debug copy.
- No unrestricted unit, driver, fuel, trip, fuel-card/private, source-document, audit, load/customer/carrier leakage.
- No broad compile/build/test suite unless explicitly requested.
- Real owner signoff is still required before final production freeze.
