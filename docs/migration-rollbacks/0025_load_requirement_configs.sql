-- Rollback for backend/migrations/0025_load_requirement_configs.sql.
-- Only run after the active Code Engine revision no longer reads or writes load requirement config.

drop index if exists load_requirement_configs_company_updated_idx;
drop table if exists load_requirement_configs;
