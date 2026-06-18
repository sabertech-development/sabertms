create table if not exists starter_tms_company_settings (
    company_name text primary key,
    company_display_name text not null,
    primary_contact_name text,
    primary_contact_email text,
    primary_contact_phone text,
    billing_contact_name text,
    billing_contact_email text,
    billing_contact_phone text,
    notifications jsonb not null default '{
        "load_created_email": true,
        "status_update_email": true,
        "support_updates_email": true
    }'::jsonb,
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists starter_tms_settings_audit (
    id uuid primary key,
    company_name text not null,
    user_id uuid references users(id),
    operation text not null,
    route text not null,
    idempotency_key text,
    changed_fields text[] not null default array[]::text[],
    before_values jsonb not null default '{}'::jsonb,
    after_values jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create unique index if not exists starter_tms_settings_audit_company_idempotency_idx
    on starter_tms_settings_audit(company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists starter_tms_settings_audit_company_created_idx
    on starter_tms_settings_audit(company_name, created_at desc);
