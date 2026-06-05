create table if not exists customer_purge_workflows (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    decision_state text not null,
    reason text,
    confirmed boolean not null default false,
    retention_eligible boolean not null default false,
    legal_hold_active boolean not null default false,
    active_operational_references jsonb not null default '{}'::jsonb,
    affected_records jsonb not null default '{}'::jsonb,
    blockers jsonb not null default '[]'::jsonb,
    decided_by_user_id uuid,
    decided_at timestamptz,
    correlation_id text,
    idempotency_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_purge_workflows_decision_state_check
        check (decision_state in ('previewed', 'blocked', 'executed')),
    constraint customer_purge_workflows_active_refs_object_check
        check (jsonb_typeof(active_operational_references) = 'object'),
    constraint customer_purge_workflows_affected_records_object_check
        check (jsonb_typeof(affected_records) = 'object'),
    constraint customer_purge_workflows_blockers_array_check
        check (jsonb_typeof(blockers) = 'array')
);

create index if not exists customer_purge_workflows_company_customer_idx
    on customer_purge_workflows (company_name, customer_id, created_at desc);

create index if not exists customer_purge_workflows_decision_idx
    on customer_purge_workflows (company_name, decision_state, created_at desc);

create unique index if not exists customer_purge_workflows_idempotency_uq
    on customer_purge_workflows (company_name, idempotency_key)
    where idempotency_key is not null;
