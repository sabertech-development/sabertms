alter table customer_tenders
    add column if not exists trading_partner text;

do $$
begin
    if not exists (
        select 1
        from pg_constraint
        where conname = 'customer_tenders_trading_partner_present_chk'
    ) then
        alter table customer_tenders
            add constraint customer_tenders_trading_partner_present_chk
            check (trading_partner is not null and btrim(trading_partner) <> '') not valid;
    end if;
end $$;

create index if not exists customer_tenders_company_partner_state_idx
    on customer_tenders (company_name, lower(trading_partner), state, updated_at desc, id desc)
    where trading_partner is not null;
