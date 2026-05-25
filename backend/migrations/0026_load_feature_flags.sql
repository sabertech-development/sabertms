create table if not exists load_feature_flags (
    id uuid primary key,
    company_name text not null,
    flag_key text not null,
    enabled boolean not null default false,
    created_by uuid references users(id),
    updated_by uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique(company_name, flag_key)
);

create index if not exists load_feature_flags_company_updated_idx
    on load_feature_flags(company_name, updated_at desc);
