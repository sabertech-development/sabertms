create table if not exists document_requests (
    id uuid primary key,
    company_name text not null,
    recipient_type text not null,
    recipient text not null,
    channel text not null,
    linked_record_type text not null,
    linked_record_id uuid not null,
    requested_document_types text[] not null,
    message text,
    response_state text not null default 'pending',
    requested_by_email text not null,
    requested_at timestamptz not null default now(),
    responded_at timestamptz,
    updated_at timestamptz not null default now(),
    constraint document_requests_recipient_type_check
        check (recipient_type in ('carrier', 'customer', 'driver', 'internal_user')),
    constraint document_requests_channel_check
        check (channel in ('email', 'portal', 'sms', 'task', 'api')),
    constraint document_requests_linked_record_type_check
        check (linked_record_type in ('load', 'carrier', 'customer', 'task', 'claim', 'invoice', 'tracking_event')),
    constraint document_requests_response_state_check
        check (response_state in ('pending', 'requested', 'received', 'cancelled', 'expired')),
    constraint document_requests_types_required_check
        check (coalesce(array_length(requested_document_types, 1), 0) > 0)
);

create table if not exists document_request_documents (
    company_name text not null,
    request_id uuid not null references document_requests(id) on delete cascade,
    document_id uuid not null references documents(id) on delete cascade,
    linked_by_email text not null,
    linked_at timestamptz not null default now(),
    primary key (company_name, request_id, document_id)
);

create index if not exists idx_document_requests_company_response
    on document_requests (company_name, response_state, updated_at desc);

create index if not exists idx_document_requests_company_recipient
    on document_requests (company_name, recipient_type, recipient, updated_at desc);

create index if not exists idx_document_requests_company_record
    on document_requests (company_name, linked_record_type, linked_record_id, updated_at desc);

create index if not exists idx_document_request_documents_company_document
    on document_request_documents (company_name, document_id, linked_at desc);
