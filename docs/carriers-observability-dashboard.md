# Carrier Observability Dashboard

## Scope

Carrier observability dashboard defines where carrier metrics, alerts, errors, and slow route signals are viewed before production release. It links every required panel to a production runbook section and treats missing observability dashboard coverage as a production blocker.

The dashboard contract is represented in the frontend by `CarrierObservabilityDashboardPolicy` and `CarrierObservabilityDashboardPanel`, checked by `carrier_observability_dashboard_policies`, surfaced by `carrier_observability_dashboard_rows`, and verified by `scripts/carriers-observability-dashboard-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_observability_dashboard_surface` | Define where carrier metrics, alerts, errors, and slow route signals are viewed. | `carrier_observability_dashboard_missing` | `carrier_observability_dashboard_reviewed` |
| `carrier_observability_required_signals` | Include list latency, detail latency, mutation failures, onboarding blockers, compliance holds, insurance holds, assignment failures, import failures, and export failures. | `carrier_observability_signal_missing` | `carrier_observability_signals_reviewed` |
| `carrier_observability_runbook_links` | Link dashboard panels to runbook sections. | `carrier_observability_runbook_link_missing` | `carrier_observability_runbook_links_reviewed` |
| `carrier_observability_production_blocker` | Treat missing observability dashboard as a production blocker. | `carrier_observability_production_blocked` | `carrier_observability_production_block_recorded` |
| `carrier_observability_route_impact` | Document route impact for every carrier observability dashboard panel. | `carrier_observability_route_impact_missing` | `carrier_observability_route_impact_documented` |

## Dashboard Panels

| Panel | Signal | Metric or log | Viewed in | Runbook section | Release blocker |
| --- | --- | --- | --- | --- | --- |
| Carrier list latency | list latency | `carrier_list_query_latency_ms` p95 and `carrier_list_route_errors_total` | Operations Observability > Carriers > Route latency | `carrier_list_failures` | Blocks release when list latency or list errors lack dashboard and alert evidence. |
| Carrier detail latency | detail latency | `carrier_detail_query_latency_ms` p95 and `carrier_detail_section_errors_total` | Operations Observability > Carriers > Route latency | `detail_hydration_failures` | Blocks release when detail latency, section hydration, or stable error dashboard evidence is missing. |
| Carrier mutation failures | mutation failures | `carrier_mutation_failures_total` by route, operation, stable error, and owner | Operations Observability > Carriers > Mutations | `mutation_failures` | Blocks release when mutation failures lack alert coverage. |
| Carrier onboarding blockers | onboarding blockers | `carrier_onboarding_blockers_total` by blocker type, owner, and age bucket | Operations Observability > Carriers > Readiness | `onboarding_blockers` | Blocks release when onboarding blocker dashboard or owner triage evidence is missing. |
| Carrier compliance holds | compliance holds | `carrier_compliance_holds_total` and `carrier_authority_verification_failures_total` | Operations Observability > Carriers > Compliance | `compliance_hold_spikes` | Blocks release when compliance hold, authority, legal hold, or bypass monitoring is missing. |
| Carrier insurance holds | insurance holds | `carrier_insurance_holds_total` and `carrier_insurance_verification_failures_total` | Operations Observability > Carriers > Compliance | `insurance_hold_spikes` | Blocks release when insurance hold, policy expiration, verification, or bypass monitoring is missing. |
| Carrier assignment failures | assignment failures | `carrier_assignment_eligibility_failures_total` by blocker, carrier status, and route | Operations Observability > Carriers > Readiness | `assignment_eligibility_failures` | Blocks release when assignment blocker or unsafe override monitoring is missing. |
| Carrier import failures | import failures | `carrier_import_failures_total` and `carrier_import_validation_errors_total` | Operations Observability > Carriers > Imports and exports | `import_failures` | Blocks release when import validation, parser, duplicate, or audit failure monitoring is missing. |
| Carrier export failures | export failures | `carrier_export_failures_total` and `carrier_export_rows_total` | Operations Observability > Carriers > Imports and exports | `export_failures` | Blocks release when export failure, redaction, row cap, or audit monitoring is missing. |

## Production Blocker Rule

Treat missing observability dashboard as a production blocker. Production signoff is blocked when any required panel lacks a metric or log, alert owner, threshold, dashboard location, runbook section, production blocker rule, or route impact.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-observability-dashboard-check.ps1` to verify the source contract, documentation contract, dashboard panels, required signals, runbook links, production blockers, and route inventory remain aligned.
