alter table carrier_lanes
    add column if not exists assignment_override boolean not null default false;

alter table carrier_lanes
    add column if not exists assignment_override_reason text;

alter table carrier_lanes
    drop constraint if exists carrier_lanes_assignment_override_reason_check;

alter table carrier_lanes
    add constraint carrier_lanes_assignment_override_reason_check
    check (
        assignment_override = false
        or assignment_override_reason is not null
        and btrim(assignment_override_reason) <> ''
    );
