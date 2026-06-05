-- Adds company-scoped appointment rules for locations.
-- Rollback: drop indexes, then drop location_appointment_rules.

create table if not exists location_appointment_rules (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    appointment_required boolean not null default false,
    fcfs_allowed boolean not null default false,
    appointment_method text,
    scheduling_lead_time_hours integer,
    reschedule_rules text not null default '{}',
    late_arrival_rules text not null default '{}',
    cutoff_times text not null default '{}',
    check_in_requirements text not null default '{}',
    confirmation_number_required boolean not null default false,
    appointment_contact_id uuid references contacts(id) on delete set null,
    appointment_contact text,
    scheduling_portal_url text,
    credentials_reference text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_appointment_rules_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint location_appointment_rules_method_supported
        check (
            appointment_method is null
            or appointment_method in (
                'phone',
                'email',
                'portal',
                'edi',
                'customer_managed',
                'facility_managed',
                'not_required',
                'fcfs'
            )
        ),
    constraint location_appointment_rules_lead_time_supported
        check (
            scheduling_lead_time_hours is null
            or scheduling_lead_time_hours between 0 and 720
        ),
    constraint location_appointment_rules_portal_url_supported
        check (
            scheduling_portal_url is null
            or scheduling_portal_url like 'https://%'
            or scheduling_portal_url like 'http://%'
        ),
    constraint location_appointment_rules_credentials_reference_safe
        check (
            credentials_reference is null
            or (
                credentials_reference !~* '(password=|passwd=|token=|api_key=|apikey=|client_secret=|username:|login:)'
                and credentials_reference !~ '[[:space:]]'
            )
        ),
    constraint location_appointment_rules_reschedule_json
        check (reschedule_rules::jsonb is not null),
    constraint location_appointment_rules_late_arrival_json
        check (late_arrival_rules::jsonb is not null),
    constraint location_appointment_rules_cutoff_times_json
        check (cutoff_times::jsonb is not null),
    constraint location_appointment_rules_check_in_json
        check (check_in_requirements::jsonb is not null)
);

create unique index if not exists location_appointment_rules_company_location_idx
    on location_appointment_rules (company_name, location_id);

create index if not exists location_appointment_rules_company_updated_idx
    on location_appointment_rules (company_name, updated_at desc);

create index if not exists location_appointment_rules_company_contact_idx
    on location_appointment_rules (company_name, appointment_contact_id)
    where appointment_contact_id is not null;
