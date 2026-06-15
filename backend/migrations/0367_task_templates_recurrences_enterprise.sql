alter table task_templates add column if not exists approval_status text not null default 'approved';
alter table task_templates add column if not exists scope text not null default 'operations';
alter table task_templates add column if not exists default_owner_user_id uuid references users(id);
alter table task_templates add column if not exists default_team text;
alter table task_templates add column if not exists checklist_items jsonb not null default '[]'::jsonb;
alter table task_templates add column if not exists source_module text not null default 'tasks';
alter table task_templates add column if not exists template_version integer not null default 1;
alter table task_templates add column if not exists sla_minutes integer;

alter table task_recurrences add column if not exists default_owner_user_id uuid references users(id);
alter table task_recurrences add column if not exists source_module text not null default 'tasks';
alter table task_recurrences add column if not exists template_version integer not null default 1;

create index if not exists task_templates_company_source_version_idx
    on task_templates(company_name, source_module, template_version desc, updated_at desc, id);

create index if not exists task_templates_company_owner_idx
    on task_templates(company_name, default_owner_user_id, updated_at desc, id)
    where default_owner_user_id is not null;

create index if not exists task_recurrences_company_owner_idx
    on task_recurrences(company_name, default_owner_user_id, next_run_at asc, id)
    where default_owner_user_id is not null;
