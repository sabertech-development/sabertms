-- Asset document library backing GET /api/assets/:id/documents.

alter table document_links
    drop constraint if exists document_links_record_type_check;

alter table document_links
    add constraint document_links_record_type_check check (
        linked_record_type in (
            'load',
            'task',
            'invoice',
            'claim',
            'tracking_event',
            'carrier',
            'shipper',
            'location',
            'asset'
        )
    );

create index if not exists asset_document_links_company_record_idx
    on document_links(company_name, linked_record_type, linked_record_id, removed_at, updated_at desc, id)
    where linked_record_type = 'asset';

create index if not exists documents_asset_library_idx
    on documents(company_name, entity_type, entity_id, document_type, updated_at desc, id)
    where entity_type = 'asset';
