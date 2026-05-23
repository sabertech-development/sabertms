create table if not exists loads (
    id uuid primary key,
    load_number text not null unique,
    status text not null,
    customer_id uuid,
    origin_location_id uuid,
    destination_location_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists load_events (
    id uuid primary key,
    load_id uuid not null references loads(id) on delete cascade,
    event_type text not null,
    actor_user_id uuid references users(id),
    event_data jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create index if not exists loads_status_idx on loads(status);
create index if not exists load_events_load_id_idx on load_events(load_id);
