-- Durable indexes for load-backed geofence event classification and duplicate suppression.
-- Rollback: drop these indexes after confirming no tracking geofence event ingestion depends on them.

create unique index if not exists load_events_tracking_geofence_provider_event_idx
    on load_events (load_id, ((event_data->>'provider_event_id')))
    where event_type = 'tracking_geofence_event'
      and event_data ? 'provider_event_id';

create index if not exists load_events_tracking_geofence_sequence_idx
    on load_events (
        load_id,
        ((event_data->>'geofence_id')),
        ((event_data->>'geofence_boundary_action')),
        created_at desc,
        id desc
    )
    where event_type = 'tracking_geofence_event';

create index if not exists load_events_tracking_geofence_classification_idx
    on load_events (
        load_id,
        ((event_data->>'event_classification')),
        created_at desc,
        id desc
    )
    where event_type = 'tracking_geofence_event';
