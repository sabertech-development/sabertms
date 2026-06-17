# Documents accessibility pass

Documents accessibility pass verifies that the production Documents tab remains usable by keyboard-only users, screen-reader users, reduced-motion users, and high-contrast operators.

Route coverage:
- Browser route: `/documents`
- `GET /api/auth/session`
- `GET /api/documents`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `POST /api/documents`
- `POST /api/documents/generate`
- `POST /api/documents/export`
- `POST /api/documents/:id/download`
- `POST /api/documents/:id/review`
- `POST /api/documents/:id/share`
- `POST /api/documents/:id/split`
- `POST /api/documents/merge`
- `POST /api/documents/:id/page-operations`
- `POST /api/documents/:id/archive`
- `POST /api/documents/:id/delete`
- `POST /api/documents/:id/restore`
- `POST /api/documents/:id/purge`
- `GET /api/documents/:id/retention`
- `POST /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`
- `PUT /api/documents/:id/legal-hold`

Required accessibility checks:
- Keyboard-only workflow covers library navigation, filter changes, saved views, selected detail, preview, page controls, upload, annotations, matching, requests, packages, exports, download controls, review, share, archive, restore, purge confirmations, and action buttons.
- Focus order moves from filters to table to detail to action panels without trapping users outside dialogs or drawers.
- Focus traps are required for destructive confirmation dialogs, package download dialogs, share dialogs, portal publication dialogs, retention/legal-hold confirmations, and purge approval prompts; focus must restore to the invoking control.
- Accessible names are required for preview controls, page operation controls, upload fields, file-type selectors, matching decisions, request reminders, package actions, export/download actions, retention/legal-hold toggles, and destructive actions.
- Disabled states expose the reason the action is unavailable without relying on color alone.
- Semantic table labels expose sortable columns, selected row state, document type, scan state, owner, source, and upload time.
- Screen-reader status messages announce loading, error, no results, degraded route state, upload progress, scan blockers, export ready, download blocked, share blocked, retention blocked, legal hold active, and purge approved.
- Contrast must meet WCAG 2.2 AA for text, chips, controls, focus indicators, validation messages, and disabled-but-readable state explanations.
- Reduced-motion behavior avoids motion-only feedback for upload progress, loading states, row selection, panel changes, and notification banners.

Release blockers:
- Any route-backed Documents action that is reachable only by pointer input.
- Any destructive action without a named confirmation and focus restoration.
- Any unlabeled control in upload, preview, page operations, export, download, share, retention, legal hold, or purge workflows.
- Any raw API label used as accessible text.
- Any disabled button that lacks a user-facing reason.
- Any table state that hides failure, loading, selected, or empty context from assistive technology.
- Any missing evidence for no inaccessible actions across upload, preview, page operations, export, download, share, retention, legal hold, purge, requests, packages, matching, annotations, and review workflows.

Audit evidence includes `documents_accessibility_checked` with route, viewport, workflow, keyboard path, focused control, failure state, actor, timestamp, and unresolved issue summary.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
