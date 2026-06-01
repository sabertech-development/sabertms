create table if not exists document_claims_packet_readiness (
    id uuid primary key,
    company_name text not null,
    claim_id uuid not null,
    packet_state text not null,
    claim_submission_allowed boolean not null default false,
    required_document_types text[] not null,
    present_document_types text[] not null default array[]::text[],
    missing_document_types text[] not null default array[]::text[],
    blockers text[] not null default array[]::text[],
    deadline date not null,
    deadline_state text not null,
    customer_visible_required boolean not null default false,
    carrier_visible_required boolean not null default false,
    document_count integer not null default 0,
    reason text,
    checked_by_email text not null,
    checked_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_claims_packet_readiness_unique
        unique (company_name, claim_id),
    constraint document_claims_packet_readiness_state_check
        check (packet_state in ('claim_ready', 'claim_hold')),
    constraint document_claims_packet_readiness_deadline_check
        check (deadline_state in ('open', 'missed')),
    constraint document_claims_packet_readiness_count_check
        check (document_count >= 0)
);

create index if not exists idx_document_claims_packet_readiness_company_state
    on document_claims_packet_readiness (company_name, packet_state, updated_at desc);
