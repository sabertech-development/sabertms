alter table saved_search_views
    add column if not exists pinned boolean not null default false,
    add column if not exists is_default boolean not null default false;

create index if not exists saved_search_views_default_user_idx
    on saved_search_views(user_id)
    where is_default;
