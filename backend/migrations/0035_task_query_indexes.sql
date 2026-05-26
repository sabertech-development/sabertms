create index if not exists tasks_query_company_status_updated_idx
    on tasks(company_name, status, updated_at desc, id);

create index if not exists tasks_query_company_priority_updated_idx
    on tasks(company_name, priority, updated_at desc, id);

create index if not exists tasks_query_company_owner_updated_idx
    on tasks(company_name, assigned_user_id, updated_at desc, id);

create index if not exists tasks_query_company_queue_updated_idx
    on tasks(company_name, queue, updated_at desc, id)
    where queue is not null;

create index if not exists tasks_query_company_due_updated_idx
    on tasks(company_name, due_at asc, updated_at desc, id)
    where due_at is not null;

create index if not exists tasks_query_company_type_updated_idx
    on tasks(company_name, task_type, updated_at desc, id);

create index if not exists tasks_query_company_related_updated_idx
    on tasks(company_name, entity_type, entity_id, updated_at desc, id);

create index if not exists tasks_query_company_source_ref_updated_idx
    on tasks(company_name, source, source_record_ref, updated_at desc, id)
    where source_record_ref is not null;

create index if not exists tasks_query_company_updated_idx
    on tasks(company_name, updated_at desc, id);

create index if not exists tasks_query_open_idx
    on tasks(company_name, updated_at desc, id)
    where status not in ('completed', 'cancelled', 'closed', 'done');

create index if not exists tasks_query_overdue_idx
    on tasks(company_name, due_at asc, updated_at desc, id)
    where due_at is not null
      and status not in ('completed', 'cancelled', 'closed', 'done');

create index if not exists tasks_query_unassigned_idx
    on tasks(company_name, priority, due_at asc, updated_at desc, id)
    where assigned_user_id is null
      and status not in ('completed', 'cancelled', 'closed', 'done');

create index if not exists tasks_query_escalated_idx
    on tasks(company_name, priority, due_at asc, updated_at desc, id)
    where priority in ('critical', 'high')
       or due_at is not null
       or queue ilike '%escalat%';

create index if not exists tasks_query_sla_overdue_idx
    on tasks(company_name, due_at asc, updated_at desc, id)
    where due_at is not null
      and status not in ('completed', 'cancelled', 'closed', 'done');

create index if not exists tasks_query_sla_stale_idx
    on tasks(company_name, updated_at asc, id)
    where status not in ('completed', 'cancelled', 'closed', 'done');

create index if not exists tasks_query_saved_view_my_open_idx
    on tasks(company_name, assigned_user_id, status, updated_at desc, id)
    where assigned_user_id is not null
      and status not in ('completed', 'cancelled', 'closed', 'done');

create index if not exists tasks_query_saved_view_stloads_issues_idx
    on tasks(company_name, source, task_type, updated_at desc, id)
    where source = 'stloads'
       or task_type = 'stloads_sync_issue';
