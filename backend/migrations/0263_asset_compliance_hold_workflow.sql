-- Asset compliance hold workflow backing GET/PUT /api/assets/:id/compliance-hold.
-- Rollback: export active compliance hold sources, reasons, owners, expected releases, releases, and audit evidence before dropping asset_compliance_hold_records.

create table if not exists asset_compliance_hold_records (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    active boolean not null default true,
    source_type text not null,
    source_record_id uuid,
    reason text not null,
    owner text not null,
    expected_release timestamptz,
    released_at timestamptz,
    release_reason text,
    notes text,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_compliance_hold_records_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_compliance_hold_records_source_type_check check (
        source_type in ('manual', 'registration_expired', 'inspection_expired', 'insurance_expired', 'permit_expired')
    ),
    constraint asset_compliance_hold_records_reason_check check (length(trim(reason)) > 0 and length(reason) <= 500),
    constraint asset_compliance_hold_records_owner_check check (length(trim(owner)) > 0 and length(owner) <= 160),
    constraint asset_compliance_hold_records_release_reason_check check (
        active or length(trim(coalesce(release_reason, ''))) > 0
    ),
    constraint asset_compliance_hold_records_notes_check check (notes is null or length(notes) <= 1000)
);

create index if not exists asset_compliance_hold_records_active_idx
    on asset_compliance_hold_records(company_name, asset_id, source_type, created_at desc)
    where active;

create index if not exists asset_compliance_hold_records_company_asset_idx
    on asset_compliance_hold_records(company_name, asset_id, active, created_at desc);

create index if not exists asset_compliance_hold_records_company_source_idx
    on asset_compliance_hold_records(company_name, source_type, active, created_at desc);

create unique index if not exists asset_compliance_hold_records_source_active_uidx
    on asset_compliance_hold_records(company_name, asset_id, source_type, source_record_id)
    where active and source_record_id is not null;

create unique index if not exists asset_compliance_hold_records_source_null_active_uidx
    on asset_compliance_hold_records(company_name, asset_id, source_type)
    where active and source_record_id is null;
