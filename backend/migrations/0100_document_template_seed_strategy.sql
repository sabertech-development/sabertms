create table if not exists document_template_seed_templates (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    template_id text not null,
    template_name text not null,
    template_type text not null,
    template_version text not null default 'v1',
    draft_json jsonb not null,
    source text not null default 'base_seed',
    edited_by_company boolean not null default false,
    generation_enabled boolean not null default false,
    seed_validation_state text not null default 'pending',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, template_type)
);

create index if not exists idx_document_template_seed_templates_company
    on document_template_seed_templates (company_name, template_type);

insert into document_template_seed_templates (
    company_name,
    template_id,
    template_name,
    template_type,
    draft_json,
    source,
    edited_by_company,
    generation_enabled,
    seed_validation_state
)
values
    (
        '__base__',
        'base-bol',
        'Base BOL',
        'bol',
        '{"template_type":"bol","template_body":"BOL {{load.number}}\nPickup {{stop.pickup_city}}\nDelivery {{stop.delivery_city}}\nCustomer {{customer.name}}","header":"Bill of Lading","footer":"Driver copy","signature_blocks":[{"role":"driver","label":"Driver Signature","required":true}],"legal_sections":[],"customer_terms":[],"carrier_terms":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":"Standard shipment terms apply."}'::jsonb,
        'base_seed',
        false,
        true,
        'validated'
    ),
    (
        '__base__',
        'base-rate-confirmation',
        'Base Rate Confirmation',
        'rate_confirmation',
        '{"template_type":"rate_confirmation","template_body":"Rate confirmation {{load.number}}\nCarrier {{carrier.name}}\nRate {{pricing.total_rate}}","header":"Carrier Rate Confirmation","footer":"Carrier copy","signature_blocks":[{"role":"carrier","label":"Carrier Signature","required":true}],"legal_sections":[],"customer_terms":[],"carrier_terms":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":"Carrier accepts the tendered rate and service terms."}'::jsonb,
        'base_seed',
        false,
        true,
        'validated'
    ),
    (
        '__base__',
        'base-invoice',
        'Base Invoice',
        'invoice',
        '{"template_type":"invoice","template_body":"Invoice {{load.number}}\nBill to {{customer.name}}\nTotal {{pricing.total_rate}}\nRemit to {{company.legal_name}}","header":"Customer Invoice","footer":"Accounting copy","signature_blocks":[],"legal_sections":[],"customer_terms":[],"carrier_terms":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":"Payment due according to customer contract terms."}'::jsonb,
        'base_seed',
        false,
        true,
        'validated'
    )
on conflict (company_name, template_type) do nothing;
