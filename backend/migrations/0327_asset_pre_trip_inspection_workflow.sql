-- Asset pre-trip inspection workflow
-- Adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

create table if not exists asset_pre_trip_inspections (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    load_assignment_id uuid null,
    driver_name text not null,
    driver_id text null,
    inspection_at timestamptz not null,
    odometer_miles bigint null,
    checklist_items jsonb not null default '[]'::jsonb,
    defects jsonb not null default '[]'::jsonb,
    defect_count integer not null default 0,
    photo_document_ids text[] not null default array[]::text[],
    signature text not null,
    result text not null,
    dispatch_blocked boolean not null default false,
    maintenance_hold_applied boolean not null default false,
    notes text null,
    created_by_user_id uuid null,
    created_by text null,
    updated_by_user_id uuid null,
    updated_by text null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_pre_trip_result_chk check (result in ('passed', 'failed', 'blocked', 'completed')),
    constraint asset_pre_trip_odometer_chk check (odometer_miles is null or odometer_miles >= 0),
    constraint asset_pre_trip_checklist_array_chk check (jsonb_typeof(checklist_items) = 'array' and jsonb_array_length(checklist_items) > 0),
    constraint asset_pre_trip_defects_array_chk check (jsonb_typeof(defects) = 'array'),
    constraint asset_pre_trip_dispatch_block_chk check (
        result not in ('failed', 'blocked')
        or dispatch_blocked = true
    )
);

create index if not exists asset_pre_trip_inspections_company_asset_time_idx
    on asset_pre_trip_inspections (company_name, asset_id, inspection_at desc, created_at desc);

create index if not exists asset_pre_trip_inspections_company_load_assignment_idx
    on asset_pre_trip_inspections (company_name, load_assignment_id)
    where load_assignment_id is not null;

create index if not exists asset_pre_trip_inspections_company_dispatch_idx
    on asset_pre_trip_inspections (company_name, result, dispatch_blocked, inspection_at desc);

create index if not exists asset_pre_trip_inspections_asset_dispatch_idx
    on asset_pre_trip_inspections (company_name, asset_id, dispatch_blocked)
    where dispatch_blocked = true;
