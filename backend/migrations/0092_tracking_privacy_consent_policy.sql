create table if not exists tracking_privacy_consent_policies (
    policy_id uuid primary key default gen_random_uuid(),
    company_name text not null unique,
    collect_driver_contact boolean not null default true,
    collect_device_location boolean not null default true,
    collect_precise_coordinates boolean not null default true,
    precise_coordinates_requires_permission boolean not null default true,
    mask_driver_contact_by_default boolean not null default true,
    mask_precise_coordinates_by_default boolean not null default true,
    consent_required boolean not null default true,
    consent_capture_method text not null default 'carrier_or_driver_acknowledgement',
    retention_days integer not null default 730,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    check (retention_days between 30 and 2555),
    check (consent_capture_method in ('carrier_or_driver_acknowledgement', 'contract', 'customer_policy', 'not_required'))
);

create index if not exists tracking_privacy_consent_policies_company_idx
    on tracking_privacy_consent_policies(company_name, updated_at desc);
