create index if not exists loads_tracking_company_status_updated_idx
    on loads(company_name, status, updated_at desc, id);

create index if not exists loads_tracking_company_customer_updated_idx
    on loads(company_name, customer_id, updated_at desc, id)
    where customer_id is not null;

create index if not exists loads_tracking_company_owner_updated_idx
    on loads(company_name, assigned_user_id, updated_at desc, id)
    where assigned_user_id is not null;

create index if not exists loads_tracking_company_origin_updated_idx
    on loads(company_name, origin_location_id, updated_at desc, id)
    where origin_location_id is not null;

create index if not exists loads_tracking_company_destination_updated_idx
    on loads(company_name, destination_location_id, updated_at desc, id)
    where destination_location_id is not null;

create index if not exists loads_tracking_stloads_visibility_idx
    on loads(company_name, stloads_state, updated_at desc, id)
    where stloads_state is not null;

create index if not exists load_events_tracking_company_load_event_idx
    on load_events(load_id, event_type, created_at desc, id)
    where event_type ilike '%tracking%'
       or event_data ? 'tracking_state'
       or event_data ? 'current_location'
       or event_data ? 'eta_at'
       or event_data ? 'gps_status'
       or event_data ? 'next_check_call_due_at';

create index if not exists load_events_tracking_last_update_idx
    on load_events(load_id, created_at desc, id)
    where event_type ilike '%tracking%'
       or event_data ? 'tracking_state'
       or event_data ? 'current_location';

create index if not exists load_events_tracking_eta_idx
    on load_events(load_id, ((event_data->>'eta_at')), created_at desc, id)
    where event_data ? 'eta_at';

create index if not exists load_events_tracking_check_call_due_idx
    on load_events(load_id, ((event_data->>'next_check_call_due_at')), created_at desc, id)
    where event_data ? 'next_check_call_due_at';

create index if not exists load_events_tracking_gps_status_idx
    on load_events(load_id, lower(coalesce(event_data->>'gps_status', '')), created_at desc, id)
    where event_data ? 'gps_status';

create index if not exists load_events_tracking_no_gps_idx
    on load_events(load_id, created_at desc, id)
    where lower(coalesce(event_data->>'gps_status', '')) in ('missing', 'offline', 'failed', 'no_gps');

create index if not exists load_events_tracking_driver_idx
    on load_events(load_id, lower(coalesce(event_data->>'driver_contact', event_data->>'driver', event_data->>'driver_name', '')), created_at desc, id)
    where event_data ? 'driver_contact'
       or event_data ? 'driver'
       or event_data ? 'driver_name';

create index if not exists load_events_tracking_carrier_idx
    on load_events(load_id, lower(coalesce(event_data->>'carrier', event_data->>'carrier_name', '')), created_at desc, id)
    where event_data ? 'carrier'
       or event_data ? 'carrier_name';

create index if not exists load_events_tracking_active_idx
    on load_events(load_id, created_at desc, id)
    where lower(coalesce(event_data->>'tracking_state', event_data->>'status', '')) in ('active', 'in_transit', 'dispatched', 'covered');

create index if not exists load_events_tracking_stale_idx
    on load_events(load_id, created_at desc, id)
    where lower(coalesce(event_data->>'tracking_state', event_data->>'status', '')) in ('stale', 'missing', 'gap', 'check_call_due');

create index if not exists load_events_tracking_late_risk_idx
    on load_events(load_id, ((event_data->>'eta_at')), created_at desc, id)
    where lower(coalesce(event_data->>'eta_risk', event_data->>'tracking_state', '')) in ('late', 'risk', 'at_risk', 'delayed');

create index if not exists load_appointments_tracking_pickup_idx
    on load_appointments(company_name, confirmed_start_at asc nulls last, requested_start_at asc nulls last, load_id, id)
    where stop_type = 'pickup'
      and state in ('requested', 'confirmed', 'changed');

create index if not exists load_appointments_tracking_delivery_idx
    on load_appointments(company_name, confirmed_start_at asc nulls last, requested_start_at asc nulls last, load_id, id)
    where stop_type = 'delivery'
      and state in ('requested', 'confirmed', 'changed');

create index if not exists load_exceptions_tracking_state_idx
    on load_exceptions(company_name, state, severity, due_at asc nulls last, load_id, id)
    where state in ('open', 'escalated');

create index if not exists load_exceptions_tracking_escalated_idx
    on load_exceptions(company_name, due_at asc nulls last, load_id, id)
    where state = 'escalated';
