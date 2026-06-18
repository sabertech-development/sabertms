create table if not exists starter_tms_observability_events (
    id uuid primary key,
    user_id uuid,
    company_name text,
    event_name text not null,
    operation text not null,
    severity text not null default 'info',
    failure_category text,
    correlation_id text,
    idempotency_key text,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create index if not exists starter_tms_observability_company_created_idx
    on starter_tms_observability_events (company_name, created_at desc);

create index if not exists starter_tms_observability_event_idx
    on starter_tms_observability_events (company_name, event_name, severity, created_at desc);

create index if not exists starter_tms_observability_failure_idx
    on starter_tms_observability_events (company_name, failure_category, created_at desc)
    where failure_category is not null;

create index if not exists starter_tms_observability_correlation_idx
    on starter_tms_observability_events (correlation_id)
    where correlation_id is not null;

create index if not exists starter_tms_observability_idempotency_idx
    on starter_tms_observability_events (idempotency_key)
    where idempotency_key is not null;
