-- Asset reservations.
--
-- Additive, tenant-scoped reservations for future loads, customers, drivers,
-- carriers, and maintenance windows.

create table if not exists asset_reservations (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    reserved_for_type text not null,
    reserved_for_id text,
    reserved_for_label text,
    starts_at timestamptz not null,
    ends_at timestamptz not null,
    status text not null default 'active',
    reason text,
    notes text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_reservation_target_type_check check (
        reserved_for_type in ('load', 'customer', 'driver', 'carrier', 'maintenance')
    ),
    constraint asset_reservation_status_check check (
        status in ('active', 'held', 'cancelled', 'completed', 'expired')
    ),
    constraint asset_reservation_valid_window_check check (ends_at > starts_at)
);

create index if not exists asset_reservations_asset_window_idx
    on asset_reservations (company_name, asset_id, starts_at, ends_at, status);

create index if not exists asset_reservations_target_idx
    on asset_reservations (company_name, reserved_for_type, reserved_for_id, status);

create index if not exists asset_reservations_active_window_idx
    on asset_reservations (company_name, asset_id, starts_at, ends_at)
    where status in ('active', 'held');
