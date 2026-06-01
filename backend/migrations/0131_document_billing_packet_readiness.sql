create table if not exists document_billing_packet_readiness (
    id uuid primary key,
    company_name text not null,
    load_id uuid not null,
    invoice_id uuid,
    packet_state text not null,
    accounting_handoff_allowed boolean not null default false,
    required_document_types text[] not null,
    present_document_types text[] not null default array[]::text[],
    missing_document_types text[] not null default array[]::text[],
    blockers text[] not null default array[]::text[],
    document_count integer not null default 0,
    reason text,
    checked_by_email text not null,
    checked_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_billing_packet_readiness_unique
        unique (company_name, load_id),
    constraint document_billing_packet_readiness_state_check
        check (packet_state in ('billing_ready', 'billing_hold')),
    constraint document_billing_packet_readiness_count_check
        check (document_count >= 0)
);

create index if not exists idx_document_billing_packet_readiness_company_state
    on document_billing_packet_readiness (company_name, packet_state, updated_at desc);
