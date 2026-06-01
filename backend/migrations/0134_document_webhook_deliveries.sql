create table if not exists document_webhook_deliveries (
    id uuid primary key,
    company_name text not null,
    subscription_event_id uuid not null references document_subscription_events(id) on delete cascade,
    endpoint_url text not null,
    signing_secret_ref text not null,
    signature_algorithm text not null,
    signature text not null,
    payload jsonb not null,
    delivery_state text not null default 'queued',
    attempt_count integer not null default 0,
    response_status integer,
    failure_reason text,
    next_retry_at timestamptz,
    last_attempt_at timestamptz,
    created_by_email text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_webhook_deliveries_state_check
        check (delivery_state in ('queued', 'delivered', 'retrying', 'failed')),
    constraint document_webhook_deliveries_attempt_check
        check (attempt_count between 0 and 100),
    constraint document_webhook_deliveries_response_status_check
        check (response_status is null or response_status between 100 and 599),
    constraint document_webhook_deliveries_signature_algorithm_check
        check (signature_algorithm = 'hmac-sha256')
);

create index if not exists idx_document_webhook_deliveries_company_state
    on document_webhook_deliveries (company_name, delivery_state, next_retry_at, created_at desc);

create index if not exists idx_document_webhook_deliveries_event
    on document_webhook_deliveries (company_name, subscription_event_id, created_at desc);
