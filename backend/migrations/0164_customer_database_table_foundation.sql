-- Customer database table foundation hardening.
--
-- This migration is intentionally additive and idempotent. Earlier migrations
-- introduced most customer tables incrementally; this pass normalizes the full
-- customer database surface required by the customer workspace and adds missing
-- company scope, safe customer foreign keys, and rollback guidance.

create table if not exists customers (
    id uuid primary key,
    company_name text not null,
    name text not null,
    status text not null default 'active',
    external_ref text,
    email text,
    phone text,
    owner_user_id uuid,
    credit_status text,
    edi_state text,
    risk_state text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table customers
    add column if not exists company_name text,
    add column if not exists owner_user_id uuid,
    add column if not exists credit_status text,
    add column if not exists edi_state text,
    add column if not exists risk_state text;

update customers
set company_name = 'default'
where company_name is null;

alter table customers
    alter column company_name set not null;

create index if not exists customers_company_name_idx
    on customers (company_name, lower(name));

create index if not exists customers_company_status_idx
    on customers (company_name, status);

create index if not exists customers_company_owner_idx
    on customers (company_name, owner_user_id)
    where owner_user_id is not null;

create index if not exists customers_company_credit_status_idx
    on customers (company_name, credit_status)
    where credit_status is not null;

create index if not exists customers_company_updated_idx
    on customers (company_name, updated_at desc, id);

create index if not exists customers_company_edi_state_idx
    on customers (company_name, edi_state)
    where edi_state is not null;

create index if not exists customers_company_risk_state_idx
    on customers (company_name, risk_state)
    where risk_state is not null;

create table if not exists contacts (
    id uuid primary key,
    company_name text not null,
    entity_type text not null,
    entity_id uuid,
    name text not null,
    email text,
    phone text,
    role text,
    preferred_communication_method text,
    active boolean not null default true,
    do_not_contact boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table contacts
    add column if not exists company_name text,
    add column if not exists preferred_communication_method text,
    add column if not exists active boolean not null default true,
    add column if not exists do_not_contact boolean not null default false;

update contacts
set company_name = 'default'
where company_name is null;

alter table contacts
    alter column company_name set not null;

create index if not exists contacts_company_customer_idx
    on contacts (company_name, entity_id, updated_at desc, id)
    where entity_type = 'customer';

create table if not exists locations (
    id uuid primary key,
    company_name text not null,
    entity_type text,
    entity_id uuid,
    linked_customer_ids uuid[] not null default '{}',
    name text not null,
    city text,
    state text,
    postal_code text,
    country text not null default 'US',
    latitude numeric,
    longitude numeric,
    customer_location_type text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table locations
    add column if not exists company_name text,
    add column if not exists entity_type text,
    add column if not exists entity_id uuid,
    add column if not exists linked_customer_ids uuid[] not null default '{}',
    add column if not exists latitude numeric,
    add column if not exists longitude numeric,
    add column if not exists customer_location_type text;

update locations
set company_name = 'default'
where company_name is null;

alter table locations
    alter column company_name set not null;

create index if not exists locations_company_customer_idx
    on locations (company_name, entity_id, updated_at desc, id)
    where entity_type = 'customer';

create index if not exists locations_company_linked_customers_idx
    on locations using gin (linked_customer_ids);

create table if not exists customer_billing_rules (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null,
    payment_terms text,
    invoice_delivery_method text,
    billing_contact text,
    po_reference_required boolean not null default false,
    reference_requirements text,
    invoice_backup_requirements text,
    consolidated_invoicing boolean not null default false,
    dispute_rules text,
    accessorial_approval_required boolean not null default false,
    accessorial_approval_rules text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create table if not exists customer_document_requirements (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    required_document_types text[] not null default '{}',
    custom_document_requirements text[] not null default '{}',
    closeout_blocking boolean not null default false,
    documents_integration_enabled boolean not null default true,
    loads_closeout_integration_enabled boolean not null default false,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create table if not exists customer_service_rules (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    check_call_frequency_minutes integer,
    customer_update_sla_minutes integer,
    tracking_visibility_required boolean not null default false,
    late_pickup_escalation_minutes integer,
    late_delivery_escalation_minutes integer,
    document_turnaround_sla_hours integer,
    tender_response_sla_minutes integer,
    after_hours_handling text,
    tracking_integration_enabled boolean not null default true,
    tasks_integration_enabled boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create table if not exists customer_tender_rules (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    manual_tender_enabled boolean not null default true,
    edi_tender_enabled boolean not null default false,
    auto_accept_enabled boolean not null default false,
    auto_accept_rules text,
    reject_rules text,
    required_reference_types text[] not null default '{}',
    appointment_requirements text,
    tender_timeout_sla_minutes integer,
    tender_failure_queue text,
    edi_tenders_integration_enabled boolean not null default true,
    loads_integration_enabled boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create table if not exists customer_contracts (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    contract_number text,
    status text not null default 'draft',
    effective_date date,
    expiration_date date,
    owner text,
    lane_count bigint not null default 0,
    approval_state text not null default 'pending',
    document_links uuid[] not null default '{}',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists customer_notes (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    author_user_id uuid not null,
    author_email text not null,
    note_type text not null default 'internal',
    visibility text not null default 'internal',
    body text not null,
    sensitive boolean not null default false,
    task_id uuid,
    load_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists customer_audit_events (
    id uuid primary key,
    company_name text not null,
    customer_id uuid references customers(id) on delete set null,
    actor_user_id uuid,
    actor_email text,
    event_type text not null,
    operation text not null,
    route text,
    result_type text,
    result_id text,
    correlation_id text,
    idempotency_key text,
    before_state jsonb,
    after_state jsonb,
    changed_fields text[] not null default '{}',
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create index if not exists customer_audit_events_company_customer_idx
    on customer_audit_events (company_name, customer_id, created_at desc, id);

create index if not exists customer_audit_events_company_operation_idx
    on customer_audit_events (company_name, operation, created_at desc);

create index if not exists customer_audit_events_correlation_idx
    on customer_audit_events (company_name, correlation_id)
    where correlation_id is not null;

do $$
begin
    if not exists (
        select 1
        from pg_constraint
        where conname = 'customer_billing_rules_customer_fk'
    ) then
        alter table customer_billing_rules
            add constraint customer_billing_rules_customer_fk
            foreign key (customer_id) references customers(id) on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1
        from pg_constraint
        where conname = 'customer_notes_author_user_fk'
    )
    and exists (
        select 1
        from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'users'
    ) then
        alter table customer_notes
            add constraint customer_notes_author_user_fk
            foreign key (author_user_id) references users(id) not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1
        from pg_constraint
        where conname = 'customer_notes_task_fk'
    )
    and exists (
        select 1
        from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'tasks'
    ) then
        alter table customer_notes
            add constraint customer_notes_task_fk
            foreign key (task_id) references tasks(id) on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1
        from pg_constraint
        where conname = 'customer_notes_load_fk'
    )
    and exists (
        select 1
        from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'loads'
    ) then
        alter table customer_notes
            add constraint customer_notes_load_fk
            foreign key (load_id) references loads(id) on delete set null not valid;
    end if;
end $$;

-- Rollback notes:
-- 1. This migration is additive. To rollback the dedicated customer surface,
--    drop customer_audit_events first, then the optional customer_notes foreign
--    key constraints, then customer_notes and the rule/contract tables if no
--    later migration depends on them.
-- 2. Do not drop customers, contacts, or locations during a routine rollback;
--    they are shared network tables. If rollback must remove only this pass,
--    drop the indexes added above and leave the company_name columns in place
--    unless all tenant-scoped customer data has been archived.
-- 3. Safe foreign keys added here can be removed with their explicit constraint
--    names: customer_billing_rules_customer_fk, customer_notes_author_user_fk,
--    customer_notes_task_fk, and customer_notes_load_fk. They are created as
--    NOT VALID to avoid blocking rollout on pre-existing legacy rows; validate
--    them separately after data cleanup.
