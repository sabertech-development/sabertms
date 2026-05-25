# Loads Production Signoff Checklist

Loads production signoff checklist records the required approvals before deployment. Release documentation must show the signoff status, owner, date, evidence, and remaining risk for each required approval.

## Required Approvals

- engineering signoff: tests, migrations, route contracts, tenant isolation, rollback, Code Engine deployment evidence, and workflow correctness are verified.
- ops signoff: dispatcher workflow correctness, STLoads handoff behavior, monitoring, smoke tests, and degraded-state procedures are verified.
- dispatcher signoff: list, detail, status update, export, and STLoads push workflows are usable without demo data or unsafe placeholder state.
- business signoff: release documentation, production risk, customer impact, and rollback readiness are accepted.

## Required Evidence

- tests pass for backend, frontend, route contracts, STLoads handoff, and smoke tests.
- migrations have rollback or forward-fix evidence and tenant isolation verification.
- route contracts are recorded in `apiroutes.md`.
- rollback evidence names the last known good Code Engine revision and recovery command path.
- secrets are stored outside the repo and verified through environment variables or secret manager references.
- monitoring checks name alert owners and escalation paths.
- workflow correctness covers create, update status, export, STLoads push, degraded STLoads handling, and audit evidence.
- release documentation links the final signoff record and any accepted residual risk.

## Route Coverage

- `GET /api/auth/session`
- `GET /api/loadboard/loads`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

## Release Block

Production release is blocked until engineering signoff, ops signoff, dispatcher signoff, and business signoff are complete and route evidence is attached.
