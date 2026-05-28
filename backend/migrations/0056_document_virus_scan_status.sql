alter table documents
    add column if not exists virus_scan_status text;

update documents
set virus_scan_status = 'pending'
where virus_scan_status is null
   or btrim(virus_scan_status) = '';

alter table documents
    alter column virus_scan_status set default 'pending';

alter table documents
    alter column virus_scan_status set not null;

alter table documents
    drop constraint if exists documents_virus_scan_status_check;

alter table documents
    add constraint documents_virus_scan_status_check
    check (virus_scan_status in ('pending', 'clean', 'failed', 'infected', 'unknown'));

create index if not exists idx_documents_company_scan_status
    on documents (company_name, virus_scan_status, updated_at desc);
