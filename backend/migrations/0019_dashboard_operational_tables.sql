alter table dashboard_preferences add column if not exists company_name text;

create index if not exists dashboard_preferences_company_user_idx
    on dashboard_preferences(company_name, user_id);

create table if not exists dashboard_saved_layouts (
    id uuid primary key,
    user_id uuid not null references users(id) on delete cascade,
    company_name text not null,
    name text not null,
    description text,
    layout jsonb not null default '[]'::jsonb,
    columns jsonb not null default '[]'::jsonb,
    open_sections jsonb not null default '[]'::jsonb,
    density text,
    inspector_width_px integer,
    inspector_pinned boolean,
    inspector_collapsed boolean,
    is_default boolean not null default false,
    pinned boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists dashboard_saved_layouts_company_user_idx
    on dashboard_saved_layouts(company_name, user_id, updated_at desc);

create unique index if not exists dashboard_saved_layouts_unique_user_name_idx
    on dashboard_saved_layouts(user_id, lower(name));

create unique index if not exists dashboard_saved_layouts_default_user_idx
    on dashboard_saved_layouts(user_id)
    where is_default;

create table if not exists dashboard_audit_events (
    id uuid primary key,
    user_id uuid references users(id) on delete set null,
    company_name text not null,
    route text not null,
    operation text not null,
    result_type text,
    record_id text,
    source text,
    success boolean not null default true,
    changed_count integer not null default 0,
    result_count integer not null default 0,
    duration_ms integer not null default 0,
    correlation_id text,
    filters jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create index if not exists dashboard_audit_events_company_created_idx
    on dashboard_audit_events(company_name, created_at desc);

create index if not exists dashboard_audit_events_route_operation_idx
    on dashboard_audit_events(route, operation, created_at desc);

create index if not exists dashboard_audit_events_correlation_id_idx
    on dashboard_audit_events(correlation_id)
    where correlation_id is not null;

create table if not exists dashboard_health_snapshots (
    id uuid primary key,
    company_name text not null,
    provider text not null,
    state text not null,
    latency_ms integer,
    failure_reason text,
    checked_at timestamptz not null default now(),
    details jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create index if not exists dashboard_health_snapshots_company_provider_checked_idx
    on dashboard_health_snapshots(company_name, provider, checked_at desc);

create index if not exists dashboard_health_snapshots_state_idx
    on dashboard_health_snapshots(state, checked_at desc);
