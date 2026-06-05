-- Asset preventive maintenance schedule backing PUT /api/assets/:id/maintenance-schedule.

create table if not exists asset_preventive_maintenance_schedules (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    schedule_name text not null,
    interval_days integer,
    interval_miles integer,
    interval_engine_hours integer,
    interval_reefer_hours integer,
    last_service_date date,
    last_service_mileage integer,
    last_service_engine_hours integer,
    last_service_reefer_hours integer,
    current_mileage integer,
    current_engine_hours integer,
    current_reefer_hours integer,
    next_service_due date,
    next_service_mileage integer,
    next_service_engine_hours integer,
    next_service_reefer_hours integer,
    reminder_lead_days integer,
    reminder_lead_miles integer,
    reminder_lead_engine_hours integer,
    reminder_lead_reefer_hours integer,
    due_state text not null default 'clear',
    task_title text,
    task_queue text,
    task_route text,
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_pm_schedule_interval_check check (
        interval_days is not null
        or interval_miles is not null
        or interval_engine_hours is not null
        or interval_reefer_hours is not null
    ),
    constraint asset_pm_schedule_non_negative_check check (
        coalesce(interval_days, 1) > 0
        and coalesce(interval_miles, 1) > 0
        and coalesce(interval_engine_hours, 1) > 0
        and coalesce(interval_reefer_hours, 1) > 0
        and coalesce(last_service_mileage, 0) >= 0
        and coalesce(last_service_engine_hours, 0) >= 0
        and coalesce(last_service_reefer_hours, 0) >= 0
        and coalesce(current_mileage, 0) >= 0
        and coalesce(current_engine_hours, 0) >= 0
        and coalesce(current_reefer_hours, 0) >= 0
        and coalesce(reminder_lead_days, 0) >= 0
        and coalesce(reminder_lead_miles, 0) >= 0
        and coalesce(reminder_lead_engine_hours, 0) >= 0
        and coalesce(reminder_lead_reefer_hours, 0) >= 0
    ),
    constraint asset_pm_schedule_due_state_check check (
        due_state in ('clear', 'due_soon', 'overdue')
    )
);

create unique index if not exists asset_pm_schedule_company_asset_idx
    on asset_preventive_maintenance_schedules (company_name, asset_id);

create index if not exists asset_pm_schedule_company_due_idx
    on asset_preventive_maintenance_schedules (company_name, due_state, next_service_due);

create index if not exists asset_pm_schedule_company_mileage_idx
    on asset_preventive_maintenance_schedules (company_name, next_service_mileage)
    where next_service_mileage is not null;

create index if not exists asset_pm_schedule_company_engine_hours_idx
    on asset_preventive_maintenance_schedules (company_name, next_service_engine_hours)
    where next_service_engine_hours is not null;

create index if not exists asset_pm_schedule_company_reefer_hours_idx
    on asset_preventive_maintenance_schedules (company_name, next_service_reefer_hours)
    where next_service_reefer_hours is not null;
