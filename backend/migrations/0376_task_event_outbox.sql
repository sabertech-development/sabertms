create table if not exists task_event_outbox (
    event_id uuid primary key,
    company_name text not null,
    event_type text not null,
    schema_version text not null default 'tasks.v1',
    task_id uuid not null references tasks(id) on delete cascade,
    payload jsonb not null,
    route text not null,
    operation text not null,
    correlation_id text,
    idempotency_key text not null,
    delivery_status text not null default 'pending',
    attempt_count integer not null default 0,
    next_attempt_at timestamptz not null default now(),
    last_error_class text,
    last_attempted_at timestamptz,
    dead_letter_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_event_outbox_status_check
        check (delivery_status in ('pending', 'retry', 'delivered', 'dead_letter')),
    constraint task_event_outbox_attempt_count_check
        check (attempt_count >= 0)
);

create unique index if not exists task_event_outbox_company_idempotency_unique
    on task_event_outbox(company_name, event_type, task_id, idempotency_key);

create index if not exists task_event_outbox_company_status_next_attempt_idx
    on task_event_outbox(company_name, delivery_status, next_attempt_at);

create index if not exists task_event_outbox_company_task_created_idx
    on task_event_outbox(company_name, task_id, created_at desc);
