alter table documents
    add column if not exists generated_version integer,
    add column if not exists template_id text,
    add column if not exists source_data_snapshot jsonb not null default '{}'::jsonb,
    add column if not exists generated_at timestamptz,
    add column if not exists generated_by uuid references users(id) on delete set null,
    add column if not exists export_route text,
    add column if not exists download_route text;

alter table documents
    drop constraint if exists documents_generated_version_check;

alter table documents
    add constraint documents_generated_version_check
    check (generated_version is null or generated_version > 0);

alter table documents
    drop constraint if exists documents_generated_snapshot_json_check;

alter table documents
    add constraint documents_generated_snapshot_json_check
    check (jsonb_typeof(source_data_snapshot) = 'object');

create unique index if not exists documents_generated_load_kind_version_uidx
    on documents (company_name, entity_id, document_type, generated_version)
    where entity_type = 'load'
      and source = 'generated_template'
      and generated_version is not null
      and lower(coalesce(status, '')) <> 'removed';

create index if not exists documents_generated_load_updated_idx
    on documents (company_name, entity_id, updated_at desc, id)
    where entity_type = 'load'
      and source = 'generated_template';
