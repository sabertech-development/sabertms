create table if not exists task_undo_attempts (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id) on delete cascade,
    mutation_kind text not null,
    undo_available boolean not null,
    corrective_action text,
    status text not null,
    reason text not null,
    route text not null,
    created_by_user_id uuid not null references users(id),
    created_at timestamptz not null default now(),
    constraint task_undo_attempts_reason_not_blank
        check (length(trim(reason)) > 0 and length(reason) <= 500),
    constraint task_undo_attempts_status_check
        check (status in ('applied', 'task_undo_denied', 'task_stale_undo_denied'))
);

create index if not exists task_undo_attempts_company_task_created_idx
    on task_undo_attempts(company_name, task_id, created_at desc);

create index if not exists task_undo_attempts_company_created_idx
    on task_undo_attempts(company_name, created_at desc);
