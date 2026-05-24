# Loads Query Plans

Run plan checks against a local or staging database after migrations and representative load, event, document, customer, carrier, and location data:

```sql
explain (analyze, buffers)
```

## Expected Route Coverage

`GET /api/loadboard/loads`

Uses `loads_query_company_status_updated_idx` for company, status, updated ordering, and stable pagination. Owner filters use `loads_query_company_owner_updated_idx`; customer filters use `loads_query_company_customer_updated_idx`; origin and destination filters use `loads_query_company_origin_updated_idx` and `loads_query_company_destination_updated_idx`. Default updated ordering and unfiltered scoped queries use `loads_query_company_updated_idx`.

The lateral read models use `load_events_loads_query_pickup_idx`, `load_events_loads_query_delivery_idx`, `load_events_loads_query_carrier_idx`, `load_events_loads_query_reference_idx`, `load_events_loads_query_tracking_idx`, and `load_events_loads_query_stloads_state_idx` for schedule, carrier, reference, tracking, and STLoads state lookups. Document readiness uses `documents_loads_query_company_entity_status_idx`.

`GET /api/loadboard/loads/export`

Uses the same filter and sort predicates as the list route, but caps output through the export limit. The plan should show the matching `loads_query_*` index for the selected filter and sort path, then bounded document/event lookups.

`GET /api/loadboard/loads/:id`

Uses the load primary key and company scope. Related document and event sections should use `documents_loads_query_company_entity_status_idx` and the `load_events_loads_query_*` indexes when detail sections request readiness, schedule, tracking, or STLoads state.

`GET /api/loadboard/loads/:id/events`

Uses the existing load event load-id indexes for timeline fetches. When category filters target tracking or STLoads families, the plan may use `load_events_loads_query_tracking_idx` or `load_events_loads_query_stloads_state_idx`.

`GET /api/loadboard/loads/:id/documents`

Uses `documents_loads_query_company_entity_status_idx` for load-owned document readiness, received/missing state checks, and stable document scans.

## Migration

The Loads index set is defined in `0024_loads_query_indexes.sql`.
