-- Asset compliance expiration alert policy and task dedupe support.

alter table asset_compliance_summaries
    add column if not exists asset_compliance_alert_days_before integer not null default 30,
    add column if not exists asset_compliance_alerts_last_synced_at timestamptz,
    add column if not exists asset_compliance_alerts_synced_by text;

create index if not exists asset_compliance_summary_company_alert_scan_idx
    on asset_compliance_summaries (
        company_name,
        compliance_due,
        compliance_expired,
        registration_expires_at,
        annual_inspection_expires_at,
        insurance_expires_at
    );

create index if not exists tasks_asset_compliance_alert_dedupe_idx
    on tasks (company_name, entity_id, source, source_record_ref, status)
    where entity_type = 'asset'
      and source = 'asset_compliance_alert'
      and status not in ('completed', 'cancelled', 'closed', 'done');
