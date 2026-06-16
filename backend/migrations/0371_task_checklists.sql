create table if not exists task_checklist_items (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id) on delete cascade,
    item_key text not null,
    title text not null,
    required boolean not null default false,
    evidence_required boolean not null default false,
    evidence_reference text,
    completion_blocker boolean not null default true,
    owner_user_id uuid references users(id),
    due_at timestamptz,
    completed boolean not null default false,
    completed_by_user_id uuid references users(id),
    completed_at timestamptz,
    audit_history jsonb not null default '[]'::jsonb,
    created_by_user_id uuid references users(id),
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_checklist_items_key_not_blank check (length(trim(item_key)) > 0),
    constraint task_checklist_items_title_not_blank check (length(trim(title)) > 0),
    constraint task_checklist_items_evidence_required_check check (
        evidence_required = false
        or completed = false
        or nullif(trim(coalesce(evidence_reference, '')), '') is not null
    )
);

create unique index if not exists task_checklist_items_company_task_key_idx
    on task_checklist_items(company_name, task_id, lower(item_key));

create index if not exists task_checklist_items_company_task_idx
    on task_checklist_items(company_name, task_id, completed, due_at asc nulls last, created_at asc);

create index if not exists task_checklist_items_required_open_idx
    on task_checklist_items(company_name, task_id, due_at asc nulls last, created_at asc)
    where required = true
      and completion_blocker = true
      and (
          completed = false
          or (
              evidence_required = true
              and nullif(trim(coalesce(evidence_reference, '')), '') is null
          )
      );
