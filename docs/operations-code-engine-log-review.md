# Operations Code Engine Log Review

This release gate verifies live IBM Code Engine logs after post-deploy Operations smoke. It is release-signoff evidence only and does not add or change any HTTP route.

## Scope

Run this review after post-deploy Operations smoke and before accepting the deployed revision as stable. Review the active Code Engine application and active revision logs for:

- WASM panics
- backend panics
- repeated 500s
- auth loops
- migration errors
- export failures
- route permission failures
- unexpected repeated `401` or `403` responses
- client-side loops that repeatedly call protected routes after a denial

Expected 401 or 403 checks are allowed only when they are intentional, isolated, tied to a permission-gated smoke role, and not repeated client-side loops.

## Required Commands

Use environment variables so commands stay repeatable and evidence does not expose secrets:

```powershell
$env:CODE_ENGINE_REGION = "us-south"
$env:CODE_ENGINE_PROJECT = "<project-name>"
$env:CODE_ENGINE_APP_NAME = "sabertms"
$env:ACTIVE_REVISION = "<active-revision-name>"

ibmcloud target -r $env:CODE_ENGINE_REGION
ibmcloud ce project select --name $env:CODE_ENGINE_PROJECT
ibmcloud ce application get --name $env:CODE_ENGINE_APP_NAME --output json
ibmcloud ce revision logs --revision $env:ACTIVE_REVISION --tail 300 --timestamps
ibmcloud ce application logs --name $env:CODE_ENGINE_APP_NAME --tail 300 --timestamps
```

If the incident or release candidate touches exports, also verify the export route family is not emitting failures:

```powershell
ibmcloud ce revision logs --revision $env:ACTIVE_REVISION --tail 500 --timestamps
```

Use the log timestamps and correlation id values to connect log review evidence to post-deploy smoke evidence for these Operations route families:

- `GET /api/operations/command-center`
- `GET /api/operations/observability`
- `GET /api/operations/audit`
- `GET /api/operations/activity`
- `POST /api/operations/exports`

## Sanitized Evidence

Capture only sanitized log evidence. Evidence may include:

- Code Engine app name
- active revision
- image digest
- git commit
- smoke actor role
- smoke timestamp
- route family
- status class counts
- correlation id
- release decision

Evidence must not include credentials, cookies, tokens, database URLs, or restricted payloads. Do not store private notes, margin, cost, exact provider payloads, customer-restricted fields, raw SQL, registry secrets, bearer values, session values, or full request/response bodies.

## Release Blockers

The release is release blocked when live logs show any unresolved condition:

- WASM panics
- backend panics
- repeated 500s
- auth loops
- migration errors
- export failures
- route permission failures that do not match the documented smoke role
- repeated expected `401` or `403` checks that behave like client-side loops
- logs exposing credentials, cookies, tokens, database URLs, restricted payloads, private notes, margin, or cost
- missing active revision evidence
- missing owner signoff for an observed failure

If any blocker appears, stop release acceptance, keep the current evidence outside the repository, and use the incident or rollback runbook before another deploy.
