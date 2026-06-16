create table if not exists task_sensitivity_labels (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id) on delete cascade,
    label text not null,
    visibility text not null default 'operator',
    source text not null default 'manual',
    reason text,
    assigned_by_user_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_sensitivity_labels_label_check check (
        label in (
            'strategic_account',
            'vip',
            'restricted',
            'escalated',
            'payment_risk',
            'compliance_sensitive',
            'privacy_sensitive'
        )
    ),
    constraint task_sensitivity_labels_visibility_check check (
        visibility in ('operator', 'supervisor', 'compliance', 'restricted')
    ),
    constraint task_sensitivity_labels_reason_length check (
        reason is null or length(reason) <= 160
    ),
    unique (company_name, task_id, label)
);

create index if not exists task_sensitivity_labels_company_label_idx
    on task_sensitivity_labels (company_name, label, task_id);

create index if not exists task_sensitivity_labels_company_task_idx
    on task_sensitivity_labels (company_name, task_id);

create index if not exists task_sensitivity_labels_visibility_idx
    on task_sensitivity_labels (company_name, visibility, updated_at desc);
