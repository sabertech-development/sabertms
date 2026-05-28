create table if not exists carrier_packets (
    carrier_id uuid not null references carriers(id) on delete cascade,
    company_name text not null,
    packet_sent boolean not null default false,
    packet_completed boolean not null default false,
    w9_received boolean not null default false,
    insurance_verified boolean not null default false,
    authority_verified boolean not null default false,
    agreement_signed boolean not null default false,
    compliance_approved boolean not null default false,
    payment_setup_complete boolean not null default false,
    tracking_setup_complete boolean not null default false,
    owner_assigned boolean not null default false,
    packet_document_id uuid references documents(id) on delete set null,
    w9_document_id uuid references documents(id) on delete set null,
    insurance_certificate_document_id uuid references documents(id) on delete set null,
    authority_document_id uuid references documents(id) on delete set null,
    carrier_agreement_document_id uuid references documents(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (carrier_id),
    constraint carrier_packet_completed_requires_sent_check check (
        packet_completed = false or packet_sent = true
    ),
    constraint carrier_packet_compliance_requires_core_steps_check check (
        compliance_approved = false
        or (
            w9_received = true
            and insurance_verified = true
            and authority_verified = true
            and agreement_signed = true
        )
    )
);

create index if not exists carrier_packets_company_idx
    on carrier_packets(company_name, carrier_id);

create index if not exists carrier_packets_progress_idx
    on carrier_packets(company_name, compliance_approved, payment_setup_complete, tracking_setup_complete);
