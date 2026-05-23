create table if not exists search_audit_log (
    id uuid primary key,
    user_id uuid references users(id) on delete set null,
    query text not null default '',
    scope text not null default 'all',
    filters jsonb not null default '{}'::jsonb,
    result_count integer not null default 0,
    duration_ms integer not null default 0,
    created_at timestamptz not null default now()
);

create index if not exists search_audit_log_user_id_idx on search_audit_log(user_id);
create index if not exists search_audit_log_created_at_idx on search_audit_log(created_at desc);
create index if not exists search_audit_log_scope_idx on search_audit_log(scope);
