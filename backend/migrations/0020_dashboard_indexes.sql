create index if not exists loads_dashboard_company_status_updated_idx
    on loads(company_name, status, updated_at desc, id);

create index if not exists loads_dashboard_company_customer_updated_idx
    on loads(company_name, customer_id, updated_at desc, id);

create index if not exists loads_dashboard_company_origin_updated_idx
    on loads(company_name, origin_location_id, updated_at desc, id);

create index if not exists loads_dashboard_company_destination_updated_idx
    on loads(company_name, destination_location_id, updated_at desc, id);

create index if not exists tasks_dashboard_company_status_due_idx
    on tasks(company_name, status, due_at asc, updated_at desc, id)
    where due_at is not null;

create index if not exists tasks_dashboard_company_owner_due_idx
    on tasks(company_name, assigned_user_id, due_at asc, updated_at desc, id);

create index if not exists tasks_dashboard_company_entity_updated_idx
    on tasks(company_name, entity_type, entity_id, updated_at desc, id);

create index if not exists documents_dashboard_company_entity_updated_idx
    on documents(company_name, entity_type, entity_id, updated_at desc, id);

create index if not exists messages_dashboard_company_entity_updated_idx
    on messages(company_name, entity_type, entity_id, updated_at desc, id);

create index if not exists invoices_dashboard_company_load_updated_idx
    on invoices(company_name, load_id, updated_at desc, id);

create index if not exists load_events_dashboard_load_created_idx
    on load_events(load_id, created_at desc, id);

create index if not exists load_events_dashboard_actor_created_idx
    on load_events(actor_user_id, created_at desc, id);

create index if not exists load_events_dashboard_schedule_pickup_idx
    on load_events(load_id, ((event_data->>'pickup_at')), created_at desc)
    where event_data ? 'pickup_at';

create index if not exists load_events_dashboard_schedule_delivery_idx
    on load_events(load_id, ((event_data->>'delivery_at')), created_at desc)
    where event_data ? 'delivery_at';

create index if not exists load_events_dashboard_carrier_id_idx
    on load_events(load_id, ((event_data->>'carrier_id')), created_at desc)
    where event_data ? 'carrier_id';

create index if not exists load_events_dashboard_loadboard_source_idx
    on load_events(load_id, ((event_data->>'loadboard_source_id')), created_at desc)
    where event_data ? 'loadboard_source_id';

create index if not exists load_events_dashboard_push_status_idx
    on load_events(load_id, ((event_data->>'push_status')), created_at desc)
    where event_data ? 'push_status';

create index if not exists dashboard_saved_layouts_company_user_updated_idx
    on dashboard_saved_layouts(company_name, user_id, updated_at desc, id);

create index if not exists dashboard_audit_events_company_route_created_idx
    on dashboard_audit_events(company_name, route, created_at desc, id);

create index if not exists dashboard_health_snapshots_company_state_checked_idx
    on dashboard_health_snapshots(company_name, state, checked_at desc, id);
