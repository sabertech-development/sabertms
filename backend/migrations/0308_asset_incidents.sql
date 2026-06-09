create table if not exists asset_incidents (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    incident_type text not null default 'accident',
    accident_date timestamptz not null,
    location text not null,
    driver text,
    load_id text,
    police_report_number text,
    severity text not null,
    injuries text,
    tow_state text not null default 'not_towed',
    claim_id text,
    resolution text,
    document_ids text,
    status text not null default 'open',
    active boolean not null default true,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_incidents_type_check check (
        incident_type in ('accident', 'incident', 'near_miss', 'safety', 'claim')
    ),
    constraint asset_incidents_severity_check check (
        severity in ('minor', 'moderate', 'major', 'critical')
    ),
    constraint asset_incidents_tow_state_check check (
        tow_state in ('not_towed', 'tow_required', 'towed', 'released')
    ),
    constraint asset_incidents_status_check check (
        status in ('open', 'investigating', 'claim_pending', 'resolved', 'closed')
    ),
    constraint asset_incidents_claim_link_check check (
        status <> 'claim_pending' or claim_id is not null
    )
);

create index if not exists asset_incidents_company_asset_active_idx
    on asset_incidents(company_name, asset_id, active, accident_date desc);

create index if not exists asset_incidents_company_status_idx
    on asset_incidents(company_name, status, accident_date desc)
    where active;
