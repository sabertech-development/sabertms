-- Append-only Saber Tech lead contact history.
-- Contact events are internal CRM evidence for Saber Tech admins and are never
-- exposed to trial/customer users.

create table if not exists saber_admin_lead_contact_events (
    id uuid primary key,
    lead_id uuid not null references saber_admin_trial_leads(id) on delete cascade,
    contact_method text not null,
    contacted_at timestamptz not null,
    outcome text not null,
    contacted_by text not null,
    note_body text not null,
    created_by_user_id uuid references users(id) on delete set null,
    correlation_id text,
    created_at timestamptz not null default now(),
    constraint saber_admin_lead_contact_method_chk check (
        contact_method in (
            'phone',
            'email',
            'meeting',
            'text',
            'demo',
            'voicemail',
            'no_answer'
        )
    )
);

create index if not exists saber_admin_lead_contact_events_lead_idx
    on saber_admin_lead_contact_events (lead_id, contacted_at desc, created_at desc);

create index if not exists saber_admin_lead_contact_events_method_idx
    on saber_admin_lead_contact_events (contact_method, contacted_at desc);

-- Rollback: drop saber_admin_lead_contact_events only before any Saber Tech CRM
-- contact history depends on persisted append-only lead touch evidence.
