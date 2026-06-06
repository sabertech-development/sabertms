create table if not exists shipper_merge_records (
    id uuid primary key,
    company_name text not null,
    survivor_shipper_id uuid not null,
    duplicate_shipper_id uuid not null,
    reason text not null check (btrim(reason) <> ''),
    merged_by_user_id uuid,
    affected_loads bigint not null default 0,
    affected_customers bigint not null default 0,
    affected_locations bigint not null default 0,
    affected_contacts bigint not null default 0,
    affected_documents bigint not null default 0,
    affected_tasks bigint not null default 0,
    affected_rules bigint not null default 0,
    affected_defaults bigint not null default 0,
    affected_audit_records bigint not null default 0,
    irreversible boolean not null default true,
    created_at timestamptz not null default now(),
    constraint shipper_merge_records_not_self_chk
        check (survivor_shipper_id <> duplicate_shipper_id),
    constraint shipper_merge_records_irreversible_chk
        check (irreversible)
);

create index if not exists shipper_merge_records_survivor_idx
    on shipper_merge_records(company_name, survivor_shipper_id, created_at desc);

create index if not exists shipper_merge_records_duplicate_idx
    on shipper_merge_records(company_name, duplicate_shipper_id, created_at desc);

-- Rollback: preserve shipper merge records and search_audit_log evidence before
-- rolling forward or restoring any relinked shipper relationships.
