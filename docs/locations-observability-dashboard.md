# Location Observability Dashboard

## Scope

`docs/locations-observability-dashboard.md` defines where location metrics, alerts, errors, and slow route signals are viewed before production release. It covers list latency, detail latency, mutation failures, geocode failures, geofence failures, duplicate detections, import failures, and export failures, links dashboard panels to runbook sections, and treats missing observability dashboard coverage as a production blocker.

The dashboard contract is represented in the backend by `LocationObservabilityDashboardPolicy` and `LocationObservabilityDashboardPanel`, checked by `location_observability_dashboard_policies`, returned by `location_observability_dashboard_panels`, validated by `location_observability_required_signal`, `location_observability_panel_has_operational_contract`, `location_observability_panels_cover_required_signals`, `location_observability_panels_have_runbook_links`, `location_observability_panel_blocks_production`, and `location_observability_dashboard_blocks_production`, surfaced by `location_observability_dashboard_rows`, and verified by `scripts/locations-observability-dashboard-check.ps1`. Each `LocationObservabilityDashboardPanel` records `panel_key`, `panel_name`, `metric_source`, `alert_threshold`, `slow_route_signal`, `error_signal`, `runbook_section`, `production_blocker`, and `route_impact`.

This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_observability_dashboard_surface` | Define where location metrics, alerts, errors, and slow route signals are viewed. | `location_observability_dashboard_missing` | `location_observability_dashboard_reviewed` |
| `location_observability_required_signals` | Include list latency, detail latency, mutation failures, geocode failures, geofence failures, duplicate detections, import failures, and export failures. | `location_observability_signal_missing` | `location_observability_signals_reviewed` |
| `location_observability_runbook_links` | Link dashboard panels to runbook sections. | `location_observability_runbook_link_missing` | `location_observability_runbook_links_reviewed` |
| `location_observability_production_blocker` | Treat missing observability dashboard as a production blocker. | `location_observability_production_blocked` | `location_observability_production_block_recorded` |
| `location_observability_route_impact` | Document route impact for every Location observability dashboard panel. | `location_observability_route_impact_missing` | `location_observability_route_impact_documented` |

## Dashboard Panels

| Panel | Metric source | Alert threshold | Slow route signal | Error signal | Runbook section | Production blocker | Route impact |
| --- | --- | --- | --- | --- | --- | --- | --- |
| list latency | `location_route_latency_ms` | p95 `GET /api/locations` latency > 750ms for 10 minutes | `GET /api/locations?q={query}&limit={limit}` | `location_list_query_failed` | `location_list_latency` | yes | Location directory list and export readiness |
| detail latency | `location_detail_hydration_latency_ms` | p95 `GET /api/locations/:id` latency > 900ms for 10 minutes | `GET /api/locations/:id` | `location_detail_hydration_failed` | `location_detail_latency` | yes | Location detail, inspector, contacts, hours, rules, geofence, and links |
| mutation failures | `location_mutation_failures_total` | mutation failure rate > 2% for 10 minutes | `PATCH /api/locations/:id` | `location_mutation_failed` | `location_mutation_failures` | yes | Location create, edit, archive, block, review, task, merge, and rule updates |
| geocode failures | `location_geocode_failures_total` | geocode failures > 5 in 15 minutes | `POST /api/locations/:id/geocode` | `location_geocode_provider_lookup_failed` | `location_geocode_failures` | yes | Address correction, geocode, timezone, map, and routing workflows |
| geofence failures | `location_geofence_failures_total` | geofence write or event failures > 5 in 15 minutes | `PUT /api/locations/:id/geofence` | `location_geofence_update_failed` | `location_geofence_failures` | yes | Geofence boundaries, events, arrivals, departures, and yard signals |
| duplicate detections | `location_duplicate_candidates_total` | duplicate candidates spike > 50 in 30 minutes | `GET /api/locations/:id/duplicate-candidates` | `location_duplicate_detection_failed` | `location_duplicate_detections` | no | Duplicate candidates, duplicate review, merge, and data quality workflows |
| import failures | `location_import_failures_total` | import validation or commit failures > 3 in 15 minutes | `POST /api/locations/import` | `location_import_failed` | `location_import_failures` | yes | Location import validation, import commit, and bulk data quality |
| export failures | `location_export_failures_total` | export failures > 3 in 15 minutes | `GET /api/locations/export` | `location_export_failed` | `location_export_failures` | yes | Location export, reporting, and operational handoff workflows |

## Production Blocker

Treat missing observability dashboard as a production blocker. Production signoff remains blocked when any required Location panel lacks a metric source, alert threshold, slow route signal, error signal, runbook section, alert ownership path, production blocker decision, or route impact.

## Route Inventory

Full Location API inventory for observability coverage: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-observability-dashboard-check.ps1` to verify the source contract, documentation contract, dashboard panels, required signals, runbook links, production blockers, and route inventory remain aligned. A successful local gate prints `Locations observability dashboard contract passed.`
