create table if not exists dashboard_shift_handoffs (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null,
    source_record_id uuid not null,
    next_shift_owner_user_id uuid not null references users(id),
    next_shift_owner_email text not null,
    handoff_at timestamptz not null,
    notes text not null,
    unresolved_risk_acceptance boolean not null,
    manager_signoff boolean not null,
    blockers jsonb not null default '[]'::jsonb,
    stale_work jsonb not null default '[]'::jsonb,
    owner_changes jsonb not null default '[]'::jsonb,
    open_exceptions jsonb not null default '[]'::jsonb,
    failed_integrations jsonb not null default '[]'::jsonb,
    created_at timestamptz not null default now(),
    constraint dashboard_shift_handoffs_kind_check
        check (source_record_kind in ('load', 'task', 'exception')),
    constraint dashboard_shift_handoffs_risk_accepted_check
        check (unresolved_risk_acceptance is true),
    constraint dashboard_shift_handoffs_manager_signoff_check
        check (manager_signoff is true)
);

create index if not exists dashboard_shift_handoffs_company_record_idx
    on dashboard_shift_handoffs (company_name, source_record_kind, source_record_id, handoff_at desc);

create index if not exists dashboard_shift_handoffs_next_owner_idx
    on dashboard_shift_handoffs (company_name, next_shift_owner_user_id, handoff_at desc);
