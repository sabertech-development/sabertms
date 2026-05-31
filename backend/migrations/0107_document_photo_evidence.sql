create table if not exists document_photo_evidence (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    evidence_type text not null,
    linked_record_type text not null,
    linked_record_id uuid not null,
    review_state text not null default 'pending_review',
    note text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, document_id),
    constraint document_photo_evidence_type_check
        check (evidence_type in (
            'load_stop',
            'tracking_event',
            'osd',
            'claim',
            'detention',
            'accessorial_proof'
        )),
    constraint document_photo_evidence_link_type_check
        check (linked_record_type in (
            'load_stop',
            'load',
            'tracking_event',
            'claim',
            'task',
            'invoice'
        )),
    constraint document_photo_evidence_review_state_check
        check (review_state in ('pending_review', 'reviewed', 'approved', 'rejected'))
);

create index if not exists idx_document_photo_evidence_company_type_record
    on document_photo_evidence (company_name, evidence_type, linked_record_type, linked_record_id);

create index if not exists idx_document_photo_evidence_company_review
    on document_photo_evidence (company_name, review_state, updated_at desc);
