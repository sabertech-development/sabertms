create table if not exists document_notes (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    note_text text not null,
    redacted_note_text text not null,
    visibility text not null,
    external_visible boolean not null default false,
    created_by_user_id uuid references users(id) on delete set null,
    created_by_email text not null,
    updated_by_user_id uuid references users(id) on delete set null,
    updated_by_email text,
    deleted_by_user_id uuid references users(id) on delete set null,
    deleted_by_email text,
    delete_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    deleted_at timestamptz,
    constraint document_notes_visibility_check
        check (visibility in ('internal', 'review', 'external')),
    constraint document_notes_external_visibility_check
        check ((external_visible = false) or visibility = 'external')
);

create index if not exists idx_document_notes_company_document_active
    on document_notes (company_name, document_id, created_at desc)
    where deleted_at is null;

create index if not exists idx_document_notes_external_visible
    on document_notes (company_name, document_id, updated_at desc)
    where external_visible = true and deleted_at is null;
