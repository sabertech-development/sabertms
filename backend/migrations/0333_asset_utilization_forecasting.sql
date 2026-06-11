-- Asset utilization forecasting.
-- Preserves tenant-scoped forecast inputs for current load, planned load,
-- maintenance schedule, reservations, and compliance expirations.

create table if not exists asset_utilization_forecasts (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    current_load_id text,
    current_load_completion_at timestamptz,
    planned_load_id text,
    planned_load_start_at timestamptz,
    maintenance_due_at timestamptz,
    reservation_until timestamptz,
    compliance_expires_at timestamptz,
    forecasted_available_at timestamptz,
    forecast_status text not null default 'available',
    forecast_blockers text[] not null default '{}',
    source_snapshot jsonb not null default '{}'::jsonb,
    calculated_at timestamptz not null default now(),
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_utilization_forecasts_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_utilization_forecasts_status_check
        check (forecast_status in (
            'available',
            'blocked',
            'reserved',
            'maintenance_due',
            'compliance_expiring',
            'planned_load',
            'current_load'
        )),
    constraint asset_utilization_forecasts_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_utilization_forecasts_company_asset_idx
    on asset_utilization_forecasts (company_name, asset_id);

create index if not exists asset_utilization_forecasts_company_status_available_idx
    on asset_utilization_forecasts (company_name, forecast_status, forecasted_available_at);
