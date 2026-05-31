# Tracking Feature Degradation Policy

Tracking feature degradation policy keeps unaffected tracking workflows usable when an optional provider, map, or delivery dependency is unavailable.

Keep unaffected tracking workflows usable.

STLoads remains the loadboard of record. Degraded tracking states may mark STLoads-origin visibility as unavailable, but they must not create, publish, withdraw, close, requeue, or mutate STLoads board records.

## Scope

Covered routes:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`
- `GET /api/loadboard/loads/tracking/export`

## GPS Provider Unavailable

Machine state: `gps_provider_unavailable`

Operator state: `GPS provider unavailable`

Only GPS refresh, retry, and provider-backed location confidence are unavailable. Tracking list, detail, events, check calls, manual ETA, manual location entry, customer updates, carrier update requests, export, and dashboard remain usable when their own routes are healthy.

Retry label: `Retry GPS`

## Map Service Unavailable

Machine state: `map_service_unavailable`

Operator state: `Map unavailable`

Only the visual map and precise map point rendering are unavailable. Tracking list, detail, events, check calls, ETA updates, location text, customer updates, carrier update requests, export, and dashboard remain usable when their own routes are healthy.

Retry label: `Retry map`

## Customer Update Delivery Unavailable

Machine state: `customer_update_delivery_unavailable`

Operator state: `Customer update delivery unavailable`

Only automated customer update delivery and delivery retry are unavailable. Tracking list, detail, events, GPS, map, check calls, ETA updates, location updates, carrier update requests, export, and dashboard remain usable when their own routes are healthy.

Retry label: `Retry customer update`

## UI Behavior

Degraded sections render terse operator language and never synthesize fake GPS positions, fake map points, fake customer messages, fake delivery confirmations, or placeholder tracking rows.

Existing usable rows, selected load, filters, pagination, visible columns, draft text, and inspector context stay visible after a scoped dependency failure.

Initial hard failure may show `Tracking unavailable` only when no usable tracking rows exist.

## Release Gate

Release is blocked if any degraded state hides the entire Tracking workspace when unaffected workflows are usable, fabricates missing provider data, leaks credentials or raw provider payloads, omits retry copy, or permits provider-dependent actions without backend evidence.
