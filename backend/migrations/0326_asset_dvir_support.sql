create table if not exists asset_dvir_reports (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null,
    dvir_type text not null,
    driver_name text not null,
    driver_id text,
    inspection_at timestamptz not null,
    odometer_miles bigint,
    defects jsonb not null default '[]'::jsonb,
    critical_defect_count integer not null default 0,
    driver_signature text not null,
    mechanic_review_status text not null default 'pending',
    mechanic_name text,
    mechanic_reviewed_at timestamptz,
    repair_certification text,
    certified_by text,
    certified_at timestamptz,
    release_status text not null default 'clear',
    released_by text,
    released_at timestamptz,
    asset_hold_applied boolean not null default false,
    notes text,
    created_by_user_id uuid,
    created_by text,
    updated_by_user_id uuid,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_dvir_reports_type_chk check (dvir_type in ('pre_trip', 'post_trip')),
    constraint asset_dvir_reports_odometer_chk check (odometer_miles is null or odometer_miles >= 0),
    constraint asset_dvir_reports_defects_chk check (jsonb_typeof(defects) = 'array'),
    constraint asset_dvir_reports_critical_count_chk check (critical_defect_count >= 0),
    constraint asset_dvir_reports_driver_signature_chk check (length(trim(driver_signature)) > 0),
    constraint asset_dvir_reports_mechanic_status_chk check (
        mechanic_review_status in ('pending', 'in_review', 'approved', 'rejected')
    ),
    constraint asset_dvir_reports_release_status_chk check (
        release_status in ('clear', 'hold', 'certified', 'released')
    ),
    constraint asset_dvir_reports_hold_chk check (
        critical_defect_count = 0 or release_status <> 'released'
    ),
    constraint asset_dvir_reports_release_certification_chk check (
        release_status <> 'released'
        or (
            mechanic_review_status = 'approved'
            and repair_certification is not null
            and certified_by is not null
            and certified_at is not null
        )
    ),
    constraint asset_dvir_reports_asset_fk foreign key (asset_id)
        references assets (id) on delete cascade
);

create index if not exists asset_dvir_reports_company_asset_time_idx
    on asset_dvir_reports (company_name, asset_id, inspection_at desc);

create index if not exists asset_dvir_reports_company_status_idx
    on asset_dvir_reports (company_name, release_status, critical_defect_count);

create index if not exists asset_dvir_reports_company_driver_idx
    on asset_dvir_reports (company_name, lower(driver_name), inspection_at desc);

create index if not exists asset_dvir_reports_defects_gin
    on asset_dvir_reports using gin (defects);
