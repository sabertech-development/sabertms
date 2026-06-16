# Tasks accessibility pass

Document: `docs/tasks-accessibility-pass.md`

Browser route:

- `/tasks`

API route coverage:

- `GET /api/auth/session`
- `GET /api/dashboard/tasks`
- `GET /api/tasks`
- `GET /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/attachments`
- `POST /api/tasks/:id/attachments`
- `GET /api/tasks/:id/checklist`
- `POST /api/tasks/:id/checklist`
- `PATCH /api/tasks/:id/checklist/:checklist_item_id`
- `POST /api/tasks/bulk/review`
- `POST /api/tasks`
- `GET /api/dashboard/export?section=tasks`

The Tasks accessibility pass covers keyboard-only queue navigation, filters, detail route access, quick create, bulk review, comments, attachments, checklist completion, and exports. The `/tasks` route keeps a page-level keyboard model for row movement, Enter-to-open inspector, and Escape-to-close inspector while avoiding shortcut capture inside editable fields.

Accessible names and semantics include a skip link, named command/filter controls, named export/create/bulk actions, `aria-live` mutation and table status messages, semantic table column scopes, a table caption, a table description with keyboard instructions, row `aria-selected`, row `aria-rowindex`, row labels generated from backend task data, and explicit retry/clear-filter labels.

Focus behavior uses visible focus rings for saved views, preference controls, filters, command actions, filter chips, table scroll region, rows, pagination, inspector controls, mobile action buttons, retry buttons, and skip link. The inspector is non-modal and declares `aria-modal="false"` plus `data-focus-trap="none-non-modal"` when open so keyboard users can leave it without a trapped focus loop. No modal task workflow is introduced by this pass.

Reduced motion behavior is governed by `prefers-reduced-motion: reduce` for the Tasks surface, disabling long transitions and animations while preserving layout and focus visibility. Contrast follows the existing dark operations palette with high-contrast focus rings and readable muted, disabled, badge, and status text.

Static coverage pins keyboard shortcuts, editable-field escape behavior, inspector open/close URL behavior, focus trap state, table labels, screen-reader status messages, route labels, focus selectors, reduced motion CSS, form error announcements, and route documentation. Manual QA remains required before release for browser-specific focus order, screen-reader spot checks, contrast checks, and keyboard-only completion of comments, attachments, checklist, quick create, bulk review, and export workflows.

STLoads remains the loadboard of record. This accessibility pass changes no STLoads route and performs no STLoads mutation.
