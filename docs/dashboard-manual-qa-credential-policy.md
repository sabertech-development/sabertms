# Dashboard Manual QA Credential Policy

## Scope

Dashboard manual QA credential policy controls how operators, QA, and DevOps run dashboard smoke tests without leaking secrets. Credentials are never stored in the repo, issue tracker, screenshots, logs, release notes, or local documentation.

## Allowed Credential Sources

- Environment variables for local smoke tests.
- Secret manager entries for shared QA, Code Engine, and production smoke tests.
- Temporary developer admin credentials only when enabled through approved environment configuration.

## Manual QA Rules

1. Do not commit usernames, passwords, bearer tokens, cookies, database URLs, API keys, or session values.
2. Use environment variables or secret manager references for smoke tests.
3. Never paste live credentials into `dashboard.md`, `apiroutes.md`, screenshots, or test fixtures.
4. Use a least-privilege QA account whenever the workflow does not require admin access.
5. Rotate any credential accidentally exposed during QA, screenshots, logs, chat, or release notes.
6. Record only credential source names and rotation evidence, never secret values.

## Smoke Test Routes

```text
GET /api/auth/session
GET /api/dashboard
POST /api/dashboard/refresh
GET /api/dashboard/preferences
PUT /api/dashboard/preferences
GET /api/dashboard/activity
GET /api/dashboard/health
GET /api/dashboard/export
GET /api/dashboard/stream
POST /api/loadboard/stloads/push
```

## Rotation Rule

If a credential is accidentally exposed, rotate it before production signoff. The release remains blocked until the old credential is revoked, the replacement secret is stored in secret manager or environment variables, and smoke tests are rerun without exposing the new value.
