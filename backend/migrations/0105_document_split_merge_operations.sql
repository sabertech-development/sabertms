create table if not exists document_derived_operations (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    operation_type text not null,
    source_document_id uuid references documents(id) on delete restrict,
    result_document_id uuid references documents(id) on delete restrict,
    reason text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_derived_operations_type_check
        check (operation_type in ('split', 'merge')),
    constraint document_derived_operations_source_result_check check (
        (operation_type = 'split' and source_document_id is not null and result_document_id is null)
        or (operation_type = 'merge' and source_document_id is null and result_document_id is not null)
    )
);

create table if not exists document_derived_operation_items (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    operation_id uuid not null references document_derived_operations(id) on delete cascade,
    source_document_id uuid not null references documents(id) on delete restrict,
    result_document_id uuid not null references documents(id) on delete restrict,
    item_order integer not null,
    page_start integer,
    page_end integer,
    created_at timestamptz not null default now(),
    constraint document_derived_operation_items_order_check check (item_order > 0),
    constraint document_derived_operation_items_page_range_check check (
        (page_start is null and page_end is null)
        or (page_start > 0 and page_end >= page_start)
    ),
    unique (company_name, operation_id, item_order)
);

create index if not exists idx_document_derived_operations_company_source
    on document_derived_operations (company_name, source_document_id, created_at desc);

create index if not exists idx_document_derived_operations_company_result
    on document_derived_operations (company_name, result_document_id, created_at desc);

create index if not exists idx_document_derived_operation_items_company_source
    on document_derived_operation_items (company_name, source_document_id, item_order);

create index if not exists idx_document_derived_operation_items_company_result
    on document_derived_operation_items (company_name, result_document_id, item_order);
