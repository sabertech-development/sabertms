-- LTL Batch 15B carrier invoice audit, overcharge dispute, and customer
-- rebill controls.
-- Rollback: export tenant-scoped carrier invoice audit rows, overcharge
-- dispute rows, customer rebill rows, linked document ids, duplicate keys,
-- blocker evidence, redaction evidence, billing-state side effects, audit
-- references, and affected route inventory before dropping these additive
-- tables or rolling forward with a compatible application revision.
-- Risk: additive LTL accounting-control storage and billing-readiness
-- blockers only; no STLoads, load board, IBM deployment, or non-LTL order
-- data is rewritten.

create table if not exists ltl_carrier_invoice_audit_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    invoice_id uuid not null,
    carrier text not null,
    control_type text not null default 'intake',
    invoice_state text not null default 'received',
    carrier_invoice_cents bigint not null default 0,
    selected_quote_cents bigint not null default 0,
    tender_cents bigint,
    accessorial_cents bigint not null default 0,
    fuel_cents bigint not null default 0,
    reweigh_reclass_cents bigint not null default 0,
    detention_cents bigint not null default 0,
    storage_cents bigint not null default 0,
    guaranteed_service_cents bigint not null default 0,
    approved_override_cents bigint not null default 0,
    expected_total_cents bigint not null default 0,
    variance_cents bigint not null default 0,
    overcharge_cents bigint not null default 0,
    undercharge_cents bigint not null default 0,
    variance_state text not null default 'not_reviewed',
    manager_approval_state text not null default 'not_required',
    lock_state text not null default 'unlocked',
    document_ids uuid[] not null default '{}',
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    actor_email text,
    reason text,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_carrier_invoice_audit_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_carrier_invoice_audit_carrier_not_blank check (length(trim(carrier)) > 0),
    constraint ltl_carrier_invoice_audit_control_check check (
        control_type in (
            'intake',
            'match',
            'variance_review',
            'approve',
            'reject',
            'dispute',
            'document_link'
        )
    ),
    constraint ltl_carrier_invoice_audit_state_check check (
        invoice_state in ('received', 'matched', 'variance', 'approved', 'rejected', 'disputed')
    ),
    constraint ltl_carrier_invoice_audit_variance_check check (
        variance_state in ('not_reviewed', 'within_threshold', 'over_threshold', 'approved', 'rejected', 'disputed')
    ),
    constraint ltl_carrier_invoice_audit_manager_check check (
        manager_approval_state in ('not_required', 'pending', 'approved', 'rejected')
    ),
    constraint ltl_carrier_invoice_audit_lock_check check (
        lock_state in ('unlocked', 'locked')
    ),
    constraint ltl_carrier_invoice_audit_amounts_non_negative check (
        carrier_invoice_cents >= 0
        and selected_quote_cents >= 0
        and (tender_cents is null or tender_cents >= 0)
        and accessorial_cents >= 0
        and fuel_cents >= 0
        and reweigh_reclass_cents >= 0
        and detention_cents >= 0
        and storage_cents >= 0
        and guaranteed_service_cents >= 0
        and approved_override_cents >= 0
        and expected_total_cents >= 0
        and overcharge_cents >= 0
        and undercharge_cents >= 0
    ),
    constraint ltl_carrier_invoice_audit_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_carrier_invoice_audit_evidence_object check (jsonb_typeof(evidence) = 'object'),
    constraint ltl_carrier_invoice_audit_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_carrier_invoice_audit_company_order_idx
    on ltl_carrier_invoice_audit_controls(company_name, order_id, invoice_state, updated_at desc);

create unique index if not exists ltl_carrier_invoice_audit_invoice_uidx
    on ltl_carrier_invoice_audit_controls(company_name, order_id, invoice_id);

create unique index if not exists ltl_carrier_invoice_audit_duplicate_uidx
    on ltl_carrier_invoice_audit_controls(company_name, order_id, duplicate_key)
    where duplicate_key is not null;

