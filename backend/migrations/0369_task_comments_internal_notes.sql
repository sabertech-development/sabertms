alter table task_comments add column if not exists visibility text not null default 'internal';
alter table task_comments add column if not exists pinned boolean not null default false;
alter table task_comments add column if not exists resolution_note text;
alter table task_comments add column if not exists edited_at timestamptz;
alter table task_comments add column if not exists edit_count integer not null default 0;
alter table task_comments add column if not exists redacted_at timestamptz;
alter table task_comments add column if not exists redacted_by_user_id uuid references users(id) on delete set null;

alter table task_comments
    drop constraint if exists task_comments_visibility_check;

alter table task_comments
    add constraint task_comments_visibility_check
    check (visibility in ('internal', 'customer_visible', 'carrier_visible', 'accounting_only'));

create table if not exists task_comment_edits (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id) on delete cascade,
    comment_id uuid not null references task_comments(id) on delete cascade,
    edited_by_user_id uuid references users(id) on delete set null,
    before_body text not null,
    after_body text not null,
    before_visibility text not null,
    after_visibility text not null,
    before_pinned boolean not null,
    after_pinned boolean not null,
    before_resolution_note text,
    after_resolution_note text,
    created_at timestamptz not null default now()
);

create index if not exists task_comments_company_task_pinned_idx
    on task_comments(company_name, task_id, pinned desc, created_at asc, id asc);

create index if not exists task_comment_edits_company_comment_idx
    on task_comment_edits(company_name, comment_id, created_at desc, id desc);
