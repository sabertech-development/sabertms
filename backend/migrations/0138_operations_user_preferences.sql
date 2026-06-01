create table if not exists operations_user_preferences (
    company_name text not null,
    user_id uuid not null,
    preferences jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, user_id),
    unique (company_name, user_id)
);

create index if not exists operations_user_preferences_company_user_idx
    on operations_user_preferences (company_name, user_id);
