alter table documents
    add column if not exists file_hash text,
    add column if not exists file_size_bytes bigint,
    add column if not exists duplicate_of_document_id uuid references documents(id) on delete set null,
    add column if not exists duplicate_marked_by_user_id uuid references users(id) on delete set null,
    add column if not exists duplicate_marked_at timestamptz,
    add column if not exists duplicate_reason text;

create index if not exists documents_duplicate_hash_idx
    on documents(company_name, file_hash)
    where file_hash is not null;

create index if not exists documents_duplicate_entity_type_idx
    on documents(company_name, entity_type, entity_id, document_type, lower(file_name), file_size_bytes, created_at desc, id);

create index if not exists documents_duplicate_of_idx
    on documents(company_name, duplicate_of_document_id, duplicate_marked_at desc)
    where duplicate_of_document_id is not null;
