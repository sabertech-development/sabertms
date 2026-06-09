create table if not exists asset_reefer_calibrations (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    calibration_date date not null,
    expires_at date not null,
    certificate_document_id uuid not null references documents(id) on delete restrict,
    provider text not null,
    result text not null,
    status text not null,
    compliance_hold_required boolean not null default false,
    compliance_hold_applied boolean not null default false,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_reefer_calibrations_result_check check (
        result in ('passed', 'failed', 'conditional', 'pending')
    ),
    constraint asset_reefer_calibrations_status_check check (
        status in ('active', 'expiring', 'expired', 'hold')
    ),
    constraint asset_reefer_calibrations_date_check check (
        calibration_date <= expires_at
    )
);

create unique index if not exists asset_reefer_calibrations_company_asset_idx
    on asset_reefer_calibrations(company_name, asset_id);

create index if not exists asset_reefer_calibrations_expiration_idx
    on asset_reefer_calibrations(company_name, expires_at, status);

create index if not exists asset_reefer_calibrations_hold_idx
    on asset_reefer_calibrations(company_name, compliance_hold_applied)
    where compliance_hold_applied = true;
