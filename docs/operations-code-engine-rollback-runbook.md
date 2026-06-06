# Operations Code Engine Rollback Runbook

This runbook covers rolling Saber TMS Operations back from a bad IBM Code Engine application deployment. Use it only when the active application image or revision is causing production impact and a previous compatible image or revision is known.

Code Engine retains the active app revision and the most recent inactive revision. Capture rollback evidence before another deploy removes the previous inactive revision from the rollback window.

## Scope

Covered browser routes:

- `/operations`
- `/dashboard`
- `/loads`
- `/tasks`
- `/load-boards`
- `/tracking`
- `/edi`
- `/documents`
- `/document-templates`

Covered API routes for rollback verification:

- `GET /api/auth/session`
- `GET /api/operations/command-center`
- `GET /api/operations/observability`
- `GET /api/operations/audit`
- `GET /api/operations/activity`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tracking`

## Required Inputs

Record these values before changing traffic:

- Incident ID
- Incident commander
- Code Engine region
- Code Engine project
- Code Engine app name
- Active revision
- Active image tag
- Active image digest
- Previous revision
- Previous deployable revision
- Previous deployable image
- Previous image digest
- Current git commit
- Candidate rollback git commit
- Database migration version
- Database backup or restore point
- STLoads provider state
- Public application URL
- Decision: rollback, forward fix, freeze mode, or escalate

Do not record credentials, tokens, raw connection strings, private notes, raw provider payloads, margin, cost data, precise coordinates, or restricted customer data.

## Pre-Rollback Evidence Commands

Use environment variables so the command path stays repeatable:

```powershell
$env:CODE_ENGINE_REGION = "us-south"
$env:CODE_ENGINE_PROJECT = "<project-name>"
$env:CODE_ENGINE_APP_NAME = "sabertms"
$env:PUBLIC_BASE_URL = "https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"

ibmcloud target -r $env:CODE_ENGINE_REGION
ibmcloud ce project select --name $env:CODE_ENGINE_PROJECT
ibmcloud ce application get --name $env:CODE_ENGINE_APP_NAME --output json
ibmcloud ce revision list --application $env:CODE_ENGINE_APP_NAME --output json
```

Inspect the active and previous revision:

```powershell
$env:ACTIVE_REVISION = "<active-revision-name>"
$env:PREVIOUS_REVISION = "<previous-revision-name>"

ibmcloud ce revision get --name $env:ACTIVE_REVISION --output json
ibmcloud ce revision get --name $env:PREVIOUS_REVISION --output json
ibmcloud ce revision logs --revision $env:ACTIVE_REVISION --tail 100 --timestamps
ibmcloud ce revision events --revision $env:ACTIVE_REVISION --output json
```

The previous revision must show the expected application, image digest, readiness state, and compatible configuration. If the previous revision does not expose the expected image digest, stop and use the registry or release evidence index to identify the last known good image.

## Rollback-Readiness Smoke After Deploy

After a deployment completes and before the release is considered stable, capture rollback-readiness evidence while the previous deployable revision is still available. This check is non-destructive and must not update traffic, mutate freight records, create documents, accept tenders, publish to STLoads, or change database state.

Record these rollback-readiness fields:

- Active revision
- Active image tag
- Active image digest
- Previous deployable revision
- Previous deployable image
- Previous image digest
- Current Code Engine traffic target
- Current git commit
- Database migration version
- Smoke actor
- Smoke timestamp

Run the non-destructive rollback-readiness smoke:

```powershell
ibmcloud ce application get --name $env:CODE_ENGINE_APP_NAME --output json
ibmcloud ce revision list --application $env:CODE_ENGINE_APP_NAME --output json
Invoke-WebRequest "$env:PUBLIC_BASE_URL/operations" -UseBasicParsing
Invoke-WebRequest "$env:PUBLIC_BASE_URL/api/auth/session" -UseBasicParsing
Invoke-WebRequest "$env:PUBLIC_BASE_URL/api/operations/command-center?limit=25" -UseBasicParsing
```

The smoke passes only when the active revision, active image tag, active image digest, previous deployable revision, and previous deployable image are identifiable, `/operations` responds without a blank shell, `GET /api/auth/session` returns a safe authenticated or unauthenticated response for the smoke context, and `GET /api/operations/command-center?limit=25` responds without a `500` or unsafe diagnostic body. The evidence does not expose credentials, tokens, database URLs, private notes, margin, cost, or restricted customer data.

The release remains blocked when the previous deployable revision cannot be identified after deploy, the previous deployable image digest is unknown, the smoke response exposes restricted evidence, or the rollback-readiness smoke cannot prove `/operations`, `GET /api/auth/session`, and `GET /api/operations/command-center?limit=25` are reachable in a non-destructive way.

## Rollback By Previous Image

Prefer image rollback when the previous revision image digest is known and database compatibility is confirmed.

```powershell
$env:ROLLBACK_IMAGE = "us.icr.io/<namespace>/sabertms@sha256:<digest>"

