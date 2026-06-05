-- Asset compliance summary backing GET /api/assets/:id/compliance.

create table if not exists asset_compliance_summaries (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    compliance_status text not null default 'clear',
    registration_status text,
    registration_expires_at date,
    annual_inspection_status text,
    annual_inspection_expires_at date,
    insurance_status text,
    insurance_expires_at date,
    lease_agreement_status text,
    lease_agreement_expires_at date,
    ifta_status text,
    ifta_expires_at date,
    permits_status text,
    permits_expires_at date,
    hazmat_cert_status text,
    hazmat_cert_expires_at date,
    reefer_calibration_status text,
    reefer_calibration_expires_at date,
    temperature_validation_status text,
    temperature_validation_expires_at date,
    tire_brake_inspection_status text,
    tire_brake_inspection_expires_at date,
    dot_inspection_history text,
    compliance_hold_reason text,
    expired_items integer not null default 0,
    expiring_items integer not null default 0,
    compliance_due boolean not null default false,
    compliance_expired boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_compliance_summary_status_check check (
        compliance_status in ('clear', 'expiring', 'expired', 'hold', 'blocked', 'missing')
    ),
    constraint asset_compliance_summary_count_check check (
        expired_items >= 0 and expiring_items >= 0
    )
);

create unique index if not exists asset_compliance_summary_company_asset_idx
    on asset_compliance_summaries (company_name, asset_id);

create index if not exists asset_compliance_summary_company_status_idx
    on asset_compliance_summaries (company_name, compliance_status);

create index if not exists asset_compliance_summary_company_due_idx
    on asset_compliance_summaries (company_name, compliance_due, compliance_expired);

create index if not exists asset_compliance_summary_company_registration_idx
    on asset_compliance_summaries (company_name, registration_expires_at)
    where registration_expires_at is not null;

create index if not exists asset_compliance_summary_company_inspection_idx
    on asset_compliance_summaries (company_name, annual_inspection_expires_at)
    where annual_inspection_expires_at is not null;

create index if not exists asset_compliance_summary_company_insurance_idx
    on asset_compliance_summaries (company_name, insurance_expires_at)
    where insurance_expires_at is not null;
