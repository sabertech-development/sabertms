create table if not exists task_external_notification_deliveries (
    id uuid primary key,
    company_name text not null,
    notification_id uuid not null references task_notifications(id),
    task_id uuid not null references tasks(id),
    recipient_user_id uuid not null references users(id),
    channel text not null,
    status text not null,
    payload jsonb not null,
    attempt_count integer not null default 0,
    last_error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_external_notification_delivery_channel_check
        check (channel in ('email', 'sms', 'webhook')),
    constraint task_external_notification_delivery_status_check
        check (status in ('queued', 'suppressed', 'sent', 'failed'))
);

create index if not exists task_external_notification_deliveries_notification_idx
    on task_external_notification_deliveries(company_name, notification_id, created_at desc);

create index if not exists task_external_notification_deliveries_status_idx
    on task_external_notification_deliveries(company_name, status, channel, created_at desc);

create index if not exists task_external_notification_deliveries_recipient_idx
    on task_external_notification_deliveries(company_name, recipient_user_id, created_at desc);
