create table if not exists asset_brake_components (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    brake_position text not null,
    inspected_at date not null,
    component_state text not null,
    defect_state text not null,
    repaired_at date,
    next_due_at date not null,
    inspection_document_id uuid not null references documents(id) on delete restrict,
    status text not null,
    maintenance_hold_required boolean not null default false,
    maintenance_hold_applied boolean not null default false,
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_brake_components_position_not_blank check (length(trim(brake_position)) > 0),
    constraint asset_brake_components_component_state_check check (component_state in ('serviceable', 'monitor', 'repair_required', 'repaired', 'out_of_service')),
    constraint asset_brake_components_defect_state_check check (defect_state in ('clear', 'minor', 'major', 'critical')),
    constraint asset_brake_components_status_check check (status in ('active', 'defect', 'overdue', 'critical')),
    constraint asset_brake_components_next_due_check check (next_due_at >= inspected_at)
);

create unique index if not exists asset_brake_components_company_asset_position_idx
    on asset_brake_components (company_name, asset_id, lower(brake_position));

create index if not exists asset_brake_components_company_asset_status_idx
    on asset_brake_components (company_name, asset_id, status);

create index if not exists asset_brake_components_company_due_idx
    on asset_brake_components (company_name, next_due_at);

create index if not exists asset_brake_components_inspection_document_idx
    on asset_brake_components (company_name, inspection_document_id);
