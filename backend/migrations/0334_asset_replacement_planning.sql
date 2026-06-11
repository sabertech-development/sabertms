-- Asset replacement planning.
-- Preserves tenant-scoped replacement recommendation evidence and task linkage.

create table if not exists asset_replacement_plans (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    age_months integer not null default 0,
    mileage integer not null default 0,
    maintenance_cost_amount numeric(12, 2),
    downtime_days integer not null default 0,
    utilization_percentage numeric(5, 2),
    lease_expires_at timestamptz,
    replacement_recommendation text not null default 'monitor',
    replacement_budget_amount numeric(12, 2),
    recommended_replacement_date date,
    planning_task_id text,
    recommendation_reason text not null,
    notes text,
    currency text not null default 'USD',
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_replacement_plans_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_replacement_plans_age_non_negative
        check (age_months >= 0),
    constraint asset_replacement_plans_mileage_non_negative
        check (mileage >= 0),
    constraint asset_replacement_plans_downtime_non_negative
        check (downtime_days >= 0),
    constraint asset_replacement_plans_utilization_range
        check (utilization_percentage is null or (utilization_percentage >= 0 and utilization_percentage <= 100)),
    constraint asset_replacement_plans_recommendation_check
        check (replacement_recommendation in ('monitor', 'plan_replacement', 'replace_now', 'retire', 'lease_return')),
    constraint asset_replacement_plans_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_replacement_plans_company_asset_idx
    on asset_replacement_plans (company_name, asset_id);

create index if not exists asset_replacement_plans_company_recommendation_idx
    on asset_replacement_plans (company_name, replacement_recommendation, recommended_replacement_date);
