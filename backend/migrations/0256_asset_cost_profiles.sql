-- Asset cost profile backing GET/PUT /api/assets/:id/costs.

create table if not exists asset_cost_profiles (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    ownership_cost_amount double precision,
    lease_cost_amount double precision,
    maintenance_cost_amount double precision,
    downtime_cost_amount double precision,
    operating_cost_amount double precision,
    currency text not null default 'USD',
    cost_period text not null default 'monthly',
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_cost_profiles_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_cost_profiles_amounts_nonnegative check (
        (ownership_cost_amount is null or ownership_cost_amount >= 0)
        and (lease_cost_amount is null or lease_cost_amount >= 0)
        and (maintenance_cost_amount is null or maintenance_cost_amount >= 0)
        and (downtime_cost_amount is null or downtime_cost_amount >= 0)
        and (operating_cost_amount is null or operating_cost_amount >= 0)
    ),
    constraint asset_cost_profiles_currency_check check (currency ~ '^[A-Z]{3}$'),
    constraint asset_cost_profiles_period_check check (
        cost_period in ('monthly', 'annual', 'weekly', 'daily', 'per_mile', 'lifetime')
    ),
    constraint asset_cost_profiles_notes_check check (notes is null or length(notes) <= 500)
);

create unique index if not exists asset_cost_profiles_company_asset_idx
    on asset_cost_profiles(company_name, asset_id);

create index if not exists asset_cost_profiles_company_updated_idx
    on asset_cost_profiles(company_name, updated_at desc, asset_id);

create index if not exists asset_cost_profiles_company_period_idx
    on asset_cost_profiles(company_name, cost_period, currency, updated_at desc);
