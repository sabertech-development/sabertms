-- Customer external identifiers.
--
-- Stores tenant-scoped customer identifiers from external systems. Identifier
-- values are permission-gated and every mutation is auditable.

create table if not exists customer_external_identifiers (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    identifier_type text not null,
    identifier_value text not null,
    display_label text,
    restricted boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_external_identifiers_type_check check (
        identifier_type in (
            'accounting_system',
            'edi_partner',
            'crm',
            'stloads',
            'portal',
            'legacy_import'
        )
    ),
    constraint customer_external_identifiers_value_not_blank check (btrim(identifier_value) <> '')
);

create unique index if not exists customer_external_identifiers_company_customer_type_idx
    on customer_external_identifiers(company_name, customer_id, identifier_type);

create unique index if not exists customer_external_identifiers_company_type_value_idx
    on customer_external_identifiers(company_name, identifier_type, lower(identifier_value));

create index if not exists customer_external_identifiers_company_customer_idx
    on customer_external_identifiers(company_name, customer_id);
