create table if not exists customer_master_data_governance (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    source_of_truth text not null,
    data_steward text not null,
    accountable_owner text not null,
    governed_fields text[] not null default '{}',
    approval_required boolean not null default true,
    approval_workflow_id uuid references customer_approval_workflows(id) on delete set null,
    last_decision_state text,
    last_decision_at timestamptz,
    last_decision_by text,
    last_decision_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_master_data_governance_company_customer_unique unique (company_name, customer_id),
    constraint customer_master_data_governance_source_required check (length(trim(source_of_truth)) > 0),
    constraint customer_master_data_governance_steward_required check (length(trim(data_steward)) > 0),
    constraint customer_master_data_governance_owner_required check (length(trim(accountable_owner)) > 0),
    constraint customer_master_data_governance_decision_state_check
        check (
            last_decision_state is null
            or last_decision_state in ('pending', 'approved', 'rejected', 'waived')
        )
);

create index if not exists idx_customer_master_data_governance_customer
    on customer_master_data_governance (company_name, customer_id);

create index if not exists idx_customer_master_data_governance_fields
    on customer_master_data_governance using gin (governed_fields);

create index if not exists idx_customer_master_data_governance_approval
    on customer_master_data_governance (company_name, approval_workflow_id)
    where approval_workflow_id is not null;
