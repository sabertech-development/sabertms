-- Durable shipper block workflow state.
-- Rollback: drop shipper_block_records after exporting active block and restore audit evidence.

create table if not exists shipper_block_records (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    block_state text not null,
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
    constraint shipper_block_records_state_chk
        check (block_state in ('active', 'restored', 'expired', 'superseded')),
    constraint shipper_block_records_reason_chk
        check (nullif(trim(reason), '') is not null),
    constraint shipper_block_records_owner_chk
        check (nullif(trim(owner), '') is not null),
    constraint shipper_block_records_restore_reason_chk
        check (block_state <> 'restored' or nullif(trim(coalesce(restore_reason, '')), '') is not null),
    constraint shipper_block_records_date_window_chk
        check (expires_at is null or expires_at >= effective_date)
);

create unique index if not exists shipper_block_records_active_uidx
    on shipper_block_records(company_name, shipper_id)
    where active;

create index if not exists shipper_block_records_company_shipper_idx
    on shipper_block_records(company_name, shipper_id, block_state, effective_date desc, created_at desc);

create index if not exists shipper_block_records_owner_idx
    on shipper_block_records(company_name, owner, block_state, effective_date desc)
    where active;
