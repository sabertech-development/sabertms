# Customers Accessibility

Customers accessibility targets WCAG 2.2 AA for the browser workspace, detail inspector, forms, modal-style confirmations, filters, export control, and error states.

## Required Checks

| Check | Requirement | Release blocker |
| --- | --- | --- |
| WCAG AA | Customers route evidence must target WCAG 2.2 AA for perceivable, operable, understandable, and robust UI behavior. | Missing WCAG AA evidence blocks release. |
| Table keyboard navigation | The customer directory table must expose an accessible name, column headers, selected state, focusable rows, and row links reachable by keyboard. | Unreachable rows, unlabeled table state, or hidden selected state blocks release. |
| Filter keyboard navigation | Search, status, credit, setup, EDI/API, document, risk, owner, region, type, sort, rows, clear, previous, and next controls must follow DOM order and keep route-backed state. | Any unreachable filter, lost state, or unlabeled control blocks release. |
| Inspector tabs | Profile, contacts, locations, billing, documents, service, tenders, contracts, activity, and audit anchors must be keyboard reachable with stable section targets. | Unreachable or unlabeled inspector navigation blocks release. |
| Forms | Customer create, edit, restore, import validation, rule, contact, location, and EDI/API profile forms must preserve labels, visible errors, CSRF behavior, and idempotency behavior. | Hidden errors, unlabeled controls, or inaccessible disabled reasons block release. |
| Modals | Confirmation and modal-style flows must expose title/body/action labels, preserve visible focus states, and keep destructive actions reachable only when visible. | Focus traps, hidden destructive actions, or unlabeled modal errors block release. |
| Visible focus states | Buttons, links, table rows, tabs, inputs, selects, inspector links, and modal controls must have visible focus states that do not rely on subtle color shifts alone. | Missing or weak focus states block release. |
| Screen-reader labels | Labels must be visible text or accessible names; placeholders alone are not acceptable labels. | Placeholder-only labels or unnamed controls block release. |
| Screen-reader errors | Loading, empty, permission denied, unavailable, validation, restore, import, and mutation errors must use plain English and remain reachable after the failed action. | Unreachable or raw-code-only errors block release. |

## Evidence To Record

Record accessibility evidence with browser, operating system, viewport, authenticated role, route, keyboard path, screen-reader or accessibility-tree check, result, defect link when present, remediation owner, and release blocker status.

## Route Coverage

Accessibility verification covers:

- `/customers`
- `/customers?status=onboarding&missing_setup=yes`
- `/customers?status=archived`
- `/customers?selected_id={customer_id}`
- `/customers/:customer_id`
- `GET /api/customers`
- `GET /api/customers/:id`
- `GET /api/customers/export`
- `POST /api/customers/import/validate`
- customer mutation routes that use `x-sabertms-csrf: customers.v1` and `idempotency-key`

No backend route, IBM deployment route, or external publication route is introduced by this document.

## Production Gate

Customers accessibility is complete only when WCAG AA evidence exists, keyboard navigation works for table, filters, inspector tabs, forms, and modals, focus states are visible, and labels and errors are screen-reader usable. Any failed required check remains a release blocker until fixed or explicitly removed from production scope.
