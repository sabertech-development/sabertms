-- Asset post-trip inspection workflow
-- Adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

create table if not exists asset_post_trip_inspections (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    completed_load_assignment_id uuid null,
    driver_name text not null,
    driver_id text null,
    inspection_at timestamptz not null,
    odometer_miles bigint not null,
    checklist_items jsonb not null default '[]'::jsonb,
    defects jsonb not null default '[]'::jsonb,
    defect_count integer not null default 0,
    photo_document_ids text[] not null default array[]::text[],
    signature text not null,
    result text not null,
    maintenance_required boolean not null default false,
    maintenance_issue_id text null,
    maintenance_routed boolean not null default false,
    asset_hold_applied boolean not null default false,
    notes text null,
    created_by_user_id uuid null,
    created_by text null,
    updated_by_user_id uuid null,
    updated_by text null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_post_trip_result_chk check (result in ('completed', 'defects_reported', 'failed', 'routed')),
    constraint asset_post_trip_odometer_chk check (odometer_miles >= 0),
    constraint asset_post_trip_checklist_array_chk check (jsonb_typeof(checklist_items) = 'array' and jsonb_array_length(checklist_items) > 0),
    constraint asset_post_trip_defects_array_chk check (jsonb_typeof(defects) = 'array'),
    constraint asset_post_trip_maintenance_route_chk check (
        maintenance_routed = false
        or maintenance_issue_id is not null
    )
);

create index if not exists asset_post_trip_inspections_company_asset_time_idx
    on asset_post_trip_inspections (company_name, asset_id, inspection_at desc, created_at desc);

create index if not exists asset_post_trip_inspections_company_completed_assignment_idx
    on asset_post_trip_inspections (company_name, completed_load_assignment_id)
    where completed_load_assignment_id is not null;

create index if not exists asset_post_trip_inspections_company_maintenance_idx
    on asset_post_trip_inspections (company_name, maintenance_required, maintenance_routed, inspection_at desc);

create index if not exists asset_post_trip_inspections_asset_hold_idx
    on asset_post_trip_inspections (company_name, asset_id, asset_hold_applied)
    where asset_hold_applied = true;
