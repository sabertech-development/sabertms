-- Durable detention evaluation state linked to Loads, Tracking, Appointments, and Accounting accessorials.
-- Rollback: drop load_detention_events after exporting any pending detention/accessorial review evidence.

create table if not exists load_detention_events (
    detention_id uuid primary key,
    company_name text not null,
    load_id uuid not null references loads(id) on delete cascade,
    stop_type text not null,
    detention_state text not null,
    dwell_minutes bigint not null default 0,
    billable_minutes bigint not null default 0,
    grace_minutes bigint not null default 120,
    appointment_id uuid references load_appointments(id) on delete set null,
    appointment_start_at timestamptz,
    appointment_end_at timestamptz,
    arrival_event_id uuid references load_events(id) on delete set null,
    departure_event_id uuid references load_events(id) on delete set null,
    detention_start_at timestamptz,
    detention_end_at timestamptz,
    accessorial_event_id uuid references load_events(id) on delete set null,
    accounting_route text,
    note text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint load_detention_events_stop_type_check
        check (stop_type in ('pickup', 'delivery')),
    constraint load_detention_events_state_check
        check (detention_state in (
            'awaiting_arrival',
            'at_risk',
            'accruing',
            'accruing_billable',
            'detention_recorded',
            'billable',
            'no_detention'
        )),
    constraint load_detention_events_minutes_check
        check (dwell_minutes >= 0 and billable_minutes >= 0 and grace_minutes >= 0),
    constraint load_detention_events_window_check
        check (
            detention_start_at is null
            or detention_end_at is null
            or detention_end_at >= detention_start_at
        )
);

create index if not exists load_detention_events_company_load_idx
    on load_detention_events(company_name, load_id, stop_type, created_at desc);

create index if not exists load_detention_events_risk_idx
    on load_detention_events(company_name, detention_state, created_at desc)
    where detention_state in ('at_risk', 'accruing', 'accruing_billable', 'billable');

create index if not exists load_detention_events_tracking_link_idx
    on load_detention_events(company_name, arrival_event_id, departure_event_id)
    where arrival_event_id is not null or departure_event_id is not null;
