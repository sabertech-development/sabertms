-- Customer portal impersonation sessions.
--
-- Records audited, tenant-scoped admin views into a customer portal user's
-- experience. Sessions are evidence only and do not mutate portal data unless
-- allow_mutation is explicitly enabled.

create table if not exists customer_portal_impersonation_sessions (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    target_portal_user_id uuid not null references customer_portal_users(id) on delete cascade,
    actor_user_id uuid not null references users(id) on delete restrict,
    reason text not null,
    state text not null default 'active',
    mutation_allowed boolean not null default false,
    started_at timestamptz not null default now(),
    ended_at timestamptz,
    ended_by_user_id uuid references users(id) on delete set null,
    end_reason text,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_portal_impersonation_sessions_state_check check (
        state in ('active', 'ended')
    ),
    constraint customer_portal_impersonation_sessions_end_check check (
        state <> 'ended'
        or (ended_at is not null and ended_by_user_id is not null)
    )
);

create index if not exists idx_customer_portal_impersonation_sessions_customer
    on customer_portal_impersonation_sessions(company_name, customer_id, started_at desc);

create index if not exists idx_customer_portal_impersonation_sessions_actor
    on customer_portal_impersonation_sessions(company_name, actor_user_id, started_at desc);

create index if not exists idx_customer_portal_impersonation_sessions_target
    on customer_portal_impersonation_sessions(company_name, target_portal_user_id, started_at desc);

create index if not exists idx_customer_portal_impersonation_sessions_open
    on customer_portal_impersonation_sessions(company_name, customer_id, target_portal_user_id)
    where state = 'active';
