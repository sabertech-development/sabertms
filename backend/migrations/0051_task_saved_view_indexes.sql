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
