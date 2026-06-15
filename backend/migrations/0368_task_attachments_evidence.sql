alter table task_attachments add column if not exists attachment_kind text not null default 'file';
alter table task_attachments add column if not exists source_record_kind text;
alter table task_attachments add column if not exists source_record_id uuid;
alter table task_attachments add column if not exists evidence_reference text;
alter table task_attachments add column if not exists document_state text not null default 'ready';
alter table task_attachments add column if not exists safe_for_download boolean not null default true;

create index if not exists task_attachments_company_source_idx
    on task_attachments(company_name, source_record_kind, source_record_id, created_at desc, id)
    where removed_at is null and source_record_kind is not null;

create index if not exists task_attachments_company_evidence_idx
    on task_attachments(company_name, attachment_kind, document_state, created_at desc, id)
    where removed_at is null;
