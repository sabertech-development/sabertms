create table if not exists customer_notes (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    author_user_id uuid not null references users(id),
    author_email text not null,
    note_type text not null default 'internal',
    visibility text not null default 'internal',
    body text not null,
    sensitive boolean not null default false,
    task_id uuid references tasks(id) on delete set null,
    load_id uuid references loads(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_notes_type_ck
        check (note_type in ('internal', 'customer_update', 'billing', 'service', 'risk')),
    constraint customer_notes_visibility_ck
        check (visibility in ('internal', 'customer_facing')),
    constraint customer_notes_body_nonempty_ck
        check (length(trim(body)) > 0)
);

create index if not exists customer_notes_company_customer_idx
    on customer_notes (company_name, customer_id, updated_at desc, id);

create index if not exists customer_notes_company_visibility_idx
    on customer_notes (company_name, visibility, sensitive, updated_at desc);

create index if not exists customer_notes_task_idx
    on customer_notes (company_name, task_id)
    where task_id is not null;

create index if not exists customer_notes_load_idx
    on customer_notes (company_name, load_id)
    where load_id is not null;
