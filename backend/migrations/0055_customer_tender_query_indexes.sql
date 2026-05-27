alter table customer_tenders
    add column if not exists response_deadline_at timestamptz,
    add column if not exists owner text,
    add column if not exists pickup_window_start timestamptz,
    add column if not exists pickup_window_end timestamptz,
    add column if not exists delivery_window_start timestamptz,
    add column if not exists delivery_window_end timestamptz,
    add column if not exists lane text,
    add column if not exists mode text,
    add column if not exists equipment text,
    add column if not exists validation_state text,
    add column if not exists pricing_state text,
    add column if not exists capacity_state text,
    add column if not exists duplicate_state text,
    add column if not exists edi_api_state text;

create index if not exists customer_tenders_company_customer_idx
    on customer_tenders (company_name, lower(customer), updated_at desc, id desc);

create index if not exists customer_tenders_company_trading_partner_idx
    on customer_tenders (company_name, lower(trading_partner), updated_at desc, id desc)
    where trading_partner is not null;

create index if not exists customer_tenders_company_status_deadline_idx
    on customer_tenders (company_name, state, response_deadline_at asc nulls last, updated_at desc, id desc);

create index if not exists customer_tenders_company_owner_idx
    on customer_tenders (company_name, lower(owner), updated_at desc, id desc)
    where owner is not null;

create index if not exists customer_tenders_company_pickup_window_idx
    on customer_tenders (company_name, pickup_window_start asc nulls last, pickup_window_end asc nulls last, updated_at desc, id desc);

create index if not exists customer_tenders_company_delivery_window_idx
    on customer_tenders (company_name, delivery_window_start asc nulls last, delivery_window_end asc nulls last, updated_at desc, id desc);

create index if not exists customer_tenders_company_lane_mode_equipment_idx
    on customer_tenders (company_name, lower(lane), lower(mode), lower(equipment), updated_at desc, id desc);

create index if not exists customer_tenders_company_validation_state_idx
    on customer_tenders (company_name, lower(validation_state), updated_at desc, id desc)
    where validation_state is not null;

create index if not exists customer_tenders_company_pricing_state_idx
    on customer_tenders (company_name, lower(pricing_state), updated_at desc, id desc)
    where pricing_state is not null;

create index if not exists customer_tenders_company_capacity_state_idx
    on customer_tenders (company_name, lower(capacity_state), updated_at desc, id desc)
    where capacity_state is not null;

create index if not exists customer_tenders_company_duplicate_state_idx
    on customer_tenders (company_name, lower(duplicate_state), updated_at desc, id desc)
    where duplicate_state is not null;

create index if not exists customer_tenders_company_edi_api_state_idx
    on customer_tenders (company_name, lower(edi_api_state), updated_at desc, id desc)
    where edi_api_state is not null;

create index if not exists customer_tenders_company_updated_idx
    on customer_tenders (company_name, updated_at desc, id desc);

create index if not exists customer_tenders_new_idx
    on customer_tenders (company_name, response_deadline_at asc nulls last, updated_at desc, id desc)
    where state in ('received', 'pending', 'review');

create index if not exists customer_tenders_expiring_soon_idx
    on customer_tenders (company_name, response_deadline_at asc, id desc)
    where response_deadline_at is not null;

create index if not exists customer_tenders_failed_response_idx
    on customer_tenders (company_name, updated_at desc, id desc)
    where edi_api_state in ('response_failed', 'failed', 'error');

create index if not exists customer_tenders_validation_failed_idx
    on customer_tenders (company_name, updated_at desc, id desc)
    where validation_state in ('validation_failed', 'failed', 'invalid');

create index if not exists customer_tenders_duplicate_conflict_idx
    on customer_tenders (company_name, updated_at desc, id desc)
    where duplicate_state in ('duplicate_conflict', 'conflict', 'possible_duplicate');

create index if not exists customer_tenders_pricing_required_idx
    on customer_tenders (company_name, updated_at desc, id desc)
    where pricing_state in ('pricing_required', 'needs_pricing', 'required');

create index if not exists customer_tenders_capacity_required_idx
    on customer_tenders (company_name, updated_at desc, id desc)
    where capacity_state in ('capacity_required', 'needs_capacity', 'required');
