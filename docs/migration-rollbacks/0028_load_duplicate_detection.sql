drop index if exists loads_company_load_number_unique_idx;

-- Only restore the legacy global load-number constraint if production data has
-- no cross-company load_number collisions.
alter table loads
    add constraint loads_load_number_key unique(load_number);
