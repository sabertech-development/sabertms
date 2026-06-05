-- Adds permission-gated restricted access instructions for locations.
-- Rollback: drop indexes, then drop location_restricted_instructions.

create table if not exists location_restricted_instructions (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    gate_code text,
    security_instructions text,
    restricted_routing_notes text,
    sensitive_facility_instructions text,
    last_update_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_restricted_instructions_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint location_restricted_instructions_reason_not_blank
        check (last_update_reason is null or length(trim(last_update_reason)) > 0),
    constraint location_restricted_instructions_any_value
        check (
            gate_code is not null
            or security_instructions is not null
            or restricted_routing_notes is not null
            or sensitive_facility_instructions is not null
        )
);

create unique index if not exists location_restricted_instructions_company_location_idx
    on location_restricted_instructions (company_name, location_id);

create index if not exists location_restricted_instructions_company_updated_idx
    on location_restricted_instructions (company_name, updated_at desc);
