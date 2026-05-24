-- Rollback for backend/migrations/0022_load_assignment.sql.
-- Run only after confirming no active deployment reads or writes load assignees.

drop index if exists loads_company_assigned_user_idx;

alter table loads
    drop column if exists assigned_user_id;
