alter table load_appointments
    add column if not exists facility_constraints text,
    add column if not exists appointment_source text,
    add column if not exists customer_notification_impact text,
    add column if not exists reschedule_history jsonb not null default '[]'::jsonb,
    add column if not exists missed_at timestamptz;

alter table load_appointments
    drop constraint if exists load_appointments_state_check;

alter table load_appointments
    drop constraint if exists load_appointments_reschedule_history_json_check;

alter table load_appointments
    add constraint load_appointments_state_check
    check (state in ('missing', 'requested', 'confirmed', 'changed', 'missed'));

alter table load_appointments
    add constraint load_appointments_reschedule_history_json_check
    check (jsonb_typeof(reschedule_history) = 'array');

create unique index if not exists load_appointments_company_active_stop_uidx
    on load_appointments (company_name, load_id, stop_type)
    where state in ('requested', 'confirmed', 'changed');

create index if not exists load_appointments_company_missed_idx
    on load_appointments (company_name, missed_at desc, load_id)
    where state = 'missed';
