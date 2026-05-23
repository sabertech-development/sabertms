create table if not exists saved_search_views (
    id uuid primary key,
    user_id uuid not null references users(id) on delete cascade,
    name text not null,
    query text not null default '',
    scope text not null default 'all',
    filters jsonb not null default '{}'::jsonb,
    sort text not null default 'updated_desc',
    pinned boolean not null default false,
    is_default boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint saved_search_views_name_not_blank check (length(trim(name)) > 0),
    constraint saved_search_views_unique_user_name unique (user_id, name)
);

create index if not exists saved_search_views_user_id_idx on saved_search_views(user_id);
create index if not exists saved_search_views_user_name_idx on saved_search_views(user_id, lower(name));
create index if not exists saved_search_views_updated_at_idx on saved_search_views(updated_at);
create index if not exists saved_search_views_default_user_idx on saved_search_views(user_id) where is_default;
