-- Batch 05 Documents production readiness: widen document relationship targets and
-- persist request/reminder workflow controls without changing existing rows.

alter table document_links
    drop constraint if exists document_links_record_type_check;

alter table document_links
    add constraint document_links_record_type_check check (
        linked_record_type in (
            'load',
            'ltl_order',
            'carrier',
            'customer',
            'shipper',
            'location',
            'asset',
            'task',
            'invoice',
            'claim',
            'tracking_event',
            'edi_tender'
        )
    );

alter table document_requests
    drop constraint if exists document_requests_linked_record_type_check;

alter table document_requests
    add constraint document_requests_linked_record_type_check check (
        linked_record_type in (
            'load',
            'ltl_order',
            'carrier',
            'customer',
            'shipper',
            'location',
            'asset',
            'task',
            'claim',
            'invoice',
            'tracking_event',
            'edi_tender'
        )
    );

alter table document_requests
    add column if not exists due_at timestamptz,
    add column if not exists template_id uuid,
    add column if not exists owner_user_id uuid,
    add column if not exists request_purpose text;

create index if not exists idx_document_requests_company_due
    on document_requests (company_name, due_at, response_state)
    where due_at is not null;

create index if not exists idx_document_requests_company_owner
    on document_requests (company_name, owner_user_id, response_state, updated_at desc)
    where owner_user_id is not null;

alter table document_request_reminders
    drop constraint if exists document_request_reminders_delivery_state_check;

alter table document_request_reminders
    add constraint document_request_reminders_delivery_state_check check (
        delivery_state in ('sent', 'queued', 'failed', 'rate_limited', 'suppressed_quiet_hours')
    );

alter table document_request_reminders
    add column if not exists schedule_at timestamptz,
    add column if not exists escalation_owner_user_id uuid,
    add column if not exists quiet_hours_suppressed boolean not null default false,
    add column if not exists suppression_key text;

create index if not exists idx_document_request_reminders_company_schedule
    on document_request_reminders (company_name, schedule_at, delivery_state)
    where schedule_at is not null;

create unique index if not exists idx_document_request_reminders_company_suppression
    on document_request_reminders (company_name, request_id, suppression_key)
    where suppression_key is not null;

alter table document_claims_packet_readiness
    drop constraint if exists document_claims_packet_readiness_state_check;

alter table document_claims_packet_readiness
    add constraint document_claims_packet_readiness_state_check check (
        packet_state in ('claim_ready', 'claim_hold', 'claim_override_ready')
    );

alter table document_notes
    drop constraint if exists document_notes_visibility_check;

alter table document_notes
    add constraint document_notes_visibility_check check (
        visibility in (
            'internal',
            'review',
            'external',
            'customer',
            'carrier',
            'billing',
            'compliance',
            'claims'
        )
    );

alter table document_notes
    drop constraint if exists document_notes_external_visibility_check;

alter table document_notes
    add constraint document_notes_external_visibility_check check (
        (external_visible = false) or visibility in ('external', 'customer', 'carrier')
    );

alter table document_annotations
    drop constraint if exists document_annotations_type_check;

alter table document_annotations
    add constraint document_annotations_type_check check (
        annotation_type in (
            'note',
            'field_comment',
            'pinned_issue',
            'resolution_note',
            'highlight',
            'redline',
            'strikeout',
            'rectangle'
        )
    );

alter table document_annotations
    drop constraint if exists document_annotations_visibility_check;

alter table document_annotations
    add constraint document_annotations_visibility_check check (
        visibility in (
            'internal',
            'published',
            'customer',
            'carrier',
            'billing',
            'compliance',
            'claims'
        )
    );

alter table document_annotations
    drop constraint if exists document_annotations_published_check;

alter table document_annotations
    add constraint document_annotations_published_check check (
        (published = false) or visibility in ('published', 'customer', 'carrier')
    );
