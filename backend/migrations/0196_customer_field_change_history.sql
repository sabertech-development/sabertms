create table if not exists customer_field_change_history (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    field_name text not null,
    previous_value text,
    new_value text,
    actor_email text,
    changed_at timestamptz not null default now(),
    route text not null,
    operation text not null,
    reason text,
    correlation_id text,
    idempotency_key text,
    created_at timestamptz not null default now(),
    constraint customer_field_change_history_field_required check (length(trim(field_name)) > 0),
    constraint customer_field_change_history_route_required check (length(trim(route)) > 0),
    constraint customer_field_change_history_operation_required check (length(trim(operation)) > 0)
);

create index if not exists idx_customer_field_change_history_customer_time
    on customer_field_change_history (company_name, customer_id, changed_at desc);

create index if not exists idx_customer_field_change_history_field_time
    on customer_field_change_history (company_name, customer_id, field_name, changed_at desc);

create unique index if not exists idx_customer_field_change_history_idempotency
    on customer_field_change_history (company_name, customer_id, field_name, idempotency_key)
    where idempotency_key is not null;
