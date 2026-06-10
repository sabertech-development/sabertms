-- LTL execution v1 production spine.
-- Rollback: export tenant-scoped LTL manual quotes, tender attempts, tracking events,
-- document links, lifecycle rows, and audit evidence before dropping these additive tables.
-- Risk: additive route storage plus check-constraint widening for documented v1 states.

alter table ltl_orders
    drop constraint if exists ltl_orders_status_check;

alter table ltl_orders
    add constraint ltl_orders_status_check check (
        status in (
            'draft',
            'rated',
            'carrier_selected',
            'tendered',
            'booked',
            'pickup_scheduled',
            'picked_up',
            'in_transit',
            'out_for_delivery',
            'delivered',
            'exception',
            'billing_hold',
            'billing_ready',
            'billed',
            'closed',
            'canceled'
        )
    );

alter table ltl_order_tender_state
    drop constraint if exists ltl_tender_state_check;

alter table ltl_order_tender_state
    add constraint ltl_tender_state_check check (
        tender_state in (
            'not_tendered',
            'pending',
            'queued',
            'sent',
            'accepted',
            'rejected',
            'failed',
            'retried',
            'canceled',
            'expired'
        )
    );

create table if not exists ltl_order_manual_quotes (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    carrier_id uuid,
    carrier_name text not null,
    service_level text not null,
    linehaul_cents bigint not null default 0,
    fuel_cents bigint not null default 0,
    accessorial_cents bigint not null default 0,
    total_cost_cents bigint not null default 0,
    customer_revenue_cents bigint not null default 0,
    margin_cents bigint not null default 0,
    expires_at timestamptz,
    transit_days integer,
    notes text,
    quote_state text not null default 'created',
    selected_at timestamptz,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_manual_quote_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_manual_quote_carrier_not_blank check (length(trim(carrier_name)) > 0),
    constraint ltl_manual_quote_service_not_blank check (length(trim(service_level)) > 0),
    constraint ltl_manual_quote_amounts_non_negative check (
        linehaul_cents >= 0
        and fuel_cents >= 0
        and accessorial_cents >= 0
        and total_cost_cents >= 0
        and customer_revenue_cents >= 0
    ),
    constraint ltl_manual_quote_state_check check (
        quote_state in ('created', 'selected', 'expired', 'voided')
    )
);

create index if not exists ltl_manual_quotes_company_order_idx
    on ltl_order_manual_quotes(company_name, order_id, created_at desc);

create unique index if not exists ltl_manual_quotes_company_order_selected_uidx
    on ltl_order_manual_quotes(company_name, order_id)
    where quote_state = 'selected';

create table if not exists ltl_order_tenders (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    tender_state text not null,
    provider_handoff_state text not null default 'local_recorded',
    carrier_id uuid,
    carrier_name text,
    selected_quote_id uuid references ltl_order_manual_quotes(id) on delete set null,
    retry_parent_tender_id uuid references ltl_order_tenders(id) on delete set null,
    attempt_number integer not null default 1,
    reason text,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_tenders_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_tenders_attempt_positive check (attempt_number > 0),
    constraint ltl_tenders_state_check check (
        tender_state in ('pending', 'sent', 'accepted', 'rejected', 'failed', 'retried', 'canceled', 'expired')
    ),
    constraint ltl_tenders_provider_handoff_check check (
        provider_handoff_state in ('local_recorded', 'pending_external', 'sent_external', 'failed_external')
    )
);

create index if not exists ltl_tenders_company_order_idx
    on ltl_order_tenders(company_name, order_id, created_at desc);

create table if not exists ltl_order_tracking_events (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    event_type text not null,
    source text not null default 'operator',
    event_at timestamptz not null,
    notes text,
    location_name text,
    city text,
    state text,
    correlation_id text,
    actor_user_id uuid,
    actor_email text,
    created_at timestamptz not null default now(),
    constraint ltl_tracking_event_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_tracking_event_type_check check (
        event_type in (
            'pickup_scheduled',
            'picked_up',
            'terminal_arrival',
            'terminal_departure',
            'in_transit',
            'out_for_delivery',
            'delivery_attempted',
            'delivered',
            'exception',
            'pod_received'
        )
    )
);

create index if not exists ltl_tracking_events_company_order_idx
    on ltl_order_tracking_events(company_name, order_id, event_at desc, created_at desc);

create index if not exists ltl_tracking_events_company_correlation_idx
    on ltl_order_tracking_events(company_name, correlation_id)
    where correlation_id is not null;
