create table if not exists dashboard_manager_notes (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null check (source_record_kind in ('load', 'task', 'exception')),
    source_record_id uuid not null,
    body text not null,
    author_user_id uuid not null references users(id),
    author_email text not null,
    visibility text not null default 'internal' check (visibility = 'internal'),
    redacted boolean not null default false,
    redaction_reason text,
    edited_by_user_id uuid references users(id),
    redacted_by_user_id uuid references users(id),
    audit_reference text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists dashboard_manager_notes_record_idx
    on dashboard_manager_notes (company_name, source_record_kind, source_record_id, updated_at desc);

create index if not exists dashboard_manager_notes_author_idx
    on dashboard_manager_notes (company_name, author_user_id, created_at desc);
