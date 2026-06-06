-- Asset inspection workflow backing GET/POST /api/assets/:id/inspections.

create table if not exists asset_inspections (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    inspection_date date not null,
    inspector text not null,
    result text not null,
    defects text,
    next_due_date date,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_inspections_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_inspections_inspector_not_blank check (length(trim(inspector)) > 0),
    constraint asset_inspections_inspector_length check (length(inspector) <= 120),
    constraint asset_inspections_result_check check (
        result in ('passed', 'failed', 'conditional', 'pending', 'expired')
    ),
    constraint asset_inspections_failed_defects_required check (
        result <> 'failed' or length(trim(coalesce(defects, ''))) > 0
    ),
    constraint asset_inspections_defects_length check (defects is null or length(defects) <= 2000),
    constraint asset_inspections_next_due_order check (
        next_due_date is null or next_due_date >= inspection_date
    )
);

create table if not exists asset_inspection_documents (
    id uuid primary key,
    company_name text not null,
    inspection_id uuid not null references asset_inspections(id) on delete cascade,
    asset_id uuid not null references assets(id) on delete cascade,
    document_id uuid not null references documents(id) on delete restrict,
    document_type text not null default 'inspection',
    linked_by_user_id uuid,
    linked_by text,
    linked_at timestamptz not null default now(),
    constraint asset_inspection_documents_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_inspection_documents_type_check check (document_type in ('inspection'))
);

create unique index if not exists asset_inspection_documents_company_inspection_document_idx
    on asset_inspection_documents(company_name, inspection_id, document_id);

create index if not exists asset_inspections_company_asset_date_idx
    on asset_inspections(company_name, asset_id, inspection_date desc, created_at desc);

create index if not exists asset_inspections_company_result_idx
    on asset_inspections(company_name, result, inspection_date desc);

create index if not exists asset_inspection_documents_company_inspection_idx
    on asset_inspection_documents(company_name, inspection_id, linked_at desc);

create index if not exists asset_inspection_documents_company_document_idx
    on asset_inspection_documents(company_name, document_id, linked_at desc);
