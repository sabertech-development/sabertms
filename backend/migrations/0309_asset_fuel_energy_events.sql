create table if not exists asset_fuel_energy_events (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    event_type text not null,
    occurred_at timestamptz not null,
    fuel_level_percent double precision,
    gallons double precision,
    kwh double precision,
    odometer_miles bigint,
    driver_id text,
    driver_name text,
    load_id text,
    invoice_id text,
    fuel_card_reference text,
    vendor text,
    location text,
    cost_amount double precision,
    currency text not null default 'USD',
    source text not null default 'manual',
    notes text,
    created_by text,
    created_at timestamptz not null default now(),
    constraint asset_fuel_energy_type_check check (
        event_type in ('fuel_purchase', 'energy_charge', 'fuel_level', 'efficiency_reading')
    ),
    constraint asset_fuel_energy_measurement_check check (
        fuel_level_percent is not null
        or gallons is not null
        or kwh is not null
        or odometer_miles is not null
    ),
    constraint asset_fuel_energy_fuel_level_check check (
        fuel_level_percent is null or (fuel_level_percent >= 0 and fuel_level_percent <= 100)
    ),
    constraint asset_fuel_energy_amounts_check check (
        (gallons is null or gallons >= 0)
        and (kwh is null or kwh >= 0)
        and (odometer_miles is null or odometer_miles >= 0)
        and (cost_amount is null or cost_amount >= 0)
    ),
    constraint asset_fuel_energy_event_measurement_check check (
        (event_type <> 'fuel_purchase' or coalesce(gallons, 0) > 0)
        and (event_type <> 'energy_charge' or coalesce(kwh, 0) > 0)
    ),
    constraint asset_fuel_energy_currency_check check (currency ~ '^[A-Z]{3}$'),
    constraint asset_fuel_energy_source_check check (
        source in ('manual', 'fuel_card', 'telematics', 'invoice', 'finance_fuel')
    )
);

create index if not exists asset_fuel_energy_company_asset_idx
    on asset_fuel_energy_events(company_name, asset_id, occurred_at desc, created_at desc);

create index if not exists asset_fuel_energy_company_load_idx
    on asset_fuel_energy_events(company_name, load_id, occurred_at desc)
    where load_id is not null;

create index if not exists asset_fuel_energy_company_invoice_idx
    on asset_fuel_energy_events(company_name, invoice_id, occurred_at desc)
    where invoice_id is not null;
