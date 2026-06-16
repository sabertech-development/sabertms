# Load Boards Visual Contract

Document: `docs/loadboards-visual-contract.md`

Make Load Boards tabs, buttons, cards, tables, filters, inspector, empty states, and action bars match the production Saber visual contract.

This adds no backend route. The visual contract applies to the existing `/load-boards` browser route.

## Contract

- Use clearer outlines.
- Use professional tab styling.
- Use command-style buttons instead of HTML-looking links.
- Keep stable table widths.
- Keep no overlapping text.
- Keep no raw API text states visible to normal operators.

## Verification

Coverage must include desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, and no raw API text states. The route must preserve dense operational tables, readable filters, a stable inspector, and plain-English empty and error states.

STLoads remains the load board of record.
