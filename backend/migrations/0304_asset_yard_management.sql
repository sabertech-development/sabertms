-- Asset yard management.
--
-- Additive, tenant-scoped yard state storage for yard, parking spot,
-- check-in/check-out timestamps, move status, and yard notes.

create table if not exists asset_yard_states (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    yard text not null,
    parking_spot text,
    checked_in_at timestamptz,
    checked_out_at timestamptz,
    move_status text not null default 'checked_in',
    yard_notes text,
    active boolean not null default true,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_yard_state_move_status_check check (
        move_status in ('checked_in', 'moving', 'spotted', 'checked_out', 'departed')
    ),
    constraint asset_yard_state_checkout_after_checkin_check check (
        checked_out_at is null or checked_in_at is not null
    )
);

create unique index if not exists asset_yard_state_one_active_idx
    on asset_yard_states (company_name, asset_id)
    where active;

create index if not exists asset_yard_state_yard_spot_idx
    on asset_yard_states (company_name, yard, parking_spot, active);

create index if not exists asset_yard_state_move_status_idx
    on asset_yard_states (company_name, move_status, active, updated_at desc);
