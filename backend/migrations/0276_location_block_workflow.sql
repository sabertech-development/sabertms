-- Durable Location blocked workflow state.
--
-- Rollback: export active location block evidence and search_audit_log rows for
-- route POST /api/locations/:id/block and POST /api/locations/:id/block/restore,
-- then drop location_block_records. The locations.status values must be restored
-- from the exported evidence before the table is removed.

create table if not exists location_block_records (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    block_state text not null default 'active',
    reason text not null,
    owner text not null,
    effective_date date not null,
    expires_at date,
    active boolean not null default true,
    restored_at timestamptz,
    restore_reason text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_block_records_state_check
        check (block_state in ('active', 'restored', 'superseded')),
    constraint location_block_records_reason_check
        check (length(btrim(reason)) > 0),
    constraint location_block_records_owner_check
        check (length(btrim(owner)) > 0),
    constraint location_block_records_expiration_check
        check (expires_at is null or expires_at >= effective_date),
    constraint location_block_records_restore_check
        check (
            (block_state = 'active' and restored_at is null and restore_reason is null and active)
            or (block_state = 'restored' and restored_at is not null and not active)
            or (block_state = 'superseded' and restored_at is null and not active)
        )
);

create unique index if not exists location_block_records_active_uidx
    on location_block_records (company_name, location_id)
    where active;

create index if not exists location_block_records_company_location_idx
    on location_block_records (company_name, location_id, effective_date desc, created_at desc);

create index if not exists location_block_records_owner_idx
    on location_block_records (company_name, owner, active, effective_date desc);
