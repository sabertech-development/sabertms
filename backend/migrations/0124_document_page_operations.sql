alter table document_derived_operations
    drop constraint if exists document_derived_operations_type_check;

alter table document_derived_operations
    add constraint document_derived_operations_type_check
    check (operation_type in ('split', 'merge', 'page_operations'));

alter table document_derived_operations
    drop constraint if exists document_derived_operations_source_result_check;

alter table document_derived_operations
    add constraint document_derived_operations_source_result_check check (
        (operation_type = 'split' and source_document_id is not null and result_document_id is null)
        or (operation_type = 'merge' and source_document_id is null and result_document_id is not null)
        or (operation_type = 'page_operations' and source_document_id is not null and result_document_id is not null)
    );

alter table document_derived_operation_items
    add column if not exists operation_action text;

alter table document_derived_operation_items
    add column if not exists rotation_degrees integer;

alter table document_derived_operation_items
    add column if not exists target_order integer;

alter table document_derived_operation_items
    add column if not exists page_document_type text;

alter table document_derived_operation_items
    drop constraint if exists document_derived_operation_items_action_check;

alter table document_derived_operation_items
    add constraint document_derived_operation_items_action_check check (
        operation_action is null
        or operation_action in ('rotate', 'reorder', 'remove_blank', 'mark_range')
    );

alter table document_derived_operation_items
    drop constraint if exists document_derived_operation_items_rotation_check;

alter table document_derived_operation_items
    add constraint document_derived_operation_items_rotation_check check (
        rotation_degrees is null
        or rotation_degrees in (90, 180, 270)
    );

alter table document_derived_operation_items
    drop constraint if exists document_derived_operation_items_target_order_check;

alter table document_derived_operation_items
    add constraint document_derived_operation_items_target_order_check check (
        target_order is null
        or target_order > 0
    );

create index if not exists idx_document_derived_operations_company_type
    on document_derived_operations (company_name, operation_type, created_at desc);
