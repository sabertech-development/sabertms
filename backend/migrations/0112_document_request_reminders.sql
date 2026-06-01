create table if not exists document_request_reminders (
    id uuid primary key,
    company_name text not null,
    request_id uuid not null references document_requests(id) on delete cascade,
    recipient_type text not null,
    recipient text not null,
    channel text not null,
    document_types text[] not null,
    delivery_state text not null default 'sent',
    reminder_count integer not null default 1,
    rate_limited_until timestamptz,
    note text,
    sent_by_email text not null,
    sent_at timestamptz not null default now(),
    constraint document_request_reminders_recipient_type_check
        check (recipient_type in ('carrier', 'customer', 'driver', 'internal_user')),
    constraint document_request_reminders_channel_check
        check (channel in ('email', 'portal', 'sms', 'task', 'api')),
    constraint document_request_reminders_delivery_state_check
        check (delivery_state in ('sent', 'queued', 'failed', 'rate_limited')),
    constraint document_request_reminders_types_required_check
        check (coalesce(array_length(document_types, 1), 0) > 0)
);

create index if not exists idx_document_request_reminders_company_request
    on document_request_reminders (company_name, request_id, sent_at desc);

create index if not exists idx_document_request_reminders_company_recipient
    on document_request_reminders (company_name, recipient_type, recipient, sent_at desc);
