-- Shipper database table foundation.
-- Existing Shipper-owned storage is spread across prior migrations for the
-- base shippers table, customer links, pickup locations, pickup/access/rule
-- tables, documents, load defaults, and workflow records. This migration fills
-- the remaining durable Shipper-owned tables and reinforces company scope on
-- the shared contact path used by Shipper contacts.

alter table shippers add column if not exists company_name text;
alter table contacts add column if not exists company_name text;
alter table search_audit_log add column if not exists company_name text;

alter table shippers drop constraint if exists shippers_company_id_unique;
alter table shippers add constraint shippers_company_id_unique unique (company_name, id);

create index if not exists contacts_shipper_company_entity_idx
    on contacts(company_name, entity_id, active, updated_at desc, id)
    where entity_type = 'shipper';

create index if not exists contacts_shipper_company_role_idx
    on contacts(company_name, entity_id, lower(coalesce(role, '')), active, id)
    where entity_type = 'shipper';

create table if not exists shipper_notes (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    note_type text not null default 'general',
    body text not null,
    visibility text not null default 'internal',
    pinned boolean not null default false,
    created_by uuid references users(id) on delete set null,
    updated_by uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_notes_type_not_blank check (btrim(note_type) <> ''),
    constraint shipper_notes_body_not_blank check (btrim(body) <> ''),
    constraint shipper_notes_visibility_check check (
        visibility in ('internal', 'dispatch', 'customer_service', 'accounting', 'compliance', 'admin')
    )
);

create index if not exists shipper_notes_company_shipper_idx
    on shipper_notes(company_name, shipper_id, pinned desc, updated_at desc, id);

create index if not exists shipper_notes_company_type_idx
    on shipper_notes(company_name, note_type, updated_at desc, id);

create table if not exists shipper_performance_snapshots (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    snapshot_period text not null,
    period_start date,
    period_end date,
    pickup_count bigint not null default 0,
    on_time_pickup_rate numeric(5, 2),
    missed_pickup_rate numeric(5, 2),
    average_dwell_minutes bigint,
    detention_incident_count bigint not null default 0,
    appointment_compliance_rate numeric(5, 2),
    document_complete_rate numeric(5, 2),
    rejected_driver_count bigint not null default 0,
    blocked_load_count bigint not null default 0,
    data_quality_issue_count bigint not null default 0,
    source text not null default 'system',
    created_by uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_performance_snapshot_period_check check (
        snapshot_period in ('daily', 'weekly', 'monthly', 'quarterly', 'annual', 'rolling_30', 'rolling_90', 'custom')
    ),
    constraint shipper_performance_snapshot_dates_check check (
        period_start is null or period_end is null or period_start <= period_end
    ),
    constraint shipper_performance_snapshot_counts_check check (
        pickup_count >= 0
        and detention_incident_count >= 0
        and rejected_driver_count >= 0
        and blocked_load_count >= 0
        and data_quality_issue_count >= 0
        and (average_dwell_minutes is null or average_dwell_minutes >= 0)
    ),
    constraint shipper_performance_snapshot_rates_check check (
        (on_time_pickup_rate is null or (on_time_pickup_rate >= 0 and on_time_pickup_rate <= 100))
        and (missed_pickup_rate is null or (missed_pickup_rate >= 0 and missed_pickup_rate <= 100))
        and (appointment_compliance_rate is null or (appointment_compliance_rate >= 0 and appointment_compliance_rate <= 100))
        and (document_complete_rate is null or (document_complete_rate >= 0 and document_complete_rate <= 100))
    )
);

create index if not exists shipper_performance_snapshots_company_shipper_idx
    on shipper_performance_snapshots(company_name, shipper_id, snapshot_period, period_end desc nulls last, id);

create unique index if not exists shipper_performance_snapshots_company_period_uidx
    on shipper_performance_snapshots(company_name, shipper_id, snapshot_period, coalesce(period_start, '0001-01-01'::date), coalesce(period_end, '0001-01-01'::date));

create table if not exists shipper_audit_events (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid references shippers(id) on delete set null,
    operation text not null,
    route text,
    actor_user_id uuid references users(id) on delete set null,
    actor_email text,
    correlation_id text,
    before_snapshot jsonb,
    after_snapshot jsonb,
    changed_fields jsonb not null default '[]'::jsonb,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint shipper_audit_events_operation_not_blank check (btrim(operation) <> '')
);

create index if not exists shipper_audit_events_company_shipper_idx
    on shipper_audit_events(company_name, shipper_id, created_at desc, id);

create index if not exists shipper_audit_events_company_operation_idx
    on shipper_audit_events(company_name, operation, created_at desc, id);

create index if not exists shipper_audit_events_correlation_idx
    on shipper_audit_events(correlation_id)
    where correlation_id is not null;

-- Rollback: after exporting any shipper_audit_events, shipper_notes, and
-- shipper_performance_snapshots records needed for audit retention,
-- drop shipper_audit_events, shipper_notes, and shipper_performance_snapshots
-- in that order. Keep company_name columns and the contacts Shipper indexes
-- unless the entire tenant-isolation migration series is being rolled back.
