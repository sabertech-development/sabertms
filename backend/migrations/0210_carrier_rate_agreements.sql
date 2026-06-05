create table if not exists carrier_rate_agreements (
    id uuid primary key,
    company_name text not null,
    carrier_id uuid not null references carriers(id) on delete cascade,
    agreement_type text not null,
    title text not null,
    lane text,
    effective_date text,
    expiration_date text,
    rate_cents bigint,
    accessorial_terms text,
    fuel_expectation text,
    detention_terms text,
    layover_terms text,
    minimum_charge_cents bigint,
    document_id uuid,
    last_quote_load_id uuid,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_rate_agreements_type_check check (
        agreement_type in ('rate_confirmation', 'carrier_agreement', 'contract_lane', 'spot_quote', 'accessorial', 'fuel', 'detention', 'layover', 'minimum_charge')
    ),
    constraint carrier_rate_agreements_title_not_blank check (btrim(title) <> ''),
    constraint carrier_rate_agreements_amount_check check (
        (rate_cents is null or rate_cents >= 0)
        and (minimum_charge_cents is null or minimum_charge_cents >= 0)
    )
);

create index if not exists carrier_rate_agreements_company_carrier_idx
    on carrier_rate_agreements(company_name, carrier_id, updated_at desc, id desc);

create unique index if not exists carrier_rate_agreements_company_carrier_type_lane_uidx
    on carrier_rate_agreements(company_name, carrier_id, agreement_type, lower(coalesce(lane, title)));

create index if not exists carrier_rate_agreements_document_idx
    on carrier_rate_agreements(document_id)
    where document_id is not null;

create index if not exists carrier_rate_agreements_last_quote_load_idx
    on carrier_rate_agreements(last_quote_load_id)
    where last_quote_load_id is not null;
