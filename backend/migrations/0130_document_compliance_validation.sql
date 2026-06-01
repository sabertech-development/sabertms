create table if not exists document_compliance_validation_rules (
    id uuid primary key,
    company_name text not null,
    rule_name text not null,
    document_type text not null,
    required_fields text[] not null,
    expiration_required boolean not null default false,
    active boolean not null default true,
    created_by_email text not null,
    updated_by_email text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_compliance_validation_rules_unique
        unique (company_name, rule_name),
    constraint document_compliance_validation_rules_type_check
        check (document_type in ('insurance', 'w_9', 'carrier_packet', 'custom')),
    constraint document_compliance_validation_rules_field_check
        check (array_length(required_fields, 1) between 1 and 50)
);

create table if not exists document_compliance_validations (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    document_type text not null,
    rule_id uuid references document_compliance_validation_rules(id) on delete set null,
    validation_state text not null,
    missing_fields text[] not null default array[]::text[],
    invalid_fields text[] not null default array[]::text[],
    expiration_status text not null,
    expiration_date date,
    validation_source text not null,
    validated_by_email text not null,
    validated_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_compliance_validations_unique
        unique (company_name, document_id),
    constraint document_compliance_validations_state_check
        check (validation_state in ('compliance_ready', 'compliance_blocked')),
    constraint document_compliance_validations_expiration_check
        check (expiration_status in ('valid', 'expired', 'missing', 'not_required')),
    constraint document_compliance_validations_source_check
        check (validation_source in ('manual', 'ocr', 'portal', 'api', 'import'))
);

create index if not exists idx_document_compliance_validation_rules_company_type
    on document_compliance_validation_rules (company_name, document_type, active);

create index if not exists idx_document_compliance_validations_company_state
    on document_compliance_validations (company_name, validation_state, updated_at desc);
