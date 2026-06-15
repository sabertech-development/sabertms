create table if not exists task_saved_views (
    id uuid primary key,
    company_name text not null,
    user_id uuid,
    owner_key text not null,
    view_id text not null,
    role text not null,
    label text not null,
    scope text not null,
    default_view_id text,
    filters jsonb not null default '{}'::jsonb,
    sort text not null default 'updated_desc',
    queue text not null default 'all',
    columns jsonb not null default '[]'::jsonb,
    density text not null default 'dense',
    visible_modules jsonb not null default '[]'::jsonb,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_saved_views_scope_check check (scope in ('user', 'company')),
    constraint task_saved_views_role_check check (role in ('dispatcher', 'supervisor', 'billing', 'tracking', 'manager', 'personal')),
    constraint task_saved_views_density_check check (density in ('compact', 'comfortable', 'dense')),
    constraint task_saved_views_owner_key_check check (
        (scope = 'user' and user_id is not null and owner_key = user_id::text)
        or (scope = 'company' and user_id is null and owner_key = 'company')
    ),
    constraint task_saved_views_unique_key unique (company_name, owner_key, view_id)
);

create unique index if not exists task_saved_views_user_unique_idx
    on task_saved_views (company_name, user_id, view_id)
    where user_id is not null;

create unique index if not exists task_saved_views_company_unique_idx
    on task_saved_views (company_name, view_id)
    where user_id is null;

create index if not exists task_saved_views_company_role_idx
    on task_saved_views (company_name, role, scope, updated_at desc);
