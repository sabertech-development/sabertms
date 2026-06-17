create table if not exists asset_shop_appointments (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    maintenance_issue_id uuid references asset_maintenance_issues(id) on delete set null,
    appointment_at timestamptz not null,
    vendor text not null,
    location text not null,
    status text not null default 'scheduled',
    owner text not null,
    required_work text not null,
    availability_status text not null default 'unavailable',
    availability_blocked boolean not null default false,
    conflict boolean not null default false,
    conflict_reason text,
    notes text,
    created_by text,
    created_at timestamptz not null default now(),
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_shop_appointments_status_check
        check (status in ('scheduled', 'confirmed', 'in_shop', 'completed', 'cancelled', 'missed', 'rescheduled')),
    constraint asset_shop_appointments_vendor_required
        check (length(btrim(vendor)) > 0),
    constraint asset_shop_appointments_location_required
        check (length(btrim(location)) > 0),
    constraint asset_shop_appointments_owner_required
        check (length(btrim(owner)) > 0),
    constraint asset_shop_appointments_required_work_required
        check (length(btrim(required_work)) > 0)
);

create index if not exists asset_shop_appointments_company_asset_time_idx
    on asset_shop_appointments (company_name, asset_id, appointment_at);

create index if not exists asset_shop_appointments_company_status_idx
    on asset_shop_appointments (company_name, status, appointment_at);

create index if not exists asset_shop_appointments_company_owner_idx
    on asset_shop_appointments (company_name, owner, appointment_at);

create index if not exists asset_shop_appointments_company_issue_idx
    on asset_shop_appointments (company_name, maintenance_issue_id)
    where maintenance_issue_id is not null;

create index if not exists asset_shop_appointments_company_conflict_idx
    on asset_shop_appointments (company_name, asset_id, conflict, appointment_at)
    where conflict = true;

create index if not exists asset_shop_appointments_company_active_window_idx
    on asset_shop_appointments (company_name, asset_id, appointment_at)
    where status not in ('completed', 'cancelled', 'missed');
