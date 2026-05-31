create table if not exists tracking_outbox_events (
    event_id uuid primary key,
    company_name text not null,
    load_id uuid not null,
    event_type text not null,
    event_key text not null,
    payload jsonb not null,
    delivery_state text not null default 'pending',
    attempt_count integer not null default 0,
    last_attempt_at timestamptz,
    next_attempt_at timestamptz,
    dead_letter_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique(company_name, event_key),
    check (delivery_state in ('pending', 'delivered', 'retry', 'dead_letter'))
);

create index if not exists tracking_outbox_events_company_state_idx
    on tracking_outbox_events(company_name, delivery_state, next_attempt_at nulls first, created_at desc);

create index if not exists tracking_outbox_events_load_idx
    on tracking_outbox_events(company_name, load_id, created_at desc);
