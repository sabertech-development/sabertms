create table if not exists document_lifecycle_actions (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    action text not null,
    previous_status text not null,
    new_status text not null,
    reason text not null,
    acted_by_user_id uuid references users(id) on delete set null,
    acted_by_email text not null,
    acted_at timestamptz not null default now(),
    constraint document_lifecycle_action_check check (
        action in ('archive', 'delete', 'restore')
    ),
    constraint document_lifecycle_reason_check check (btrim(reason) <> '')
);

create index if not exists document_lifecycle_actions_document_idx
    on document_lifecycle_actions(company_name, document_id, acted_at desc);

create index if not exists document_lifecycle_actions_action_idx
    on document_lifecycle_actions(company_name, action, acted_at desc);
