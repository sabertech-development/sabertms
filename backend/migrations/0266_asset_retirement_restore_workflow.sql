-- Asset retired-restore workflow backing POST /api/assets/:id/retirement/restore.
-- Rollback: export restored retirement evidence, restore reasons, restore compliance-readiness confirmations, restored actor metadata, asset availability recalculation evidence, and audit events before dropping these columns.

alter table asset_retirement_records
    add column if not exists restored_at timestamptz,
    add column if not exists restored_by_user_id uuid,
    add column if not exists restored_by text,
    add column if not exists restore_reason text,
    add column if not exists restore_notes text,
    add column if not exists restore_compliance_readiness boolean not null default false;

alter table asset_retirement_records
    add constraint asset_retirement_records_restore_reason_check
        check (restore_reason is null or (length(trim(restore_reason)) > 0 and length(restore_reason) <= 500)),
    add constraint asset_retirement_records_restore_notes_check
        check (restore_notes is null or length(restore_notes) <= 1000);

create index if not exists asset_retirement_records_company_restored_idx
    on asset_retirement_records(company_name, asset_id, restored_at desc)
    where restored_at is not null;

create index if not exists asset_retirement_records_company_restore_actor_idx
    on asset_retirement_records(company_name, restored_by, restored_at desc)
    where restored_by is not null;
