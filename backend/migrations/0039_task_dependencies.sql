create table if not exists task_dependencies (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id),
    depends_on_task_id uuid references tasks(id),
    blocks_entity_type text,
    blocks_entity_id uuid,
    dependency_kind text not null,
    active boolean not null default true,
    created_by_user_id uuid references users(id),
    resolved_by_user_id uuid references users(id),
    resolved_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_dependencies_target_check
        check (depends_on_task_id is not null or (blocks_entity_type is not null and blocks_entity_id is not null)),
    constraint task_dependencies_kind_check
        check (dependency_kind in ('blocks_completion', 'blocks_workflow', 'related'))
);

create index if not exists task_dependencies_company_task_idx
    on task_dependencies(company_name, task_id, active, created_at desc, id);

create index if not exists task_dependencies_company_depends_on_idx
    on task_dependencies(company_name, depends_on_task_id, active, created_at desc, id)
    where depends_on_task_id is not null;

create index if not exists task_dependencies_company_entity_idx
    on task_dependencies(company_name, blocks_entity_type, blocks_entity_id, active, created_at desc, id)
    where blocks_entity_type is not null and blocks_entity_id is not null;

create unique index if not exists task_dependencies_unique_active_idx
    on task_dependencies(company_name, task_id, coalesce(depends_on_task_id, '00000000-0000-0000-0000-000000000000'::uuid), coalesce(blocks_entity_id, '00000000-0000-0000-0000-000000000000'::uuid), coalesce(blocks_entity_type, ''), dependency_kind)
    where active = true;
