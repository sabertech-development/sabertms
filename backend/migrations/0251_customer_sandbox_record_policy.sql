alter table customers add column if not exists sandbox_record boolean not null default false;
alter table customers add column if not exists sandbox_reason text;
alter table customers add column if not exists sandbox_created_by_user_id uuid references users(id) on delete set null;
alter table customers add column if not exists sandbox_created_at timestamptz;

create index if not exists customers_sandbox_record_idx
    on customers (company_name, sandbox_record, updated_at desc, id);
