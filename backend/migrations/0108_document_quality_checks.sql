create table if not exists document_quality_checks (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    unreadable_scan boolean not null default false,
    missing_pages boolean not null default false,
    wrong_document_type boolean not null default false,
    blank_file boolean not null default false,
    low_confidence_ocr boolean not null default false,
    ocr_confidence double precision,
    quality_score integer not null,
    quality_state text not null,
    review_state text not null,
    failure_codes text[] not null default '{}',
    failure_reason text,
    checked_by_email text not null,
    checked_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, document_id),
    constraint document_quality_checks_score_check
        check (quality_score between 0 and 100),
    constraint document_quality_checks_ocr_confidence_check
        check (ocr_confidence is null or (ocr_confidence >= 0 and ocr_confidence <= 1)),
    constraint document_quality_checks_state_check
        check (quality_state in ('passed', 'failed')),
    constraint document_quality_checks_review_state_check
        check (review_state in ('ready', 'needs_review')),
    constraint document_quality_checks_failure_reason_check
        check (quality_state = 'passed' or failure_reason is not null)
);

create index if not exists idx_document_quality_checks_company_state
    on document_quality_checks (company_name, quality_state, updated_at desc);

create index if not exists idx_document_quality_checks_company_review
    on document_quality_checks (company_name, review_state, updated_at desc);
