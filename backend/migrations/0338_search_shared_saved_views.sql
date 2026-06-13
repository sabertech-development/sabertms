alter table saved_search_views
    add column if not exists view_scope text not null default 'personal',
    add column if not exists team_key text,
    add column if not exists owner_label text;

alter table saved_search_views
    add constraint saved_search_views_view_scope_check
    check (view_scope in ('personal', 'team', 'company')) not valid;

create index if not exists saved_search_views_company_scope_idx
    on saved_search_views(company_name, view_scope, team_key, is_default desc, pinned desc, last_used_at desc);

create unique index if not exists saved_search_views_company_shared_name_idx
    on saved_search_views(company_name, view_scope, coalesce(team_key, ''), lower(name))
    where view_scope in ('team', 'company');

create index if not exists saved_search_views_owner_idx
    on saved_search_views(user_id, view_scope, updated_at desc);
