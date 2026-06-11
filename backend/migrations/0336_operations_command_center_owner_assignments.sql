create table if not exists operations_command_center_owner_assignments (
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    assigned_owner text not null,
    previous_owner text not null,
    reason text not null,
    actor_id uuid not null,
    actor_email text not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, item_id)
);

create index if not exists operations_command_center_owner_assignments_company_module_idx
    on operations_command_center_owner_assignments (company_name, module, updated_at desc);

create index if not exists operations_command_center_owner_assignments_company_record_idx
    on operations_command_center_owner_assignments (company_name, record_id);
