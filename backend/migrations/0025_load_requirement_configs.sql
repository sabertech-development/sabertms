create table if not exists load_requirement_configs (
    id uuid primary key,
    company_name text not null unique,
    required_documents jsonb not null default '["bol", "pod", "rate_confirmation"]'::jsonb,
    reason_codes jsonb not null default '[]'::jsonb,
    status_labels jsonb not null default '[]'::jsonb,
    action_rules jsonb not null default '[]'::jsonb,
    created_by uuid references users(id),
    updated_by uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists load_requirement_configs_company_updated_idx
    on load_requirement_configs(company_name, updated_at desc);
