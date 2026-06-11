# Asset Utilization Forecasting

Asset utilization forecasting is documented in `docs/assets-utilization-forecasting.md`.

## Scope

Utilization Forecast adds `GET /api/assets/:id/utilization-forecast` and `PUT /api/assets/:id/utilization-forecast` for forecasting asset availability from current load, planned load, maintenance schedule, reservations, and compliance expirations.

The workflow stores one tenant-scoped row per asset in `asset_utilization_forecasts`, shows a forecasted availability date, surfaces forecast blockers, and keeps the forecast calculation auditable.

## Forecast Calculation

The API validates each supplied date or timestamp, records source evidence, and calculates availability with these inputs:

- current load completion date
- planned load start date
- maintenance schedule due date
- reservations held-through date
- compliance expirations date

When one or more dated blockers exist, the latest dated blocker becomes the forecasted availability date. The forecast blockers list names the blocking source using operator language: current load, planned load, maintenance schedule, reservations, and compliance expirations.

## Production Notes

This feature adds no IBM deployment route.
This feature adds no STLoads mutation route.
This feature adds no build step.
This feature adds no commit.
This feature adds no git push.

## Verification

Run `./scripts/assets-utilization-forecasting-check.ps1` to verify backend contracts, migration coverage, browser inspector wording, route documentation, acceptance criteria, and API route inventory entries.
