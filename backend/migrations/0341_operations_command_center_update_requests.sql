create table if not exists operations_command_center_update_requests (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    duplicate_key text not null,
    requested_party text not null,
    channel text not null,
    due_time timestamptz not null,
    message_template text not null,
    reason text not null,
    requested_by text not null,
    requested_by_id uuid not null,
    requested_at timestamptz not null,
    active boolean not null default true,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists operations_command_center_update_requests_company_item_idx
    on operations_command_center_update_requests (company_name, item_id, active, requested_at desc);

create index if not exists operations_command_center_update_requests_duplicate_idx
    on operations_command_center_update_requests (company_name, duplicate_key, active, requested_at desc);

