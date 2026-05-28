create table if not exists carrier_authority_verifications (
    carrier_id uuid not null references carriers(id) on delete cascade,
    company_name text not null,
    authority_status text,
    operating_status text,
    safety_rating text,
    out_of_service boolean not null default false,
    out_of_service_reason text,
    verification_source text,
    snapshot_date date,
    manual_override boolean not null default false,
    manual_override_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (carrier_id),
    constraint carrier_authority_status_check check (
        authority_status is null or authority_status in (
            'active',
            'inactive',
            'pending',
            'revoked',
            'out_of_service',
            'not_applicable'
        )
    ),
    constraint carrier_operating_status_check check (
        operating_status is null or operating_status in (
            'authorized',
            'active',
            'inactive',
            'pending',
            'out_of_service',
            'not_applicable'
        )
    ),
    constraint carrier_authority_safety_rating_check check (
        safety_rating is null or safety_rating in (
            'satisfactory',
            'conditional',
            'unsatisfactory',
            'not_rated',
            'review'
        )
    ),
    constraint carrier_authority_source_check check (
        verification_source is null or verification_source in (
            'fmcsa',
            'manual_review',
            'api',
            'document'
        )
    ),
    constraint carrier_authority_override_reason_check check (
        manual_override = false or nullif(trim(manual_override_reason), '') is not null
    )
);

create index if not exists carrier_authority_verifications_company_idx
    on carrier_authority_verifications(company_name, carrier_id);

create index if not exists carrier_authority_verifications_state_idx
    on carrier_authority_verifications(company_name, authority_status, operating_status, out_of_service);
