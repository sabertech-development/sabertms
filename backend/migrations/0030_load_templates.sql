create table if not exists load_templates (
    id uuid primary key,
    company_name text not null,
    name text not null,
    customer text not null,
    origin text not null,
    destination text not null,
    equipment text,
    reference_patterns text[] not null default array[]::text[],
    stop_patterns text[] not null default array[]::text[],
    notes text,
    created_by uuid references users(id) on delete set null,
    updated_by uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists load_template_recurrences (
    id uuid primary key,
    template_id uuid not null references load_templates(id) on delete cascade,
    company_name text not null,
    frequency text not null,
    start_at timestamptz not null,
    end_at timestamptz,
    enabled boolean not null default true,
    created_by uuid references users(id) on delete set null,
    updated_by uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists load_templates_company_name_idx
    on load_templates (company_name, lower(name), updated_at desc);

create index if not exists load_template_recurrences_company_due_idx
    on load_template_recurrences (company_name, enabled, start_at);
