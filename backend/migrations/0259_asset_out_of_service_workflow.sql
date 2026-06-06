-- Asset out-of-service workflow backing GET/PUT /api/assets/:id/out-of-service.

create table if not exists asset_out_of_service_records (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    active boolean not null default true,
    blocker_type text not null,
    reason text not null,
    owner text not null,
    expected_return timestamptz,
    released_at timestamptz,
    release_reason text,
    notes text,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_out_of_service_records_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_out_of_service_records_blocker_type_check check (
        blocker_type in (
            'maintenance', 'mechanical', 'inspection', 'safety', 'compliance',
            'accident', 'damage', 'driver_report', 'manual', 'other'
        )
    ),
    constraint asset_out_of_service_records_reason_check check (length(trim(reason)) > 0 and length(reason) <= 500),
    constraint asset_out_of_service_records_owner_check check (length(trim(owner)) > 0 and length(owner) <= 160),
    constraint asset_out_of_service_records_release_reason_check check (
        active or length(trim(coalesce(release_reason, ''))) > 0
    ),
    constraint asset_out_of_service_records_notes_check check (notes is null or length(notes) <= 1000)
);

create unique index if not exists asset_out_of_service_records_active_uidx
    on asset_out_of_service_records(company_name, asset_id)
    where active;

create index if not exists asset_out_of_service_records_company_asset_idx
    on asset_out_of_service_records(company_name, asset_id, active, created_at desc);

create index if not exists asset_out_of_service_records_company_owner_idx
    on asset_out_of_service_records(company_name, owner, active, expected_return);

create index if not exists asset_out_of_service_records_company_blocker_idx
    on asset_out_of_service_records(company_name, blocker_type, active, created_at desc);
