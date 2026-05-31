create table if not exists document_external_shares (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    recipient_type text not null,
    recipient text not null,
    channel text not null,
    delivery_state text not null,
    sent_at timestamptz not null default now(),
    actor_email text not null,
    message_id text not null,
    note text,
    redaction_policy text not null,
    watermark_code text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_document_external_shares_company_document
    on document_external_shares (company_name, document_id, sent_at desc);

create index if not exists idx_document_external_shares_company_recipient
    on document_external_shares (company_name, recipient_type, recipient, sent_at desc);
