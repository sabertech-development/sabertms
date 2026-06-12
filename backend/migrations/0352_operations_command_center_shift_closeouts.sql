create table if not exists operations_command_center_shift_closeouts (
    id uuid primary key,
    company_name text not null,
    closeout_notes text not null,
    next_shift_owner text not null,
    unresolved_risk_accepted boolean not null,
    manager_signoff boolean not null,
    closeout_at timestamptz not null,
    summary jsonb not null,
    created_by uuid not null,
    created_at timestamptz not null default now()
);

create index if not exists operations_command_center_shift_closeouts_company_closeout_idx
    on operations_command_center_shift_closeouts (
        company_name,
        closeout_at desc,
        created_at desc
    );
