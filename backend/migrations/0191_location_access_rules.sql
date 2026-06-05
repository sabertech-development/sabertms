-- Adds company-scoped dock and access rules for locations.
-- Rollback: drop indexes, then drop location_access_rules.

create table if not exists location_access_rules (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    dock_count integer,
    dock_hours text not null default '{}',
    trailer_drop_allowed boolean not null default false,
    overnight_parking_allowed boolean not null default false,
    driver_restroom_available boolean not null default false,
    lumper_required boolean not null default false,
    scale_on_site boolean not null default false,
    pallet_exchange_required boolean not null default false,
    load_locks_required boolean not null default false,
    straps_required boolean not null default false,
    ppe_required boolean not null default false,
    ppe_requirements text,
    truck_route_notes text,
    hazmat_restrictions text,
    reefer_plugin_available boolean not null default false,
    reefer_plugin_instructions text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_access_rules_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint location_access_rules_dock_count_supported
        check (dock_count is null or dock_count between 0 and 999),
    constraint location_access_rules_dock_hours_json
        check (dock_hours::jsonb is not null)
);

create unique index if not exists location_access_rules_company_location_idx
    on location_access_rules (company_name, location_id);

create index if not exists location_access_rules_company_updated_idx
    on location_access_rules (company_name, updated_at desc);

create index if not exists location_access_rules_company_reefer_idx
    on location_access_rules (company_name, reefer_plugin_available)
    where reefer_plugin_available = true;
