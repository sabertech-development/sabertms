alter table loads
    add column if not exists assigned_user_id uuid references users(id);

create index if not exists loads_company_assigned_user_idx
    on loads(company_name, assigned_user_id, updated_at desc, id)
    where assigned_user_id is not null;
