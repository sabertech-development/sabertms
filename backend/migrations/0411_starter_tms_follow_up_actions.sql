create table if not exists starter_tms_follow_up_actions (
    id uuid primary key,
    company_name text not null,
    load_id uuid not null references loads(id) on delete cascade,
    follow_up_key text not null,
    follow_up_type text not null,
    action text not null,
    status_label text not null,
    acted_by_user_id uuid references users(id) on delete set null,
    idempotency_key text not null,
    created_at timestamptz not null default now(),
    constraint starter_tms_follow_up_actions_company_not_blank check (length(trim(company_name)) > 0),
    constraint starter_tms_follow_up_actions_key_not_blank check (length(trim(follow_up_key)) > 0),
    constraint starter_tms_follow_up_actions_type_check check (
        follow_up_type in (
            'missing_document',
            'check_call',
            'push_failed',
            'customer_update',
            'carrier_follow_up'
        )
    ),
    constraint starter_tms_follow_up_actions_action_check check (action in ('complete', 'dismiss')),
    constraint starter_tms_follow_up_actions_status_check check (status_label in ('Completed', 'Dismissed'))
);

create unique index if not exists starter_tms_follow_up_actions_company_idempotency_uidx
    on starter_tms_follow_up_actions (lower(company_name), idempotency_key);

create index if not exists starter_tms_follow_up_actions_company_key_idx
    on starter_tms_follow_up_actions (company_name, follow_up_key, created_at desc);

create index if not exists starter_tms_follow_up_actions_company_load_idx
    on starter_tms_follow_up_actions (company_name, load_id, created_at desc);
