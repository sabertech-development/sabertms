create table if not exists document_portal_publications (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    recipient_type text not null,
    portal_reference text,
    visibility text not null,
    publication_state text not null default 'published',
    published_by_email text not null,
    published_at timestamptz not null default now(),
    unpublished_by_email text,
    unpublished_reason text,
    unpublished_at timestamptz,
    updated_at timestamptz not null default now(),
    constraint document_portal_publications_recipient_check
        check (recipient_type in ('customer', 'carrier')),
    constraint document_portal_publications_visibility_check
        check (visibility in ('customer_visible', 'carrier_visible')),
    constraint document_portal_publications_state_check
        check (publication_state in ('published', 'unpublished')),
    constraint document_portal_publications_unpublish_check
        check (
            publication_state = 'published'
            or (unpublished_at is not null and unpublished_reason is not null)
        ),
    unique (company_name, document_id, recipient_type)
);

create index if not exists idx_document_portal_publications_company_state
    on document_portal_publications (company_name, recipient_type, publication_state, updated_at desc);

create index if not exists idx_document_portal_publications_company_document
    on document_portal_publications (company_name, document_id, updated_at desc);
