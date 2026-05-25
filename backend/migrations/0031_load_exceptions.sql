create table if not exists load_exceptions (
    id uuid primary key,
    load_id uuid not null references loads(id) on delete cascade,
    company_name text not null,
    reason_code text not null,
    reason_label text not null,
    owner text,
    severity text not null,
    state text not null default 'open',
    due_at timestamptz,
    note text,
    resolution_note text,
    created_by uuid references users(id) on delete set null,
    updated_by uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint load_exceptions_reason_check check (
        reason_code in ('late_pickup', 'late_delivery', 'missing_document', 'billing_hold', 'carrier_issue', 'custom')
    ),
    constraint load_exceptions_severity_check check (
        severity in ('low', 'medium', 'high', 'critical')
    ),
    constraint load_exceptions_state_check check (
        state in ('open', 'escalated', 'resolved')
    )
);

create index if not exists load_exceptions_company_load_state_idx
    on load_exceptions (company_name, load_id, state, severity, due_at);

create index if not exists load_exceptions_company_owner_due_idx
    on load_exceptions (company_name, owner, due_at)
    where state in ('open', 'escalated');
