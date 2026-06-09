create table if not exists asset_tire_components (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    tire_position text not null,
    serial_number text not null,
    installed_at date not null,
    tread_depth_32nds double precision not null,
    pressure_psi double precision,
    inspected_at date not null,
    replacement_state text not null,
    defect_state text not null,
    maintenance_issue_id uuid references asset_maintenance_issues(id) on delete set null,
    status text not null,
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_tire_components_tread_depth_check check (tread_depth_32nds >= 0 and tread_depth_32nds <= 32),
    constraint asset_tire_components_pressure_check check (pressure_psi is null or (pressure_psi >= 0 and pressure_psi <= 160)),
    constraint asset_tire_components_replacement_state_check check (replacement_state in ('in_service', 'monitor', 'replace', 'replaced', 'removed')),
    constraint asset_tire_components_defect_state_check check (defect_state in ('clear', 'minor', 'major', 'critical')),
    constraint asset_tire_components_status_check check (status in ('active', 'defect', 'overdue', 'replace')),
    constraint asset_tire_components_position_not_blank check (length(trim(tire_position)) > 0),
    constraint asset_tire_components_serial_not_blank check (length(trim(serial_number)) > 0)
);

create unique index if not exists asset_tire_components_company_asset_position_idx
    on asset_tire_components (company_name, asset_id, lower(tire_position));

create index if not exists asset_tire_components_company_asset_status_idx
    on asset_tire_components (company_name, asset_id, status);

create index if not exists asset_tire_components_company_inspected_idx
    on asset_tire_components (company_name, inspected_at);

create index if not exists asset_tire_components_maintenance_issue_idx
    on asset_tire_components (company_name, maintenance_issue_id)
    where maintenance_issue_id is not null;
