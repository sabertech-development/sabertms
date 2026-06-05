-- Customer communication templates.
--
-- Stores customer-specific approved message templates for tracking updates,
-- tender responses, document requests, billing notices, and escalation notices.

create table if not exists customer_communication_templates (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    template_key text not null,
    template_name text not null,
    template_type text not null,
    channel text not null default 'email',
    subject_template text,
    body_template text not null,
    merge_fields text[] not null default '{}',
    restricted_merge_fields text[] not null default '{}',
    approval_status text not null default 'draft',
    active boolean not null default false,
    approved_by_user_id uuid references users(id) on delete set null,
    approved_at timestamptz,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_communication_templates_type_check check (
        template_type in ('tracking_update', 'tender_response', 'document_request', 'billing_notice', 'escalation_notice')
    ),
    constraint customer_communication_templates_channel_check check (
        channel in ('email', 'portal', 'sms', 'edi')
    ),
    constraint customer_communication_templates_approval_check check (
        approval_status in ('draft', 'pending_approval', 'approved', 'rejected', 'retired')
        and (not active or approval_status = 'approved')
        and (approval_status <> 'approved' or approved_by_user_id is not null)
        and (approval_status <> 'approved' or approved_at is not null)
    )
);

create unique index if not exists customer_communication_templates_company_customer_key_unique
    on customer_communication_templates(company_name, customer_id, template_key);

create index if not exists idx_customer_communication_templates_customer
    on customer_communication_templates(company_name, customer_id);

create index if not exists idx_customer_communication_templates_type
    on customer_communication_templates(company_name, template_type, active);

create index if not exists idx_customer_communication_templates_approval
    on customer_communication_templates(company_name, approval_status, updated_at);
