alter table documents
    add column if not exists source text not null default 'upload',
    add column if not exists external_source_id text,
    add column if not exists received_at timestamptz not null default now();

do $$
begin
    if not exists (
        select 1
        from pg_constraint
        where conname = 'documents_source_check'
    ) then
        alter table documents
            add constraint documents_source_check check (
                source in (
                    'upload',
                    'email',
                    'edi',
                    'stloads',
                    'carrier_portal',
                    'customer_portal',
                    'api',
                    'generated_template'
                )
            );
    end if;
end $$;

create index if not exists documents_company_source_received_idx
    on documents(company_name, source, received_at desc, id);

create index if not exists documents_company_external_source_idx
    on documents(company_name, source, external_source_id)
    where external_source_id is not null;
