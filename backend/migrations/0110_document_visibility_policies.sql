create table if not exists document_visibility_policies (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    visibility text not null,
    customer_visible boolean not null default false,
    carrier_visible boolean not null default false,
    driver_visible boolean not null default false,
    accounting_only boolean not null default false,
    compliance_only boolean not null default false,
    blocks_external_share boolean not null default true,
    reason text,
    updated_by_email text not null,
    updated_at timestamptz not null default now(),
    primary key (company_name, document_id),
    constraint document_visibility_policies_visibility_check
        check (visibility in (
            'internal',
            'customer_visible',
            'carrier_visible',
            'driver_visible',
            'accounting_only',
            'compliance_only'
        )),
    constraint document_visibility_policies_flags_check
        check (
            (visibility = 'internal' and not customer_visible and not carrier_visible and not driver_visible and not accounting_only and not compliance_only and blocks_external_share)
            or (visibility = 'customer_visible' and customer_visible and not carrier_visible and not driver_visible and not accounting_only and not compliance_only and not blocks_external_share)
            or (visibility = 'carrier_visible' and carrier_visible and not customer_visible and not driver_visible and not accounting_only and not compliance_only and not blocks_external_share)
            or (visibility = 'driver_visible' and driver_visible and not customer_visible and not carrier_visible and not accounting_only and not compliance_only and not blocks_external_share)
            or (visibility = 'accounting_only' and accounting_only and not customer_visible and not carrier_visible and not driver_visible and not compliance_only and not blocks_external_share)
            or (visibility = 'compliance_only' and compliance_only and not customer_visible and not carrier_visible and not driver_visible and not accounting_only and not blocks_external_share)
        )
);

create index if not exists idx_document_visibility_policies_company_visibility
    on document_visibility_policies (company_name, visibility, updated_at desc);
