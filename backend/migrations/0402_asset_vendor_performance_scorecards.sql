alter table asset_vendor_shop_links
    add column if not exists repair_turnaround_days double precision,
    add column if not exists estimate_accuracy_percent double precision,
    add column if not exists repeat_repair_count integer not null default 0,
    add column if not exists invoice_dispute_count integer not null default 0,
    add column if not exists compliance_document_quality_score double precision,
    add column if not exists service_availability_percent double precision,
    add column if not exists vendor_review_task_route text,
    add column if not exists vendor_review_required boolean not null default false;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'asset_vendor_scorecard_turnaround_non_negative'
    ) then
        alter table asset_vendor_shop_links
            add constraint asset_vendor_scorecard_turnaround_non_negative
            check (repair_turnaround_days is null or repair_turnaround_days >= 0);
    end if;
    if not exists (
        select 1 from pg_constraint where conname = 'asset_vendor_scorecard_estimate_accuracy_range'
    ) then
        alter table asset_vendor_shop_links
            add constraint asset_vendor_scorecard_estimate_accuracy_range
            check (estimate_accuracy_percent is null or (estimate_accuracy_percent >= 0 and estimate_accuracy_percent <= 100));
    end if;
    if not exists (
        select 1 from pg_constraint where conname = 'asset_vendor_scorecard_repeat_repair_non_negative'
    ) then
        alter table asset_vendor_shop_links
            add constraint asset_vendor_scorecard_repeat_repair_non_negative
            check (repeat_repair_count >= 0);
    end if;
    if not exists (
        select 1 from pg_constraint where conname = 'asset_vendor_scorecard_invoice_dispute_non_negative'
    ) then
        alter table asset_vendor_shop_links
            add constraint asset_vendor_scorecard_invoice_dispute_non_negative
            check (invoice_dispute_count >= 0);
    end if;
    if not exists (
        select 1 from pg_constraint where conname = 'asset_vendor_scorecard_compliance_quality_range'
    ) then
        alter table asset_vendor_shop_links
            add constraint asset_vendor_scorecard_compliance_quality_range
            check (compliance_document_quality_score is null or (compliance_document_quality_score >= 0 and compliance_document_quality_score <= 100));
    end if;
    if not exists (
        select 1 from pg_constraint where conname = 'asset_vendor_scorecard_service_availability_range'
    ) then
        alter table asset_vendor_shop_links
            add constraint asset_vendor_scorecard_service_availability_range
            check (service_availability_percent is null or (service_availability_percent >= 0 and service_availability_percent <= 100));
    end if;
    if not exists (
        select 1 from pg_constraint where conname = 'asset_vendor_scorecard_review_task_route_required'
    ) then
        alter table asset_vendor_shop_links
            add constraint asset_vendor_scorecard_review_task_route_required
            check (vendor_review_required = false or nullif(trim(vendor_review_task_route), '') is not null);
    end if;
end $$;

create index if not exists asset_vendor_scorecard_company_vendor_idx
    on asset_vendor_shop_links (company_name, vendor_id, performance_score);

create index if not exists asset_vendor_scorecard_company_review_required_idx
    on asset_vendor_shop_links (company_name, vendor_review_required, vendor_id)
    where vendor_review_required = true;
