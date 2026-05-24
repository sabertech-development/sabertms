create index if not exists loads_query_company_status_updated_idx
    on loads(company_name, status, updated_at desc, id);

create index if not exists loads_query_company_owner_updated_idx
    on loads(company_name, assigned_user_id, updated_at desc, id)
    where assigned_user_id is not null;

create index if not exists loads_query_company_customer_updated_idx
    on loads(company_name, customer_id, updated_at desc, id)
    where customer_id is not null;

create index if not exists loads_query_company_origin_updated_idx
    on loads(company_name, origin_location_id, updated_at desc, id)
    where origin_location_id is not null;

create index if not exists loads_query_company_destination_updated_idx
    on loads(company_name, destination_location_id, updated_at desc, id)
    where destination_location_id is not null;

create index if not exists loads_query_company_updated_idx
    on loads(company_name, updated_at desc, id);

create index if not exists load_events_loads_query_pickup_idx
    on load_events(load_id, ((event_data->>'pickup_at')), created_at desc, id)
    where event_data ? 'pickup_at';

create index if not exists load_events_loads_query_delivery_idx
    on load_events(load_id, ((event_data->>'delivery_at')), created_at desc, id)
    where event_data ? 'delivery_at';

create index if not exists load_events_loads_query_carrier_idx
    on load_events(load_id, ((event_data->>'carrier')), created_at desc, id)
    where event_data ? 'carrier';

create index if not exists load_events_loads_query_reference_idx
    on load_events(load_id, ((event_data->>'reference_number')), created_at desc, id)
    where event_data ? 'reference_number';

create index if not exists load_events_loads_query_tracking_idx
    on load_events(load_id, event_type, created_at desc, id)
    where event_type ilike '%tracking%' or event_data ? 'tracking_state';

create index if not exists load_events_loads_query_stloads_state_idx
    on load_events(load_id, ((event_data->>'push_status')), created_at desc, id)
    where event_type ilike '%stloads%' or event_data ? 'push_status';

create index if not exists documents_loads_query_company_entity_status_idx
    on documents(company_name, entity_type, entity_id, status, updated_at desc, id)
    where entity_type = 'load';
