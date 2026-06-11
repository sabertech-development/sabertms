-- Asset driver reported defects
-- Adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

create table if not exists asset_driver_reported_defects (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    driver_name text not null,
    driver_id text null,
    reported_at timestamptz not null,
    severity text not null,
    category text not null,
    notes text not null,
    photo_document_ids text[] not null default array[]::text[],
    asset_hold_recommended boolean not null default false,
    asset_hold_applied boolean not null default false,
    maintenance_work_order_id text null,
    maintenance_issue_id text null,
    status text not null default 'open',
    resolution_notes text null,
    created_by_user_id uuid null,
    created_by text null,
    updated_by_user_id uuid null,
    updated_by text null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_driver_reported_defects_severity_chk check (severity in ('low', 'medium', 'high', 'critical', 'out_of_service')),
    constraint asset_driver_reported_defects_category_chk check (category in ('brake', 'tire', 'reefer', 'engine', 'lights', 'body', 'safety', 'trailer', 'cab', 'other')),
    constraint asset_driver_reported_defects_status_chk check (status in ('open', 'routed', 'in_review', 'deferred', 'resolved', 'closed')),
    constraint asset_driver_reported_defects_routed_chk check (
        status <> 'routed'
        or maintenance_work_order_id is not null
        or maintenance_issue_id is not null
    )
);

create index if not exists asset_driver_reported_defects_company_asset_time_idx
    on asset_driver_reported_defects (company_name, asset_id, reported_at desc, created_at desc);

create index if not exists asset_driver_reported_defects_company_status_idx
    on asset_driver_reported_defects (company_name, status, severity, reported_at desc);

create index if not exists asset_driver_reported_defects_company_work_order_idx
    on asset_driver_reported_defects (company_name, maintenance_work_order_id)
    where maintenance_work_order_id is not null;

create index if not exists asset_driver_reported_defects_asset_hold_idx
    on asset_driver_reported_defects (company_name, asset_id, asset_hold_applied)
    where asset_hold_applied = true;
