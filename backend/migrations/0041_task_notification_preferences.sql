create table if not exists task_company_notification_controls (
    company_name text not null,
    assignments_enabled boolean not null default true,
    mentions_enabled boolean not null default true,
    due_soon_enabled boolean not null default true,
    overdue_enabled boolean not null default true,
    comments_enabled boolean not null default true,
    escalations_enabled boolean not null default true,
    queue_changes_enabled boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name)
);

create table if not exists task_notification_preferences (
    id uuid primary key,
    company_name text not null,
    user_id uuid not null references users(id),
    in_app_enabled boolean not null default true,
    email_enabled boolean not null default false,
    sms_enabled boolean not null default false,
    quiet_hours_start text,
    quiet_hours_end text,
    timezone text,
    kinds text[] not null default array[
        'assignments',
        'mentions',
        'due_soon',
        'overdue',
        'comments',
        'escalations',
        'queue_changes'
    ],
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, user_id)
);

create index if not exists task_company_notification_controls_company_idx
    on task_company_notification_controls (company_name);

create index if not exists task_notification_preferences_company_user_idx
    on task_notification_preferences (company_name, user_id);
