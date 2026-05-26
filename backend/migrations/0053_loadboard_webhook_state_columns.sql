alter table loads
    add column if not exists stloads_state text,
    add column if not exists stloads_last_webhook_at timestamptz,
    add column if not exists stloads_remote_load_id text,
    add column if not exists stloads_last_event_id text,
    add column if not exists carrier_assignment_state text;

create index if not exists loads_company_stloads_state_idx
    on loads(company_name, stloads_state, updated_at desc, id)
    where stloads_state is not null;

create index if not exists loads_company_carrier_assignment_state_idx
    on loads(company_name, carrier_assignment_state, updated_at desc, id)
    where carrier_assignment_state is not null;
