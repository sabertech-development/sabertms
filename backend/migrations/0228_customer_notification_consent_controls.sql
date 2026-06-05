create table if not exists customer_notification_consents (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    contact_id uuid,
    communication_preference_id uuid,
    notification_channel text not null,
    consent_state text not null,
    consent_source text,
    consented_at timestamptz,
    revoked_at timestamptz,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_notification_consents_channel_check
        check (notification_channel in ('email', 'sms', 'portal', 'edi', 'automated')),
    constraint customer_notification_consents_state_check
        check (consent_state in ('granted', 'revoked', 'pending', 'not_required'))
);

create unique index if not exists customer_notification_consents_company_customer_channel_contact_uq
    on customer_notification_consents (
        company_name,
        customer_id,
        notification_channel,
        coalesce(contact_id, '00000000-0000-0000-0000-000000000000'::uuid),
        coalesce(communication_preference_id, '00000000-0000-0000-0000-000000000000'::uuid)
    );

create index if not exists customer_notification_consents_company_customer_idx
    on customer_notification_consents (company_name, customer_id, notification_channel);

create index if not exists customer_notification_consents_contact_idx
    on customer_notification_consents (company_name, contact_id)
    where contact_id is not null;

create index if not exists customer_notification_consents_preference_idx
    on customer_notification_consents (company_name, communication_preference_id)
    where communication_preference_id is not null;

create index if not exists customer_notification_consents_state_idx
    on customer_notification_consents (company_name, consent_state, updated_at desc);
