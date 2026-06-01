create table if not exists document_recognized_codes (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    code_type text not null,
    code_value text not null,
    confidence double precision not null,
    recognition_source text not null,
    page_number integer,
    symbology text,
    high_confidence boolean not null default false,
    created_by_email text not null,
    created_at timestamptz not null default now(),
    constraint document_recognized_codes_confidence_check
        check (confidence >= 0 and confidence <= 1),
    constraint document_recognized_codes_page_check
        check (page_number is null or page_number > 0),
    constraint document_recognized_codes_type_check
        check (code_type in ('bol', 'pro', 'load_number', 'reference', 'qr')),
    constraint document_recognized_codes_source_check
        check (recognition_source in ('barcode', 'qr', 'ocr', 'scanner', 'manual'))
);

create index if not exists idx_document_recognized_codes_company_document
    on document_recognized_codes (company_name, document_id, created_at asc);

create index if not exists idx_document_recognized_codes_high_confidence
    on document_recognized_codes (company_name, code_type, code_value)
    where high_confidence = true;
