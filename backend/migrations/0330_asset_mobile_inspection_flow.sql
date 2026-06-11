-- Asset mobile inspection flow
-- Adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

create table if not exists asset_mobile_inspection_drafts (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    inspection_type text not null,
    driver_name text not null,
    driver_id text null,
    device_id text not null,
    client_draft_id text not null,
    offline_created_at timestamptz null,
    last_synced_at timestamptz not null default now(),
    checklist_items jsonb not null default '[]'::jsonb,
    required_photo_keys text[] not null default array[]::text[],
    photo_document_ids text[] not null default array[]::text[],
    signature text null,
    status text not null default 'draft',
    validation_errors text[] not null default array[]::text[],
    submitted_at timestamptz null,
    notes text null,
    created_by_user_id uuid null,
    created_by text null,
    updated_by_user_id uuid null,
    updated_by text null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_mobile_inspection_type_chk check (inspection_type in ('pre_trip', 'post_trip', 'driver_defect', 'yard', 'custom')),
    constraint asset_mobile_inspection_status_chk check (status in ('draft', 'ready', 'submitted', 'void')),
    constraint asset_mobile_inspection_checklist_array_chk check (jsonb_typeof(checklist_items) = 'array'),
    constraint asset_mobile_inspection_submit_evidence_chk check (
        status <> 'submitted'
        or (
            signature is not null
            and cardinality(validation_errors) = 0
            and cardinality(photo_document_ids) >= cardinality(required_photo_keys)
        )
    )
);

create unique index if not exists asset_mobile_inspection_drafts_company_device_client_idx
    on asset_mobile_inspection_drafts (company_name, device_id, client_draft_id);

create index if not exists asset_mobile_inspection_drafts_company_asset_sync_idx
    on asset_mobile_inspection_drafts (company_name, asset_id, last_synced_at desc, created_at desc);

create index if not exists asset_mobile_inspection_drafts_company_status_idx
    on asset_mobile_inspection_drafts (company_name, status, inspection_type, last_synced_at desc);

create index if not exists asset_mobile_inspection_drafts_company_device_idx
    on asset_mobile_inspection_drafts (company_name, device_id, last_synced_at desc);
