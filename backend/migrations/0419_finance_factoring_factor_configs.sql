-- Finance Factoring factor company configuration.
--
-- Stores tenant-scoped factor configuration, approval state, redacted funding
-- terms, and immutable config snapshots. This migration adds no IBM deployment
-- resource, build step, commit, or push.

create table if not exists finance_factoring_factors (
    id uuid primary key,
    company_name text not null,
    factor_name text not null,
    agreement_ref text,
    advance_percentage numeric(8, 4) not null default 85,
    reserve_percentage numeric(8, 4) not null default 15,
    fee_schedule jsonb not null default '{}'::jsonb,
    eligible_customers text[] not null default '{}',
    eligible_debtors text[] not null default '{}',
    excluded_accounts text[] not null default '{}',
    document_requirements text[] not null default '{}',
    submission_method text not null default 'manual',
    remittance_rules jsonb not null default '{}'::jsonb,
    external_identifiers jsonb not null default '{}'::jsonb,
    approval_state text not null default 'draft',
    version integer not null default 1,
    created_by_user_id uuid,
    updated_by_user_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_factoring_factors_company_id_uidx
    on finance_factoring_factors (company_name, id);

create unique index if not exists finance_factoring_factors_company_name_uidx
    on finance_factoring_factors (company_name, lower(factor_name));

create index if not exists finance_factoring_factors_queue_idx
    on finance_factoring_factors (company_name, approval_state, updated_at desc, id);

create table if not exists finance_factoring_factor_versions (
    id uuid primary key,
    company_name text not null,
    factor_id uuid not null,
    version integer not null,
    snapshot jsonb not null,
    changed_by_user_id uuid,
    change_reason text,
    operation text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists finance_factoring_factor_versions_uidx
    on finance_factoring_factor_versions (company_name, factor_id, version);
