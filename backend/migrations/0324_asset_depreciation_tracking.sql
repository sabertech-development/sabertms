create table if not exists asset_depreciation_profiles (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    depreciation_method text not null default 'straight_line',
    useful_life_months integer not null,
    salvage_value_amount numeric(14, 2),
    book_value_amount numeric(14, 2),
    currency text not null default 'USD',
    depreciation_status text not null default 'active',
    retirement_linked boolean not null default false,
    disposal_linked boolean not null default false,
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_depreciation_profiles_company_asset_uidx unique (company_name, asset_id),
    constraint asset_depreciation_profiles_method_chk check (
        depreciation_method in ('straight_line', 'declining_balance', 'double_declining', 'units_of_production', 'none')
    ),
    constraint asset_depreciation_profiles_useful_life_chk check (
        useful_life_months > 0 and useful_life_months <= 600
    ),
    constraint asset_depreciation_profiles_values_chk check (
        (salvage_value_amount is null or salvage_value_amount >= 0)
        and (book_value_amount is null or book_value_amount >= 0)
    ),
    constraint asset_depreciation_profiles_currency_chk check (
        currency ~ '^[A-Z]{3}$'
    ),
    constraint asset_depreciation_profiles_status_chk check (
        depreciation_status in ('active', 'fully_depreciated', 'retired', 'disposed', 'paused')
    ),
    constraint asset_depreciation_profiles_retirement_link_chk check (
        depreciation_status <> 'retired' or retirement_linked
    ),
    constraint asset_depreciation_profiles_disposal_link_chk check (
        depreciation_status <> 'disposed' or disposal_linked
    )
);

create index if not exists asset_depreciation_profiles_company_status_idx
    on asset_depreciation_profiles (company_name, depreciation_status);

create index if not exists asset_depreciation_profiles_company_method_idx
    on asset_depreciation_profiles (company_name, depreciation_method);
