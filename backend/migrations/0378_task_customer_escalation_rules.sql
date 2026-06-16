alter table task_escalation_policies
    add column if not exists match_customer_id uuid,
    add column if not exists match_customer_tier text,
    add column if not exists match_customer_risk text,
    add column if not exists response_window_minutes integer,
    add column if not exists notification_recipient_user_ids uuid[] not null default '{}'::uuid[],
    add column if not exists supervisor_user_id uuid references users(id),
    add column if not exists restricted_visibility boolean not null default false;

create table if not exists task_customer_escalation_profiles (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null,
    customer_tier text not null,
    customer_risk text not null default 'normal',
    response_window_minutes integer,
    supervisor_user_id uuid references users(id),
    notification_recipient_user_ids uuid[] not null default '{}'::uuid[],
    restricted_visibility boolean not null default false,
    active boolean not null default true,
    created_by_user_id uuid references users(id),
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create index if not exists task_escalation_policies_customer_idx
    on task_escalation_policies(company_name, match_customer_id, match_customer_tier, match_customer_risk)
    where active = true;

create index if not exists task_customer_escalation_profiles_company_customer_idx
    on task_customer_escalation_profiles(company_name, customer_id)
    where active = true;

create index if not exists task_customer_escalation_profiles_tier_risk_idx
    on task_customer_escalation_profiles(company_name, customer_tier, customer_risk)
    where active = true;
