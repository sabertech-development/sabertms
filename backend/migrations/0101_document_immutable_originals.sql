alter table documents
    add column if not exists original_file_name text,
    add column if not exists content_type text,
    add column if not exists immutable_original_object_key text;

update documents
set original_file_name = coalesce(original_file_name, file_name),
    content_type = coalesce(content_type, 'application/octet-stream'),
    immutable_original_object_key = coalesce(
        immutable_original_object_key,
        'documents/'
            || regexp_replace(lower(coalesce(company_name, 'company')), '[^a-z0-9]+', '_', 'g')
            || '/'
            || id::text
            || '/original/'
            || coalesce(nullif(file_hash, ''), 'unhashed')
    )
where original_file_name is null
   or content_type is null
   or immutable_original_object_key is null;

alter table documents
    alter column original_file_name set not null,
    alter column content_type set not null,
    alter column immutable_original_object_key set not null;

create unique index if not exists documents_immutable_original_object_key_idx
    on documents(company_name, immutable_original_object_key);

create index if not exists documents_original_hash_size_idx
    on documents(company_name, file_hash, file_size_bytes)
    where file_hash is not null;

alter table document_versions
    add column if not exists derived_from_document_id uuid references documents(id) on delete set null,
    add column if not exists immutable_object_key text;

update document_versions
set derived_from_document_id = coalesce(derived_from_document_id, document_id),
    immutable_object_key = coalesce(
        immutable_object_key,
        'documents/'
            || regexp_replace(lower(coalesce(company_name, 'company')), '[^a-z0-9]+', '_', 'g')
            || '/'
            || document_id::text
            || '/versions/'
            || version_number::text
            || '/'
            || id::text
    )
where derived_from_document_id is null
   or immutable_object_key is null;

alter table document_versions
    alter column derived_from_document_id set not null,
    alter column immutable_object_key set not null;

create unique index if not exists document_versions_immutable_object_key_idx
    on document_versions(company_name, immutable_object_key);
