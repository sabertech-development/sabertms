-- Asset maintenance issue workflow backing POST /api/assets/:id/maintenance.

create table if not exists asset_maintenance_issues (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    issue_type text not null,
    severity text not null,
    status text not null default 'open',
    reported_by text,
    reported_at timestamptz not null default now(),
    description text not null,
    vendor text,
    estimated_return timestamptz,
    hold boolean not null default false,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_maintenance_issues_type_check check (
        issue_type in (
            'preventive', 'mechanical', 'tire', 'brake', 'reefer',
            'body', 'inspection', 'damage', 'electrical', 'other'
        )
    ),
    constraint asset_maintenance_issues_severity_check check (
        severity in ('low', 'medium', 'high', 'critical', 'out_of_service')
    ),
    constraint asset_maintenance_issues_status_check check (
        status in ('open', 'in_progress', 'waiting_parts', 'closed', 'cancelled')
    )
);

create index if not exists asset_maintenance_issues_company_asset_idx
    on asset_maintenance_issues (company_name, asset_id, reported_at desc);

create index if not exists asset_maintenance_issues_company_status_idx
    on asset_maintenance_issues (company_name, status);

create index if not exists asset_maintenance_issues_company_severity_idx
    on asset_maintenance_issues (company_name, severity);

create index if not exists asset_maintenance_issues_company_hold_idx
    on asset_maintenance_issues (company_name, hold)
    where hold is true;

create index if not exists asset_maintenance_issues_company_vendor_idx
    on asset_maintenance_issues (company_name, vendor)
    where vendor is not null;
