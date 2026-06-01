alter table locations add column if not exists customer_location_type text;
alter table locations add column if not exists hours text;
alter table locations add column if not exists appointment_rules text;
alter table locations add column if not exists dock_rules text;
alter table locations add column if not exists accessorial_defaults text;
alter table locations add column if not exists facility_contact text;

create index if not exists locations_customer_linked_idx
    on locations using gin (linked_customer_ids);

create index if not exists locations_company_customer_location_type_idx
    on locations (company_name, customer_location_type)
    where customer_location_type is not null;
