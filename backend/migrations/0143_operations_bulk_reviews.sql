create table if not exists operations_bulk_review_audit_events (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    actor_id uuid not null,
    actor_email text not null,
    action text not null,
    route text not null,
    reason text,
    idempotency_key text not null,
    confirmed boolean not null default false,
    affected_count integer not null,
    skipped_count integer not null,
    blocked_count integer not null,
    per_record_results jsonb not null,
    correlation_id text,
    created_at timestamptz not null default now()
);

create unique index if not exists operations_bulk_review_audit_events_company_key_idx
    on operations_bulk_review_audit_events (company_name, idempotency_key);

create index if not exists operations_bulk_review_audit_events_company_action_idx
    on operations_bulk_review_audit_events (company_name, action, created_at desc);
