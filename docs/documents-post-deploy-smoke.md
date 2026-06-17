# Documents post-deploy smoke

Documents post-deploy smoke is the release evidence contract for validating the deployed Documents surface after a production deployment. This file defines what must be checked; it does not deploy, build, push, or mutate infrastructure.

Route coverage:
- Browser route: `/documents`
- `GET /api/auth/session`
- `GET /api/documents`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `GET /api/documents/:id/versions`
- `GET /api/documents/:id/notes`
- `GET /api/documents/:id/audit`
- `GET /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`
- `POST /api/documents`
- `POST /api/documents/generate`
- `POST /api/documents/export`
- `POST /api/documents/packages`
- `POST /api/documents/packages/:package_id/download`
- `POST /api/documents/requests`
- `POST /api/documents/email/ingest`
- `POST /api/documents/:id/download`
- `POST /api/documents/:id/review`
- `POST /api/documents/:id/share`
- `POST /api/documents/:id/split`
- `POST /api/documents/merge`
- `POST /api/documents/:id/page-operations`

Smoke workflow:
- Load `/documents` as an authenticated user and verify session hydration, company scope, no demo rows, no blank screen, and no raw API labels.
- Filter views for library, review, missing required, expiring, legal hold, billing ready, compliance ready, claims, STLoads sync, and email intake.
- Open a detail inspector from a real company-scoped row and verify preview, metadata, versions, notes, audit timestamp, retention, legal hold, scan state, and permission-gated actions.
- Validate upload controls, generated document controls, request controls, package controls, matching controls, export controls, download controls, share controls, and page operation controls render with safe disabled states when evidence is missing.
- Exercise degraded state rendering with route failure evidence and confirm no unsafe action becomes enabled.
- Record environment, image tag, image digest when available, tested user, company scope, permission role, browser, timestamp, route coverage, screenshot or log pointer, and unresolved blocker notes.

Pass and fail behavior:
- A pass records `documents_post_deploy_smoke_passed`.
- A blocked release records `documents_post_deploy_smoke_blocked`.
- Missing evidence, stale evidence, route coverage mismatch, auth failure, company-scope failure, blank screen, inaccessible action, raw API copy, demo rows, unsafe scan/export/download/share behavior, retention/legal-hold bypass, package failure, request failure, or unreviewed 500/403/401 loops block release.

This smoke is allowed to call read routes and approved smoke-safe metadata-intent routes only when an environment-specific smoke plan authorizes them. It must not create production customer-facing shares, portal publications, destructive page operations, purges, or external notifications unless a named release owner has approved the smoke data set.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
