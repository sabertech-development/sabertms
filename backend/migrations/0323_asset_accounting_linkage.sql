create table if not exists asset_accounting_links (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    accounting_asset_id text not null,
    depreciation_group text not null,
    cost_center text not null,
    acquisition_date date not null,
    disposal_date date,
    financial_owner text not null,
    accounting_export_state text not null default 'ready',
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_accounting_links_company_asset_uidx unique (company_name, asset_id),
    constraint asset_accounting_links_accounting_asset_id_chk check (nullif(trim(accounting_asset_id), '') is not null),
    constraint asset_accounting_links_depreciation_group_chk check (nullif(trim(depreciation_group), '') is not null),
    constraint asset_accounting_links_cost_center_chk check (nullif(trim(cost_center), '') is not null),
    constraint asset_accounting_links_financial_owner_chk check (nullif(trim(financial_owner), '') is not null),
    constraint asset_accounting_links_disposal_date_chk check (
        disposal_date is null or disposal_date >= acquisition_date
    ),
    constraint asset_accounting_links_export_state_chk check (
        accounting_export_state in ('not_ready', 'ready', 'exported', 'excluded')
    )
);

create index if not exists asset_accounting_links_company_accounting_asset_idx
    on asset_accounting_links (company_name, accounting_asset_id);

create index if not exists asset_accounting_links_company_cost_center_idx
    on asset_accounting_links (company_name, cost_center);

create index if not exists asset_accounting_links_company_export_state_idx
    on asset_accounting_links (company_name, accounting_export_state);
