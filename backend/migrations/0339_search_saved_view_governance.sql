alter table saved_search_views
    add column if not exists modified_by_label text,
    add column if not exists modified_at timestamptz,
    add column if not exists default_source text not null default 'user',
    add column if not exists change_reason text;

alter table saved_search_views
    add constraint saved_search_views_default_source_check
    check (default_source in ('user', 'system')) not valid;

update saved_search_views
set modified_by_label = coalesce(modified_by_label, owner_label),
    modified_at = coalesce(modified_at, updated_at),
    change_reason = coalesce(change_reason, 'Initial saved view')
where modified_by_label is null
   or modified_at is null
   or change_reason is null;

create index if not exists saved_search_views_governance_idx
    on saved_search_views(company_name, view_scope, default_source, modified_at desc);
