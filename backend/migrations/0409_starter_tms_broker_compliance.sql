alter table starter_tms_company_settings
    add column if not exists legal_business_name text,
    add column if not exists mc_number text,
    add column if not exists dot_number text,
    add column if not exists broker_authority_status text not null default 'not_confirmed',
    add column if not exists boc3_filing_confirmed boolean not null default false,
    add column if not exists fmcsa_profile_confirmed boolean not null default false,
    add column if not exists kyc_certification_confirmed boolean not null default false,
    add column if not exists kyc_certified_at timestamptz,
    add column if not exists kyc_certified_by_user_id uuid references users(id);

alter table starter_tms_company_settings
    drop constraint if exists starter_tms_company_settings_broker_authority_status_chk;

alter table starter_tms_company_settings
    add constraint starter_tms_company_settings_broker_authority_status_chk
    check (broker_authority_status in ('not_confirmed', 'pending', 'active', 'inactive'));

create index if not exists starter_tms_company_settings_mc_number_idx
    on starter_tms_company_settings(lower(mc_number))
    where mc_number is not null;
