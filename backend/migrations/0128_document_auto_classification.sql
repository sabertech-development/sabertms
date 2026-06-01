create table if not exists document_classification_rules (
    id uuid primary key,
    company_name text not null,
    rule_name text not null,
    document_type text not null,
    confidence double precision not null,
    sender_contains text,
    file_name_contains text,
    ocr_text_contains text,
    source text,
    load_number_contains text,
    carrier_contains text,
    customer_contains text,
    active boolean not null default true,
    created_by_email text not null,
    updated_by_email text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_classification_rules_confidence_check
        check (confidence >= 0 and confidence <= 1),
    constraint document_classification_rules_signal_check
        check (
            sender_contains is not null
            or file_name_contains is not null
            or ocr_text_contains is not null
            or source is not null
            or load_number_contains is not null
            or carrier_contains is not null
            or customer_contains is not null
        ),
    unique (company_name, rule_name)
);

create table if not exists document_auto_classifications (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    rule_id uuid references document_classification_rules(id) on delete set null,
    document_type text not null,
    confidence double precision not null,
    classification_state text not null,
    matched_signals text[] not null default '{}',
    routed_to_review boolean not null default false,
    classified_by_email text not null,
    classified_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_auto_classifications_confidence_check
        check (confidence >= 0 and confidence <= 1),
    constraint document_auto_classifications_state_check
        check (classification_state in ('auto_classified', 'needs_review')),
    unique (company_name, document_id)
);

create index if not exists idx_document_classification_rules_company_active
    on document_classification_rules (company_name, active, confidence desc);

create index if not exists idx_document_auto_classifications_company_state
    on document_auto_classifications (company_name, classification_state, updated_at desc);
