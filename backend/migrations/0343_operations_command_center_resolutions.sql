create table if not exists operations_command_center_resolutions (
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    resolution_state text not null,
    resolved_by text not null,
    resolved_by_id uuid not null,
    reason text not null,
    resolution_note text not null,
    evidence_link text,
    blockers_snapshot jsonb not null default '[]'::jsonb,
    active boolean not null default true,
    correlation_id text,
    resolved_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, item_id)
);

create index if not exists operations_command_center_resolutions_company_state_idx
    on operations_command_center_resolutions (company_name, resolution_state, active);

create index if not exists operations_command_center_resolutions_company_actor_idx
    on operations_command_center_resolutions (company_name, resolved_by_id, resolved_at desc);
