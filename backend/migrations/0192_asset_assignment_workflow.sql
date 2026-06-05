-- Active asset assignment workflow records for load, driver, carrier, terminal, and yard dispatch.

create table if not exists asset_assignments (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    assignment_type text not null,
    load_id text,
    driver text,
    carrier text,
    terminal text,
    yard text,
    status text not null default 'active',
    reason text,
    assigned_at timestamptz not null default now(),
    ended_at timestamptz,
    created_by text,
    created_at timestamptz not null default now(),
    constraint asset_assignments_type_check check (
        assignment_type in ('load', 'driver', 'carrier', 'terminal', 'yard')
    ),
    constraint asset_assignments_status_check check (
        status in ('active', 'ended', 'cancelled')
    ),
    constraint asset_assignments_target_check check (
        (assignment_type = 'load' and load_id is not null)
        or (assignment_type = 'driver' and driver is not null)
        or (assignment_type = 'carrier' and carrier is not null)
        or (assignment_type = 'terminal' and terminal is not null)
        or (assignment_type = 'yard' and yard is not null)
    )
);

create index if not exists assets_assignment_company_asset_idx
    on asset_assignments (company_name, asset_id, assigned_at desc);

create index if not exists assets_assignment_company_load_idx
    on asset_assignments (company_name, load_id)
    where load_id is not null;

create index if not exists assets_assignment_company_driver_idx
    on asset_assignments (company_name, driver)
    where driver is not null;

create index if not exists assets_assignment_company_carrier_idx
    on asset_assignments (company_name, carrier)
    where carrier is not null;

create index if not exists assets_assignment_company_terminal_idx
    on asset_assignments (company_name, terminal)
    where terminal is not null;

create index if not exists assets_assignment_company_yard_idx
    on asset_assignments (company_name, yard)
    where yard is not null;

create index if not exists assets_assignment_company_active_idx
    on asset_assignments (company_name, asset_id, status)
    where status = 'active';
