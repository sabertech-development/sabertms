create table if not exists document_email_ingestions (
    id uuid primary key,
    company_name text not null,
    message_id text not null,
    sender text not null,
    subject text,
    received_at timestamptz not null,
    attachment_count integer not null default 0,
    match_confidence_threshold double precision not null default 0.85,
    ingested_by_user_id uuid references users(id) on delete set null,
    ingested_by_email text not null,
    created_at timestamptz not null default now(),
    unique(company_name, message_id)
);

create table if not exists document_email_attachments (
    id uuid primary key,
    company_name text not null,
    ingestion_id uuid not null references document_email_ingestions(id) on delete cascade,
    document_id uuid not null references documents(id) on delete cascade,
    file_name text not null,
    content_type text not null,
    file_size_bytes bigint not null,
    file_hash text,
    document_type text not null,
    match_state text not null,
    match_confidence double precision,
    matched_record_type text,
    matched_record_id uuid,
    match_reason text,
    match_candidates jsonb not null default '[]'::jsonb,
    created_at timestamptz not null default now(),
    constraint document_email_attachment_match_state_check check (
        match_state in ('auto_linked', 'needs_review')
    ),
    constraint document_email_attachment_size_check check (file_size_bytes > 0)
);

create index if not exists document_email_ingestions_company_received_idx
    on document_email_ingestions(company_name, received_at desc, id);

create index if not exists document_email_attachments_company_ingestion_idx
    on document_email_attachments(company_name, ingestion_id, created_at desc);

create index if not exists document_email_attachments_company_match_idx
    on document_email_attachments(company_name, match_state, created_at desc, id);

create index if not exists document_email_attachments_company_record_idx
    on document_email_attachments(company_name, matched_record_type, matched_record_id)
    where matched_record_id is not null;
