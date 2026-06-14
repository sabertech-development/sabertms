alter table load_exceptions
    add column if not exists root_cause text,
    add column if not exists blocking_state text,
    add column if not exists next_action text,
    add column if not exists sla_at timestamptz,
    add column if not exists audit_reference text;

alter table load_exceptions
    drop constraint if exists load_exceptions_reason_check;

update load_exceptions
set reason_code = case reason_code
    when 'late_pickup' then 'carrier'
    when 'late_delivery' then 'carrier'
    when 'missing_document' then 'documents'
    when 'billing_hold' then 'billing'
    when 'carrier_issue' then 'carrier'
    else reason_code
end,
reason_label = case reason_code
    when 'late_pickup' then 'Carrier'
    when 'late_delivery' then 'Carrier'
    when 'missing_document' then 'Documents'
    when 'billing_hold' then 'Billing'
    when 'carrier_issue' then 'Carrier'
    else reason_label
end
where reason_code in ('late_pickup', 'late_delivery', 'missing_document', 'billing_hold', 'carrier_issue');

alter table load_exceptions
    add constraint load_exceptions_reason_check check (
        reason_code in (
            'carrier',
            'customer',
            'facility',
            'documents',
            'tracking',
            'edi',
            'billing',
            'stloads',
            'compliance',
            'internal_owner',
            'custom'
        )
    );

alter table load_exceptions
    drop constraint if exists load_exceptions_state_check,
    add constraint load_exceptions_state_check check (
        state in ('open', 'blocked', 'escalated', 'resolved')
    );

create unique index if not exists load_exceptions_active_duplicate_idx
    on load_exceptions (
        company_name,
        load_id,
        reason_code,
        coalesce(blocking_state, ''),
        coalesce(root_cause, ''),
        coalesce(next_action, '')
    )
    where state in ('open', 'blocked', 'escalated');

create index if not exists load_exceptions_company_sla_idx
    on load_exceptions (company_name, state, sla_at, severity)
    where state in ('open', 'blocked', 'escalated');
