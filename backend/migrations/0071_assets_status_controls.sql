alter table assets add column if not exists status_reason text;
alter table assets add column if not exists dispatch_blocked boolean not null default false;

update assets
set dispatch_blocked = lower(coalesce(status, '')) in (
    'out_of_service',
    'maintenance',
    'compliance_hold',
    'retired'
);

create index if not exists assets_company_dispatch_blocked_idx
    on assets(company_name, dispatch_blocked)
    where dispatch_blocked = true;
