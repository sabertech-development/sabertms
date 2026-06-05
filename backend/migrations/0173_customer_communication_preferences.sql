-- Customer communication preferences.
--
-- Stores tenant-scoped per-contact notification preferences for customer-facing
-- updates and task notifications.

create table if not exists customer_communication_preferences (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    contact_id uuid references customer_contacts(id) on delete set null,
    contact_label text not null,
    preferred_channel text not null default 'email',
    notification_rules text[] not null default '{}',
    quiet_hours_start text,
    quiet_hours_end text,
    timezone text,
    escalation_path text,
    after_hours_behavior text,
    tracking_updates_enabled boolean not null default true,
    task_notifications_enabled boolean not null default true,
    inactive boolean not null default false,
    do_not_contact boolean not null default false,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_communication_preferences_channel_check check (preferred_channel in ('email', 'phone', 'sms', 'portal', 'none')),
    constraint customer_communication_preferences_quiet_hours_start_check check (quiet_hours_start is null or quiet_hours_start ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
    constraint customer_communication_preferences_quiet_hours_end_check check (quiet_hours_end is null or quiet_hours_end ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$')
);

create index if not exists customer_communication_preferences_company_customer_idx
    on customer_communication_preferences(company_name, customer_id);

create index if not exists customer_communication_preferences_contact_idx
    on customer_communication_preferences(company_name, contact_id);
