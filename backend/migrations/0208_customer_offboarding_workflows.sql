-- Customer offboarding workflow.
--
-- Stores tenant-scoped offboarding state and review evidence. Offboarding is
-- non-destructive: historical customer records remain preserved while portal
-- access is disabled through the Customers API when requested.

create table if not exists customer_offboarding_workflows (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    state text not null default 'not_started',
    reason text,
    owner_user_id uuid references users(id) on delete set null,
    effective_date date,
    open_load_review_completed boolean not null default false,
    open_invoice_review_completed boolean not null default false,
    document_retention_review_completed boolean not null default false,
    portal_access_removed boolean not null default false,
    completed_at timestamptz,
    completed_by_user_id uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_offboarding_workflows_state_check check (
        state in ('not_started', 'reviewing', 'blocked', 'ready', 'completed', 'cancelled')
    ),
    constraint customer_offboarding_workflows_completed_check check (
        state <> 'completed'
        or (
            reason is not null
            and effective_date is not null
            and open_load_review_completed
            and open_invoice_review_completed
            and document_retention_review_completed
            and portal_access_removed
            and completed_at is not null
            and completed_by_user_id is not null
        )
    )
);

create unique index if not exists customer_offboarding_workflows_company_customer_unique
    on customer_offboarding_workflows(company_name, customer_id);

create index if not exists idx_customer_offboarding_workflows_customer
    on customer_offboarding_workflows(company_name, customer_id);

create index if not exists idx_customer_offboarding_workflows_state
    on customer_offboarding_workflows(company_name, state, effective_date);

create index if not exists idx_customer_offboarding_workflows_owner
    on customer_offboarding_workflows(company_name, owner_user_id)
    where owner_user_id is not null;
