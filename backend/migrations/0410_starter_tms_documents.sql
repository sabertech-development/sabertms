create table if not exists starter_tms_documents (
    id uuid primary key,
    company_name text not null,
    load_id uuid not null references loads(id) on delete cascade,
    safe_document_ref text not null,
    intent text not null,
    label text not null,
    file_name text not null,
    content_type text not null,
    file_size_bytes bigint not null,
    scan_state text not null default 'pending_scan',
    packet_state text not null default 'included_in_packet',
    retention_state text not null default 'retained_90_days',
    retention_expires_at timestamptz not null default (now() + interval '90 days'),
    uploaded_by_user_id uuid references users(id) on delete set null,
    idempotency_key text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint starter_tms_documents_company_not_blank check (length(trim(company_name)) > 0),
    constraint starter_tms_documents_ref_not_blank check (length(trim(safe_document_ref)) > 0),
    constraint starter_tms_documents_intent_check check (
        intent in (
            'upload_pod',
            'upload_rate_confirmation',
            'upload_lumper_receipt',
            'upload_scale_ticket',
            'attach_to_starter_load'
        )
    ),
    constraint starter_tms_documents_file_name_not_blank check (length(trim(file_name)) > 0),
    constraint starter_tms_documents_content_type_not_blank check (length(trim(content_type)) > 0),
    constraint starter_tms_documents_file_size_check check (
        file_size_bytes > 0 and file_size_bytes <= 10485760
    ),
    constraint starter_tms_documents_scan_state_check check (
        scan_state in ('pending_scan', 'scan_clean', 'scan_unavailable', 'scan_failed')
    ),
    constraint starter_tms_documents_packet_state_check check (
        packet_state in ('included_in_packet', 'waiting_for_scan', 'blocked')
    ),
    constraint starter_tms_documents_retention_state_check check (
        retention_state in ('retained_90_days', 'retention_pending', 'expired')
    )
);

create unique index if not exists starter_tms_documents_company_idempotency_uidx
    on starter_tms_documents (company_name, idempotency_key);

create unique index if not exists starter_tms_documents_company_ref_uidx
    on starter_tms_documents (company_name, safe_document_ref);

create index if not exists starter_tms_documents_company_load_idx
    on starter_tms_documents (company_name, load_id, created_at desc, id);

create index if not exists starter_tms_documents_company_scan_idx
    on starter_tms_documents (company_name, scan_state, updated_at desc);
