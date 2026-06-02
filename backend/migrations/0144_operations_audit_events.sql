create table if not exists operations_audit_events (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    actor_id uuid not null,
    actor_email text not null,
    operation text not null,
    route text not null,
    record_type text not null,
    record_id text not null,
    old_values jsonb,
    new_values jsonb,
    reason text,
    correlation_id text,
    created_at timestamptz not null default now()
);

create index if not exists operations_audit_events_company_record_idx
    on operations_audit_events (company_name, record_type, record_id, created_at desc);

create index if not exists operations_audit_events_company_route_idx
    on operations_audit_events (company_name, route, created_at desc);

create index if not exists operations_audit_events_correlation_idx
    on operations_audit_events (correlation_id)
    where correlation_id is not null;
