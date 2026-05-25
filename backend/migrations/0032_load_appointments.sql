create table if not exists load_appointments (
    id uuid primary key,
    load_id uuid not null references loads(id) on delete cascade,
    company_name text not null,
    stop_type text not null,
    requested_start_at timestamptz,
    requested_end_at timestamptz,
    confirmed_start_at timestamptz,
    confirmed_end_at timestamptz,
    facility_timezone text not null default 'UTC',
    state text not null default 'requested',
    note text,
    created_by uuid references users(id) on delete set null,
    updated_by uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint load_appointments_stop_type_check check (stop_type in ('pickup', 'delivery')),
    constraint load_appointments_state_check check (state in ('missing', 'requested', 'confirmed', 'changed')),
    constraint load_appointments_requested_window_check check (
        requested_start_at is null or requested_end_at is null or requested_end_at > requested_start_at
    ),
    constraint load_appointments_confirmed_window_check check (
        confirmed_start_at is null or confirmed_end_at is null or confirmed_end_at > confirmed_start_at
    )
);

create index if not exists load_appointments_company_load_stop_idx
    on load_appointments (company_name, load_id, stop_type, state);

create index if not exists load_appointments_company_confirmed_idx
    on load_appointments (company_name, confirmed_start_at, confirmed_end_at)
    where state in ('requested', 'confirmed', 'changed');
