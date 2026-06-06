-- Asset retirement workflow backing GET/PUT /api/assets/:id/retirement.
-- Rollback: export active retirement reasons, retired dates, owners, previous status evidence, preserved history links, assignment-blocking state, and audit evidence before dropping asset_retirement_records.

create table if not exists asset_retirement_records (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    active boolean not null default true,
    reason text not null,
    owner text not null,
    retired_date date not null,
    previous_status text,
    previous_status_reason text,
    notes text,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_retirement_records_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_retirement_records_reason_check check (length(trim(reason)) > 0 and length(reason) <= 500),
    constraint asset_retirement_records_owner_check check (length(trim(owner)) > 0 and length(owner) <= 160),
    constraint asset_retirement_records_previous_status_check check (
        previous_status is null
        or previous_status in ('available', 'assigned', 'in_service', 'out_of_service', 'maintenance', 'retired', 'compliance_hold')
    ),
    constraint asset_retirement_records_notes_check check (notes is null or length(notes) <= 1000)
);

create unique index if not exists asset_retirement_records_active_uidx
    on asset_retirement_records(company_name, asset_id)
    where active;

create index if not exists asset_retirement_records_company_asset_idx
    on asset_retirement_records(company_name, asset_id, active, retired_date desc, created_at desc);

create index if not exists asset_retirement_records_company_owner_idx
    on asset_retirement_records(company_name, owner, active, retired_date desc);

create index if not exists asset_retirement_records_company_date_idx
    on asset_retirement_records(company_name, retired_date desc, active, created_at desc);
