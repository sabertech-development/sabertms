create table if not exists asset_damage_reports (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    severity text not null,
    damage_location text not null,
    description text,
    photo_refs text,
    reporter text not null,
    reported_at timestamptz not null,
    owner text,
    repair_required boolean not null default false,
    maintenance_issue_id uuid,
    claim_id text,
    document_ids text,
    status text not null default 'open',
    dispatch_blocking boolean not null default false,
    active boolean not null default true,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_damage_reports_severity_check check (
        severity in ('minor', 'moderate', 'major', 'critical')
    ),
    constraint asset_damage_reports_status_check check (
        status in ('open', 'in_repair', 'claim_pending', 'repaired', 'closed')
    ),
    constraint asset_damage_reports_repair_link_check check (
        not repair_required or maintenance_issue_id is not null
    ),
    constraint asset_damage_reports_claim_link_check check (
        status <> 'claim_pending' or claim_id is not null
    )
);

create index if not exists asset_damage_reports_company_asset_active_idx
    on asset_damage_reports (company_name, asset_id, active, reported_at desc);

create index if not exists asset_damage_reports_company_status_idx
    on asset_damage_reports (company_name, status, dispatch_blocking, reported_at desc)
    where active;
