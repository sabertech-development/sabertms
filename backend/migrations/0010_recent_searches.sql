create table if not exists recent_searches (
    id uuid primary key,
    user_id uuid not null references users(id) on delete cascade,
    query text not null default '',
    scope text not null default 'all',
    filters jsonb not null default '{}'::jsonb,
    sort text not null default 'updated_desc',
    search_key text not null,
    last_used_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    constraint recent_searches_unique_user_query unique (user_id, search_key)
);

create index if not exists recent_searches_user_id_idx on recent_searches(user_id);
create index if not exists recent_searches_user_last_used_idx on recent_searches(user_id, last_used_at desc);
