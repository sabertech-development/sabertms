create table if not exists customer_tender_acknowledgments (
    id uuid primary key,
    company_name text not null,
    tender_id uuid not null references customer_tenders(id) on delete cascade,
    trading_partner text not null,
    message_type text not null,
    acknowledgment_state text not null,
    direction text not null,
    control_number text,
    related_response_state text,
    error_reason text,
    payload_reference text,
    actor_user_id uuid references users(id) on delete set null,
    route text not null,
    source text not null default 'saber_tms',
    event_data jsonb not null default '{}'::jsonb,
    acknowledged_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_tender_ack_message_type_chk check (
        message_type in ('997', '999', '824', 'partner_acknowledgment')
    ),
    constraint customer_tender_ack_state_chk check (
        acknowledgment_state in (
            'accepted',
            'accepted_with_errors',
            'rejected',
            'missing',
            'late',
            'duplicate',
            'mismatched',
            'received',
            'warning',
            'timeout'
        )
    ),
    constraint customer_tender_ack_direction_chk check (
        direction in ('inbound', 'outbound')
    )
);

create index if not exists customer_tender_ack_company_tender_idx
    on customer_tender_acknowledgments (company_name, tender_id, acknowledged_at desc, id desc);

create index if not exists customer_tender_ack_company_partner_state_idx
    on customer_tender_acknowledgments (
        company_name,
        lower(trading_partner),
        acknowledgment_state,
        acknowledged_at desc,
        id desc
    );

create index if not exists customer_tender_ack_control_number_idx
    on customer_tender_acknowledgments (company_name, lower(control_number), acknowledged_at desc, id desc)
    where control_number is not null;
