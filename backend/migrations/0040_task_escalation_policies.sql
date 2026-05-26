create table if not exists task_escalation_policies (
    id uuid primary key,
    company_name text not null,
    name text not null,
    active boolean not null default true,
    match_priority text,
    match_queue text,
    match_task_type text,
    match_due_state text,
    match_sla_state text,
    escalate_to_user_id uuid references users(id),
    escalate_to_queue text,
    created_by_user_id uuid references users(id),
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists task_escalation_history (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id),
    policy_id uuid references task_escalation_policies(id),
    condition_key text not null,
    escalated_to_user_id uuid references users(id),
    escalated_to_queue text,
    created_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    unique (company_name, task_id, condition_key)
);

create index if not exists task_escalation_policies_company_active_idx
    on task_escalation_policies(company_name, active, updated_at desc, id)
    where active = true;

create index if not exists task_escalation_policies_company_match_idx
    on task_escalation_policies(company_name, match_priority, match_queue, match_task_type, match_due_state, match_sla_state)
    where active = true;

create index if not exists task_escalation_history_company_task_idx
    on task_escalation_history(company_name, task_id, created_at desc, id);

create index if not exists task_escalation_history_company_policy_idx
    on task_escalation_history(company_name, policy_id, created_at desc, id);
