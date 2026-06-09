# Assets Fuel And Energy Tracking

The asset fuel and energy workflow tracks fuel level, fuel purchases, fuel card reference, energy charge events, cost when permissioned, and fuel efficiency for company-scoped assets.

## Routes

- `GET /api/assets/:id`
- `GET /api/assets/:id/fuel-energy`
- `POST /api/assets/:id/fuel-energy`

## Production Contract

- Store active fuel and energy events in `asset_fuel_energy_events`.
- Link fuel events to assets, drivers, loads, and invoices where available.
- Permission-gate cost fields with `assets.cost`, `assets.fuel.cost`, `assets.utilization.financials`, `finance.fuel.restricted`, accounting, asset admin, or search admin permissions.
- Calculate fuel efficiency from odometer deltas and gallons; calculate energy efficiency from odometer deltas and kWh.
- Audit fuel and energy changes with `asset_fuel_energy_audit_event` and `asset_fuel_energy_event_created`.
- Surface fuel and energy summary rows in the asset inspector at `/assets?selected_id={asset_id}`.
