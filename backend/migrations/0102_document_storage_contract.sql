alter table documents
    add column if not exists storage_bucket text,
    add column if not exists storage_object_key text,
    add column if not exists storage_signed_url_policy text,
    add column if not exists storage_encryption text,
    add column if not exists storage_metadata jsonb not null default '{}'::jsonb;

update documents
set storage_bucket = coalesce(storage_bucket, 'sabertms-documents'),
    storage_object_key = coalesce(
        storage_object_key,
        'tenants/'
            || regexp_replace(lower(coalesce(company_name, 'company')), '[^a-z0-9]+', '_', 'g')
            || '/'
            || immutable_original_object_key
    ),
    storage_signed_url_policy = coalesce(storage_signed_url_policy, 'session_scoped_15m'),
    storage_encryption = coalesce(storage_encryption, 'AES256'),
    storage_metadata = coalesce(storage_metadata, '{}'::jsonb)
        || jsonb_build_object(
            'document_id', id::text,
            'content_type', content_type,
            'file_size_bytes', file_size_bytes,
            'file_hash', file_hash,
            'immutable_original', true
        )
where storage_bucket is null
   or storage_object_key is null
   or storage_signed_url_policy is null
   or storage_encryption is null
   or storage_metadata = '{}'::jsonb;

alter table documents
    alter column storage_bucket set not null,
    alter column storage_object_key set not null,
    alter column storage_signed_url_policy set not null,
    alter column storage_encryption set not null;

create unique index if not exists documents_storage_object_key_idx
    on documents(company_name, storage_bucket, storage_object_key);

alter table document_versions
    add column if not exists storage_bucket text,
    add column if not exists storage_object_key text,
    add column if not exists storage_signed_url_policy text,
    add column if not exists storage_encryption text,
    add column if not exists storage_metadata jsonb not null default '{}'::jsonb;

update document_versions
set storage_bucket = coalesce(storage_bucket, 'sabertms-documents'),
    storage_object_key = coalesce(
        storage_object_key,
        'tenants/'
            || regexp_replace(lower(coalesce(company_name, 'company')), '[^a-z0-9]+', '_', 'g')
            || '/'
            || immutable_object_key
    ),
    storage_signed_url_policy = coalesce(storage_signed_url_policy, 'session_scoped_15m'),
    storage_encryption = coalesce(storage_encryption, 'AES256'),
    storage_metadata = coalesce(storage_metadata, '{}'::jsonb)
        || jsonb_build_object(
            'document_id', document_id::text,
            'version_id', id::text,
            'version_number', version_number,
            'content_type', content_type,
            'file_size_bytes', file_size_bytes,
            'immutable_original', false
        )
where storage_bucket is null
   or storage_object_key is null
   or storage_signed_url_policy is null
   or storage_encryption is null
   or storage_metadata = '{}'::jsonb;

alter table document_versions
    alter column storage_bucket set not null,
    alter column storage_object_key set not null,
    alter column storage_signed_url_policy set not null,
    alter column storage_encryption set not null;

create unique index if not exists document_versions_storage_object_key_idx
    on document_versions(company_name, storage_bucket, storage_object_key);
