alter table search_alerts add column if not exists last_run_at timestamptz;
alter table search_alerts add column if not exists next_run_at timestamptz;
alter table search_alerts add column if not exists last_matched_count integer;
alter table search_alerts add column if not exists last_failure text;

create table if not exists search_alert_executions (
    id uuid primary key,
    alert_id uuid not null references search_alerts(id) on delete cascade,
    user_id uuid references users(id) on delete set null,
    company_name text,
    matched_count integer not null default 0,
    success boolean not null default true,
    failure text,
    created_at timestamptz not null default now()
);

create index if not exists search_alerts_next_run_idx on search_alerts(enabled, next_run_at);
create index if not exists search_alerts_last_run_idx on search_alerts(last_run_at desc);
create index if not exists search_alert_executions_alert_created_idx on search_alert_executions(alert_id, created_at desc);
create index if not exists search_alert_executions_company_created_idx on search_alert_executions(company_name, created_at desc);
