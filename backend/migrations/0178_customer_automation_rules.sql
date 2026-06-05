-- Customer automation rules.
--
-- Stores tenant-scoped customer automation rules for task creation, customer
-- updates, load blocking, tender handling, document requirements, and escalation.
-- Mutations are admin-only and must be dry-run validated before enabling rules.

create table if not exists customer_automation_rules (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    rule_key text not null,
    rule_type text not null,
    enabled boolean not null default false,
    dry_run_required boolean not null default true,
    dry_run_passed boolean not null default false,
    condition_summary text not null,
    action_summary text not null,
    priority integer not null default 100,
    escalation_minutes integer,
    task_type text,
    document_types text[] not null default '{}'::text[],
    notification_channels text[] not null default '{}'::text[],
    last_dry_run_at timestamptz,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_automation_rules_type_check check (
        rule_type in (
            'auto_task',
            'customer_update',
            'load_blocking',
            'tender_handling',
            'document_requirement',
            'escalation'
        )
    ),
    constraint customer_automation_rules_key_not_blank check (btrim(rule_key) <> ''),
    constraint customer_automation_rules_condition_not_blank check (btrim(condition_summary) <> ''),
    constraint customer_automation_rules_action_not_blank check (btrim(action_summary) <> ''),
    constraint customer_automation_rules_priority_check check (priority >= 0 and priority <= 1000),
    constraint customer_automation_rules_escalation_check check (escalation_minutes is null or escalation_minutes > 0),
    constraint customer_automation_rules_dry_run_required_check check (enabled = false or dry_run_passed = true)
);

create unique index if not exists customer_automation_rules_company_customer_key_idx
    on customer_automation_rules(company_name, customer_id, lower(rule_key));

create index if not exists customer_automation_rules_company_customer_type_idx
    on customer_automation_rules(company_name, customer_id, rule_type, enabled, priority);
