-- Customer approval workflows.
--
-- Stores tenant-scoped approval records for high-impact customer changes.
-- Protected changes must be approved before taking effect, and every approval
-- or rejection is auditable.

create table if not exists customer_approval_workflows (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    approval_type text not null,
    status text not null default 'pending',
    requested_change_summary text not null,
    effective_route text not null,
    requested_by text,
    approver text,
    requested_at timestamptz not null default now(),
    approved_at timestamptz,
    reason text,
    rejection_notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_approval_workflows_type_check check (
        approval_type in (
            'credit_limit_change',
            'payment_term_change',
            'rate_change',
            'billing_rule_change',
            'merge',
            'archive',
            'blocked_status_removal'
        )
    ),
    constraint customer_approval_workflows_status_check check (
        status in ('pending', 'approved', 'rejected')
    ),
    constraint customer_approval_workflows_summary_not_blank check (btrim(requested_change_summary) <> ''),
    constraint customer_approval_workflows_route_not_blank check (btrim(effective_route) <> ''),
    constraint customer_approval_workflows_decision_check check (
        (status = 'pending' and approved_at is null)
        or (status in ('approved', 'rejected') and approved_at is not null and approver is not null)
    )
);

create index if not exists customer_approval_workflows_company_customer_status_idx
    on customer_approval_workflows(company_name, customer_id, status, approval_type, requested_at desc);

create unique index if not exists customer_approval_workflows_one_pending_type_idx
    on customer_approval_workflows(company_name, customer_id, approval_type)
    where status = 'pending';
