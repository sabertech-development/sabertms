-- LTL Batch 15A accessorial evidence, customer visibility, and customer
-- billing controls.
-- Rollback: export tenant-scoped ltl_accessorial_controls and
-- ltl_customer_billing_controls rows, linked order billing-state snapshots,
-- duplicate keys, blocker evidence, redaction evidence, audit references, and
-- affected route inventory before dropping these additive tables or rolling
-- forward with a compatible application revision.
-- Risk: additive LTL control storage and billing-readiness blockers only; no
-- STLoads, load board, IBM deployment, or non-LTL order data is rewritten.

create table if not exists ltl_accessorial_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    accessorial_code text not null,
    accessorial_label text not null,
    accessorial_state text not null default 'requested',
    accessorial_cents bigint,
    billing_handoff_state text not null default 'not_ready',
    customer_visible boolean not null default false,
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    actor_email text,
    reason text,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_accessorial_controls_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_accessorial_controls_code_check check (
        accessorial_code in (
            'liftgate',
            'residential',
            'inside_pickup',
            'inside_delivery',
            'limited_access',
            'appointment',
            'sort_seg',
            'detention',
            'reweigh',
            'reclass',
            'redelivery',
            'storage',
            'notification',
            'fuel',
            'guaranteed_service_failure',
            'manual'
        )
    ),
    constraint ltl_accessorial_controls_state_check check (
        accessorial_state in (
            'requested',
            'approved',
            'rejected',
            'disputed',
            'billed',
            'customer_visible',
            'provider_evidence',
            'billing_ready',
            'blocked'
        )
    ),
    constraint ltl_accessorial_controls_handoff_check check (
        billing_handoff_state in ('not_ready', 'ready', 'handed_off', 'blocked')
    ),
    constraint ltl_accessorial_controls_amount_non_negative check (
        accessorial_cents is null or accessorial_cents >= 0
    ),
    constraint ltl_accessorial_controls_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_accessorial_controls_evidence_object check (jsonb_typeof(evidence) = 'object'),
    constraint ltl_accessorial_controls_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_accessorial_controls_company_order_idx
    on ltl_accessorial_controls(company_name, order_id, accessorial_state, updated_at desc);

create index if not exists ltl_accessorial_controls_customer_visible_idx
    on ltl_accessorial_controls(company_name, order_id, customer_visible, updated_at desc)
    where customer_visible;

create unique index if not exists ltl_accessorial_controls_duplicate_uidx
    on ltl_accessorial_controls(company_name, order_id, duplicate_key)
    where duplicate_key is not null;

create table if not exists ltl_customer_billing_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    control_type text not null,
    billing_terms text,
    payer text,
    billing_account text,
    third_party_payer text,
    invoice_recipient text,
    remittance_profile text,
    tax_jurisdiction text,
    surcharge_visibility text,
    currency text,
    billing_contact_name text,
    billing_contact_email text,
    validation_state text not null default 'pending',
    approval_state text not null default 'pending',
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    actor_email text,
    reason text,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_customer_billing_controls_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_customer_billing_controls_type_check check (
        control_type in (
            'third_party_billing',
            'billing_validation',
            'billing_account_approval',
            'terms_override',
            'customer_billing_rule',
            'tax_surcharge',
            'currency',
            'billing_contact'
        )
    ),
    constraint ltl_customer_billing_controls_terms_check check (
        billing_terms is null or billing_terms in ('prepaid', 'collect', 'third_party')
    ),
    constraint ltl_customer_billing_controls_validation_check check (
        validation_state in ('pending', 'valid', 'invalid', 'approved', 'blocked', 'overridden')
    ),
    constraint ltl_customer_billing_controls_approval_check check (
        approval_state in ('not_required', 'pending', 'approved', 'rejected')
    ),
    constraint ltl_customer_billing_controls_surcharge_check check (
        surcharge_visibility is null or surcharge_visibility in ('internal', 'customer_visible', 'restricted')
    ),
    constraint ltl_customer_billing_controls_currency_check check (
        currency is null or currency ~ '^[A-Z]{3}$'
    ),
    constraint ltl_customer_billing_controls_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_customer_billing_controls_evidence_object check (jsonb_typeof(evidence) = 'object'),
    constraint ltl_customer_billing_controls_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_customer_billing_controls_company_order_idx
    on ltl_customer_billing_controls(company_name, order_id, control_type, updated_at desc);

create index if not exists ltl_customer_billing_controls_validation_idx
    on ltl_customer_billing_controls(company_name, order_id, validation_state, approval_state);

create unique index if not exists ltl_customer_billing_controls_duplicate_uidx
    on ltl_customer_billing_controls(company_name, order_id, duplicate_key)
    where duplicate_key is not null;