create table if not exists ltl_overcharge_dispute_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    carrier_invoice_audit_id uuid,
    invoice_id uuid,
    carrier text,
    dispute_state text not null default 'draft',
    dispute_amount_cents bigint not null default 0,
    deadline text,
    submitted_at timestamptz,
    carrier_response_state text not null default 'pending',
    carrier_response_cents bigint,
    escalation_state text not null default 'none',
    accounting_hold_state text not null default 'hold',
    document_ids uuid[] not null default '{}',
    provider_evidence jsonb not null default '{}'::jsonb,
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    actor_email text,
    reason text,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_overcharge_dispute_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_overcharge_dispute_state_check check (
        dispute_state in (
            'draft',
            'updated',
            'submitted',
            'carrier_responded',
            'accepted',
            'denied',
            'escalated',
            'closed'
        )
    ),
    constraint ltl_overcharge_dispute_response_check check (
        carrier_response_state in ('pending', 'accepted', 'denied', 'partial', 'no_response')
    ),
    constraint ltl_overcharge_dispute_escalation_check check (
        escalation_state in ('none', 'escalated', 'manager_review')
    ),
    constraint ltl_overcharge_dispute_hold_check check (
        accounting_hold_state in ('none', 'hold', 'released')
    ),
    constraint ltl_overcharge_dispute_amount_non_negative check (
        dispute_amount_cents >= 0 and (carrier_response_cents is null or carrier_response_cents >= 0)
    ),
    constraint ltl_overcharge_dispute_provider_object check (jsonb_typeof(provider_evidence) = 'object'),
    constraint ltl_overcharge_dispute_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_overcharge_dispute_evidence_object check (jsonb_typeof(evidence) = 'object'),
    constraint ltl_overcharge_dispute_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_overcharge_dispute_company_order_idx
    on ltl_overcharge_dispute_controls(company_name, order_id, dispute_state, updated_at desc);

create unique index if not exists ltl_overcharge_dispute_duplicate_uidx
    on ltl_overcharge_dispute_controls(company_name, order_id, duplicate_key)
    where duplicate_key is not null;

create table if not exists ltl_customer_rebill_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    invoice_id uuid,
    source_type text not null default 'manual',
    control_type text not null default 'rebill',
    carrier_cost_delta_cents bigint not null default 0,
    customer_rebill_cents bigint not null default 0,
    credit_cents bigint not null default 0,
    adjustment_cents bigint not null default 0,
    approval_state text not null default 'pending',
    customer_dispute_state text not null default 'none',
    customer_visibility_state text not null default 'internal',
    notification_state text not null default 'not_sent',
    release_state text not null default 'approval_required',
    document_ids uuid[] not null default '{}',
    linked_overcharge_dispute_id uuid,
    linked_claim_id text,
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    actor_email text,
    reason text,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_customer_rebill_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_customer_rebill_source_check check (
        source_type in (
            'accessorial',
            'carrier_invoice_variance',
            'reweigh',
            'reclass',
            'overcharge_dispute',
            'delivery_receipt',
            'claim',
            'customer_contract',
            'manual',
            'credit'
        )
    ),
    constraint ltl_customer_rebill_control_check check (
        control_type in (
            'rebill',
            'approval',
            'approval_approved',
            'approval_rejected',
            'credit',
            'customer_dispute',
            'invoice_adjustment'
        )
    ),
    constraint ltl_customer_rebill_approval_check check (
        approval_state in ('pending', 'approved', 'rejected')
    ),
    constraint ltl_customer_rebill_dispute_check check (
        customer_dispute_state in ('none', 'opened', 'accepted', 'denied', 'closed')
    ),
    constraint ltl_customer_rebill_visibility_check check (
        customer_visibility_state in ('internal', 'customer_visible', 'restricted')
    ),
    constraint ltl_customer_rebill_notification_check check (
        notification_state in ('not_sent', 'ready', 'sent', 'suppressed')
    ),
    constraint ltl_customer_rebill_release_check check (
        release_state in ('approval_required', 'rebill_ready', 'credit_ready', 'disputed', 'blocked', 'released')
    ),
    constraint ltl_customer_rebill_amounts_non_negative check (
        carrier_cost_delta_cents >= 0
        and customer_rebill_cents >= 0
        and credit_cents >= 0
        and adjustment_cents >= 0
    ),
    constraint ltl_customer_rebill_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_customer_rebill_evidence_object check (jsonb_typeof(evidence) = 'object'),
    constraint ltl_customer_rebill_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_customer_rebill_company_order_idx
    on ltl_customer_rebill_controls(company_name, order_id, approval_state, updated_at desc);

create unique index if not exists ltl_customer_rebill_duplicate_uidx
    on ltl_customer_rebill_controls(company_name, order_id, duplicate_key)
    where duplicate_key is not null;
