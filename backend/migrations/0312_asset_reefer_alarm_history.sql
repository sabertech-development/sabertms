create table if not exists asset_reefer_alarms (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    alarm_code text not null,
    severity text not null,
    occurred_at timestamptz not null,
    cleared boolean not null default false,
    cleared_by text,
    cleared_at timestamptz,
    provider text not null,
    task_id text,
    maintenance_issue_id text,
    notes text,
    created_by text,
    created_at timestamptz not null default now(),
    constraint asset_reefer_alarms_severity_check check (
        severity in ('info', 'warning', 'critical', 'cleared')
    ),
    constraint asset_reefer_alarms_cleared_metadata_check check (
        (cleared = false and cleared_at is null)
        or (cleared = true and cleared_by is not null and cleared_at is not null)
    ),
    constraint asset_reefer_alarms_critical_task_check check (
        severity <> 'critical' or task_id is not null
    )
);

create index if not exists asset_reefer_alarms_company_asset_idx
    on asset_reefer_alarms(company_name, asset_id, occurred_at desc);

create index if not exists asset_reefer_alarms_unresolved_critical_idx
    on asset_reefer_alarms(company_name, asset_id, occurred_at desc)
    where severity = 'critical' and cleared = false;

create index if not exists asset_reefer_alarms_maintenance_idx
    on asset_reefer_alarms(company_name, maintenance_issue_id)
    where maintenance_issue_id is not null;
