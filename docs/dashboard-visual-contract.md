# Dashboard Visual Contract

This contract keeps `/operations/dashboard` dense, readable, and enterprise-operation ready without changing backend API behavior.

## Required Surfaces

- KPI strips stay compact, equal-height, and readable without oversized cards.
- Panel borders remain visible but restrained; weak outlines are a release blocker.
- Table widths use stable minimums and internal horizontal scroll behavior instead of pushing the page sideways.
- Scroll behavior keeps command bars, filters, tables, and inspector panels reachable at desktop, laptop, tablet, and narrow viewport sizes.
- Inspector alignment stays pinned beside the work area on wide screens and stacks below panels on smaller screens.
- Empty states use route-owned production copy, not demo rows, browser-invented rows, or placeholder business data.
- Action placement keeps refresh, filters, reset, export, bulk, role modes, panel actions, and inspector actions visible and consistently styled.
- Responsive wrapping must prevent overlap between KPI strips, command strip, panel headers, filters, tables, inspector controls, and bulk preview surfaces.

## Forbidden Visual Regressions

Release is release blocked when Dashboard shows layout overlap, cramped text, raw route labels, weak panel borders, inconsistent button styling, inaccessible focus states, poor contrast, hidden controls, table text collision, horizontal page spill, blank screens, raw API copy, permission leaks, or demo rows in normal accounts.

## Verification

Run the static visual contract gate:

```powershell
npm run test:dashboard:visual-contract
```

Run the deployed/no-local-server visual proof when a deployed URL is available:

```powershell
$env:PLAYWRIGHT_BASE_URL = "https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"
$env:PLAYWRIGHT_SKIP_WEB_SERVER = "1"
npm run test:e2e:dashboard:visual-contract
```

The Playwright proof covers visual regression, no overlap, no layout shift, focus states, contrast, responsive tables, and clean empty states at desktop, laptop, tablet, and narrow viewport sizes. It must not start a local server.

## Route Impact

This task changes `/operations/dashboard` browser styling and release evidence only. It adds no backend API route, mutation route, migration, STLoads mutation, build step, deploy step, IBM route, commit, or push. The visual proof uses `GET /api/auth/session` and `GET /api/dashboard` mocks to verify the deployed Dashboard shell can render safely.
