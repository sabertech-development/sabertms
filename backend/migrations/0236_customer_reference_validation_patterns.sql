-- Customer reference validation patterns.

create table if not exists customer_reference_validation_patterns (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    reference_name text not null,
    regex_pattern text,
    min_length integer,
    max_length integer,
    unique_per_load boolean not null default false,
    required_for_new_load boolean not null default true,
    required_for_tender_intake boolean not null default true,
    operator_error_message text,
    effective_start_date date,
    effective_end_date date,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_reference_validation_patterns_name_check
        check (length(trim(reference_name)) > 0),
    constraint customer_reference_validation_patterns_length_check check (
        (min_length is null or min_length >= 0)
        and (max_length is null or max_length >= 0)
        and (min_length is null or max_length is null or min_length <= max_length)
    ),
    constraint customer_reference_validation_patterns_effective_check check (
        effective_end_date is null
        or effective_start_date is null
        or effective_end_date >= effective_start_date
    )
);

create unique index if not exists customer_reference_validation_patterns_name_unique
    on customer_reference_validation_patterns(company_name, customer_id, lower(reference_name));

create index if not exists idx_customer_reference_validation_patterns_customer
    on customer_reference_validation_patterns(company_name, customer_id, lower(reference_name));

create index if not exists idx_customer_reference_validation_patterns_effective
    on customer_reference_validation_patterns(company_name, customer_id, effective_start_date, effective_end_date);
