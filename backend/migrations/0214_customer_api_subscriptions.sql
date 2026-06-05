-- Customer webhook/API subscriptions.

create table if not exists customer_api_subscriptions (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    endpoint text not null,
    event_types text[] not null,
    status text not null default 'active',
    owner_user_id uuid references users(id),
    last_delivery_state text,
    last_delivery_at timestamptz,
    secret_ref text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_api_subscriptions_event_types_check check (
        event_types <@ array['load_update', 'tracking_update', 'document', 'invoice', 'tender_event']::text[]
        and cardinality(event_types) > 0
    ),
    constraint customer_api_subscriptions_status_check check (
        status in ('active', 'paused', 'disabled')
    ),
    constraint customer_api_subscriptions_delivery_state_check check (
        last_delivery_state is null
        or last_delivery_state in ('never_sent', 'delivered', 'failed', 'retrying', 'suppressed')
    ),
    constraint customer_api_subscriptions_secret_ref_check check (
        secret_ref is null
        or (
            secret_ref !~* '(token|password|secret|apikey|api_key)='
            and secret_ref !~* '^[A-Za-z0-9+/=_-]{24,}$'
        )
    )
);

create index if not exists idx_customer_api_subscriptions_customer
    on customer_api_subscriptions(company_name, customer_id, created_at desc);

create index if not exists idx_customer_api_subscriptions_status
    on customer_api_subscriptions(company_name, status, updated_at desc);

create index if not exists idx_customer_api_subscriptions_owner
    on customer_api_subscriptions(company_name, owner_user_id, updated_at desc)
    where owner_user_id is not null;
