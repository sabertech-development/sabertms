create table if not exists operations_legal_holds (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    record_type text not null,
    record_id text not null,
    hold_state text not null,
    hold_type text not null,
    reason text not null,
    release_reason text,
    updated_by uuid not null,
    updated_by_email text not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint operations_legal_holds_state_ck
        check (hold_state in ('active', 'released')),
    constraint operations_legal_holds_type_ck
        check (hold_type in ('litigation', 'claim', 'audit', 'customer_dispute', 'regulatory')),
    constraint operations_legal_holds_record_type_ck
        check (record_type in ('activity', 'audit', 'exception', 'handoff', 'export', 'notification', 'attachment')),
    constraint operations_legal_holds_reason_ck
        check (length(trim(reason)) > 0),
    constraint operations_legal_holds_release_reason_ck
        check (hold_state <> 'released' or release_reason is not null and length(trim(release_reason)) > 0)
);

create unique index if not exists operations_legal_holds_company_record_type_uidx
    on operations_legal_holds (company_name, record_type, record_id, hold_type);

create index if not exists operations_legal_holds_company_record_idx
    on operations_legal_holds (company_name, record_type, record_id, hold_state, updated_at desc);

create index if not exists operations_legal_holds_company_active_idx
    on operations_legal_holds (company_name, hold_type, updated_at desc)
    where hold_state = 'active';
