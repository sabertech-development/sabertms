-- Asset downtime reason codes.
-- Preserves standard downtime reason, unavailable-state validation, reporting, and ownership evidence.

create table if not exists asset_downtime_reason_codes (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    downtime_reason text not null,
    unavailable_state boolean not null default false,
    reason_required boolean not null default false,
    reportable boolean not null default true,
    owner text not null,
    notes text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_downtime_reason_codes_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_downtime_reason_codes_reason_valid
        check (downtime_reason in ('maintenance', 'compliance', 'accident', 'damage', 'telematics', 'dispatch_hold', 'yard_hold', 'unknown')),
    constraint asset_downtime_reason_codes_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_downtime_reason_codes_required_when_unavailable
        check (not (unavailable_state and reason_required) or downtime_reason <> 'unknown'),
    constraint asset_downtime_reason_codes_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_downtime_reason_codes_company_asset_idx
    on asset_downtime_reason_codes (company_name, asset_id);

create index if not exists asset_downtime_reason_codes_company_reason_idx
    on asset_downtime_reason_codes (company_name, downtime_reason, unavailable_state, reportable);
