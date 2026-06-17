-- Asset data ownership labels.
-- Preserves section-level accountable owner groups and routing for tasks, approvals, data quality, inspector ownership, and audit scopes.

create table if not exists asset_data_ownership_labels (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    section_key text not null,
    accountable_owner_group text not null,
    task_owner_group text not null,
    approval_owner_group text not null,
    data_quality_owner_group text not null,
    audit_owner_group text not null,
    task_route text not null,
    approval_route text not null,
    data_quality_route text not null,
    audit_scope text not null,
    inspector_visible boolean not null default true,
    notes text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_data_ownership_labels_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_data_ownership_labels_section_valid
        check (section_key in ('profile', 'ownership', 'availability', 'assignments', 'maintenance', 'compliance', 'documents', 'telematics_profile', 'terminal', 'tasks', 'approvals', 'data_quality', 'audit')),
    constraint asset_data_ownership_labels_accountable_owner_not_blank
        check (length(trim(accountable_owner_group)) > 0),
    constraint asset_data_ownership_labels_task_owner_not_blank
        check (length(trim(task_owner_group)) > 0),
    constraint asset_data_ownership_labels_approval_owner_not_blank
        check (length(trim(approval_owner_group)) > 0),
    constraint asset_data_ownership_labels_quality_owner_not_blank
        check (length(trim(data_quality_owner_group)) > 0),
    constraint asset_data_ownership_labels_audit_owner_not_blank
        check (length(trim(audit_owner_group)) > 0),
    constraint asset_data_ownership_labels_task_route_not_blank
        check (length(trim(task_route)) > 0),
    constraint asset_data_ownership_labels_approval_route_not_blank
        check (length(trim(approval_route)) > 0),
    constraint asset_data_ownership_labels_quality_route_not_blank
        check (length(trim(data_quality_route)) > 0),
    constraint asset_data_ownership_labels_audit_scope_not_blank
        check (length(trim(audit_scope)) > 0),
    constraint asset_data_ownership_labels_company_asset_section_unique
        unique (company_name, asset_id, section_key)
);

create index if not exists asset_data_ownership_labels_company_asset_idx
    on asset_data_ownership_labels (company_name, asset_id);

create index if not exists asset_data_ownership_labels_company_owner_idx
    on asset_data_ownership_labels (company_name, accountable_owner_group, section_key);

create index if not exists asset_data_ownership_labels_company_quality_idx
    on asset_data_ownership_labels (company_name, data_quality_owner_group, section_key);
