create table if not exists starter_tms_subscriptions (
    company_name text primary key,
    stripe_customer_id text,
    stripe_subscription_id text,
    plan_code text not null default 'starter',
    status text not null default 'none',
    entitlement_state text not null default 'inactive',
    current_period_end timestamptz,
    updated_at timestamptz not null default now()
);

create unique index if not exists starter_tms_subscriptions_customer_idx
    on starter_tms_subscriptions (stripe_customer_id)
    where stripe_customer_id is not null;

create unique index if not exists starter_tms_subscriptions_subscription_idx
    on starter_tms_subscriptions (stripe_subscription_id)
    where stripe_subscription_id is not null;

create index if not exists starter_tms_subscriptions_entitlement_idx
    on starter_tms_subscriptions (company_name, plan_code, status, entitlement_state);

create table if not exists starter_tms_billing_events (
    id uuid primary key,
    user_id uuid,
    company_name text,
    route text not null,
    operation text not null,
    status text not null,
    idempotency_key text,
    stripe_event_id text,
    stripe_event_type text,
    created_at timestamptz not null default now()
);

create unique index if not exists starter_tms_billing_events_stripe_event_idx
    on starter_tms_billing_events (stripe_event_id)
    where stripe_event_id is not null;

create unique index if not exists starter_tms_billing_events_idempotency_idx
    on starter_tms_billing_events (company_name, route, operation, idempotency_key)
    where idempotency_key is not null;

create index if not exists starter_tms_billing_events_company_route_idx
    on starter_tms_billing_events (company_name, route, operation, created_at desc);
