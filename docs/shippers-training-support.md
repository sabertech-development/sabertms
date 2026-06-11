# Shipper Training And Support

## Scope

`docs/shippers-training-support.md` defines terse operator training and support notes for the Shippers tab. Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export. Include common failure states and support escalation path. Keep notes terse and production-focused. Review notes before rollout.

The training support contract is represented in the frontend by `ShipperTrainingSupportPolicy` and `ShipperTrainingSupportNote`, checked by `shipper_training_support_policies`, returned by `shipper_training_support_notes`, validated by `shipper_training_support_note_has_required_controls` and `shipper_training_support_note_ready_for_rollout`, surfaced by `shipper_training_support_rows`, and verified by `scripts/shippers-training-support-check.ps1`.

Each `ShipperTrainingSupportNote` records `note_key`, `workflow`, `operator_steps`, `common_failure_states`, `support_escalation_path`, `production_note`, `rollout_review`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_training_support_operator_notes` | Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export. | `shipper_training_support_notes_missing` | `shipper_training_support_operator_notes_reviewed` |
| `shipper_training_support_failure_states` | Include common failure states. | `shipper_training_support_failure_states_missing` | `shipper_training_support_failure_states_reviewed` |
| `shipper_training_support_escalation_path` | Include support escalation path. | `shipper_training_support_escalation_missing` | `shipper_training_support_escalation_recorded` |
| `shipper_training_support_production_focus` | Keep notes terse and production-focused. | `shipper_training_support_production_focus_missing` | `shipper_training_support_production_focus_reviewed` |
| `shipper_training_support_rollout_review` | Review notes before rollout. | `shipper_training_support_rollout_review_missing` | `shipper_training_support_rollout_review_recorded` |
| `shipper_training_support_route_impact` | Document route impact for every training and support note. | `shipper_training_support_route_impact_missing` | `shipper_training_support_route_impact_documented` |

## Workflow Notes

| Workflow | Operator note | Common failure states | Support escalation path | Rollout review |
| --- | --- | --- | --- | --- |
| `directory` | Use directory status, owner, updated, risk, appointment, and pickup columns before opening the inspector. | empty directory; permission denied; stale directory results | support escalation path: dispatcher lead, customer operations owner, engineering support | Review notes before rollout with dispatcher support |
| `filters` | Use status, appointment, flag, owner, and sort filters; clear filters before reporting missing shippers. | no matches; invalid filter state; stale filtered route | support escalation path: customer operations support, frontend owner | Review notes before rollout with customer operations |
| `inspector` | Use inspector profile, risk, performance, setup, contacts, tasks, and audit state; do not copy restricted values. | shipper not found; restricted field redacted; inspector permission denied | support escalation path: shipper owner, compliance owner, engineering support | Review notes before rollout with compliance |
| `linked customers` | Confirm linked customer context and duplicate candidates before linking or merging. | customer mismatch; duplicate candidate unresolved; merge blocked | support escalation path: customer operations owner, admin approver | Review notes before rollout with customer operations |
| `pickup locations` | Verify pickup locations, geofences, and check-ins against facility evidence. | missing location; geofence mismatch; check-in blocked | support escalation path: warehouse operations owner, dispatcher lead | Review notes before rollout with warehouse operations |
| `contacts` | Verify contacts by role and channel; keep private contact values out of tickets. | missing primary contact; invalid contact channel; contact mutation denied | support escalation path: customer operations support, compliance owner | Review notes before rollout with customer operations |
| `pickup rules` | Review pickup hours and appointment requirements before dispatch use. | missing pickup hours; appointment rule conflict; pickup rule update denied | support escalation path: dispatcher lead, warehouse operations owner | Review notes before rollout with dispatcher |
| `access rules` | Review driver-facing access rules and permissioned restricted instructions. | restricted instruction redacted; access rule missing; access mutation denied | support escalation path: warehouse operations owner, compliance owner | Review notes before rollout with compliance |
| `commodity rules` | Confirm commodity rules, packaging rules, hazmat, and temperature handling before load creation. | commodity rule missing; packaging conflict; compliance review required | support escalation path: warehouse operations owner, compliance support | Review notes before rollout with warehouse operations |
| `documents` | Confirm document requirements and document status before pickup. | document missing; document requirement conflict; document update denied | support escalation path: compliance support, warehouse operations owner | Review notes before rollout with compliance |
| `load defaults` | Review load defaults and required reference rules before load creation. | load default missing; required reference rule missing; default update denied | support escalation path: customer operations support, dispatcher lead | Review notes before rollout with customer operations |
| `import` | Run import validation before import and fix validation errors before mutation. | import validation failed; duplicate candidate detected; blocked shipper import rejected | support escalation path: customer operations import owner, engineering support | Review notes before rollout with QA evidence |
| `export` | Confirm export permission and redaction before sharing files. | export permission denied; export redaction mismatch; export route failed | support escalation path: customer operations support, compliance owner | Review notes before rollout with compliance |

Every workflow note must stay terse and production-focused, include common failure states, name the support escalation path, and be reviewed before rollout.

## Route Inventory

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-training-support-check.ps1` to verify the source contract, training support documentation, route inventory, operator notes, common failure states, support escalation path, production focus, and rollout review remain aligned. A successful local gate prints `Shippers training support contract passed.`
