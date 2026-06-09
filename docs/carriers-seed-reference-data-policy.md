# Carrier Seed And Reference Data Policy

Carrier seed and reference data policy defines allowed carrier types, equipment codes, compliance codes, insurance codes, hold codes, onboarding steps, and risk codes. It separates production reference data from local test fixtures, prevents demo seed data from appearing in production, and documents reference data ownership. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Reference Data Matrix

| Category | Allowed values | Production reference data source | Local test fixtures boundary | Demo data guard | Reference data ownership | Stable error |
| --- | --- | --- | --- | --- | --- | --- |
| carrier_types | asset; brokerage; owner_operator; drayage; intermodal; ltl; expedited | carrier reference data registry | local fixtures may use only values listed here and must set fixture_scope=local_test | reject demo carrier type seeds in production import, create, and update workflows | carrier operations owner | `carrier_reference_data_invalid_value` |
| equipment_codes | dry_van; reefer; flatbed; step_deck; power_only; tanker; hazmat_van; intermodal_container | equipment reference data registry | test equipment fixtures stay under local seed files and cannot hydrate production directories | reject demo equipment codes and free-text equipment aliases in production | carrier operations owner | `carrier_reference_data_invalid_value` |
| compliance_codes | authority_active; authority_inactive; safety_satisfactory; safety_conditional; safety_unsatisfactory; document_missing; document_expired | compliance reference data registry | compliance fixtures must not create production compliance states or document evidence | reject demo compliance codes in carrier compliance, authority, import, and onboarding workflows | compliance owner | `carrier_reference_data_invalid_value` |
| insurance_codes | auto_liability; cargo; general_liability; workers_comp; umbrella; certificate_pending; certificate_verified; certificate_expired | insurance reference data registry | insurance fixtures may use synthetic certificates only when fixture_scope=local_test | reject demo insurance policies, fake certificates, and placeholder limits in production | insurance owner | `carrier_reference_data_demo_seed_forbidden` |
| hold_codes | compliance_hold; insurance_hold; payment_hold; fraud_hold; customer_restriction_hold; do_not_use_hold; legal_hold | carrier hold reference data registry | hold fixtures must not create active production blockers or assignment restrictions | reject demo hold codes that would block or unblock production assignment | risk owner | `carrier_reference_data_invalid_value` |
| onboarding_steps | collect_profile; verify_authority; verify_insurance; collect_packet; approve_packet; setup_payment; setup_tracking; activate_carrier | carrier onboarding reference data registry | onboarding fixtures are local-only and cannot satisfy production activation prerequisites | reject demo onboarding steps, fake packet completion, and placeholder approval evidence in production | carrier onboarding owner | `carrier_reference_data_demo_seed_forbidden` |
| risk_codes | low; medium; high; critical; fraud_clear; fraud_review; fraud_blocked; claims_watch; do_not_use | carrier risk reference data registry | risk fixtures must not alter production fraud, claims, or do-not-use evaluation | reject demo risk codes, fake fraud clearances, and placeholder claims outcomes in production | risk owner | `carrier_reference_data_demo_seed_forbidden` |

## Production Rules

- Production reference data must come from the named reference data registry for the category.
- Local test fixtures must be clearly scoped as `local_test` and must not hydrate production directories, imports, exports, assignment decisions, compliance automation, insurance verification, payment workflow, or customer notifications.
- Prevent demo seed data from appearing in production by rejecting placeholder company names, fake carrier records, demo certificates, synthetic authority evidence, fake packet approvals, and sample risk decisions.
- Reference data ownership belongs to the owner listed in the matrix; owner changes require release review and route documentation updates.
- Mutating routes must reject unsupported reference values with `carrier_reference_data_invalid_value`.
- Production routes must reject demo or fixture-scoped values with `carrier_reference_data_demo_seed_forbidden`.

## Route Coverage

Seed and reference data policy evidence covers browser routes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

Seed and reference data policy evidence covers API routes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Local Gate

Run `scripts/carriers-seed-reference-data-policy-check.ps1` before carrier production signoff. The gate validates this document, `apiroutes.md`, frontend `CarrierReferenceDataPolicy`, `carrier_seed_reference_data_policies`, allowed values, fixture boundaries, demo-data guards, and reference data ownership.
