-- Customer webhook delivery history.

create table if not exists customer_webhook_deliveries (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    subscription_id uuid references customer_api_subscriptions(id) on delete set null,
    event_type text not null,
    delivery_status text not null,
    attempt_number integer not null,
    response_code integer,
    retry_count integer not null default 0,
    failure_reason text,
    task_id uuid references tasks(id) on delete set null,
    payload jsonb,
    payload_hash text,
    next_retry_at timestamptz,
    delivered_at timestamptz,
    suppressed_at timestamptz,
    suppressed_by_user_id uuid references users(id),
    suppression_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_webhook_deliveries_status_check check (
        delivery_status in ('queued', 'delivered', 'failed', 'retrying', 'suppressed')
    ),
    constraint customer_webhook_deliveries_attempt_check check (attempt_number > 0),
    constraint customer_webhook_deliveries_retry_check check (retry_count >= 0),
    constraint customer_webhook_deliveries_response_code_check check (
        response_code is null or (response_code >= 100 and response_code <= 599)
    )
);

create index if not exists idx_customer_webhook_deliveries_customer
    on customer_webhook_deliveries(company_name, customer_id, created_at desc);

create index if not exists idx_customer_webhook_deliveries_subscription
    on customer_webhook_deliveries(company_name, subscription_id, created_at desc)
    where subscription_id is not null;

create index if not exists idx_customer_webhook_deliveries_status
    on customer_webhook_deliveries(company_name, delivery_status, next_retry_at, created_at desc);

create index if not exists idx_customer_webhook_deliveries_task
    on customer_webhook_deliveries(company_name, task_id, created_at desc)
    where task_id is not null;
