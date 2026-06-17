-- LTL Batch 15C POD, OS&D, and reweigh/reclass financial controls.
-- Rollback: export tenant-scoped ltl_pod_osd_controls and
-- ltl_reweigh_reclass_controls rows, duplicate keys, blocker evidence,
-- redaction evidence, document links, claim-state side effects, billing-state
-- side effects, audit references, and affected route inventory before dropping
-- these additive tables or rolling forward with a compatible application
-- revision.
-- Risk: additive LTL accounting control storage and billing-readiness blockers
-- only; no STLoads, load board, IBM deployment, or non-LTL order data is
-- rewritten.

create table if not exists ltl_pod_osd_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    control_type text not null,
    receipt_state text,
    review_state text,
    osd_type text,
    claim_id text,
    document_ids uuid[] not null default '{}',
    photo_ids uuid[] not null default '{}',
    provider_key text,
    customer_visible boolean not null default false,
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    actor_email text,
    reason text,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_pod_osd_controls_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_pod_osd_controls_type_check check (
        control_type in (
            'delivery_receipt',
            'pod_upload',
            'pod_provider_ingestion',
            'delivery_receipt_review',
            'osd_detail',
            'osd_claim_link',
            'osd_shortage',
            'osd_overage',
            'osd_damage',
            'osd_refusal',
            'osd_concealed_damage'
        )
    ),
    constraint ltl_pod_osd_controls_receipt_state_check check (
        receipt_state is null or receipt_state in ('signed', 'short', 'damaged', 'clear', 'refused', 'exception')
    ),
    constraint ltl_pod_osd_controls_review_state_check check (
        review_state is null or review_state in (
            'not_required',
            'pending_review',
            'approved',
            'rejected',
            'quarantined',
            'contradictory'
        )
    ),
    constraint ltl_pod_osd_controls_osd_type_check check (
        osd_type is null or osd_type in (
            'overage',
            'shortage',
            'damage',
            'concealed_damage',
            'refused',
            'lost'
        )
    ),
    constraint ltl_pod_osd_controls_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_pod_osd_controls_evidence_object check (jsonb_typeof(evidence) = 'object'),
    constraint ltl_pod_osd_controls_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_pod_osd_controls_company_order_idx
    on ltl_pod_osd_controls(company_name, order_id, control_type, updated_at desc);

create index if not exists ltl_pod_osd_controls_blocker_idx
    on ltl_pod_osd_controls(company_name, order_id, review_state, customer_visible, updated_at desc);

create unique index if not exists ltl_pod_osd_controls_duplicate_uidx
    on ltl_pod_osd_controls(company_name, order_id, duplicate_key)
    where duplicate_key is not null;

create table if not exists ltl_reweigh_reclass_controls (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    control_type text not null,
    change_type text not null,
    carrier text,
    original_weight_lbs bigint,
    revised_weight_lbs bigint,
    original_class text,
    revised_class text,
    carrier_invoice_delta_cents bigint,
    quote_delta_cents bigint,
    customer_rebill_cents bigint,
    claim_impact_cents bigint,
    margin_impact_cents bigint,
    approval_state text not null default 'pending',
    dispute_state text not null default 'not_disputed',
    customer_approval_state text not null default 'pending',
    accounting_sync_state text not null default 'not_synced',
    document_ids uuid[] not null default '{}',
    customer_visible boolean not null default false,
    blockers jsonb not null default '[]'::jsonb,
    evidence jsonb not null default '{}'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    actor_email text,
    reason text,
    duplicate_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_reweigh_reclass_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_reweigh_reclass_type_check check (
        control_type in (
            'change',
            'packet',
            'decision',
            'dispute',
            'carrier_evidence',
            'customer_approval',
            'billing_impact',
            'document_packet'
        )
    ),
    constraint ltl_reweigh_reclass_change_type_check check (
        change_type in ('reweigh', 'reclass')
    ),
    constraint ltl_reweigh_reclass_approval_check check (
        approval_state in ('pending', 'approved', 'rejected')
    ),
    constraint ltl_reweigh_reclass_dispute_check check (
        dispute_state in ('not_disputed', 'customer_disputed', 'carrier_disputed', 'resolved')
    ),
    constraint ltl_reweigh_reclass_customer_approval_check check (
        customer_approval_state in ('not_required', 'pending', 'approved', 'rejected')
    ),
    constraint ltl_reweigh_reclass_accounting_sync_check check (
        accounting_sync_state in ('not_synced', 'pending', 'synced', 'failed', 'blocked')
    ),
    constraint ltl_reweigh_reclass_weight_positive check (
        (original_weight_lbs is null or original_weight_lbs > 0)
        and (revised_weight_lbs is null or revised_weight_lbs > 0)
    ),
    constraint ltl_reweigh_reclass_blockers_array check (jsonb_typeof(blockers) = 'array'),
    constraint ltl_reweigh_reclass_evidence_object check (jsonb_typeof(evidence) = 'object'),
    constraint ltl_reweigh_reclass_redacted_array check (jsonb_typeof(redacted_fields) = 'array')
);

create index if not exists ltl_reweigh_reclass_company_order_idx
    on ltl_reweigh_reclass_controls(company_name, order_id, control_type, updated_at desc);

create index if not exists ltl_reweigh_reclass_state_idx
    on ltl_reweigh_reclass_controls(company_name, order_id, approval_state, dispute_state, updated_at desc);

create unique index if not exists ltl_reweigh_reclass_duplicate_uidx
    on ltl_reweigh_reclass_controls(company_name, order_id, duplicate_key)
    where duplicate_key is not null;
