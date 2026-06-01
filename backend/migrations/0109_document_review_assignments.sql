create table if not exists document_review_assignments (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    owner_user_id uuid not null references users(id) on delete restrict,
    due_at timestamptz not null,
    queue text not null,
    priority text not null default 'normal',
    sla_state text not null,
    escalated boolean not null default false,
    escalated_at timestamptz,
    escalated_queue text,
    note text,
    assigned_by_email text not null,
    assigned_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, document_id),
    constraint document_review_assignments_priority_check
        check (priority in ('low', 'normal', 'high', 'urgent', 'critical')),
    constraint document_review_assignments_sla_state_check
        check (sla_state in ('on_track', 'due_soon', 'overdue')),
    constraint document_review_assignments_escalation_check
        check (
            escalated = false
            or (
                escalated_at is not null
                and escalated_queue is not null
                and btrim(escalated_queue) <> ''
            )
        )
);

create index if not exists idx_document_review_assignments_company_owner_due
    on document_review_assignments (company_name, owner_user_id, due_at asc);

create index if not exists idx_document_review_assignments_company_sla
    on document_review_assignments (company_name, sla_state, due_at asc);

create index if not exists idx_document_review_assignments_company_queue_priority
    on document_review_assignments (company_name, queue, priority, updated_at desc);
