-- Customer privacy classification.
--
-- Defines privacy classes for customer fields so list, detail, export, audit,
-- and search redaction can be reviewed against a stable production contract.

create table if not exists customer_privacy_classification_rules (
    id uuid primary key,
    company_name text,
    field_name text not null,
    classification text not null,
    applies_to text[] not null default '{}'::text[],
    redaction_permission text,
    redacted_placeholder text not null default '[redacted]',
    audit_redacted boolean not null default true,
    search_redacted boolean not null default true,
    export_redacted boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_privacy_classification_rules_class_check check (
        classification in (
            'public',
            'internal',
            'sensitive',
            'financial',
            'contact',
            'credential_adjacent'
        )
    ),
    constraint customer_privacy_classification_rules_field_not_blank check (btrim(field_name) <> '')
);

create unique index if not exists customer_privacy_classification_rules_company_field_idx
    on customer_privacy_classification_rules(coalesce(company_name, ''), lower(field_name));

create index if not exists customer_privacy_classification_rules_class_idx
    on customer_privacy_classification_rules(classification, audit_redacted, search_redacted, export_redacted);
