create table if not exists customer_idempotency_keys (
    id uuid primary key,
    user_id uuid not null references users(id) on delete cascade,
    company_name text not null,
    route text not null,
    operation text not null,
    idempotency_key text not null,
    request_hash text not null,
    response_summary jsonb,
    http_status integer,
    completed_at timestamptz,
    expires_at timestamptz not null,
    created_at timestamptz not null default now()
);

create unique index if not exists customer_idempotency_keys_unique_key_idx
    on customer_idempotency_keys(company_name, route, idempotency_key);

create index if not exists customer_idempotency_keys_expiry_idx
    on customer_idempotency_keys(expires_at);

create index if not exists customer_idempotency_keys_company_route_idx
    on customer_idempotency_keys(company_name, route, created_at desc);
