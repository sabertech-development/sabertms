-- Finance Factoring production submission workspace.
--
-- Stores company-scoped factoring batches, funding state, eligibility evidence,
-- and immutable submission snapshots. This migration adds no STLoads mutation,
-- IBM deployment resource, build step, commit, or push.

create table if not exists finance_factoring_submissions (
    id uuid primary key,
    company_name text not null,
    factor_name text not null,
    factor_account_ref text,
    customer_name text,
    invoice_ids uuid[] not null default '{}',
    invoice_numbers text[] not null default '{}',
    batch_key text not null,
    status text not null default 'draft',
    funding_status text not null default 'draft',
    advance_rate numeric(8, 4) not null default 85,
    reserve_rate numeric(8, 4) not null default 15,
    invoice_amount numeric(14, 2) not null default 0,
    advance_amount numeric(14, 2) not null default 0,
    reserve_amount numeric(14, 2) not null default 0,
    rejection_reason text,
    document_packet_refs text[] not null default '{}',
    eligibility_snapshot jsonb not null default '{}'::jsonb,
    blockers text[] not null default '{}',
    sent_at timestamptz,
    funded_at timestamptz,
    paid_at timestamptz,
    version integer not null default 1,
    created_by_user_id uuid,
    idempotency_key text,
    request_hash text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_factoring_submissions_company_id_uidx
    on finance_factoring_submissions (company_name, id);

create unique index if not exists finance_factoring_submissions_company_batch_uidx
    on finance_factoring_submissions (company_name, lower(batch_key));

create unique index if not exists finance_factoring_submissions_company_idempotency_uidx
    on finance_factoring_submissions (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists finance_factoring_submissions_queue_idx
    on finance_factoring_submissions (company_name, status, funding_status, updated_at desc, id);

create table if not exists finance_factoring_submission_versions (
    id uuid primary key,
    company_name text not null,
    submission_id uuid not null,
    version integer not null,
    snapshot jsonb not null,
    changed_by_user_id uuid,
    change_reason text,
    operation text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists finance_factoring_submission_versions_uidx
    on finance_factoring_submission_versions (company_name, submission_id, version);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.factoring.read'),
        ('search_admin', 'finance.factoring.write'),
        ('search_admin', 'finance.factoring.funding'),
        ('search_admin', 'finance.factoring.export'),
        ('search_admin', 'finance.factoring.restricted')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