ibmcloud ce application update `
  --name $env:CODE_ENGINE_APP_NAME `
  --image $env:ROLLBACK_IMAGE `
  --wait
```

If the image must be referenced through the Code Engine private registry alias after pushing through the public IBM registry flow, record both the pushed public reference and the deployed private reference in the incident evidence.

Confirm that Code Engine created a new active revision from the rollback image and routes all app traffic to it:

```powershell
ibmcloud ce application get --name $env:CODE_ENGINE_APP_NAME --output json
ibmcloud ce revision list --application $env:CODE_ENGINE_APP_NAME --output json
```

The latest ready revision must show `Traffic` as `100%`. If traffic is not 100 percent on the rollback revision, stop and escalate to the DevOps owner before making another change.

## Rollback By Rebuild Or Forward Fix

Use this only when the previous image digest is unavailable, unsafe, or incompatible with the current database schema:

```powershell
ibmcloud ce application update `
  --name $env:CODE_ENGINE_APP_NAME `
  --build-source "<repository-url>" `
  --build-commit "<known-good-commit>" `
  --wait
```

Forward fix is required instead of rollback when new production data has been written under an incompatible schema or when the previous image cannot safely read the current database state.

## Health Checks

Run immediately after the rollback revision becomes ready:

```powershell
Invoke-WebRequest "$env:PUBLIC_BASE_URL/api/auth/session" -UseBasicParsing
Invoke-WebRequest "$env:PUBLIC_BASE_URL/api/operations/command-center?limit=25" -UseBasicParsing
Invoke-WebRequest "$env:PUBLIC_BASE_URL/api/operations/observability" -UseBasicParsing
```

Then perform authenticated browser smoke:

- Sign in with an approved smoke-test account.
- Open `/operations`, `/dashboard`, `/loads`, `/tasks`, `/load-boards`, `/tracking`, `/edi`, `/documents`, and `/document-templates`.
- Confirm no blank screen, login loop, WASM panic, raw stack trace, `403` loop, `500` response, placeholder row, or demo-data leakage appears.
- Confirm blocked actions show plain-English next steps.
- Confirm STLoads-backed actions are either healthy or safely degraded.
- Confirm `GET /api/operations/audit` and `GET /api/operations/activity` preserve evidence for any write that happened during the incident.

## Rollback Verification Evidence

Record:

- Rollback start time
- Rollback completion time
- New active rollback revision
- Active image tag before rollback
- Rollback image digest
- Previous deployable revision
- Previous deployable image
- Revision list showing 100 percent traffic on the rollback revision
- Startup log excerpt showing no migration, auth, or asset failure
- Health check results
- Browser smoke results
- Database compatibility decision
- STLoads provider status
- Owner signoff
- Customer-safe status message, if customer-visible

## Rollback Blockers

Do not roll back when any blocker is present:

- Previous image digest is unknown.
- Previous revision has aged out and no release evidence identifies a safe image.
- Current database schema is incompatible with the rollback image.
- A migration is forward-only and no restore point has been approved.
- Production writes already depend on the new schema.
- Rollback would bypass tenant isolation, auth, permission, CSRF, idempotency, audit, or retention controls.
- Rollback would publish, withdraw, close, requeue, or mutate STLoads records outside the documented STLoads handoff routes.
- Rollback evidence contains credentials, raw connection strings, tokens, private notes, margin, cost data, precise coordinates, or restricted customer data.
- The incident commander, DevOps owner, or database owner refuses signoff.

## Escalate Instead Of Rolling Back

Escalate to the incident commander, DevOps owner, database owner, and business owner when:

- The active failure is caused by database state, provider outage, credentials, permissions, or customer-specific data rather than the application image.
- The previous image cannot be proven compatible.
- The issue is isolated to STLoads, EDI, tracking provider, document processing, or auth configuration.
- A safe operational freeze or forward fix is lower risk than image rollback.
- Customer-visible impact requires coordinated status language or business approval.

## Customer-Safe Status Language

Use short, nontechnical language:

- "We are rolling back the Operations application to a previously verified version. Freight records remain protected. Next update: {time}."
- "Operations is temporarily degraded while we verify the rollback. Dispatch work remains visible where safe. Next update: {time}."

Never include stack traces, SQL, raw route internals, registry tokens, credentials, private notes, exact coordinates, margin, cost data, raw provider payloads, or audit payloads.
