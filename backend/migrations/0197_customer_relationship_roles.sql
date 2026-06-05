create table if not exists customer_relationship_roles (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    role_type text not null,
    owner_user_id uuid,
    owner_email text,
    owner_name text,
    owner_queue text,
    routes_tasks boolean not null default false,
    escalation_owner boolean not null default false,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_relationship_roles_type_check
        check (
            role_type in (
                'broker_rep',
                'sales_rep',
                'operations_owner',
                'billing_owner',
                'escalation_owner',
                'executive_sponsor'
            )
        ),
    constraint customer_relationship_roles_owner_check
        check (
            owner_user_id is not null
            or length(trim(coalesce(owner_email, ''))) > 0
            or length(trim(coalesce(owner_name, ''))) > 0
            or length(trim(coalesce(owner_queue, ''))) > 0
        ),
    constraint customer_relationship_roles_company_customer_role_unique unique (
        company_name,
        customer_id,
        role_type
    )
);

create index if not exists idx_customer_relationship_roles_customer
    on customer_relationship_roles (company_name, customer_id);

create index if not exists idx_customer_relationship_roles_task_routing
    on customer_relationship_roles (company_name, customer_id, role_type)
    where routes_tasks = true;

create index if not exists idx_customer_relationship_roles_escalation
    on customer_relationship_roles (company_name, customer_id)
    where escalation_owner = true;
