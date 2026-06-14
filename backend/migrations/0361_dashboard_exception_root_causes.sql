create table if not exists dashboard_exception_root_causes (
    id uuid primary key,
    company_name text not null,
    exception_id uuid not null,
    root_cause text not null check (
        root_cause in (
            'carrier',
            'customer',
            'facility',
            'document',
            'edi',
            'tracking',
            'billing',
            'internal_owner',
            'integration',
            'compliance',
            'unknown'
        )
    ),
    reason text not null,
    audit_reference text not null,
    created_by_user_id uuid not null references users(id),
    created_at timestamptz not null default now(),
    superseded_at timestamptz
);

create unique index if not exists dashboard_exception_root_causes_active_idx
    on dashboard_exception_root_causes (company_name, exception_id)
    where superseded_at is null;

create index if not exists dashboard_exception_root_causes_exception_idx
    on dashboard_exception_root_causes (exception_id, created_at desc);
