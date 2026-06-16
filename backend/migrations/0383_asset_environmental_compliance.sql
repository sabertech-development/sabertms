-- Asset environmental compliance reporting.
-- Preserves tenant-scoped environmental profile, blocker, and regulatory export eligibility evidence.

create table if not exists asset_environmental_compliance_profiles (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    emissions_class text not null,
    fuel_type text not null,
    clean_air_restrictions text,
    carb_required boolean not null default false,
    jurisdictional_requirements text,
    reporting_eligible boolean not null default false,
    reporting_region text,
    environmental_blocker boolean not null default false,
    regulatory_report_export_restricted boolean not null default true,
    owner text not null,
    notes text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_environmental_compliance_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_environmental_compliance_emissions_not_blank
        check (length(trim(emissions_class)) > 0),
    constraint asset_environmental_compliance_fuel_not_blank
        check (length(trim(fuel_type)) > 0),
    constraint asset_environmental_compliance_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_environmental_compliance_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_environmental_compliance_company_asset_idx
    on asset_environmental_compliance_profiles (company_name, asset_id);

create index if not exists asset_environmental_compliance_company_region_idx
    on asset_environmental_compliance_profiles (company_name, reporting_region, environmental_blocker, reporting_eligible);
