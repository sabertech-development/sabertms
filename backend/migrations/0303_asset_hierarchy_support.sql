-- Asset hierarchy support.
--
-- Additive, tenant-scoped relationship storage for tractor-trailer pairings,
-- container-chassis pairings, dolly relationships, and parent-child equipment
-- records.

create table if not exists asset_hierarchy_relationships (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    related_asset_id uuid not null references assets(id) on delete cascade,
    relationship_type text not null,
    relationship_label text,
    active boolean not null default true,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_hierarchy_relationship_type_check check (
        relationship_type in (
            'tractor_trailer',
            'container_chassis',
            'dolly',
            'parent_child'
        )
    ),
    constraint asset_hierarchy_no_self_relationship check (asset_id <> related_asset_id)
);

create unique index if not exists asset_hierarchy_unique_active_relationship_idx
    on asset_hierarchy_relationships (
        company_name,
        asset_id,
        related_asset_id,
        relationship_type
    )
    where active;

create index if not exists asset_hierarchy_asset_idx
    on asset_hierarchy_relationships (company_name, asset_id, relationship_type, active);

create index if not exists asset_hierarchy_related_asset_idx
    on asset_hierarchy_relationships (company_name, related_asset_id, relationship_type, active);

create or replace function prevent_asset_hierarchy_cycle()
returns trigger
language plpgsql
as $$
begin
    if new.active
       and exists (
           with recursive hierarchy_edges as (
               select asset_id as parent_id, related_asset_id as child_id
               from asset_hierarchy_relationships
               where company_name = new.company_name
                 and active
                 and id <> new.id
               union all
               select new.asset_id, new.related_asset_id
           ),
           walk(parent_id, child_id, path) as (
               select parent_id, child_id, array[parent_id]
               from hierarchy_edges
               union all
               select walk.parent_id, hierarchy_edges.child_id, path || hierarchy_edges.parent_id
               from walk
               join hierarchy_edges on hierarchy_edges.parent_id = walk.child_id
               where not hierarchy_edges.parent_id = any(path)
           )
           select 1
           from walk
           where parent_id = child_id
       )
    then
        raise exception 'asset_hierarchy_cycle_detected'
            using errcode = '23514';
    end if;

    return new;
end;
$$;

drop trigger if exists asset_hierarchy_cycle_guard
    on asset_hierarchy_relationships;

create trigger asset_hierarchy_cycle_guard
    before insert or update on asset_hierarchy_relationships
    for each row
    execute function prevent_asset_hierarchy_cycle();
