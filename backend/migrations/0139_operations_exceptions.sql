create table if not exists operations_exceptions (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    source_module text not null,
    source_route text not null,
    related_record_type text not null,
    related_record_id text not null,
    severity text not null,
    owner text not null,
    reason_code text not null,
    reason text not null,
    blocking_status text not null,
    status text not null default 'open',
    next_action text not null,
    due_time timestamptz,
    created_by uuid not null,
    updated_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists operations_exceptions_company_id_idx
    on operations_exceptions (company_name, id);

create index if not exists operations_exceptions_company_status_idx
    on operations_exceptions (company_name, status, severity, owner);

create table if not exists operations_exception_audit_events (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    exception_id uuid not null references operations_exceptions(id) on delete cascade,
    operation text not null,
    actor_id uuid not null,
    actor_email text not null,
    route text not null,
    correlation_id text,
    created_at timestamptz not null default now()
);

create index if not exists operations_exception_audit_events_company_exception_idx
    on operations_exception_audit_events (company_name, exception_id, created_at desc);
