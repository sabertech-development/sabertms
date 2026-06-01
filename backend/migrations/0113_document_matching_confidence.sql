create table if not exists document_matching_confidence (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    threshold double precision not null default 0.85,
    match_state text not null,
    review_state text not null,
    top_confidence double precision,
    matched_record_type text,
    matched_record_id uuid,
    match_reason text,
    candidates jsonb not null default '[]'::jsonb,
    review_required boolean not null default true,
    note text,
    updated_by_email text not null,
    updated_at timestamptz not null default now(),
    primary key (company_name, document_id),
    constraint document_matching_confidence_threshold_check
        check (threshold >= 0 and threshold <= 1),
    constraint document_matching_confidence_top_check
        check (top_confidence is null or (top_confidence >= 0 and top_confidence <= 1)),
    constraint document_matching_confidence_state_check
        check (match_state in ('auto_linked', 'needs_review')),
    constraint document_matching_confidence_review_state_check
        check (review_state in ('auto_link_ready', 'needs_review')),
    constraint document_matching_confidence_match_pair_check
        check (
            (matched_record_type is null and matched_record_id is null)
            or (matched_record_type is not null and matched_record_id is not null)
        )
);

create index if not exists idx_document_matching_confidence_company_state
    on document_matching_confidence (company_name, match_state, review_state, updated_at desc);

create index if not exists idx_document_matching_confidence_company_record
    on document_matching_confidence (company_name, matched_record_type, matched_record_id)
    where matched_record_id is not null;
