create table if not exists document_request_templates (
    id uuid primary key,
    company_name text not null,
    template_code text not null,
    template_name text not null,
    recipient_types text[] not null,
    requested_document_types text[] not null,
    channel text not null default 'email',
    subject text,
    message text not null,
    active boolean not null default true,
    created_by_email text not null,
    updated_by_email text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_request_templates_recipient_types_required_check
        check (coalesce(array_length(recipient_types, 1), 0) > 0),
    constraint document_request_templates_requested_types_required_check
        check (coalesce(array_length(requested_document_types, 1), 0) > 0),
    constraint document_request_templates_channel_check
        check (channel in ('email', 'portal', 'sms', 'task', 'api')),
    unique (company_name, template_code)
);

create table if not exists document_request_template_sends (
    id uuid primary key,
    company_name text not null,
    template_id uuid not null references document_request_templates(id) on delete restrict,
    request_id uuid not null references document_requests(id) on delete cascade,
    sent_by_email text not null,
    sent_at timestamptz not null default now(),
    unique (company_name, request_id)
);

create index if not exists idx_document_request_templates_company_active
    on document_request_templates (company_name, active, template_name);

create index if not exists idx_document_request_template_sends_company_template
    on document_request_template_sends (company_name, template_id, sent_at desc);

insert into document_request_templates (
    id, company_name, template_code, template_name, recipient_types,
    requested_document_types, channel, subject, message, active, created_by_email
)
values
    (gen_random_uuid(), 'Saber Logistics', 'missing_pod', 'Missing POD', array['carrier', 'driver'], array['pod'], 'email', 'POD needed', 'Please upload the signed POD for this load.', true, 'system'),
    (gen_random_uuid(), 'Saber Logistics', 'missing_invoice', 'Missing invoice', array['carrier'], array['invoice'], 'email', 'Invoice needed', 'Please upload the carrier invoice for this load.', true, 'system'),
    (gen_random_uuid(), 'Saber Logistics', 'missing_w9', 'Missing W-9', array['carrier'], array['w_9'], 'email', 'W-9 needed', 'Please upload a current W-9 for carrier setup.', true, 'system'),
    (gen_random_uuid(), 'Saber Logistics', 'missing_insurance', 'Missing insurance certificate', array['carrier'], array['insurance'], 'email', 'Insurance certificate needed', 'Please upload a current insurance certificate.', true, 'system'),
    (gen_random_uuid(), 'Saber Logistics', 'claim_support', 'Claim support documents', array['carrier', 'customer'], array['claim_document'], 'email', 'Claim support needed', 'Please upload supporting claim documents and correspondence.', true, 'system'),
    (gen_random_uuid(), 'Saber Logistics', 'compliance_documents', 'Compliance documents', array['carrier'], array['carrier_packet', 'insurance', 'w_9'], 'email', 'Compliance documents needed', 'Please upload the required carrier compliance documents.', true, 'system')
on conflict (company_name, template_code) do nothing;
