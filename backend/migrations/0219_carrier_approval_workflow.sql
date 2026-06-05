create table if not exists carrier_approval_workflows (
    carrier_id uuid primary key references carriers(id) on delete cascade,
    company_name text not null,
    approval_state text not null default 'pending',
    approver_user_id uuid,
    approver_email text,
    approval_reason text,
    rejection_reason text,
    approved_at timestamptz,
    rejected_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_approval_workflows_state_check check (
        approval_state in ('pending', 'approved', 'rejected', 'correction_requested')
    ),
    constraint carrier_approval_workflows_reason_check check (
        (
            approval_state = 'approved'
            and approval_reason is not null
            and btrim(approval_reason) <> ''
            and approved_at is not null
        )
        or (
            approval_state = 'rejected'
            and rejection_reason is not null
            and btrim(rejection_reason) <> ''
            and rejected_at is not null
        )
        or (
            approval_state = 'correction_requested'
            and rejection_reason is not null
            and btrim(rejection_reason) <> ''
        )
        or approval_state = 'pending'
    )
);

create index if not exists carrier_approval_workflows_company_state_idx
    on carrier_approval_workflows(company_name, approval_state, updated_at desc);

create index if not exists carrier_approval_workflows_approver_idx
    on carrier_approval_workflows(company_name, approver_email)
    where approver_email is not null;
