create table if not exists shipper_archive_records (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    archive_state text not null
        check (archive_state in ('archived', 'restored', 'superseded')),
    reason text not null check (btrim(reason) <> ''),
    owner text not null check (btrim(owner) <> ''),
    archived_at timestamptz not null default now(),
    restored_at timestamptz,
    restore_reason text,
    restore_status text,
    notes text,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_archive_records_restore_reason_chk
        check (archive_state <> 'restored' or nullif(trim(coalesce(restore_reason, '')), '') is not null),
    constraint shipper_archive_records_restore_status_chk
        check (restore_status is null or restore_status in ('active', 'inactive', 'onboarding', 'needs_review'))
);

create unique index if not exists shipper_archive_records_active_uidx
    on shipper_archive_records(company_name, shipper_id)
    where active and archive_state = 'archived';

create index if not exists shipper_archive_records_shipper_idx
    on shipper_archive_records(company_name, shipper_id, created_at desc);

create index if not exists shipper_archive_records_state_idx
    on shipper_archive_records(company_name, archive_state, active);

-- Rollback: export active archive and restore evidence, then drop shipper_archive_records
-- only after a compatible application revision no longer reads the archive workflow.
