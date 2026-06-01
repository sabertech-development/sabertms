create table if not exists operations_exception_reassignment_events (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    exception_id uuid not null references operations_exceptions(id) on delete cascade,
    previous_owner text not null,
    new_owner text not null,
    actor_id uuid not null,
    actor_email text not null,
    reason text not null,
    source_route text not null,
    correlation_id text,
    created_at timestamptz not null default now()
);

create index if not exists operations_exception_reassignment_events_company_exception_idx
    on operations_exception_reassignment_events (company_name, exception_id, created_at desc);
