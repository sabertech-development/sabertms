-- LTL quote lifecycle and pickup execution evidence.
-- Rollback: export tenant-scoped quote lifecycle rows, pickup execution rows, selected
-- manual quote links, and matching audit events before dropping the additive tables or
-- re-tightening quote-state constraints.
-- Risk: additive quote/pickup storage plus check-constraint widening for documented LTL quote states.

alter table ltl_order_manual_quotes
    drop constraint if exists ltl_manual_quote_state_check;

alter table ltl_order_manual_quotes
    add constraint ltl_manual_quote_state_check check (
        quote_state in (
            'created',
            'requested',
            'compared',
            'selected',
            'expired',
            'rejected',
            'requote',
            'converted',
            'voided'
        )
    );

create table if not exists ltl_quote_lifecycle (
    id uuid primary key,
    company_name text not null,
    order_id uuid references ltl_orders(id) on delete cascade,
    quote_id text not null,
    quote_state text not null default 'requested',
    carrier_name text not null,
    service_level text not null,
    customer_total_cents bigint not null default 0,
    carrier_cost_cents bigint not null default 0,
    fuel_surcharge_cents bigint not null default 0,
    accessorial_total_cents bigint not null default 0,
    transit_days integer,
    expires_at timestamptz,
    provider_state text not null default 'local',
    approval_state text not null default 'not_required',
    guaranteed_service boolean not null default false,
    volume_quote boolean not null default false,
    dimensional_rating boolean not null default false,
    linear_feet numeric,
    lane_reliability_score integer,
    source text not null default 'operator',
    converted_order_id uuid references ltl_orders(id) on delete set null,
    metadata jsonb not null default '{}'::jsonb,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_quote_lifecycle_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_quote_lifecycle_quote_not_blank check (length(trim(quote_id)) > 0),
    constraint ltl_quote_lifecycle_carrier_not_blank check (length(trim(carrier_name)) > 0),
    constraint ltl_quote_lifecycle_service_not_blank check (length(trim(service_level)) > 0),
    constraint ltl_quote_lifecycle_state_check check (
        quote_state in ('requested', 'compared', 'selected', 'expired', 'rejected', 'requote', 'converted', 'failed')
    ),
    constraint ltl_quote_lifecycle_amounts_non_negative check (
        customer_total_cents >= 0
        and carrier_cost_cents >= 0
        and fuel_surcharge_cents >= 0
        and accessorial_total_cents >= 0
    ),
    constraint ltl_quote_lifecycle_provider_state_check check (
        provider_state in ('local', 'requested', 'available', 'partial', 'failed', 'unavailable', 'disabled')
    ),
    constraint ltl_quote_lifecycle_approval_state_check check (
        approval_state in ('not_required', 'pending', 'approved', 'rejected')
    ),
    constraint ltl_quote_lifecycle_linear_feet_check check (linear_feet is null or linear_feet >= 0),
    constraint ltl_quote_lifecycle_reliability_check check (
        lane_reliability_score is null or (lane_reliability_score >= 0 and lane_reliability_score <= 100)
    )
);

create unique index if not exists ltl_quote_lifecycle_company_quote_uidx
    on ltl_quote_lifecycle(company_name, quote_id);

create index if not exists ltl_quote_lifecycle_company_order_idx
    on ltl_quote_lifecycle(company_name, order_id, quote_state, created_at desc);

create table if not exists ltl_order_pickup_execution_events (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    event_type text not null,
    event_state text not null default 'recorded',
    appointment_id uuid references ltl_order_appointments(id) on delete set null,
    manifest_id uuid,
    document_id uuid,
    reason text,
    timezone text not null default 'America/New_York',
    occurred_at timestamptz not null default now(),
    actor_email text,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint ltl_pickup_execution_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_pickup_execution_event_type_check check (
        event_type in (
            'request',
            'confirm',
            'dock_ready',
            'missed',
            'reschedule',
            'documents',
            'exceptions',
            'manifest',
            'signoff',
            'dock_event',
            'appointment_link'
        )
    ),
    constraint ltl_pickup_execution_event_state_check check (
        event_state in ('recorded', 'scheduled', 'confirmed', 'missed', 'rescheduled', 'blocked', 'linked', 'signed', 'exception')
    ),
    constraint ltl_pickup_execution_timezone_not_blank check (length(trim(timezone)) > 0)
);

create index if not exists ltl_pickup_execution_company_order_idx
    on ltl_order_pickup_execution_events(company_name, order_id, occurred_at desc, created_at desc);

create index if not exists ltl_pickup_execution_company_event_idx
    on ltl_order_pickup_execution_events(company_name, order_id, event_type, event_state);
