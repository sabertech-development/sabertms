alter table saved_search_views
    add column if not exists last_used_at timestamptz;

create index if not exists saved_search_views_user_last_used_idx
    on saved_search_views(user_id, last_used_at desc);

create unique index if not exists saved_search_views_unique_user_lower_name_idx
    on saved_search_views(user_id, lower(name));
