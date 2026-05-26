create table if not exists task_comment_mentions (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id),
    comment_id uuid not null references task_comments(id),
    mentioned_user_id uuid not null references users(id),
    mentioned_email text not null,
    created_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    unique (company_name, comment_id, mentioned_user_id)
);

create index if not exists task_comment_mentions_company_task_idx
    on task_comment_mentions (company_name, task_id, created_at desc);

create index if not exists task_comment_mentions_user_idx
    on task_comment_mentions (company_name, mentioned_user_id, created_at desc);
