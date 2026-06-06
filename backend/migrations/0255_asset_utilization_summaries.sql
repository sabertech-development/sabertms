-- Asset utilization summary backing GET /api/assets/:id/utilization.

create table if not exists asset_utilization_summaries (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    loads_completed bigint not null default 0,
    total_miles bigint not null default 0,
    loaded_miles bigint not null default 0,
    empty_miles bigint not null default 0,
    dwell_minutes bigint not null default 0,
    maintenance_downtime_minutes bigint not null default 0,
    utilization_percentage double precision not null default 0,
    last_active_at timestamptz,
    revenue_amount double precision,
    margin_amount double precision,
    operating_cost_amount double precision,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_utilization_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_utilization_counts_nonnegative check (
        loads_completed >= 0
        and total_miles >= 0
        and loaded_miles >= 0
        and empty_miles >= 0
        and dwell_minutes >= 0
        and maintenance_downtime_minutes >= 0
    ),
    constraint asset_utilization_percentage_range check (
        utilization_percentage >= 0 and utilization_percentage <= 100
    ),
    constraint asset_utilization_financials_finite check (
        (revenue_amount is null or revenue_amount >= 0)
        and (operating_cost_amount is null or operating_cost_amount >= 0)
    )
);

create unique index if not exists asset_utilization_company_asset_idx
    on asset_utilization_summaries(company_name, asset_id);

create index if not exists asset_utilization_company_activity_idx
    on asset_utilization_summaries(company_name, last_active_at desc, utilization_percentage desc);

create index if not exists asset_utilization_company_miles_idx
    on asset_utilization_summaries(company_name, total_miles desc, loads_completed desc);
