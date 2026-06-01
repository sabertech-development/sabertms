create table if not exists document_annotations (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    annotation_type text not null,
    page_number integer not null,
    anchor_text text,
    note_text text not null,
    redacted_note_text text not null,
    color text,
    visibility text not null default 'internal',
    published boolean not null default false,
    annotation_state text not null default 'open',
    created_by_user_id uuid references users(id) on delete set null,
    created_by_email text not null,
    updated_by_user_id uuid references users(id) on delete set null,
    updated_by_email text,
    resolved_by_user_id uuid references users(id) on delete set null,
    resolved_by_email text,
    resolved_reason text,
    deleted_by_user_id uuid references users(id) on delete set null,
    deleted_by_email text,
    delete_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    resolved_at timestamptz,
    deleted_at timestamptz,
    constraint document_annotations_type_check
        check (annotation_type in ('note', 'highlight', 'redline', 'strikeout', 'rectangle')),
    constraint document_annotations_page_check
        check (page_number > 0),
    constraint document_annotations_visibility_check
        check (visibility in ('internal', 'published')),
    constraint document_annotations_published_check
        check ((published = false) or visibility = 'published'),
    constraint document_annotations_state_check
        check (annotation_state in ('open', 'resolved', 'deleted')),
    constraint document_annotations_resolved_check
        check (
            (annotation_state <> 'resolved')
            or (resolved_at is not null and resolved_reason is not null)
        ),
    constraint document_annotations_deleted_check
        check (
            (annotation_state <> 'deleted')
            or (deleted_at is not null and delete_reason is not null and published = false)
        )
);

create index if not exists idx_document_annotations_company_document_active
    on document_annotations (company_name, document_id, page_number, created_at desc)
    where deleted_at is null;

create index if not exists idx_document_annotations_company_published
    on document_annotations (company_name, document_id, updated_at desc)
    where published = true and deleted_at is null;
