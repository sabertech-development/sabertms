alter table load_requirement_configs
    add column if not exists required_reference_types jsonb not null default '[]'::jsonb;

alter table load_requirement_configs
    add column if not exists customer_reference_rules jsonb not null default '[]'::jsonb;
