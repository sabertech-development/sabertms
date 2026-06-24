create table if not exists finance_rate_saved_views (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    user_id uuid not null,
    view_id text not null,
    label text not null,
    tab text not null default 'Active',
    filters jsonb not null default '{}'::jsonb,
    sort text,
    visible_columns jsonb not null default '[]'::jsonb,
    density text,
    selected_tab text,
    created_by_user_id uuid,
    updated_by_user_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint finance_rate_saved_views_company_user_view_unique unique (company_name, user_id, view_id),
    constraint finance_rate_saved_views_filter_shape check (jsonb_typeof(filters) = 'object'),
    constraint finance_rate_saved_views_columns_shape check (jsonb_typeof(visible_columns) = 'array')
);

create index if not exists finance_rate_saved_views_company_user_idx
    on finance_rate_saved_views (company_name, user_id, lower(label), view_id);
