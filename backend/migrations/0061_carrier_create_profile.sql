alter table carriers add column if not exists dba_name text;
alter table carriers add column if not exists scac text;
alter table carriers add column if not exists carrier_type text;
alter table carriers add column if not exists owner text;
alter table carriers add column if not exists dispatch_contact text;
alter table carriers add column if not exists after_hours_contact text;
alter table carriers add column if not exists billing_contact text;
alter table carriers add column if not exists remittance_address text;
alter table carriers add column if not exists operating_regions text;
alter table carriers add column if not exists equipment_offered text;
alter table carriers add column if not exists notes text;
alter table carriers add column if not exists approved_exemption boolean not null default false;

create index if not exists carriers_company_name_name_lower_idx
    on carriers(company_name, lower(trim(name)));

create index if not exists carriers_company_name_mc_normalized_idx
    on carriers(company_name, lower(regexp_replace(coalesce(mc_number, ''), '[^[:alnum:]]', '', 'g')))
    where mc_number is not null;

create index if not exists carriers_company_name_dot_normalized_idx
    on carriers(company_name, lower(regexp_replace(coalesce(dot_number, ''), '[^[:alnum:]]', '', 'g')))
    where dot_number is not null;

create index if not exists carriers_company_name_scac_normalized_idx
    on carriers(company_name, lower(regexp_replace(coalesce(scac, ''), '[^[:alnum:]]', '', 'g')))
    where scac is not null;
