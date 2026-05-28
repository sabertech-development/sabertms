create table if not exists document_text_extractions (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    extraction_status text not null,
    raw_text text,
    redacted_text text,
    failure_reason text,
    extraction_source text not null default 'ocr',
    extracted_by_user_id uuid references users(id) on delete set null,
    extracted_by_email text not null,
    extracted_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_text_extractions_status_check check (
        extraction_status in ('pending', 'completed', 'failed')
    )
);

create extension if not exists pg_trgm with schema public;

create unique index if not exists document_text_extractions_document_idx
    on document_text_extractions(company_name, document_id);

create index if not exists document_text_extractions_search_idx
    on document_text_extractions using gin (redacted_text gin_trgm_ops)
    where extraction_status = 'completed';

create index if not exists document_text_extractions_status_idx
    on document_text_extractions(company_name, extraction_status, updated_at desc);
