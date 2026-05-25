-- Rollback only after active application revisions no longer read or write
-- load requirement reference rule columns.

alter table load_requirement_configs
    drop column if exists customer_reference_rules;

alter table load_requirement_configs
    drop column if exists required_reference_types;
