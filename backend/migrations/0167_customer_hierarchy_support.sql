-- Customer hierarchy support.
--
-- Additive, tenant-scoped relationship storage for parent accounts, child
-- accounts, divisions, bill-to customers, and shipper relationships.

create table if not exists customer_hierarchy_relationships (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    related_customer_id uuid not null references customers(id) on delete cascade,
    relationship_type text not null,
    relationship_label text,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_hierarchy_relationship_type_check check (
        relationship_type in (
            'parent_account',
            'child_account',
            'division',
            'bill_to',
            'shipper'
        )
    ),
    constraint customer_hierarchy_no_self_relationship check (customer_id <> related_customer_id)
);

create unique index if not exists customer_hierarchy_unique_active_relationship_idx
    on customer_hierarchy_relationships (
        company_name,
        customer_id,
        related_customer_id,
        relationship_type
    )
    where active;

create index if not exists customer_hierarchy_customer_idx
    on customer_hierarchy_relationships (company_name, customer_id, relationship_type, active);

create index if not exists customer_hierarchy_related_customer_idx
    on customer_hierarchy_relationships (company_name, related_customer_id, relationship_type, active);

create or replace function prevent_customer_hierarchy_cycle()
returns trigger
language plpgsql
as $$
begin
    if new.active
       and new.relationship_type in ('parent_account', 'child_account', 'division')
       and exists (
           with recursive hierarchy_edges as (
               select
                   case
                       when relationship_type = 'parent_account' then customer_id
                       when relationship_type = 'child_account' then related_customer_id
                       else related_customer_id
                   end as child_id,
                   case
                       when relationship_type = 'parent_account' then related_customer_id
                       when relationship_type = 'child_account' then customer_id
                       else customer_id
                   end as parent_id
               from customer_hierarchy_relationships
               where company_name = new.company_name
                 and active
                 and relationship_type in ('parent_account', 'child_account', 'division')
                 and id <> new.id
               union all
               select
                   case
                       when new.relationship_type = 'parent_account' then new.customer_id
                       when new.relationship_type = 'child_account' then new.related_customer_id
                       else new.related_customer_id
                   end,
                   case
                       when new.relationship_type = 'parent_account' then new.related_customer_id
                       when new.relationship_type = 'child_account' then new.customer_id
                       else new.customer_id
                   end
           ),
           walk(child_id, parent_id, path) as (
               select child_id, parent_id, array[child_id]
               from hierarchy_edges
               union all
               select walk.child_id, hierarchy_edges.parent_id, path || hierarchy_edges.child_id
               from walk
               join hierarchy_edges on hierarchy_edges.child_id = walk.parent_id
               where not hierarchy_edges.child_id = any(path)
           )
           select 1
           from walk
           where child_id = parent_id
       )
    then
        raise exception 'customer_hierarchy_cycle_detected'
            using errcode = '23514';
    end if;

    return new;
end;
$$;

drop trigger if exists customer_hierarchy_cycle_guard
    on customer_hierarchy_relationships;

create trigger customer_hierarchy_cycle_guard
    before insert or update on customer_hierarchy_relationships
    for each row
    execute function prevent_customer_hierarchy_cycle();
