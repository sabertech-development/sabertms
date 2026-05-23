create table if not exists search_quality_events (
    id uuid primary key,
    user_id uuid references users(id) on delete set null,
    event_type text not null,
    scope text not null default 'all',
    provider text not null,
    details jsonb not null default '{}'::jsonb,
    duration_ms integer not null default 0,
    created_at timestamptz not null default now()
);

create index if not exists search_quality_events_type_created_idx
    on search_quality_events(event_type, created_at desc);
create index if not exists search_quality_events_provider_idx
    on search_quality_events(provider);
create index if not exists search_quality_events_user_id_idx
    on search_quality_events(user_id);
