create index if not exists tasks_perf_company_updated_idx
    on tasks(company_name, updated_at desc, id desc);

create index if not exists tasks_perf_company_status_due_idx
    on tasks(company_name, status, due_at asc, updated_at desc, id desc);

create index if not exists tasks_perf_company_queue_priority_idx
    on tasks(company_name, queue, priority, updated_at desc, id desc)
    where queue is not null;

create index if not exists tasks_perf_company_owner_due_idx
    on tasks(company_name, assigned_user_id, due_at asc, updated_at desc, id desc)
    where assigned_user_id is not null;

create index if not exists task_comments_perf_company_task_created_idx
    on task_comments(company_name, task_id, created_at desc, id desc);

create index if not exists search_audit_tasks_perf_company_record_created_idx
    on search_audit_log(company_name, scope, record_id, created_at desc)
    where scope = 'tasks';

create index if not exists task_saved_views_perf_company_role_idx
    on task_saved_views(company_name, role, scope, updated_at desc, view_id);

create index if not exists task_event_outbox_perf_company_delivery_idx
    on task_event_outbox(company_name, delivery_status, next_attempt_at, updated_at desc);
