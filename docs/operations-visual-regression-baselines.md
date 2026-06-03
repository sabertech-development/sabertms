# Operations Visual Regression Baselines

This workflow captures baseline screenshots for key Operations and Network routes at approved viewport sizes and keeps the current Saber TMS visual contract stable. It is a repeatable test workflow for release verification.

## Covered Routes

- `/operations`
- `/loads`
- `/tracking`
- `/edi`
- `/customers`
- `/shippers`
- `/assets`
- `/carriers`
- `/locations`

## Approved Viewport Sizes

- desktop: `1440x960`
- narrow desktop: `900x900`

## Baseline Screenshots

Baseline screenshots are owned by `e2e/operations_visual_regression.spec.ts` and stored in the Playwright snapshot folder next to that spec. They are production evidence, not design exploration images.

## Repeatable Test Workflow

Run the visual regression check:

```powershell
npm run test:e2e:visual-regression
```

Update approved baseline screenshots only after a reviewed visual contract change:

```powershell
npm run test:e2e:visual-regression:update
```

## Failure Conditions

The workflow must fail when panels overlap, borders disappear, tabs become cartoon-like, raw links appear, tables collide, or visual density drifts. It must also fail when protected routes render blank screens, login loops, placeholder data, demo leakage, browser-invented records, or WASM panic text.

## Evidence Link

The production evidence index is `docs/operations-production-evidence-index.md`. This baseline workflow is release evidence for the Operations visual contract and blocks release when stale, missing, or failing.
