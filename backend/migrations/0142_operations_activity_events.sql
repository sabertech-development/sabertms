create table if not exists operations_activity_events (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    module text not null,
    event_type text not null,
    actor_id uuid,
    actor_email text not null,
    route text not null,
    source_route text not null,
    record_type text not null,
    record_id text not null,
    title text not null,
    message text not null,
    correlation_id text,
    public_payload jsonb not null default '{}'::jsonb,
    restricted_payload jsonb not null default '{}'::jsonb,
    occurred_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    constraint operations_activity_events_record_type_chk check (
        record_type in (
            'load',
            'carrier',
            'task',
            'edi_tender',
            'tracking',
            'document',
            'invoice',
            'exception'
        )
    )
);

create index if not exists operations_activity_events_company_time_idx
    on operations_activity_events (company_name, occurred_at desc, id asc);

create index if not exists operations_activity_events_company_record_idx
    on operations_activity_events (company_name, record_type, record_id, occurred_at desc);

create index if not exists operations_activity_events_company_module_idx
    on operations_activity_events (company_name, module, occurred_at desc);
