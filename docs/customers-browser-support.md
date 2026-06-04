# Customers Browser Support

Customers is a dense operator workspace. Browser support must preserve table scanning, route-backed filters, inspector review, customer forms, confirmation behavior, export controls, and safe empty/error states without demo records.

## Supported Browsers

Supported desktop browsers:

- Chrome stable
- Edge stable
- Firefox ESR
- Safari current on macOS

Supported mobile browsers:

- iOS Safari current
- Android Chrome stable

Desktop verification must cover table scrolling, inspector scrolling, forms, modal-style confirmations, filters, exports, empty/error states, and permission-gated controls.

Mobile verification must confirm that the customer table remains horizontally scrollable, the inspector stacks into normal page flow, filters wrap into reachable rows, form controls remain tappable, export controls remain visible or safely disabled, and text does not overlap controls.

## Workflow Matrix

| Workflow | Supported-browser expectation | Mobile expectation | Release blocker |
| --- | --- | --- | --- |
| Table scrolling | `.table-wrap` owns horizontal overflow; row heights stay stable and selected rows remain readable. | Horizontal table scroll remains available without trapping page scroll. | Any overlapping table text, hidden columns with no scroll, or trapped scroll blocks release. |
| Inspector scrolling | The customer inspector and detail sections stay reachable for long profiles, blockers, data quality issues, and related links. | Inspector stacks below the table and remains reachable through normal page scroll. | Unreachable, stale, or overlapping inspector content blocks release. |
| Forms | Customer mutations keep CSRF and idempotency behavior, preserve safe errors, and keep labels and controls readable. | Inputs and selects wrap into usable full-width rows. | Broken form controls, hidden errors, missing CSRF behavior, or overlapping fields block release. |
| Modals | Confirmation or modal-style flows must keep body content scroll-contained and actions visible. | Modal-style confirmations become full-width scrollable sheets when needed. | Hidden destructive actions, trapped scroll, or overlapping dialog controls block release. |
| Filters | Filter bars preserve route-backed query state, keyboard order, and clear behavior. | Filters wrap into reachable rows with no page-level horizontal overflow. | Unreachable filters, lost query state, or overlapping controls block release. |
| Exports | Export remains permission-gated, redacted by backend policy, and reachable from grid tools. | Export remains visible or safely disabled in wrapped tools. | Permission bypass, hidden enabled export, or unreachable export control blocks release. |
| Mobile usability | Desktop keeps table and inspector side by side at supported widths. | Table, inspector, forms, filters, and export controls remain usable. | Any supported mobile browser that cannot inspect or safely filter customers blocks release. |
| Overlap prevention | Long names, contacts, addresses, owners, risk flags, and statuses wrap or stay inside scroll containers. | Controls stack and text remains inside parent containers. | Any incoherent overlap between text and controls blocks release. |

## Route Coverage

Browser support verification covers:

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

## Unsupported Browser Behavior

Unsupported browser behavior must fail safely. The Customers tab may show the same authenticated shell, a reduced read-only layout, or a standard unavailable state, but it must not expose demo data, placeholder customer records, cross-company records, credentials, stack traces, hidden executable mutations, or unredacted export controls.

Internet Explorer, legacy WebView engines, and browsers without current security updates are unsupported.

## Evidence To Record

Manual QA evidence must record browser, browser version, operating system, viewport size, authenticated role, route tested, workflow tested, pass/fail result, defect link when present, remediation owner, and release blocker status.

## Production Gate

Customers browser support is complete only when supported browsers pass table scrolling, inspector scrolling, forms, modals, filters, exports, mobile usability, and overlap prevention checks. Unsupported browser behavior must be safe and documented. Any failed supported-browser workflow remains a release blocker until fixed or explicitly removed from production scope.
