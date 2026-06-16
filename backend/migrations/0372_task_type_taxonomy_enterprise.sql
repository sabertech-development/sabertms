create table if not exists task_type_taxonomy (
    task_type text primary key,
    label text not null,
    allowed_source_modules text[] not null,
    required_fields text[] not null,
    default_priority text not null,
    default_sla_minutes integer not null,
    default_queue text not null,
    default_owner_rule text not null,
    available_actions text[] not null,
    required_permission text not null,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_type_taxonomy_default_sla_positive check (default_sla_minutes > 0)
);

insert into task_type_taxonomy (
    task_type, label, allowed_source_modules, required_fields, default_priority,
    default_sla_minutes, default_queue, default_owner_rule, available_actions,
    required_permission
)
values
    ('tracking_check', 'Tracking check', array['tracking','load'], array['title','related_entity'], 'high', 60, 'tracking', 'tracking_queue_or_assignment_rule', array['assign','comment','complete','escalate','link_load'], 'search.loads'),
    ('document_request', 'Document request', array['document','load','carrier','customer','shipper'], array['title','related_entity','evidence'], 'normal', 240, 'documents', 'documents_queue_or_assignment_rule', array['assign','comment','request_document','complete'], 'search.documents'),
    ('billing_review', 'Billing review', array['invoice','load','customer','carrier'], array['title','related_entity'], 'high', 180, 'billing', 'billing_queue_or_assignment_rule', array['assign','comment','complete','escalate','link_invoice'], 'search.accounting'),
    ('carrier_call', 'Carrier call', array['carrier','load','tracking'], array['title','related_entity'], 'normal', 120, 'carrier', 'carrier_queue_or_assignment_rule', array['assign','comment','complete','link_carrier'], 'search.network'),
    ('customer_update', 'Customer update', array['customer','load','tracking'], array['title','related_entity'], 'normal', 90, 'customer_service', 'customer_service_queue_or_assignment_rule', array['assign','comment','complete','link_customer'], 'search.network'),
    ('tender_follow_up', 'Tender follow-up', array['edi_tender','load','loadboard'], array['title','related_entity'], 'high', 45, 'tenders', 'tender_queue_or_assignment_rule', array['assign','comment','complete','escalate','link_tender'], 'search.loads'),
    ('load_follow_up', 'Load follow-up', array['load','tracking','loadboard','task'], array['title','related_entity'], 'normal', 240, 'dispatch', 'dispatch_queue_or_assignment_rule', array['assign','comment','complete','escalate','link_load'], 'search.loads'),
    ('ltl_follow_up', 'LTL follow-up', array['ltl_order','load','customer'], array['title','related_entity'], 'normal', 240, 'ltl', 'ltl_queue_or_assignment_rule', array['assign','comment','complete','link_ltl_order'], 'search.loads'),
    ('exception_resolution', 'Exception resolution', array['load','tracking','task'], array['title','related_entity','reason'], 'critical', 60, 'exceptions', 'exceptions_queue_or_assignment_rule', array['assign','comment','complete','escalate','link_load'], 'search.loads'),
    ('compliance_review', 'Compliance review', array['carrier','customer','shipper','location','asset','task'], array['title','related_entity','reason'], 'high', 480, 'compliance', 'compliance_queue_or_assignment_rule', array['assign','comment','complete','escalate','legal_hold'], 'tasks.compliance'),
    ('general_follow_up', 'General follow-up', array['task','load','customer','carrier','shipper','location'], array['title'], 'normal', 480, 'general', 'general_queue_or_assignment_rule', array['assign','comment','complete'], 'tasks.read')
on conflict (task_type) do update
set label = excluded.label,
    allowed_source_modules = excluded.allowed_source_modules,
    required_fields = excluded.required_fields,
    default_priority = excluded.default_priority,
    default_sla_minutes = excluded.default_sla_minutes,
    default_queue = excluded.default_queue,
    default_owner_rule = excluded.default_owner_rule,
    available_actions = excluded.available_actions,
    required_permission = excluded.required_permission,
    active = true,
    updated_at = now();

update tasks
set task_type = case
    when task_type in ('tracking_check','document_request','billing_review','carrier_call',
                       'customer_update','tender_follow_up','load_follow_up','ltl_follow_up',
                       'exception_resolution','compliance_review','general_follow_up',
                       'rate_confirmation','stloads_sync_issue','claim_osd_follow_up','internal_admin')
        then task_type
    when task_type ilike '%tender%' then 'tender_follow_up'
    when task_type ilike '%ltl%' then 'ltl_follow_up'
    when task_type ilike '%compliance%' then 'compliance_review'
    when task_type ilike '%general%' then 'general_follow_up'
    else 'load_follow_up'
end
where task_type is null
   or trim(task_type) = ''
   or task_type not in ('tracking_check','document_request','billing_review','carrier_call',
                        'customer_update','tender_follow_up','load_follow_up','ltl_follow_up',
                        'exception_resolution','compliance_review','general_follow_up',
                        'rate_confirmation','stloads_sync_issue','claim_osd_follow_up','internal_admin');

create index if not exists task_type_taxonomy_task_type_idx
    on task_type_taxonomy(task_type)
    where active = true;
