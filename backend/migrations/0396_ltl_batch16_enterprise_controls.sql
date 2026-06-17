-- LTL Batch 16 enterprise liability, notification, margin, data-quality,
-- closeout, and scope-freeze control ledger.
-- Rollback: export tenant-scoped ltl_enterprise_controls rows, linked order
-- audit references, duplicate keys, blocker evidence, redaction evidence, and
-- closeout side-effect inventory before dropping this additive table or rolling
-- forward with a compatible application revision.
-- Risk: additive LTL control storage only; no STLoads, load board, or non-LTL
-- order data is rewritten. Closeout status updates are application-side effects.

create table if not exists ltl_enterprise_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid references ltl_orders(id) on delete cascade,
    control_domain text not null,
    control_type text not null,
    control_state text not null default 'draft',
    route text not null,
    actor_email text,
    reason text,
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_enterprise_controls_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_enterprise_controls_domain_check check (
        control_domain in ('liability', 'notification', 'margin', 'data_quality', 'closeout', 'freeze')
    ),
    constraint ltl_enterprise_controls_state_check check (
        control_state in (
            'draft',
            'previewed',
            'queued',
            'sent',
            'approved',
            'blocked',
            'ready',
            'remediated',
            'suppressed',
            'reviewed',
            'closed',
            'reopened',
            'accepted',
            'failed'
        )
    ),
    constraint ltl_enterprise_controls_route_not_blank check (length(trim(route)) > 0),
    constraint ltl_enterprise_controls_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_enterprise_controls_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_enterprise_controls_company_order_domain_idx
    on ltl_enterprise_controls(company_name, order_id, control_domain, control_state, created_at desc)
    where order_id is not null;

create index if not exists ltl_enterprise_controls_company_domain_idx
    on ltl_enterprise_controls(company_name, control_domain, control_state, created_at desc);

create unique index if not exists ltl_enterprise_controls_order_duplicate_uidx
    on ltl_enterprise_controls(company_name, order_id, control_domain, duplicate_key)
    where order_id is not null and duplicate_key is not null;

create unique index if not exists ltl_enterprise_controls_global_duplicate_uidx
    on ltl_enterprise_controls(company_name, control_domain, duplicate_key)
    where order_id is null and duplicate_key is not null;
