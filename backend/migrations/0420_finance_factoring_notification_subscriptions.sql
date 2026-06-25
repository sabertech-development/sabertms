-- Finance Factoring notification subscriptions.
--
-- Stores company-scoped factoring notification routing and preferences for
-- owner, watcher, team, and role recipients. This migration adds no API route,
-- browser route, STLoads mutation, IBM deployment resource, build step, commit,
-- or push.

create table if not exists finance_factoring_notification_subscriptions (
    id uuid primary key,
    company_name text not null,
    owner_user_id uuid not null,
    name text not null,
    event_type text not null,
    target_scope text not null default 'owner',
    target_ref text,
    source_record_kind text,
    source_record_id uuid,
    recipient_routing jsonb not null default '{}'::jsonb,
    preference_metadata jsonb not null default '{}'::jsonb,
    audit_metadata jsonb not null default '{}'::jsonb,
    restricted_payload_allowed boolean not null default false,
    enabled boolean not null default true,
    idempotency_key text,
    version integer not null default 1,
    created_by_user_id uuid not null,
    updated_by_user_id uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table finance_factoring_notification_subscriptions
    add column if not exists company_name text,
    add column if not exists owner_user_id uuid,
    add column if not exists name text,
    add column if not exists event_type text,
    add column if not exists target_scope text not null default 'owner',
    add column if not exists target_ref text,
    add column if not exists source_record_kind text,
    add column if not exists source_record_id uuid,
    add column if not exists recipient_routing jsonb not null default '{}'::jsonb,
    add column if not exists preference_metadata jsonb not null default '{}'::jsonb,
    add column if not exists audit_metadata jsonb not null default '{}'::jsonb,
    add column if not exists restricted_payload_allowed boolean not null default false,
    add column if not exists enabled boolean not null default true,
    add column if not exists idempotency_key text,
    add column if not exists version integer not null default 1,
    add column if not exists created_by_user_id uuid,
    add column if not exists updated_by_user_id uuid,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists updated_at timestamptz not null default now();

do $$
begin
    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_factoring_notification_subscriptions_name_chk'
    ) then
        alter table finance_factoring_notification_subscriptions
            add constraint finance_factoring_notification_subscriptions_name_chk
            check (length(btrim(name)) between 1 and 140)
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_factoring_notification_subscriptions_event_type_chk'
    ) then
        alter table finance_factoring_notification_subscriptions
            add constraint finance_factoring_notification_subscriptions_event_type_chk
            check (
                event_type in (
                    'invoice_eligible',
                    'batch_submitted',
                    'batch_rejected',
                    'batch_funded',
                    'reserve_released',
                    'chargeback_opened',
                    'sync_failed',
                    'cutoff_missed',
                    'approval_needed',
                    'document_missing'
                )
            )
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_factoring_notification_subscriptions_target_scope_chk'
    ) then
        alter table finance_factoring_notification_subscriptions
            add constraint finance_factoring_notification_subscriptions_target_scope_chk
            check (target_scope in ('owner', 'watcher', 'team', 'role'))
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_factoring_notification_subscriptions_source_kind_chk'
    ) then
        alter table finance_factoring_notification_subscriptions
            add constraint finance_factoring_notification_subscriptions_source_kind_chk
            check (
                source_record_kind is null
                or source_record_kind in ('invoice', 'batch', 'factor', 'reserve', 'chargeback', 'sync', 'cutoff', 'document')
            )
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_factoring_notification_subscriptions_version_chk'
    ) then
        alter table finance_factoring_notification_subscriptions
            add constraint finance_factoring_notification_subscriptions_version_chk
            check (version >= 1)
            not valid;
    end if;
end $$;

create index if not exists finance_factoring_notification_subscriptions_company_owner_idx
    on finance_factoring_notification_subscriptions (company_name, owner_user_id, updated_at desc, id);

create index if not exists finance_factoring_notification_subscriptions_company_event_idx
    on finance_factoring_notification_subscriptions (company_name, event_type, enabled, id);

create index if not exists finance_factoring_notification_subscriptions_company_target_idx
    on finance_factoring_notification_subscriptions (company_name, target_scope, target_ref, enabled, id);

create index if not exists finance_factoring_notification_subscriptions_source_record_idx
    on finance_factoring_notification_subscriptions (company_name, source_record_kind, source_record_id, updated_at desc)
    where source_record_id is not null;

create unique index if not exists finance_factoring_notification_subscriptions_idempotency_idx
    on finance_factoring_notification_subscriptions (company_name, idempotency_key)
    where idempotency_key is not null;
