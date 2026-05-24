alter table tasks
    add column if not exists source_record_ref text;

update tasks
set source_record_ref = entity_id::text
where source_record_ref is null
  and entity_id is not null;

create index if not exists tasks_source_record_ref_idx
    on tasks(source_record_ref)
    where source_record_ref is not null;
