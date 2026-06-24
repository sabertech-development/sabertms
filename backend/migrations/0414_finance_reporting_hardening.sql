-- Finance Reporting durable run lifecycle hardening.
--
-- Adds lifecycle metadata and guarded constraints for company-scoped reporting
-- runs. This migration adds no STLoads mutation, IBM deployment resource,
-- build step, commit, or push.

alter table finance_report_runs
    add column if not exists queued_at timestamptz,
    add column if not exists started_at timestamptz,
    add column if not exists failed_at timestamptz,
    add column if not exists expires_at timestamptz,
    add column if not exists failure_code text,
    add column if not exists failure_message_redacted text,
    add column if not exists created_by_user_id uuid,
    add column if not exists cancelled_by_user_id uuid,
    add column if not exists retention_class text not null default 'finance_report_run_7y',
    add column if not exists purge_eligible_after timestamptz,
    add column if not exists legal_hold_active boolean not null default false,
    add column if not exists legal_hold_reason text,
    add column if not exists legal_hold_placed_at timestamptz,
    add column if not exists legal_hold_placed_by_user_id uuid,
    add column if not exists legal_hold_released_at timestamptz,
    add column if not exists legal_hold_released_by_user_id uuid,
    add column if not exists expired_by_policy boolean not null default false;

update finance_report_runs
set queued_at = coalesce(queued_at, created_at),
    started_at = coalesce(started_at, created_at),
    created_by_user_id = coalesce(created_by_user_id, run_by_user_id),
    failure_code = coalesce(failure_code, error_code),
    retention_class = coalesce(retention_class, 'finance_report_run_7y'),
    expires_at = coalesce(expires_at, created_at + interval '2555 days'),
    purge_eligible_after = coalesce(purge_eligible_after, expires_at, created_at + interval '2555 days')
where queued_at is null
   or started_at is null
   or created_by_user_id is null
   or (failure_code is null and error_code is not null)
   or expires_at is null
   or purge_eligible_after is null;

do $$
begin
    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_status_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_status_chk
            check (status in ('queued', 'running', 'completed', 'failed', 'expired', 'cancelled'))
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_redaction_state_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_redaction_state_chk
            check (redaction_state in ('full', 'financial_restricted'))
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_export_formats_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_export_formats_chk
            check (
                cardinality(export_formats) > 0
                and export_formats <@ array['csv']::text[]
            )
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_row_count_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_row_count_chk
            check (row_count >= 0)
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_date_range_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_date_range_chk
            check (date_from is not null and date_to is not null and date_to >= date_from)
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_lifecycle_timestamp_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_lifecycle_timestamp_chk
            check (
                (status = 'queued' and completed_at is null and failed_at is null)
                or (status = 'running' and started_at is not null and completed_at is null and failed_at is null)
                or (status = 'completed' and completed_at is not null)
                or (status = 'failed' and failed_at is not null and failure_code is not null)
                or (status = 'expired' and expires_at is not null)
                or (status = 'cancelled' and cancelled_by_user_id is not null)
            )
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_retention_class_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_retention_class_chk
            check (retention_class in ('finance_report_run_7y', 'finance_report_run_legal_hold'))
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_runs_legal_hold_chk'
    ) then
        alter table finance_report_runs
            add constraint finance_report_runs_legal_hold_chk
            check (
                (legal_hold_active = false and legal_hold_reason is null)
                or (legal_hold_active = true and legal_hold_reason is not null and legal_hold_placed_at is not null)
            )
            not valid;
    end if;
end $$;

create index if not exists finance_report_runs_company_history_idx
    on finance_report_runs (company_name, created_at desc, id);

create index if not exists finance_report_runs_company_report_status_history_idx
    on finance_report_runs (company_name, report_key, status, created_at desc, id);

create index if not exists finance_report_runs_company_expiry_idx
    on finance_report_runs (company_name, expires_at)
    where status in ('completed', 'failed');

create index if not exists finance_report_runs_company_purge_idx
    on finance_report_runs (company_name, purge_eligible_after)
    where legal_hold_active = false;

create index if not exists finance_report_runs_company_legal_hold_idx
    on finance_report_runs (company_name, legal_hold_active, legal_hold_placed_at)
    where legal_hold_active = true;
