create table if not exists customer_security_incidents (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    incident_key text not null,
    title text not null,
    owner_user_id uuid,
    severity text not null,
    affected_systems text[] not null default '{}'::text[],
    status text not null,
    resolution text,
    details text,
    portal_user_ids uuid[] not null default '{}'::uuid[],
    api_subscription_ids uuid[] not null default '{}'::uuid[],
    audit_event_ids uuid[] not null default '{}'::uuid[],
    task_ids uuid[] not null default '{}'::uuid[],
    opened_at timestamptz,
    resolved_at timestamptz,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_security_incidents_severity_check
        check (severity in ('low', 'medium', 'high', 'critical')),
    constraint customer_security_incidents_status_check
        check (status in ('open', 'investigating', 'contained', 'resolved', 'closed'))
);

create unique index if not exists customer_security_incidents_company_customer_key_uq
    on customer_security_incidents (company_name, customer_id, lower(incident_key));

create index if not exists customer_security_incidents_customer_idx
    on customer_security_incidents (company_name, customer_id, severity, status);

create index if not exists customer_security_incidents_owner_idx
    on customer_security_incidents (company_name, owner_user_id)
    where owner_user_id is not null;

create index if not exists customer_security_incidents_status_idx
    on customer_security_incidents (company_name, status, updated_at desc);
