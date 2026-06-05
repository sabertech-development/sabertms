create table if not exists carrier_block_workflows (
    carrier_id uuid primary key references carriers(id) on delete cascade,
    company_name text not null,
    block_state text not null,
    reason text not null,
    owner text,
    effective_at timestamptz not null default now(),
    expires_at timestamptz,
    created_by_user_id uuid,
    created_by_email text,
    restored_at timestamptz,
    restored_by_user_id uuid,
    restored_by_email text,
    restore_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_block_workflows_state_check check (
        block_state in ('blocked', 'do_not_use', 'restored')
    ),
    constraint carrier_block_workflows_reason_check check (btrim(reason) <> ''),
    constraint carrier_block_workflows_expiration_check check (
        expires_at is null or expires_at > effective_at
    ),
    constraint carrier_block_workflows_restore_check check (
        (
            block_state = 'restored'
            and restored_at is not null
            and restore_reason is not null
            and btrim(restore_reason) <> ''
        )
        or (
            block_state in ('blocked', 'do_not_use')
            and restored_at is null
            and restore_reason is null
        )
    )
);

create index if not exists carrier_block_workflows_company_state_idx
    on carrier_block_workflows(company_name, block_state, effective_at desc);

create index if not exists carrier_block_workflows_expiration_idx
    on carrier_block_workflows(company_name, expires_at)
    where expires_at is not null and block_state in ('blocked', 'do_not_use');

create index if not exists carrier_block_workflows_owner_idx
    on carrier_block_workflows(company_name, owner)
    where owner is not null;
