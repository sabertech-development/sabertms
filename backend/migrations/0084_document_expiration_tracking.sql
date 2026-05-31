create table if not exists document_expirations (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    expiration_date date,
    expiration_status text not null,
    alert_days_before integer not null default 30,
    task_required boolean not null default false,
    task_created_id uuid references tasks(id) on delete set null,
    failure_reason text,
    updated_by_user_id uuid references users(id) on delete set null,
    updated_by_email text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_expirations_status_check check (
        expiration_status in ('missing', 'valid', 'expiring', 'expired')
    ),
    constraint document_expirations_alert_days_check check (
        alert_days_before >= 0 and alert_days_before <= 365
    )
);

create unique index if not exists document_expirations_document_idx
    on document_expirations(company_name, document_id);

create index if not exists document_expirations_status_idx
    on document_expirations(company_name, expiration_status, expiration_date);

create index if not exists document_expirations_task_idx
    on document_expirations(company_name, task_required, task_created_id)
    where task_required = true;
