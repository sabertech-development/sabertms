create table if not exists dashboard_escalations (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null,
    source_record_id uuid not null,
    escalation_type text not null,
    reason text not null,
    target_manager_user_id uuid not null references users(id),
    target_manager_email text not null,
    severity text not null,
    due_at timestamptz not null,
    current_owner_email text,
    audit_reference text not null,
    state text not null default 'open',
    created_at timestamptz not null default now(),
    resolved_at timestamptz,
    resolved_by_user_id uuid references users(id),
    resolution_note text,
    constraint dashboard_escalations_kind_check
        check (source_record_kind in ('load', 'task', 'exception')),
    constraint dashboard_escalations_state_check
        check (state in ('open', 'acknowledged', 'resolved', 'cancelled')),
    constraint dashboard_escalations_severity_check
        check (severity in ('medium', 'high', 'critical'))
);

create unique index if not exists dashboard_escalations_open_unique
    on dashboard_escalations (
        company_name,
        source_record_kind,
        source_record_id,
        lower(escalation_type)
    )
    where resolved_at is null;

create index if not exists dashboard_escalations_company_due_idx
    on dashboard_escalations (company_name, state, due_at);
