-- Asset maintenance summary backing GET /api/assets/:id/maintenance.

create table if not exists asset_maintenance_summaries (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    maintenance_status text not null default 'clear',
    pm_schedule text,
    next_service_due date,
    last_service_date date,
    mileage integer,
    engine_hours integer,
    open_issues integer not null default 0,
    repair_orders text,
    shop_vendor text,
    estimated_return_to_service timestamptz,
    notes text,
    documents text,
    maintenance_due boolean not null default false,
    maintenance_overdue boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_maintenance_summary_status_check check (
        maintenance_status in ('clear', 'due', 'overdue', 'maintenance', 'hold', 'out_of_service')
    ),
    constraint asset_maintenance_summary_meter_check check (
        (mileage is null or mileage >= 0)
        and (engine_hours is null or engine_hours >= 0)
        and open_issues >= 0
    )
);

create unique index if not exists asset_maintenance_summary_company_asset_idx
    on asset_maintenance_summaries (company_name, asset_id);

create index if not exists asset_maintenance_summary_company_status_idx
    on asset_maintenance_summaries (company_name, maintenance_status);

create index if not exists asset_maintenance_summary_company_next_service_idx
    on asset_maintenance_summaries (company_name, next_service_due)
    where next_service_due is not null;

create index if not exists asset_maintenance_summary_company_due_idx
    on asset_maintenance_summaries (company_name, maintenance_due, maintenance_overdue);

create index if not exists asset_maintenance_summary_company_vendor_idx
    on asset_maintenance_summaries (company_name, shop_vendor)
    where shop_vendor is not null;
