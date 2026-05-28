create table if not exists assets (
    id uuid primary key,
    company_name text not null,
    unit_number text not null,
    asset_type text not null,
    status text not null,
    ownership_type text not null,
    equipment_class text not null,
    terminal text,
    owner text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists assets_company_unit_number_unique_idx
    on assets(company_name, lower(trim(unit_number)));

create index if not exists assets_company_status_idx
    on assets(company_name, status);

create index if not exists assets_company_terminal_idx
    on assets(company_name, terminal)
    where terminal is not null;
