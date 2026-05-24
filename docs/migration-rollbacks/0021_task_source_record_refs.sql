-- Rollback for backend/migrations/0021_task_source_record_refs.sql.
-- Run only after confirming no active deployment reads task source_record_ref.

drop index if exists tasks_source_record_ref_idx;

alter table tasks
    drop column if exists source_record_ref;
