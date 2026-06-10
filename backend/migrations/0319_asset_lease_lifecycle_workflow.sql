create table if not exists asset_lease_lifecycle_states (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    lease_start date not null,
    lease_end date not null,
    lessor text not null,
    return_requirements text not null,
    mileage_limit integer,
    hour_limit integer,
    buyout_option boolean not null default false,
    buyout_amount double precision,
    renewal_state text not null default 'not_started',
    return_state text not null default 'not_started',
    renewal_task_id text,
    return_task_id text,
    lifecycle_status text not null default 'active',
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_lease_lifecycle_company_asset_unique unique (company_name, asset_id),
    constraint asset_lease_lifecycle_lessor_not_blank check (length(trim(lessor)) > 0),
    constraint asset_lease_lifecycle_return_requirements_not_blank check (length(trim(return_requirements)) > 0),
    constraint asset_lease_lifecycle_end_after_start check (lease_end >= lease_start),
    constraint asset_lease_lifecycle_mileage_non_negative check (mileage_limit is null or mileage_limit >= 0),
    constraint asset_lease_lifecycle_hours_non_negative check (hour_limit is null or hour_limit >= 0),
    constraint asset_lease_lifecycle_buyout_non_negative check (buyout_amount is null or buyout_amount >= 0),
    constraint asset_lease_lifecycle_renewal_state_check check (renewal_state in ('not_started', 'review', 'renewing', 'renewed', 'declined')),
    constraint asset_lease_lifecycle_return_state_check check (return_state in ('not_started', 'scheduled', 'in_progress', 'returned', 'cancelled')),
    constraint asset_lease_lifecycle_status_check check (lifecycle_status in ('active', 'expiring', 'expired', 'renewed', 'returned')),
    constraint asset_lease_lifecycle_renewal_task_check check (renewal_state not in ('review', 'renewing') or renewal_task_id is not null),
    constraint asset_lease_lifecycle_return_task_check check (return_state not in ('scheduled', 'in_progress') or return_task_id is not null)
);

create index if not exists asset_lease_lifecycle_company_end_idx
    on asset_lease_lifecycle_states (company_name, lease_end);

create index if not exists asset_lease_lifecycle_company_status_idx
    on asset_lease_lifecycle_states (company_name, lifecycle_status);

create index if not exists asset_lease_lifecycle_company_tasks_idx
    on asset_lease_lifecycle_states (company_name, renewal_task_id, return_task_id);
