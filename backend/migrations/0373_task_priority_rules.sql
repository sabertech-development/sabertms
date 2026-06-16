create table if not exists task_priority_rules (
    priority text primary key,
    label text not null,
    rank integer not null,
    sort_bucket text not null,
    escalation_behavior text not null,
    notification_behavior text not null,
    bulk_action_rule text not null,
    downgrade_requires_permission boolean not null default false,
    downgrade_requires_reason boolean not null default false,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_priority_rules_rank_positive check (rank > 0)
);

insert into task_priority_rules (
    priority, label, rank, sort_bucket, escalation_behavior,
    notification_behavior, bulk_action_rule, downgrade_requires_permission,
    downgrade_requires_reason
)
values
    ('normal', 'Normal', 20, 'standard_work',
     'no automatic escalation; due-date escalation policies may still apply',
     'assignment and due-soon notifications only',
     'bulk changes allowed with normal confirmation', false, false),
    ('high', 'High', 50, 'expedited_work',
     'eligible for high-priority escalation windows',
     'notify owner and queue when assigned, due soon, or overdue',
     'bulk downgrade requires review confirmation', false, true),
    ('critical', 'Critical', 100, 'critical_work',
     'immediate supervisor escalation and escalation-policy matching',
     'notify owner, queue, and supervisor channels',
     'bulk downgrade blocked without priority downgrade permission and reason', true, true),
    ('revenue_risk', 'Revenue Risk', 85, 'financial_risk_work',
     'route to billing or accounting escalation when stale or overdue',
     'notify owner and billing queue',
     'bulk downgrade blocked without priority downgrade permission and reason', true, true),
    ('customer_risk', 'Customer Risk', 90, 'customer_risk_work',
     'route to customer-risk supervisor review when stale or overdue',
     'notify owner, customer service queue, and supervisor channels',
     'bulk downgrade blocked without priority downgrade permission and reason', true, true),
    ('sla_risk', 'SLA Risk', 80, 'sla_risk_work',
     'route to SLA escalation when due window is missed or stale',
     'notify owner and queue when due soon, stale, or overdue',
     'bulk downgrade blocked without priority downgrade permission and reason', true, true)
on conflict (priority) do update
set label = excluded.label,
    rank = excluded.rank,
    sort_bucket = excluded.sort_bucket,
    escalation_behavior = excluded.escalation_behavior,
    notification_behavior = excluded.notification_behavior,
    bulk_action_rule = excluded.bulk_action_rule,
    downgrade_requires_permission = excluded.downgrade_requires_permission,
    downgrade_requires_reason = excluded.downgrade_requires_reason,
    active = true,
    updated_at = now();

create index if not exists task_priority_rules_priority_idx
    on task_priority_rules(priority)
    where active = true;

create index if not exists tasks_priority_rules_sort_idx
    on tasks(company_name, priority, due_at asc nulls last, updated_at desc, id)
    where status not in ('completed', 'canceled', 'cancelled', 'archived', 'closed', 'done');
