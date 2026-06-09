create table if not exists asset_compatibility_rules (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    customer_requirements text,
    commodity_requirements text,
    lane_requirements text,
    equipment_requirements text,
    carrier_requirements text,
    compliance_requirements text,
    capability_requirements text,
    temperature_min_f integer,
    temperature_max_f integer,
    override_allowed boolean not null default false,
    override_requires_reason boolean not null default true,
    active boolean not null default true,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_compatibility_temperature_range_check check (
        temperature_min_f is null
        or temperature_max_f is null
        or temperature_min_f <= temperature_max_f
    )
);

create unique index if not exists asset_compatibility_rules_company_asset_active_idx
    on asset_compatibility_rules (company_name, asset_id)
    where active;

create index if not exists asset_compatibility_rules_company_active_updated_idx
    on asset_compatibility_rules (company_name, active, updated_at desc);
