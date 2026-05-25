alter table tasks
    add column if not exists priority text not null default 'normal',
    add column if not exists queue text,
    add column if not exists source text not null default 'manual',
    add column if not exists created_by_user_id uuid references users(id);

create index if not exists tasks_priority_btree_idx on tasks(priority);
create index if not exists tasks_queue_btree_idx on tasks(queue);
create index if not exists tasks_source_btree_idx on tasks(source);
create index if not exists tasks_created_by_user_id_btree_idx on tasks(created_by_user_id);
