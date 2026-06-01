create table if not exists document_tags (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    folder_code text not null,
    tag_code text not null,
    assigned_by_user_id uuid,
    assigned_by_email text,
    assigned_at timestamptz not null default now(),
    primary key (company_name, document_id, tag_code),
    constraint document_tags_folder_controlled check (
        folder_code in (
            'billing',
            'claims',
            'compliance',
            'carrier_setup',
            'customer_docs',
            'load_docs'
        )
    ),
    constraint document_tags_tag_controlled check (
        tag_code in (
            'billing',
            'claims',
            'compliance',
            'carrier_setup',
            'customer_docs',
            'load_docs'
        )
    ),
    constraint document_tags_folder_matches_tag check (folder_code = tag_code)
);

create index if not exists idx_document_tags_company_tag
    on document_tags (company_name, tag_code, document_id);

create index if not exists idx_document_tags_document
    on document_tags (company_name, document_id);
