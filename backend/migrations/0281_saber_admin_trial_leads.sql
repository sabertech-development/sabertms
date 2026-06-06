-- Additive Saber Tech administrative lead capture for self-registration.
-- This table is internal-admin owned and append-only: duplicate signup attempts
-- must preserve history instead of updating or replacing earlier lead records.

create table if not exists saber_admin_trial_leads (
    id uuid primary key,
    submitted_email text not null,
    normalized_email text not null,
    submitted_phone text,
    normalized_phone text,
    display_name text not null,
    company_name text not null,
    normalized_company_name text not null,
    role_title text,
    source_route text not null default '/signup',
    marketing_contact_consent boolean not null default false,
    phone_contact_consent boolean not null default false,
    privacy_policy_version text,
    trial_status text not null,
    lead_status text not null default 'new',
    lead_owner text,
    lead_contact_state text not null default 'uncontacted',
    contacted_at timestamptz,
    converted_at timestamptz,
    follow_up_at timestamptz,
    do_not_contact boolean not null default false,
    suppression_reason text,
    suppressed_at timestamptz,
    suppressed_by_user_id uuid references users(id) on delete set null,
    retention_classification text not null default 'active_trial_lead_retention',
    created_user_id uuid references users(id) on delete set null,
    duplicate_group_key text not null,
    created_at timestamptz not null default now()
);

create index if not exists saber_admin_trial_leads_normalized_email_idx
    on saber_admin_trial_leads (normalized_email, created_at desc);

create index if not exists saber_admin_trial_leads_normalized_phone_idx
    on saber_admin_trial_leads (normalized_phone, created_at desc)
    where normalized_phone is not null;

create index if not exists saber_admin_trial_leads_company_status_idx
    on saber_admin_trial_leads (normalized_company_name, trial_status, created_at desc);

create index if not exists saber_admin_trial_leads_owner_idx
    on saber_admin_trial_leads (lead_owner, created_at desc)
    where lead_owner is not null;

create index if not exists saber_admin_trial_leads_contact_state_idx
    on saber_admin_trial_leads (lead_contact_state, created_at desc);

create index if not exists saber_admin_trial_leads_lead_status_idx
    on saber_admin_trial_leads (lead_status, created_at desc);

create index if not exists saber_admin_trial_leads_follow_up_idx
    on saber_admin_trial_leads (follow_up_at, created_at desc)
    where follow_up_at is not null;

create index if not exists saber_admin_trial_leads_converted_idx
    on saber_admin_trial_leads (converted_at desc)
    where converted_at is not null;

create index if not exists saber_admin_trial_leads_duplicate_group_idx
    on saber_admin_trial_leads (duplicate_group_key, created_at desc);

create index if not exists saber_admin_trial_leads_suppression_idx
    on saber_admin_trial_leads (do_not_contact, suppressed_at desc, created_at desc)
    where do_not_contact = true;

create index if not exists saber_admin_trial_leads_retention_idx
    on saber_admin_trial_leads (retention_classification, created_at desc);

create table if not exists saber_admin_lead_notes (
    id uuid primary key,
    lead_id uuid not null references saber_admin_trial_leads(id) on delete cascade,
    note_body text not null,
    created_by_user_id uuid references users(id) on delete set null,
    created_at timestamptz not null default now()
);

create index if not exists saber_admin_lead_notes_lead_idx
    on saber_admin_lead_notes (lead_id, created_at desc);

create table if not exists saber_admin_lead_workflow_events (
    id uuid primary key,
    lead_id uuid not null references saber_admin_trial_leads(id) on delete cascade,
    actor_user_id uuid references users(id) on delete set null,
    event_type text not null,
    reason text not null,
    before_state jsonb not null default '{}'::jsonb,
    after_state jsonb not null default '{}'::jsonb,
    task_id uuid,
    correlation_id text,
    created_at timestamptz not null default now()
);

create index if not exists saber_admin_lead_workflow_events_lead_idx
    on saber_admin_lead_workflow_events (lead_id, created_at desc);

-- Rollback: drop saber_admin_trial_leads and its indexes only before any Saber
-- Tech admin center lead workflow depends on persisted registration history.
