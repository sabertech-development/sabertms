create table if not exists operations_handoffs (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    shift_name text not null,
    from_owner text not null,
    to_owner text not null,
    note text not null,
    unresolved_blockers text[] not null default array[]::text[],
    next_actions text[] not null default array[]::text[],
    created_by uuid not null,
    created_by_email text not null,
    correlation_id text,
    created_at timestamptz not null default now()
);

create table if not exists operations_handoff_related_records (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    handoff_id uuid not null references operations_handoffs(id) on delete cascade,
    record_type text not null,
    record_id text not null,
    route text not null,
    created_at timestamptz not null default now(),
    constraint operations_handoff_related_record_type_ck
        check (record_type in ('load', 'task', 'edi_tender', 'tracking', 'document', 'ltl_order', 'exception', 'load_board', 'carrier', 'customer'))
);

create index if not exists operations_handoffs_company_created_idx
    on operations_handoffs (company_name, created_at desc, id);

create index if not exists operations_handoffs_company_owner_idx
    on operations_handoffs (company_name, from_owner, to_owner, created_at desc);

create index if not exists operations_handoff_related_records_record_idx
    on operations_handoff_related_records (company_name, record_type, record_id, created_at desc);

create index if not exists operations_handoff_related_records_handoff_idx
    on operations_handoff_related_records (company_name, handoff_id);
