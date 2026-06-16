-- Asset record locking behavior.
-- Preserves tenant-scoped conflict detection, overwrite warnings, and both versions when concurrent edits occur.

create table if not exists asset_record_locks (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    locked_section text not null,
    lock_version bigint not null,
    locked_by text not null,
    lock_reason text not null,
    conflict_detected boolean not null default false,
    newer_data_preserved boolean not null default false,
    preserved_version jsonb not null default '{}'::jsonb,
    warning_message text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_record_locks_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_record_locks_section_valid
        check (locked_section in ('profile', 'assignments', 'maintenance', 'compliance', 'documents', 'telematics_profile', 'holds')),
    constraint asset_record_locks_version_non_negative
        check (lock_version >= 0),
    constraint asset_record_locks_locked_by_not_blank
        check (length(trim(locked_by)) > 0),
    constraint asset_record_locks_reason_not_blank
        check (length(trim(lock_reason)) > 0),
    constraint asset_record_locks_preserve_conflicts
        check (not conflict_detected or newer_data_preserved),
    constraint asset_record_locks_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_record_locks_company_asset_idx
    on asset_record_locks (company_name, asset_id);

create index if not exists asset_record_locks_company_section_idx
    on asset_record_locks (company_name, locked_section, conflict_detected);
