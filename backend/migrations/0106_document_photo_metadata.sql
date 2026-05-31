create table if not exists document_photo_metadata (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    captured_at timestamptz,
    location_latitude double precision,
    location_longitude double precision,
    source text not null,
    uploader text not null,
    exif_policy text not null,
    exif_present boolean not null default false,
    exif_preserved boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, document_id),
    constraint document_photo_metadata_latitude_check
        check (location_latitude is null or location_latitude between -90 and 90),
    constraint document_photo_metadata_longitude_check
        check (location_longitude is null or location_longitude between -180 and 180),
    constraint document_photo_metadata_exif_policy_check
        check (exif_policy in ('strip', 'preserve')),
    constraint document_photo_metadata_exif_preserved_check
        check (exif_preserved = false or (exif_present = true and exif_policy = 'preserve'))
);

create index if not exists idx_document_photo_metadata_company_updated
    on document_photo_metadata (company_name, updated_at desc);

create index if not exists idx_document_photo_metadata_company_source
    on document_photo_metadata (company_name, source, updated_at desc);
