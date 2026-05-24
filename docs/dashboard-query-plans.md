# Dashboard Query Plans

Run plan checks against a local or staging database after migrations and representative fixtures:

```sql
explain (analyze, buffers)
```

## Expected Route Coverage

`GET /api/dashboard/summary`

Uses `loads_dashboard_company_status_updated_idx` for company and status counts, and `tasks_dashboard_company_status_due_idx` for open exception and overdue task counts.

`GET /api/dashboard/loads`

Uses `loads_dashboard_company_status_updated_idx` for company, status, updated sort, and stable pagination. Customer and location filters can use `loads_dashboard_company_customer_updated_idx`, `loads_dashboard_company_origin_updated_idx`, and `loads_dashboard_company_destination_updated_idx`. Schedule and loadboard lateral lookups can use `load_events_dashboard_load_created_idx`, `load_events_dashboard_schedule_pickup_idx`, `load_events_dashboard_schedule_delivery_idx`, `load_events_dashboard_carrier_id_idx`, `load_events_dashboard_loadboard_source_idx`, and `load_events_dashboard_push_status_idx`.

`GET /api/dashboard/exceptions`

Uses `tasks_dashboard_company_entity_updated_idx` for company, exception source linkage, and updated ordering. Owner joins continue to use `tasks_dashboard_company_owner_due_idx` when assignment filters are present.

`GET /api/dashboard/tasks`

Uses `tasks_dashboard_company_owner_due_idx` for the signed-in operator queue, due ordering, and stable pagination. Status and overdue filters can use `tasks_dashboard_company_status_due_idx`.

`GET /api/dashboard/activity`

Uses `load_events_dashboard_load_created_idx`, `load_events_dashboard_actor_created_idx`, `tasks_dashboard_company_entity_updated_idx`, `documents_dashboard_company_entity_updated_idx`, `messages_dashboard_company_entity_updated_idx`, and `invoices_dashboard_company_load_updated_idx` for the unioned activity feed.

`GET /api/dashboard/preferences`

Uses `dashboard_preferences_company_user_idx` from the dashboard operational migration for user-owned preference fetches.

`GET /api/dashboard/layouts`

Uses `dashboard_saved_layouts_company_user_updated_idx` for user-owned saved layout lists.

`GET /api/dashboard/health`

Uses `dashboard_health_snapshots_company_state_checked_idx` when optional persisted health snapshots are enabled. The current live health check still performs a direct database probe.

## Migration

The dashboard index set is defined in `0020_dashboard_indexes.sql`.
