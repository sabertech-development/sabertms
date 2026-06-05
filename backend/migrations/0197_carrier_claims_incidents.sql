create table if not exists carrier_claims_incidents (
    id uuid primary key,
    company_name text not null,
    carrier_id uuid not null references carriers(id) on delete cascade,
    record_type text not null,
    claim_number text,
    title text not null,
    severity text not null,
    status text not null,
    owner text,
    load_id uuid,
    document_id uuid,
    task_id uuid,
    amount_cents bigint,
    description text,
    resolution text,
    occurred_on text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_claims_incidents_type_check check (
        record_type in ('claim', 'incident', 'damage_report', 'accident', 'service_failure')
    ),
    constraint carrier_claims_incidents_severity_check check (
        severity in ('low', 'medium', 'high', 'critical')
    ),
    constraint carrier_claims_incidents_status_check check (
        status in ('open', 'investigating', 'carrier_review', 'customer_review', 'resolved', 'closed', 'denied')
    ),
    constraint carrier_claims_incidents_amount_check check (
        amount_cents is null or amount_cents >= 0
    ),
    constraint carrier_claims_incidents_title_not_blank check (btrim(title) <> '')
);

create index if not exists carrier_claims_incidents_company_carrier_idx
    on carrier_claims_incidents(company_name, carrier_id, updated_at desc, id desc);

create unique index if not exists carrier_claims_incidents_company_carrier_claim_uidx
    on carrier_claims_incidents(company_name, carrier_id, record_type, lower(claim_number))
    where claim_number is not null;

create index if not exists carrier_claims_incidents_load_idx
    on carrier_claims_incidents(load_id)
    where load_id is not null;

create index if not exists carrier_claims_incidents_document_idx
    on carrier_claims_incidents(document_id)
    where document_id is not null;

create index if not exists carrier_claims_incidents_task_idx
    on carrier_claims_incidents(task_id)
    where task_id is not null;
