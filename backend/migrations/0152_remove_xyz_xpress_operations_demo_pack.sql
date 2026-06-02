begin;

-- Remove the old XYZ XPRESS LTD demo pack from already-migrated databases.
-- Keep the account itself intact; only seeded demo operations records and demo
-- dashboard layout preferences are removed.

delete from dashboard_preferences
where company_name = 'XYZ XPRESS LTD'
  and (
    active_layout_id = 'xyz-demo-operations'
    or layout::text ilike '%demo_pack%'
    or saved_layouts::text ilike '%xyz-demo-operations%'
  );

delete from document_template_seed_templates
where company_name = 'XYZ XPRESS LTD'
  and (
    id in (
      '01370000-0000-4000-8000-000000002001',
      '01370000-0000-4000-8000-000000002002'
    )
    or source = 'demo_pack'
    or draft_json::text ilike '%demo_pack%'
  );

delete from customer_tenders
where company_name = 'XYZ XPRESS LTD'
  and (
    id = '01370000-0000-4000-8000-000000001001'
    or notes ilike '%demo_pack%'
    or owner = 'XYZ Xpress Demo Operator'
  );

delete from invoices
where company_name = 'XYZ XPRESS LTD'
  and (
    id = '01370000-0000-4000-8000-000000000901'
    or invoice_number = 'XYZ-DEMO-INV-1001'
  );

delete from messages
where company_name = 'XYZ XPRESS LTD'
  and (
    id = '01370000-0000-4000-8000-000000000801'
    or subject ilike 'XYZ-DEMO-%'
  );

delete from documents
where company_name = 'XYZ XPRESS LTD'
  and (
    id in (
      '01370000-0000-4000-8000-000000000701',
      '01370000-0000-4000-8000-000000000702',
      '01370000-0000-4000-8000-000000000703'
    )
    or storage_metadata::text ilike '%demo_pack%'
    or file_name ilike 'XYZ-DEMO-%'
    or file_name ilike 'XYZ-LTL-2001-%'
  );

delete from tasks
where company_name = 'XYZ XPRESS LTD'
  and (
    id in (
      '01370000-0000-4000-8000-000000000601',
      '01370000-0000-4000-8000-000000000602'
    )
    or source = 'demo_pack'
    or source_record_ref in ('XYZ-DEMO-1001', 'XYZ-LTL-2001')
  );

delete from load_events
where id in (
    '01370000-0000-4000-8000-000000000501',
    '01370000-0000-4000-8000-000000000502',
    '01370000-0000-4000-8000-000000000503',
    '01370000-0000-4000-8000-000000000504'
  )
  or event_data::text ilike '%demo_pack%'
  or event_data::text ilike '%ltl_demo%';

delete from loads
where company_name = 'XYZ XPRESS LTD'
  and (
    id in (
      '01370000-0000-4000-8000-000000000401',
      '01370000-0000-4000-8000-000000000402'
    )
    or load_number in ('XYZ-DEMO-1001', 'XYZ-LTL-2001')
    or stloads_remote_load_id in ('STL-XYZ-1001', 'STL-XYZ-LTL-2001')
  );

delete from locations
where company_name = 'XYZ XPRESS LTD'
  and id in (
    '01370000-0000-4000-8000-000000000301',
    '01370000-0000-4000-8000-000000000302',
    '01370000-0000-4000-8000-000000000303'
  );

delete from carriers
where company_name = 'XYZ XPRESS LTD'
  and (
    id = '01370000-0000-4000-8000-000000000201'
    or notes ilike '%demo_pack%'
  );

delete from customers
where company_name = 'XYZ XPRESS LTD'
  and (
    id = '01370000-0000-4000-8000-000000000101'
    or external_ref = 'XYZ-DEMO-CUST-ATLAS'
    or notes ilike '%demo_pack%'
  );

commit;
