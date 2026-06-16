-- Asset command/event boundary rules.
-- Preserves command route ownership, append-only event requirements, and read-model-only violation blocking.

create table if not exists asset_command_event_boundaries (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    command_route text not null,
    event_name text not null,
    boundary_type text not null,
    append_only_required boolean not null default true,
    read_model_only_state boolean not null default false,
    command_owns_event boolean not null default false,
    violation_blocked boolean not null default false,
    owner text not null,
    notes text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_command_event_boundaries_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_command_event_boundaries_route_not_blank
        check (length(trim(command_route)) > 0),
    constraint asset_command_event_boundaries_event_not_blank
        check (length(trim(event_name)) > 0),
    constraint asset_command_event_boundaries_type_valid
        check (boundary_type in ('command', 'event', 'read_model')),
    constraint asset_command_event_boundaries_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_command_event_boundaries_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_command_event_boundaries_company_asset_idx
    on asset_command_event_boundaries (company_name, asset_id);

create index if not exists asset_command_event_boundaries_company_route_idx
    on asset_command_event_boundaries (company_name, command_route, violation_blocked);
