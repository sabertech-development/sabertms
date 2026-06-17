-- LTL saved views for mounted Batch 12 route-backed filters.
-- Rollback: export company-scoped LTL saved view rows and matching ltl_order_audit_events before dropping this additive table.
-- Risk: additive storage only; no LTL order, load board, Operations, or STLoads rows are rewritten.

create table if not exists ltl_order_saved_views (
    id uuid primary key,
    company_name text not null,
    user_id uuid,
    owner_key text not null,
    view_id text not null,
    role text not null default 'operator',
    label text not null,
    scope text not null,
    filters jsonb not null default '{}'::jsonb,
    sort text not null default 'updated_desc',
    columns jsonb not null default '[]'::jsonb,
    tab text not null default 'orders',
    created_by uuid not null,
    updated_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_saved_views_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_saved_views_view_id_not_blank check (length(trim(view_id)) > 0),
    constraint ltl_saved_views_label_not_blank check (length(trim(label)) > 0),
    constraint ltl_saved_views_scope_check check (scope in ('user', 'company')),
    constraint ltl_saved_views_owner_key_check check (
        (scope = 'user' and user_id is not null and owner_key = user_id::text)
        or (scope = 'company' and user_id is null and owner_key = 'company')
    ),
    constraint ltl_saved_views_unique_key unique (company_name, owner_key, view_id)
);

create unique index if not exists ltl_saved_views_user_unique_idx
    on ltl_order_saved_views (company_name, user_id, view_id)
    where user_id is not null;

create unique index if not exists ltl_saved_views_company_unique_idx
    on ltl_order_saved_views (company_name, view_id)
    where user_id is null;

create index if not exists ltl_saved_views_company_role_idx
    on ltl_order_saved_views (company_name, role, scope, updated_at desc);
