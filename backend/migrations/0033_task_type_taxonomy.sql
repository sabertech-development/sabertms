alter table tasks
    add column if not exists task_type text;

update tasks
set task_type = case
    when source = 'stloads' or title ilike '%stloads%' then 'stloads_sync_issue'
    when title ilike '%rate confirmation%' or title ilike '%rate con%' then 'rate_confirmation'
    when title ilike '%claim%' or title ilike '%os&d%' or title ilike '%osd%' then 'claim_osd_follow_up'
    when entity_type = 'document' or title ilike '%document%' then 'document_request'
    when entity_type in ('accounting', 'invoice') or title ilike '%billing%' then 'billing_review'
    when title ilike '%carrier%' then 'carrier_call'
    when title ilike '%customer%' then 'customer_update'
    when title ilike '%tracking%' or title ilike '%check call%' then 'tracking_check'
    when entity_type = 'exception' or title ilike '%exception%' then 'exception_resolution'
    when entity_type = 'health' or title ilike '%admin%' then 'internal_admin'
    else 'load_follow_up'
end
where task_type is null or trim(task_type) = '';

alter table tasks
    alter column task_type set default 'load_follow_up',
    alter column task_type set not null;

create index if not exists tasks_task_type_btree_idx on tasks(task_type);
