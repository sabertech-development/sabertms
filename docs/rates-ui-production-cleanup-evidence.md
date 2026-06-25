# Rates UI Production Cleanup Evidence

Status: Tasks 33-55 complete for the no-compile UI cleanup pass.

Scope:
- Browser route: `/rates`
- Confirmed API routes: `GET /api/finance/rates`, `GET /api/finance/rates/:rate_id`, `GET /api/finance/rates/summary`, `GET /api/finance/rates/saved-views`, `POST /api/finance/rates/saved-views`, `PATCH /api/finance/rates/saved-views/:view_id`, `POST /api/finance/rates`, `POST /api/finance/rates/validate`, `POST /api/finance/rates/conflicts`, `POST /api/finance/rates/import/validate`, `POST /api/finance/rates/import`, `GET /api/finance/rates/imports/:import_id`, `GET /api/finance/rates/imports/:import_id/rejected-rows`, `POST /api/finance/rates/bulk`, `GET /api/finance/rates/export`, `GET /api/finance/rates/:rate_id/activity`, `GET /api/finance/rates/:rate_id/documents`, `GET /api/finance/rates/:rate_id/diagnostics`, and `GET /api/finance/rates/observability`.

Completed UI/UX decisions:
- Normal `/rates` users no longer see production-visible scaffold, QA badge, route-safe, raw-copy, viewport, keyboard-ready, or route-backed proof text.
- KPI summary is compact and limited to Active, Pending, Expiring Soon, Conflicts, Missing Evidence, and Import Review.
- Workflow tabs are Active, Pending, Expiring, Drafts, Import Review, and Issues.
- Conflicts, missing evidence, legal hold, and data quality are grouped under Issues.
- Advanced filters remain in a collapsible More filters panel; active filter count stays visible.
- Empty, no-results, denied, failed, degraded, support-denied, and no-selection states use business-readable next actions without fake rows.
- The table is prioritized above oversized proof chrome and includes stable loading skeleton rows.
- Inspector no-selection state is compact; selected state prioritizes summary, parties, lane, pricing, approval, evidence, usage, activity, and collapsed support details.
- Normal operator UI hides enterprise evidence/proof panels; support diagnostics remain collapsed and permission-oriented.
- Primary, secondary, disabled, and permission-restricted actions have consistent placement and business-readable disabled reasons.
- Table row states include hover, selected, keyboard focus, conflict, legal hold, approval-blocked, missing-evidence, and restricted state hooks with non-color labels.
- Bulk selection includes page selection, row checkboxes, selected count, eligible, skipped, blocked, restricted, high-risk, and approval-required counts before mutation.
- Column management remains visible for show, hide, reset, saved-view persistence, keyboard access, and restricted-field protection.
- Sort state, cursor/page metadata, range context, filters, and export-empty behavior remain route-backed and operator-safe.
- Import Review is separated into a focused panel with Validate, Apply Import, Review Duplicates, Review Conflicts, and Download Rejected Rows actions.
- New Rate uses Save Draft, Submit Approval, and Cancel flows with duplicate/conflict preview, evidence prompts, effective-date checks, and pricing preview markers.
- Responsive behavior relies on contained table scroll, collapsed inspector behavior at narrow widths, and stable control dimensions.
- Toast/live-region feedback and inline error locations are present for save, import, update, export, bulk, diagnostics, and denied outcomes.
- Loading states reserve KPI, table, inspector, and drawer dimensions with reduced-motion support.
- Labels, tooltips, status chips, disabled reasons, approval states, legal hold, restricted values, and issue states use business-readable copy.
- Accessibility coverage includes tab order, escape/focus restore contracts, keyboard row selection, live regions, grid semantics, accessible names, reduced motion, high contrast, and zoom-safe dimensions.

Targeted checks:
- `scripts/rates-tasks33-55-ui-cleanup-check.ps1`
- `git diff --check -- rates.md apiroutes.md frontend/src/pages/rates.rs frontend/src/page_frame.rs frontend/styles.css docs/rates-ui-production-cleanup-evidence.md scripts/rates-tasks33-55-ui-cleanup-check.ps1`

Not run by instruction:
- Compile
- Full test suites
- Build
- Deploy
- IBM push/deploy
- Git commit or push
