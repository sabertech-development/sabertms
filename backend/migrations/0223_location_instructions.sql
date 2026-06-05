-- Location instruction management for dispatch, driver-facing, and restricted workflow notes.
-- Rollback: export any location_instructions records and related search_audit_log evidence, then drop this table.

create table if not exists location_instructions (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    internal_dispatch_instructions text,
    driver_facing_instructions text,
    restricted_instructions text,
    link_to_loads boolean not null default true,
    link_to_new_load boolean not null default true,
    last_update_reason text,
    updated_by_user_id uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_instructions_company_not_blank check (length(trim(company_name)) > 0),
    constraint location_instructions_reason_not_blank check (
        last_update_reason is null or length(trim(last_update_reason)) > 0
    ),
    constraint location_instructions_restricted_reason_required check (
        restricted_instructions is null or last_update_reason is not null
    )
);

create unique index if not exists location_instructions_company_location_idx
    on location_instructions(company_name, location_id);

create index if not exists location_instructions_company_updated_idx
    on location_instructions(company_name, updated_at desc);

create index if not exists location_instructions_load_link_idx
    on location_instructions(company_name, link_to_loads, link_to_new_load, updated_at desc);
