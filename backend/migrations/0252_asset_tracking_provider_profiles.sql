-- Asset tracking provider profile backing GET/PUT /api/assets/:id/tracking-provider.

create table if not exists asset_tracking_provider_profiles (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    provider_key text not null,
    provider_type text not null,
    provider_status text not null default 'testing',
    device_id text,
    provider_account_ref text,
    provider_secret_ref text,
    last_sync_at timestamptz,
    signal_health text not null default 'unknown',
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_tracking_provider_type_check check (
        provider_type in ('gps', 'eld', 'telematics', 'carrier_portal', 'visibility')
    ),
    constraint asset_tracking_provider_status_check check (
        provider_status in ('active', 'disabled', 'testing', 'failed')
    ),
    constraint asset_tracking_signal_health_check check (
        signal_health in ('healthy', 'degraded', 'failed', 'offline', 'stale', 'unknown')
    ),
    constraint asset_tracking_provider_secret_ref_check check (
        provider_secret_ref is null
        or (
            provider_secret_ref !~* '(token|password|secret|apikey|api_key)='
            and provider_secret_ref !~* '^[A-Za-z0-9+/=_-]{24,}$'
        )
    )
);

create unique index if not exists asset_tracking_provider_profiles_company_asset_idx
    on asset_tracking_provider_profiles(company_name, asset_id);

create index if not exists asset_tracking_provider_profiles_company_provider_idx
    on asset_tracking_provider_profiles(company_name, provider_key, provider_status, updated_at desc);

create index if not exists asset_tracking_provider_profiles_company_signal_idx
    on asset_tracking_provider_profiles(company_name, signal_health, last_sync_at desc)
    where provider_status = 'active';
