-- Asset security and theft workflow.
-- Preserves tenant-scoped theft case evidence and dispatch-prevention state.

create table if not exists asset_security_theft_cases (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    theft_status text not null default 'clear',
    reported_at timestamptz,
    recovered_at timestamptz,
    police_report_number text,
    last_known_location text,
    owner text not null,
    resolution text,
    sensitive_security_details text,
    dispatch_blocked boolean not null default false,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_security_theft_cases_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_security_theft_cases_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_security_theft_cases_status_check
        check (theft_status in ('clear', 'suspected_theft', 'stolen', 'recovered', 'resolved')),
    constraint asset_security_theft_cases_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_security_theft_cases_company_asset_idx
    on asset_security_theft_cases (company_name, asset_id);

create index if not exists asset_security_theft_cases_company_status_idx
    on asset_security_theft_cases (company_name, theft_status, dispatch_blocked);
