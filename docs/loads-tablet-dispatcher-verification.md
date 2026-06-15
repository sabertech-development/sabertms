# Loads Tablet Dispatcher Verification

Loads tablet verification covers dispatcher workflows at 641px through 1024px viewport widths without changing the dense desktop layout.

## Scope

- `/loads` filters, row actions, bulk preview, export review, selected-row inspector, and detail section links remain reachable on tablet.
- `/loads/new` keeps the new-load form, review area, and sticky actions usable with safe wrapping.
- Table layouts keep horizontal scrolling instead of collapsing enterprise rows into cards.
- Inspector behavior uses a fixed drawer with an independently scrolling body on tablet-sized viewports.

## Guards

Tablet controls must keep at least 44px touch targets, visible focus outlines, stable horizontal scroll containers, no hidden critical actions, no clipped controls, no overlapping text, and no layout shift when the inspector opens or closes.

## Route Inventory

This verification adds no backend API route. It covers existing browser/API surfaces:

- Browser route `/loads`
- Browser route `/loads/new`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `POST /api/loadboard/loads`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/export/review`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

No IBM deployment, build step, commit, push, STLoads publication, demo data, or placeholder load row is part of this verification.
