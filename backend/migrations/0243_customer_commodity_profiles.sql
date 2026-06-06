create table if not exists customer_commodity_profiles (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    common_commodities text[] not null default '{}'::text[],
    handling_requirements text[] not null default '{}'::text[],
    temperature_min_f numeric,
    temperature_max_f numeric,
    hazmat_required boolean not null default false,
    high_value_risk boolean not null default false,
    packaging_notes text,
    carrier_compliance_requirement_keys text[] not null default '{}'::text[],
    document_requirement_types text[] not null default '{}'::text[],
    apply_to_new_load boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_commodity_profiles_company_customer_unique unique (company_name, customer_id),
    constraint customer_commodity_profiles_temperature_range_check check (
        temperature_min_f is null or temperature_max_f is null or temperature_max_f >= temperature_min_f
    ),
    constraint customer_commodity_profiles_common_limit check (cardinality(common_commodities) <= 200),
    constraint customer_commodity_profiles_handling_limit check (cardinality(handling_requirements) <= 200)
);

create index if not exists customer_commodity_profiles_customer_idx
    on customer_commodity_profiles (company_name, customer_id);

create index if not exists customer_commodity_profiles_commodities_gin_idx
    on customer_commodity_profiles using gin (common_commodities);
