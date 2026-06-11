create table if not exists asset_inspection_checklist_templates (
    id uuid primary key,
    company_name text not null,
    template_name text not null,
    template_version integer not null default 1,
    active boolean not null default true,
    asset_type_scope text,
    terminal_scope text,
    jurisdiction_scope text,
    customer_requirement_scope text,
    required_checklist_items jsonb not null,
    notes text,
    supersedes_template_id uuid,
    created_by_user_id uuid,
    created_by text,
    updated_by_user_id uuid,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_inspection_checklist_templates_version_chk check (template_version > 0),
    constraint asset_inspection_checklist_templates_scope_chk check (
        asset_type_scope is not null
        or terminal_scope is not null
        or jurisdiction_scope is not null
        or customer_requirement_scope is not null
    ),
    constraint asset_inspection_checklist_templates_items_array_chk check (
        jsonb_typeof(required_checklist_items) = 'array'
        and jsonb_array_length(required_checklist_items) between 1 and 100
    ),
    constraint asset_inspection_checklist_templates_name_chk check (length(trim(template_name)) > 0)
);

create unique index if not exists asset_inspection_checklist_templates_company_name_version_uidx
    on asset_inspection_checklist_templates (company_name, lower(template_name), template_version);

create index if not exists asset_inspection_checklist_templates_company_active_idx
    on asset_inspection_checklist_templates (company_name, active, updated_at desc);

create index if not exists asset_inspection_checklist_templates_company_scope_idx
    on asset_inspection_checklist_templates (
        company_name,
        lower(coalesce(asset_type_scope, '')),
        lower(coalesce(terminal_scope, '')),
        lower(coalesce(jurisdiction_scope, '')),
        lower(coalesce(customer_requirement_scope, ''))
    );

create index if not exists asset_inspection_checklist_templates_items_gin
    on asset_inspection_checklist_templates using gin (required_checklist_items);
