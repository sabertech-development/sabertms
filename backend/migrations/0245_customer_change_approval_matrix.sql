create table if not exists customer_change_approval_matrix (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    change_type text not null,
    customer_segment text not null,
    risk_level text not null,
    field_sensitivity text not null,
    approver_role text not null,
    approver_user_id uuid,
    approval_queue text not null,
    active boolean not null default true,
    sort_order integer not null default 0,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_change_approval_matrix_unique unique (
        company_name, customer_id, change_type, customer_segment, risk_level, field_sensitivity
    ),
    constraint customer_change_approval_matrix_risk_check check (risk_level in ('low', 'medium', 'high', 'critical', '*')),
    constraint customer_change_approval_matrix_sensitivity_check check (field_sensitivity in ('public', 'internal', 'sensitive', 'financial', 'restricted', '*')),
    constraint customer_change_approval_matrix_approver_check check (length(trim(approver_role)) > 0),
    constraint customer_change_approval_matrix_queue_check check (length(trim(approval_queue)) > 0)
);

create index if not exists customer_change_approval_matrix_lookup_idx
    on customer_change_approval_matrix (
        company_name, customer_id, change_type, customer_segment, risk_level, field_sensitivity, active, sort_order
    );
