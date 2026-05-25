# Loads Manual QA Credential Policy

## Scope

Loads manual QA credential policy controls how operators, QA, engineering, and DevOps run Loads smoke tests without leaking secrets. Credentials are never stored in the repo, issue tracker, screenshots, logs, fixtures, release notes, chat, or local documentation.

This policy applies to manual QA for `/loads`, API smoke checks, Code Engine smoke checks, STLoads handoff verification, document workflow checks, export checks, and auth/session checks.

## Allowed Credential Sources

- Environment variables for local smoke tests and one-off operator checks.
- Secret manager references for shared QA, Code Engine, staging, and production smoke tests.
- Temporary developer admin credentials only when enabled through approved environment configuration.
- Least-privilege QA accounts for workflows that do not require admin or export access.

## Manual QA Rules

1. Do not commit usernames, passwords, bearer tokens, cookies, database URLs, API keys, STLoads tokens, session values, or CSRF values.
2. Use environment variables or secret manager references for smoke tests.
3. Never paste live credentials into `loads.md`, `apiroutes.md`, screenshots, logs, fixtures, release notes, test output, or documentation.
4. Use a least-privilege QA account whenever the workflow does not require admin, export, document, accounting, or STLoads access.
5. Redact cookies, authorization headers, session ids, database URLs, and any credential-bearing query strings before sharing screenshots or logs.
6. Rotate any credential accidentally exposed during QA, screenshots, logs, fixtures, chat, release notes, or local troubleshooting.
7. Record only credential source names, smoke tester role, rotation evidence, and result status. Never record secret values.

## Smoke Test Routes

Manual QA credentials may be used only through environment variables or secret manager values when smoke-testing these route families:

```text
GET /api/auth/session
GET /api/loadboard/loads
GET /api/loadboard/loads/:id
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET /api/loadboard/loads/:id/events
GET /api/loadboard/loads/:id/notes
GET /api/loadboard/loads/:id/documents
GET /api/loadboard/loads/export
GET /api/loadboard/search
POST /api/loadboard/stloads/push?load_id={load_id}
POST /api/loadboard/stloads/webhooks/status
```

## Rotation Rule

Rotate any credential accidentally exposed before production signoff. The Loads release remains blocked until the old credential is revoked, the replacement secret is stored in secret manager or environment variables, affected screenshots/logs/fixtures/release notes are removed or redacted, and smoke tests are rerun without exposing the new value.

## Release Rule

A Loads task cannot close when QA credentials, cookies, bearer tokens, CSRF values, database URLs, API keys, or STLoads secrets appear in the repo, screenshots, logs, fixtures, release notes, or task files. The task can close only after the credential source is safe, route evidence is recorded without secret values, and any exposure has been rotated.
