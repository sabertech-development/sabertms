create extension if not exists pg_trgm;

create index if not exists loads_load_number_compact_trgm_idx on loads using gin ((regexp_replace(load_number, '[^[:alnum:]]', '', 'g')) gin_trgm_ops);
create index if not exists customers_phone_digits_trgm_idx on customers using gin ((regexp_replace(phone, '[^[:digit:]]', '', 'g')) gin_trgm_ops);
create index if not exists carriers_phone_digits_trgm_idx on carriers using gin ((regexp_replace(phone, '[^[:digit:]]', '', 'g')) gin_trgm_ops);
create index if not exists contacts_phone_digits_trgm_idx on contacts using gin ((regexp_replace(phone, '[^[:digit:]]', '', 'g')) gin_trgm_ops);
