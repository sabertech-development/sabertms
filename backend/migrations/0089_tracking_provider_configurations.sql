create table if not exists tracking_provider_configurations (
    provider_id uuid primary key default gen_random_uuid(),
    company_name text not null,
    provider_key text not null,
    provider_type text not null,
    display_name text not null,
    status text not null default 'disabled',
    secret_ref text not null,
    webhook_secret_ref text,
    account_ref text,
    config jsonb not null default '{}'::jsonb,
    health_status text not null default 'unknown',
    last_success_at timestamptz,
    last_failure_at timestamptz,
    failure_reason text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique(company_name, provider_key),
    check (provider_type in ('gps', 'eld', 'telematics', 'carrier_portal', 'visibility', 'weather', 'traffic', 'road_closure')),
    check (status in ('active', 'disabled', 'testing', 'failed')),
    check (health_status in ('healthy', 'degraded', 'failed', 'disabled', 'unknown')),
    check (secret_ref !~* '(token|password|secret|apikey|api_key)='),
    check (webhook_secret_ref is null or webhook_secret_ref !~* '(token|password|secret|apikey|api_key)=')
);

create index if not exists tracking_provider_configurations_company_type_idx
    on tracking_provider_configurations(company_name, provider_type, status, updated_at desc);

create index if not exists tracking_provider_configurations_company_health_idx
    on tracking_provider_configurations(company_name, health_status, updated_at desc);
