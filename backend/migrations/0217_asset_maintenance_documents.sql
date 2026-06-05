-- Asset maintenance documents backing GET/PUT /api/assets/:id/maintenance-documents.

create table if not exists asset_maintenance_documents (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    document_id uuid not null references documents(id) on delete restrict,
    document_type text not null,
    repair_order_number text,
    invoice_number text,
    vendor text,
    notes text,
    linked_by_user_id uuid references users(id) on delete set null,
    linked_by text,
    linked_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_maintenance_documents_type_check check (
        document_type in (
            'repair_order',
            'maintenance_invoice',
            'photo',
            'inspection_form',
            'vendor_document'
        )
    )
);

create unique index if not exists asset_maintenance_documents_company_asset_document_idx
    on asset_maintenance_documents (company_name, asset_id, document_id);

create index if not exists asset_maintenance_documents_company_asset_idx
    on asset_maintenance_documents (company_name, asset_id, linked_at desc);

create index if not exists asset_maintenance_documents_company_type_idx
    on asset_maintenance_documents (company_name, document_type, linked_at desc);

create index if not exists asset_maintenance_documents_company_repair_order_idx
    on asset_maintenance_documents (company_name, repair_order_number)
    where repair_order_number is not null;

create index if not exists asset_maintenance_documents_company_invoice_idx
    on asset_maintenance_documents (company_name, invoice_number)
    where invoice_number is not null;
