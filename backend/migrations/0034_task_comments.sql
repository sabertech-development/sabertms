create table if not exists task_comments (
    id uuid primary key,
    task_id uuid not null references tasks(id) on delete cascade,
    company_name text not null,
    author_user_id uuid references users(id) on delete set null,
    body text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_comments_body_not_blank check (length(trim(body)) > 0)
);

create index if not exists task_comments_company_task_created_idx
    on task_comments(company_name, task_id, created_at asc, id asc);

create index if not exists task_comments_author_created_idx
    on task_comments(author_user_id, created_at desc)
    where author_user_id is not null;
