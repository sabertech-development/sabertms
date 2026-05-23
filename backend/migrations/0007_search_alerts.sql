create table if not exists search_alerts (
    id uuid primary key,
    user_id uuid not null references users(id) on delete cascade,
    name text not null,
    query text not null default '',
    scope text not null default 'all',
    filters jsonb not null default '{}'::jsonb,
    enabled boolean not null default true,
    last_checked_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint search_alerts_name_not_blank check (length(trim(name)) > 0),
    constraint search_alerts_unique_user_name unique (user_id, name)
);

create index if not exists search_alerts_user_id_idx on search_alerts(user_id);
create index if not exists search_alerts_user_name_idx on search_alerts(user_id, lower(name));
create index if not exists search_alerts_enabled_idx on search_alerts(user_id, enabled);
create index if not exists search_alerts_last_checked_at_idx on search_alerts(last_checked_at);
