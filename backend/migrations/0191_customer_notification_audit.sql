-- Customer notification audit trail.
--
-- Stores tenant-scoped customer notification evidence for email, portal, EDI,
-- SMS, and automated customer updates. Message content is sensitive and must be
-- redacted unless the operator has customer notification content permission.

create table if not exists customer_notification_audit (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    channel text not null,
    notification_type text not null,
    recipient_label text,
    message_subject text,
    message_content text,
    delivery_state text not null,
    delivery_state_reason text,
    state_changed_at timestamptz not null default now(),
    state_changed_by text,
    load_id uuid,
    tender_id uuid,
    document_id uuid,
    invoice_id uuid,
    task_id uuid,
    automation_rule_id uuid references customer_automation_rules(id) on delete set null,
    provider_message_id text,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_notification_audit_channel_check check (
        channel in ('email', 'portal', 'edi', 'sms', 'automated_update')
    ),
    constraint customer_notification_audit_delivery_state_check check (
        delivery_state in ('queued', 'sent', 'delivered', 'failed', 'suppressed', 'bounced', 'read')
    )
);

create index if not exists customer_notification_audit_customer_idx
    on customer_notification_audit(company_name, customer_id, state_changed_at desc);

create index if not exists customer_notification_audit_delivery_state_idx
    on customer_notification_audit(company_name, customer_id, delivery_state);

create index if not exists customer_notification_audit_load_idx
    on customer_notification_audit(load_id) where load_id is not null;

create index if not exists customer_notification_audit_tender_idx
    on customer_notification_audit(tender_id) where tender_id is not null;

create index if not exists customer_notification_audit_document_idx
    on customer_notification_audit(document_id) where document_id is not null;

create index if not exists customer_notification_audit_invoice_idx
    on customer_notification_audit(invoice_id) where invoice_id is not null;

create index if not exists customer_notification_audit_task_idx
    on customer_notification_audit(task_id) where task_id is not null;
