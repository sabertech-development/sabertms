-- Carrier database table foundation.
-- Existing carrier-owned storage is spread across prior migrations for carriers,
-- contacts, documents, compliance, insurance, lanes, packets, rates, workflows,
-- and search_audit_log. This migration fills the remaining durable carrier
-- tables and reinforces company scope on shared tables.

alter table carriers add column if not exists company_name text;
alter table contacts add column if not exists company_name text;
alter table documents add column if not exists company_name text;
alter table search_audit_log add column if not exists company_name text;

alter table carriers drop constraint if exists carriers_company_id_unique;
alter table carriers add constraint carriers_company_id_unique unique (company_name, id);

create table if not exists carrier_equipment (
    id uuid primary key,
    company_name text not null,
    carrier_id uuid not null references carriers(id) on delete cascade,
    equipment_type text not null,
    quantity bigint not null default 0,
    availability_state text not null default 'available',
    temperature_min_f integer,
    temperature_max_f integer,
    capability_notes text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_equipment_type_check check (btrim(equipment_type) <> ''),
    constraint carrier_equipment_quantity_nonnegative check (quantity >= 0),
    constraint carrier_equipment_availability_state_check check (
        availability_state in ('available', 'limited', 'unavailable', 'seasonal', 'unknown')
    ),
    constraint carrier_equipment_temperature_range_check check (
        temperature_min_f is null
        or temperature_max_f is null
        or temperature_min_f <= temperature_max_f
    )
);

create index if not exists carrier_equipment_company_carrier_idx
    on carrier_equipment(company_name, carrier_id, availability_state, equipment_type, updated_at desc, id);

create unique index if not exists carrier_equipment_company_carrier_type_uidx
    on carrier_equipment(company_name, carrier_id, lower(equipment_type));

create table if not exists carrier_performance_snapshots (
    id uuid primary key,
    company_name text not null,
    carrier_id uuid not null references carriers(id) on delete cascade,
    snapshot_period text not null,
    period_start date,
    period_end date,
    loads_completed bigint not null default 0,
    on_time_pickup_rate numeric(5, 2),
    on_time_delivery_rate numeric(5, 2),
    tender_acceptance_rate numeric(5, 2),
    fall_off_rate numeric(5, 2),
    tracking_responsiveness_rate numeric(5, 2),
    claims_count bigint not null default 0,
    incidents_count bigint not null default 0,
    late_paperwork_count bigint not null default 0,
    billing_disputes_count bigint not null default 0,
    revenue_cents bigint,
    cost_cents bigint,
    source text not null default 'system',
    created_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_performance_snapshot_period_check check (
        snapshot_period in ('daily', 'weekly', 'monthly', 'quarterly', 'annual', 'rolling_30', 'rolling_90', 'custom')
    ),
    constraint carrier_performance_snapshot_dates_check check (
        period_start is null or period_end is null or period_start <= period_end
    ),
    constraint carrier_performance_snapshot_counts_check check (
        loads_completed >= 0
        and claims_count >= 0
        and incidents_count >= 0
        and late_paperwork_count >= 0
        and billing_disputes_count >= 0
    ),
    constraint carrier_performance_snapshot_rates_check check (
        (on_time_pickup_rate is null or (on_time_pickup_rate >= 0 and on_time_pickup_rate <= 100))
        and (on_time_delivery_rate is null or (on_time_delivery_rate >= 0 and on_time_delivery_rate <= 100))
        and (tender_acceptance_rate is null or (tender_acceptance_rate >= 0 and tender_acceptance_rate <= 100))
        and (fall_off_rate is null or (fall_off_rate >= 0 and fall_off_rate <= 100))
        and (tracking_responsiveness_rate is null or (tracking_responsiveness_rate >= 0 and tracking_responsiveness_rate <= 100))
    ),
    constraint carrier_performance_snapshot_financials_check check (
        (revenue_cents is null or revenue_cents >= 0)
        and (cost_cents is null or cost_cents >= 0)
    )
);

create index if not exists carrier_performance_snapshots_company_carrier_idx
    on carrier_performance_snapshots(company_name, carrier_id, snapshot_period, period_end desc nulls last, id);

create unique index if not exists carrier_performance_snapshots_company_period_uidx
    on carrier_performance_snapshots(company_name, carrier_id, snapshot_period, coalesce(period_start, '0001-01-01'::date), coalesce(period_end, '0001-01-01'::date));

create table if not exists carrier_notes (
    id uuid primary key,
    company_name text not null,
    carrier_id uuid not null references carriers(id) on delete cascade,
    note_type text not null default 'general',
    body text not null,
    visibility text not null default 'internal',
    pinned boolean not null default false,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_notes_type_not_blank check (btrim(note_type) <> ''),
    constraint carrier_notes_body_not_blank check (btrim(body) <> ''),
    constraint carrier_notes_visibility_check check (
        visibility in ('internal', 'dispatch', 'compliance', 'accounting', 'claims', 'admin')
    )
);

create index if not exists carrier_notes_company_carrier_idx
    on carrier_notes(company_name, carrier_id, pinned desc, updated_at desc, id);

create index if not exists carrier_notes_company_type_idx
    on carrier_notes(company_name, note_type, updated_at desc, id);

create table if not exists carrier_audit_events (
    id uuid primary key,
    company_name text not null,
    carrier_id uuid references carriers(id) on delete set null,
    operation text not null,
    route text,
    actor_user_id uuid,
    actor_email text,
    correlation_id text,
    before_snapshot jsonb,
    after_snapshot jsonb,
    changed_fields jsonb not null default '[]'::jsonb,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint carrier_audit_events_operation_not_blank check (btrim(operation) <> '')
);

create index if not exists carrier_audit_events_company_carrier_idx
    on carrier_audit_events(company_name, carrier_id, created_at desc, id);

create index if not exists carrier_audit_events_company_operation_idx
    on carrier_audit_events(company_name, operation, created_at desc, id);

create index if not exists carrier_audit_events_correlation_idx
    on carrier_audit_events(correlation_id)
    where correlation_id is not null;

-- Rollback: after exporting any carrier_equipment, carrier_performance_snapshots,
-- carrier_notes, and carrier_audit_events records needed for audit retention,
-- drop carrier_audit_events, carrier_notes, carrier_performance_snapshots, and
-- carrier_equipment in that order. Keep company_name columns on shared tables
-- unless the entire tenant-isolation migration series is being rolled back.
