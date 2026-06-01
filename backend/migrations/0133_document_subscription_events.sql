create table if not exists document_subscription_events (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    event_type text not null,
    linked_record_type text,
    linked_record_id uuid,
    actor_email text not null,
    occurred_at timestamptz not null,
    payload jsonb not null default '{}'::jsonb,
    delivery_state text not null default 'pending',
    created_at timestamptz not null default now(),
    constraint document_subscription_events_type_check
        check (event_type in (
            'uploaded',
            'approved',
            'rejected',
            'expired',
            'shared',
            'archived',
            'deleted',
            'billing_ready'
        )),
    constraint document_subscription_events_delivery_state_check
        check (delivery_state in ('pending', 'delivered', 'failed')),
    constraint document_subscription_events_link_check
        check (
            (linked_record_type is null and linked_record_id is null)
            or (linked_record_type is not null and linked_record_id is not null)
        )
);

create index if not exists idx_document_subscription_events_company_occurred
    on document_subscription_events (company_name, occurred_at desc);

create index if not exists idx_document_subscription_events_document
    on document_subscription_events (company_name, document_id, occurred_at desc);

create index if not exists idx_document_subscription_events_delivery
    on document_subscription_events (company_name, delivery_state, occurred_at desc);

create index if not exists idx_document_subscription_events_type
    on document_subscription_events (company_name, event_type, occurred_at desc);
