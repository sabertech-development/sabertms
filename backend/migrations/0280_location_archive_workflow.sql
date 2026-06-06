-- Durable Location archive workflow state.
--
-- Rollback: export active location archive evidence and search_audit_log rows for
-- route POST /api/locations/:id/archive and
-- POST /api/locations/:id/archive/restore, restore affected
-- locations.status/status_reason/owner from the exported evidence, then drop
-- location_archive_records.

create table if not exists location_archive_records (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    archive_state text not null,
    reason text not null,
    owner text not null,
    archived_at timestamptz not null default now(),
    restored_at timestamptz,
    restore_reason text,
    restore_status text,
    notes text,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_archive_records_state_check
        check (archive_state in ('active', 'restored', 'superseded')),
    constraint location_archive_records_reason_check
        check (length(btrim(reason)) > 0),
    constraint location_archive_records_owner_check
        check (length(btrim(owner)) > 0),
    constraint location_archive_records_restore_reason_check
        check (archive_state <> 'restored' or length(btrim(coalesce(restore_reason, ''))) > 0),
    constraint location_archive_records_restored_at_check
        check (archive_state <> 'restored' or restored_at is not null),
    constraint location_archive_records_restore_status_check
        check (restore_status is null or restore_status in ('active', 'inactive', 'needs_review', 'geocode_review'))
);

create unique index if not exists location_archive_records_active_uidx
    on location_archive_records (company_name, location_id)
    where active and archive_state = 'active';

create index if not exists location_archive_records_company_location_idx
    on location_archive_records (company_name, location_id, archive_state, archived_at desc, created_at desc);

create index if not exists location_archive_records_owner_idx
    on location_archive_records (company_name, owner, archive_state, archived_at desc)
    where active;

create index if not exists location_archive_records_state_idx
    on location_archive_records (company_name, archive_state, active);
