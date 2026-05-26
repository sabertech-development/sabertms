# Tasks Manual QA Credential Policy

## Scope

Tasks manual QA credential policy controls how operators, QA, engineering, and DevOps run Tasks smoke tests without leaking secrets. Credentials are never stored in the repo, issue tracker, screenshots, logs, fixtures, release notes, chat, local documentation, task exports, import files, or task comments.

For release evidence searches, credentials are never stored in the repo.

This policy applies to manual QA for `/tasks`, task-owned API smoke checks, dashboard compatibility action checks, Code Engine smoke checks, task import validation, task export checks, comments/activity checks, related entity checks, and auth/session checks.

## Allowed Credential Sources

- Environment variables for local smoke tests and one-off operator checks.
- Secret manager references for shared QA, Code Engine, staging, and production smoke tests.
- Temporary developer admin credentials only when enabled through approved environment configuration.
- Least-privilege QA accounts for workflows that do not require admin, export, import, reassignment, or escalation access.

## Manual QA Rules

1. Do not commit usernames, passwords, bearer tokens, cookies, database URLs, API keys, STLoads tokens, session values, CSRF values, idempotency keys, or provider credentials.
2. Use environment variables or secret manager references for smoke tests.
3. Never paste live credentials into `tasks.md`, `apiroutes.md`, screenshots, logs, fixtures, release notes, test output, task comments, task imports, task exports, or documentation.
4. Use a least-privilege QA account whenever the workflow does not require admin, export, import, reassignment, escalation, related entity, or STLoads follow-up access.
5. Redact cookies, authorization headers, session ids, database URLs, API keys, CSRF values, idempotency keys, and credential-bearing query strings before sharing screenshots, logs, or route evidence.
6. Rotate any credential accidentally exposed during QA, screenshots, logs, fixtures, chat, release notes, import testing, export testing, or local troubleshooting.
7. Record only credential source names, smoke tester role, rotation evidence, route family, and result status. Never record secret values.

## Smoke Test Routes

Manual QA credentials may be used only through environment variables or secret manager values when smoke-testing these route families:

```text
/tasks
GET /api/auth/session
GET /api/dashboard/tasks
GET /api/tasks
POST /api/tasks
GET /api/tasks/:id
PATCH /api/tasks/:id
GET /api/tasks/:id/comments
POST /api/tasks/:id/comments
GET /api/tasks/:id/activity
GET /api/dashboard/export?section=tasks
POST /api/tasks/import/validate
POST /api/dashboard/actions/create-task
POST /api/dashboard/actions/assign
POST /api/dashboard/actions/status
POST /api/dashboard/bulk
```

## Rotation Rule

Rotate any credential accidentally exposed before production signoff. The Tasks release remains blocked until the old credential is revoked, the replacement secret is stored in secret manager or environment variables, affected screenshots/logs/fixtures/release notes/import files/export files/task comments are removed or redacted, and smoke tests are rerun without exposing the new value.

## Release Rule

A Tasks task cannot close when QA credentials, cookies, bearer tokens, CSRF values, idempotency keys, database URLs, API keys, STLoads secrets, provider secrets, or session values appear in the repo, screenshots, logs, fixtures, release notes, task files, task comments, imports, exports, or route evidence. The task can close only after the credential source is safe, route evidence is recorded without secret values, and any exposure has been rotated.

STLoads remains the loadboard of record. Tasks manual QA may verify STLoads-origin follow-up visibility through Saber TMS task routes, but credentials must not be used to authorize Tasks workflows to create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
