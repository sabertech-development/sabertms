alter table asset_maintenance_issues
    add column if not exists sla_policy_key text,
    add column if not exists sla_target_minutes integer,
    add column if not exists sla_due_at timestamptz,
    add column if not exists sla_state text,
    add column if not exists sla_breached boolean not null default false,
    add column if not exists sla_task_route text;

alter table asset_maintenance_summaries
    add column if not exists sla_policy_key text,
    add column if not exists sla_due_at timestamptz,
    add column if not exists sla_state text,
    add column if not exists sla_due_soon boolean not null default false,
    add column if not exists sla_overdue boolean not null default false,
    add column if not exists sla_breached boolean not null default false,
    add column if not exists sla_task_route text;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'asset_maintenance_issue_sla_target_positive'
    ) then
        alter table asset_maintenance_issues
            add constraint asset_maintenance_issue_sla_target_positive
            check (sla_target_minutes is null or sla_target_minutes > 0);
    end if;

    if not exists (
        select 1 from pg_constraint where conname = 'asset_maintenance_issue_sla_state_check'
    ) then
        alter table asset_maintenance_issues
            add constraint asset_maintenance_issue_sla_state_check
            check (sla_state is null or sla_state in ('due', 'due_soon', 'overdue', 'breached', 'satisfied', 'cancelled'));
    end if;

    if not exists (
        select 1 from pg_constraint where conname = 'asset_maintenance_issue_sla_task_route_check'
    ) then
        alter table asset_maintenance_issues
            add constraint asset_maintenance_issue_sla_task_route_check
            check (sla_task_route is null or sla_task_route like '/tasks%');
    end if;

    if not exists (
        select 1 from pg_constraint where conname = 'asset_maintenance_summary_sla_state_check'
    ) then
        alter table asset_maintenance_summaries
            add constraint asset_maintenance_summary_sla_state_check
            check (sla_state is null or sla_state in ('clear', 'due', 'due_soon', 'overdue', 'breached', 'satisfied', 'cancelled'));
    end if;

    if not exists (
        select 1 from pg_constraint where conname = 'asset_maintenance_summary_sla_task_route_check'
    ) then
        alter table asset_maintenance_summaries
            add constraint asset_maintenance_summary_sla_task_route_check
            check (sla_task_route is null or sla_task_route like '/tasks%');
    end if;
end $$;

with issue_sla_targets as (
    select
        mi.id,
        mi.status,
        mi.reported_at,
        mi.severity,
        greatest(
            60,
            case mi.severity
                when 'critical' then 240
                when 'out_of_service' then 240
                when 'high' then 720
                when 'medium' then 1440
                when 'low' then 4320
                else 1440
            end
            + case
                when coalesce(a.asset_type, '') ilike '%reefer%'
                    or coalesce(a.asset_type, '') ilike '%temperature%'
                    or coalesce(a.asset_type, '') ilike '%hazmat%' then -120
                when coalesce(a.asset_type, '') ilike '%trailer%'
                    or coalesce(a.asset_type, '') ilike '%chassis%'
                    or coalesce(a.asset_type, '') ilike '%container%' then 60
                else 0
              end
            + case
                when coalesce(a.terminal, '') ilike '%remote%'
                    or coalesce(a.terminal, '') ilike '%outstation%' then 240
                when coalesce(a.terminal, '') ilike '%hub%'
                    or coalesce(a.terminal, '') ilike '%main%' then -30
                else 0
              end
            + case
                when coalesce(mi.vendor, '') ilike '%preferred%'
                    or coalesce(mi.vendor, '') ilike '%fleet shop%'
                    or coalesce(mi.vendor, '') ilike '%dedicated%' then -60
                when coalesce(mi.vendor, '') ilike '%third party%'
                    or coalesce(mi.vendor, '') ilike '%external%' then 120
                else 0
              end
        )::integer as target_minutes,
        'maintenance_sla:'
            || coalesce(nullif(mi.severity, ''), 'medium')
            || ':'
            || coalesce(nullif(trim(both '_' from regexp_replace(lower(trim(coalesce(a.asset_type, ''))), '[^a-z0-9]+', '_', 'g')), ''), 'any')
            || ':'
            || coalesce(nullif(trim(both '_' from regexp_replace(lower(trim(coalesce(a.terminal, ''))), '[^a-z0-9]+', '_', 'g')), ''), 'any')
            || ':'
            || case
                when coalesce(mi.vendor, '') ilike '%preferred%'
                    or coalesce(mi.vendor, '') ilike '%fleet shop%'
                    or coalesce(mi.vendor, '') ilike '%dedicated%' then 'preferred'
                when coalesce(mi.vendor, '') ilike '%third party%'
                    or coalesce(mi.vendor, '') ilike '%external%' then 'external'
                when nullif(trim(coalesce(mi.vendor, '')), '') is null then 'unassigned'
                else 'standard'
              end as policy_key
    from asset_maintenance_issues mi
    join assets a
        on a.company_name = mi.company_name and a.id = mi.asset_id
    where mi.sla_state is null
),
issue_sla_backfill as (
    select
        id,
        policy_key,
        target_minutes,
        reported_at + target_minutes * interval '1 minute' as due_at,
        case
            when status = 'closed' then 'satisfied'
            when status = 'cancelled' then 'cancelled'
            when now() > reported_at + target_minutes * interval '1 minute' + interval '60 minutes' then 'breached'
            when now() > reported_at + target_minutes * interval '1 minute' then 'overdue'
            when reported_at + target_minutes * interval '1 minute' - now() <= interval '120 minutes' then 'due_soon'
            else 'due'
        end as sla_state
    from issue_sla_targets
)
update asset_maintenance_issues mi
set sla_policy_key = issue_sla_backfill.policy_key,
    sla_target_minutes = issue_sla_backfill.target_minutes,
    sla_due_at = issue_sla_backfill.due_at,
    sla_state = issue_sla_backfill.sla_state,
    sla_breached = issue_sla_backfill.sla_state = 'breached',
    sla_task_route = case
        when issue_sla_backfill.sla_state in ('overdue', 'breached')
            then '/tasks?source=asset_maintenance_sla&issue_id=' || mi.id::text
        else null
    end
