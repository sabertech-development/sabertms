create table if not exists document_stloads_syncs (
    id uuid primary key,
    company_name text not null,
    stloads_load_id text not null,
    load_id uuid not null references loads(id) on delete cascade,
    synced_at timestamptz not null,
    document_count integer not null default 0,
    synced_by_user_id uuid references users(id) on delete set null,
    synced_by_email text not null,
    created_at timestamptz not null default now()
);

create table if not exists document_stloads_sync_items (
    id uuid primary key,
    company_name text not null,
    sync_id uuid not null references document_stloads_syncs(id) on delete cascade,
    document_id uuid references documents(id) on delete cascade,
    stloads_load_id text not null,
    stloads_document_id text not null,
    stloads_url text,
    stloads_updated_at timestamptz,
    action text not null,
    created_at timestamptz not null default now(),
    constraint document_stloads_sync_items_action_check check (
        action in ('imported', 'duplicate_skipped')
    )
);

create unique index if not exists document_stloads_sync_items_company_document_uidx
    on document_stloads_sync_items(company_name, stloads_document_id)
    where document_id is not null;

create index if not exists document_stloads_syncs_company_load_idx
    on document_stloads_syncs(company_name, load_id, synced_at desc, id);

create index if not exists document_stloads_sync_items_company_load_idx
    on document_stloads_sync_items(company_name, stloads_load_id, created_at desc, id);

create index if not exists document_stloads_documents_company_external_idx
    on documents(company_name, external_source_id)
    where source = 'stloads' and external_source_id is not null;
