create table if not exists customer_onboarding_checklist_templates (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    template_name text not null,
    customer_type text,
    segment_key text,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_onboarding_checklist_templates_name_check
        check (length(trim(template_name)) > 0),
    constraint customer_onboarding_checklist_templates_company_customer_unique
        unique (company_name, customer_id, template_name, customer_type, segment_key)
);

create table if not exists customer_onboarding_checklist_items (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    template_id uuid not null references customer_onboarding_checklist_templates(id) on delete cascade,
    item_key text not null,
    title text not null,
    task_type text not null,
    queue text,
    owner_user_id uuid references users(id) on delete set null,
    due_offset_days integer,
    required boolean not null default true,
    sort_order integer not null default 0,
    created_task_id uuid references tasks(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_onboarding_checklist_items_title_check
        check (length(trim(title)) > 0),
    constraint customer_onboarding_checklist_items_due_offset_check
        check (due_offset_days is null or due_offset_days between -30 and 365),
    constraint customer_onboarding_checklist_items_template_key_unique
        unique (company_name, template_id, item_key)
);

create index if not exists idx_customer_onboarding_checklist_templates_customer
    on customer_onboarding_checklist_templates (company_name, customer_id, active);

create index if not exists idx_customer_onboarding_checklist_templates_target
    on customer_onboarding_checklist_templates (company_name, customer_type, segment_key)
    where active;

create index if not exists idx_customer_onboarding_checklist_items_template
    on customer_onboarding_checklist_items (company_name, template_id, sort_order);

create index if not exists idx_customer_onboarding_checklist_items_task
    on customer_onboarding_checklist_items (company_name, created_task_id)
    where created_task_id is not null;

create index if not exists idx_customer_onboarding_checklist_items_owner
    on customer_onboarding_checklist_items (company_name, owner_user_id)
    where owner_user_id is not null;