from issue_sla_backfill
where mi.id = issue_sla_backfill.id;

with open_issues as (
    select *
    from asset_maintenance_issues
    where status not in ('closed', 'cancelled')
),
issue_rollup as (
    select
        company_name,
        asset_id,
        count(*)::int as open_count,
        count(*) filter (where hold is true)::int as hold_count,
        count(*) filter (where severity in ('critical', 'out_of_service'))::int as critical_count,
        count(*) filter (where sla_state = 'due_soon')::int as due_soon_count,
        count(*) filter (where sla_state in ('overdue', 'breached') or sla_breached is true)::int as sla_overdue_count,
        count(*) filter (where sla_state = 'breached' or sla_breached is true)::int as breached_count
    from open_issues
    group by company_name, asset_id
),
urgent_issue as (
    select distinct on (company_name, asset_id)
        company_name,
        asset_id,
        sla_policy_key,
        sla_due_at,
        sla_state,
        sla_breached,
        sla_task_route,
        vendor,
        estimated_return,
        notes
    from open_issues
    order by
        company_name,
        asset_id,
        case sla_state
            when 'breached' then 0
            when 'overdue' then 1
            when 'due_soon' then 2
            when 'due' then 3
            else 4
        end,
        sla_due_at nulls last,
        created_at desc
)
insert into asset_maintenance_summaries (
    id, company_name, asset_id, maintenance_status, open_issues,
    shop_vendor, estimated_return_to_service, notes, maintenance_due,
    maintenance_overdue, sla_policy_key, sla_due_at, sla_state,
    sla_due_soon, sla_overdue, sla_breached, sla_task_route
)
select
    gen_random_uuid(),
    issue_rollup.company_name,
    issue_rollup.asset_id,
    case
        when issue_rollup.hold_count > 0 then 'hold'
        when issue_rollup.critical_count > 0
            or issue_rollup.sla_overdue_count > 0
            or issue_rollup.breached_count > 0 then 'overdue'
        when issue_rollup.open_count > 0 then 'due'
        else 'clear'
    end,
    issue_rollup.open_count,
    urgent_issue.vendor,
    urgent_issue.estimated_return,
    urgent_issue.notes,
    issue_rollup.open_count > 0,
    issue_rollup.critical_count > 0
        or issue_rollup.sla_overdue_count > 0
        or issue_rollup.breached_count > 0,
    urgent_issue.sla_policy_key,
    urgent_issue.sla_due_at,
    coalesce(urgent_issue.sla_state, 'due'),
    issue_rollup.due_soon_count > 0,
    issue_rollup.sla_overdue_count > 0,
    issue_rollup.breached_count > 0,
    urgent_issue.sla_task_route
from issue_rollup
left join urgent_issue
    on urgent_issue.company_name = issue_rollup.company_name
    and urgent_issue.asset_id = issue_rollup.asset_id
on conflict (company_name, asset_id) do update
set maintenance_status = excluded.maintenance_status,
    open_issues = excluded.open_issues,
    shop_vendor = coalesce(excluded.shop_vendor, asset_maintenance_summaries.shop_vendor),
    estimated_return_to_service = coalesce(
        excluded.estimated_return_to_service,
        asset_maintenance_summaries.estimated_return_to_service
    ),
    notes = coalesce(excluded.notes, asset_maintenance_summaries.notes),
    maintenance_due = excluded.maintenance_due,
    maintenance_overdue = excluded.maintenance_overdue,
    sla_policy_key = excluded.sla_policy_key,
    sla_due_at = excluded.sla_due_at,
    sla_state = excluded.sla_state,
    sla_due_soon = excluded.sla_due_soon,
    sla_overdue = excluded.sla_overdue,
    sla_breached = excluded.sla_breached,
    sla_task_route = excluded.sla_task_route,
    updated_at = now();

create index if not exists asset_maintenance_issues_company_sla_state_idx
    on asset_maintenance_issues (company_name, sla_state, sla_due_at)
    where status not in ('closed', 'cancelled');

create index if not exists asset_maintenance_issues_company_sla_breached_idx
    on asset_maintenance_issues (company_name, sla_breached, sla_due_at)
    where sla_breached is true;

create index if not exists asset_maintenance_summary_company_sla_idx
    on asset_maintenance_summaries (company_name, sla_state, sla_due_at);

create index if not exists asset_maintenance_summary_company_sla_breached_idx
    on asset_maintenance_summaries (company_name, sla_breached, sla_due_at)
    where sla_breached is true;
