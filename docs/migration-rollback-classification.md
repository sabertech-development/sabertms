# Migration Rollback Classification

Saber TMS migrations must have rollback classification before production release. This file is checked by `scripts/check-migration-rollback-classification.ps1`.

## Classification Rules

- `reversible`: the migration can be backed out directly with rollback SQL or by dropping additive indexes/objects after the application revision is made compatible.
- `compensating`: direct rollback can remove route-facing configuration or records, so recovery requires a compatible application revision plus preservation, correction, or forward-fix evidence.
- `forward-only`: rollback is not safe without restoring from a verified database backup or restore point because the migration removes data, rewrites production state, or intentionally removes demo/seed data.

## Release Gate

Release is blocked when any file in `backend/migrations` is missing from this inventory, uses a class other than `reversible`, `compensating`, or `forward-only`, has no restore point requirement, has no tested recovery path, or exposes credentials, tokens, private notes, raw provider payloads, contact details, precise coordinates, margin, cost data, database URLs, authorization headers, cookies, or SQL stack traces.

Forward-only migrations require restore-point evidence before deployment. Compensating migrations require evidence that the forward fix or compatible application revision was tested before deployment. Reversible migrations require direct rollback SQL, index/object drop notes, or documented compatibility checks before deployment.

## Required Verification

Run both migration gates before release:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1
powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1
```

## Inventory

| Migration | Classification | Restore Point | Tested Recovery Path |
| --- | --- | --- | --- |
| backend/migrations/0001_auth.sql | compensating | required before auth schema deploy | Compatible app revision or forward fix must preserve users, sessions, password hashes, company scope, and auth audit evidence; restore from backup if identity rows are corrupted. |
| backend/migrations/0002_loadboard_core.sql | compensating | required before loadboard core deploy | Compatible app revision or forward fix must preserve loads, load events, company scope, STLoads references, and audit evidence; restore from backup if core freight records are corrupted. |
| backend/migrations/0003_network_core.sql | compensating | required before network core deploy | Compatible app revision or forward fix must preserve customers, shippers, carriers, assets, locations, company scope, and audit evidence; restore from backup if network records are corrupted. |
| backend/migrations/0004_search_permissions.sql | compensating | required before permission schema deploy | Compatible app revision or forward fix must preserve permission assignments and deny unsafe access until permission records are verified. |
| backend/migrations/0005_search_indexes.sql | reversible | restore point recommended before index deploy | Drop only added search indexes after deploying a compatible app revision; verify search reads remain company scoped. |
| backend/migrations/0006_saved_search_views.sql | compensating | required before saved view deploy | Compatible app revision or forward fix must preserve user saved views or export them before table rollback. |
| backend/migrations/0007_search_alerts.sql | compensating | required before alert deploy | Compatible app revision or forward fix must preserve alert definitions and notification state before rollback. |
| backend/migrations/0008_search_audit.sql | compensating | required before audit schema deploy | Preserve audit rows before rollback; restore from backup if audit history is corrupted or removed. |
| backend/migrations/0009_auth_registration.sql | compensating | required before registration deploy | Compatible app revision or forward fix must preserve registered users, companies, trial state, and auth safety. |
| backend/migrations/0010_recent_searches.sql | compensating | required before recent search deploy | Compatible app revision or forward fix must preserve or safely discard user-owned recent search preferences with approval. |
| backend/migrations/0011_saved_search_view_state.sql | compensating | required before saved view state deploy | Compatible app revision or forward fix must preserve view state or reset safely per user. |
| backend/migrations/0012_search_quality_events.sql | compensating | required before quality event deploy | Preserve search quality evidence before rollback or use forward fix for event shape changes. |
| backend/migrations/0013_tenant_isolation.sql | compensating | required before tenant isolation deploy | Compatible app revision or forward fix must prove company scope and reject cross-company reads before rollback. |
| backend/migrations/0014_standardized_search_audit.sql | compensating | required before audit standardization deploy | Preserve standardized audit events and restore from backup if audit rows are corrupted. |
| backend/migrations/0015_normalized_search_indexes.sql | reversible | restore point recommended before index deploy | Drop only added normalized search indexes after compatible app deploy; verify search performance and tenant scope. |
| backend/migrations/0016_saved_search_view_last_used.sql | compensating | required before saved view metadata deploy | Compatible app revision or forward fix must preserve or safely reset last-used metadata. |
| backend/migrations/0017_search_alert_execution.sql | compensating | required before alert execution deploy | Preserve alert execution state and use compatible app revision before rollback. |
| backend/migrations/0018_dashboard_preferences.sql | compensating | required before dashboard preference deploy | Preserve user/company dashboard preferences or reset safely with approval after compatible app deploy. |
| backend/migrations/0019_dashboard_operational_tables.sql | compensating | required before dashboard table deploy | Compatible app revision or forward fix must preserve operational dashboard records and company scope. |
| backend/migrations/0020_dashboard_indexes.sql | reversible | restore point recommended before index deploy | Drop only dashboard indexes after compatible app deploy; verify dashboard query plans. |
| backend/migrations/0021_task_source_record_refs.sql | compensating | required before task reference deploy | Preserve task source references or forward fix related record links before rollback. |
| backend/migrations/0022_load_assignment.sql | compensating | required before load assignment deploy | Preserve dispatcher, carrier, and assignment state; restore from backup if assignment history is corrupted. |
| backend/migrations/0023_dashboard_idempotency_keys.sql | compensating | required before idempotency deploy | Preserve idempotency keys or safely expire them with duplicate-write review. |
| backend/migrations/0024_loads_query_indexes.sql | reversible | restore point recommended before index deploy | Drop only added load query indexes after compatible app deploy; verify load list/export query plans. |
| backend/migrations/0025_load_requirement_configs.sql | compensating | required before load requirement deploy | Preserve load requirement configs or deploy compatible defaults before rollback. |
| backend/migrations/0026_load_feature_flags.sql | compensating | required before feature flag deploy | Preserve company feature flags or deploy compatible defaults before rollback. |
| backend/migrations/0027_task_table_columns.sql | compensating | required before task column deploy | Preserve task state and deploy compatible app revision before column rollback or forward fix. |
| backend/migrations/0028_load_duplicate_detection.sql | compensating | required before duplicate detection deploy | Preserve duplicate detection evidence and verify same-company duplicate rules before rollback. |
| backend/migrations/0029_customer_tenders.sql | compensating | required before tender deploy | Preserve tender records and acceptance links; use documented tender rollback only after compatible app deploy. |
| backend/migrations/0030_load_templates.sql | compensating | required before template deploy | Preserve template definitions and recurrence state before rollback. |
| backend/migrations/0031_load_exceptions.sql | compensating | required before exception deploy | Preserve open exception state and audit evidence before rollback. |
| backend/migrations/0032_load_appointments.sql | compensating | required before appointment deploy | Preserve active appointment windows and facility timezones before rollback. |
| backend/migrations/0033_task_type_taxonomy.sql | compensating | required before task taxonomy deploy | Preserve task type mappings and deploy compatible app handling before rollback. |
| backend/migrations/0034_task_comments.sql | compensating | required before task comments deploy | Preserve task comments and audit evidence before rollback. |
| backend/migrations/0035_task_query_indexes.sql | reversible | restore point recommended before index deploy | Drop only task query indexes after compatible app deploy; verify task query plans. |
| backend/migrations/0036_load_requirement_reference_rules.sql | compensating | required before reference rule deploy | Preserve reference validation rules or deploy compatible defaults before rollback. |
| backend/migrations/0037_task_templates.sql | compensating | required before task template deploy | Preserve task template definitions before rollback. |
| backend/migrations/0038_task_recurrences.sql | compensating | required before task recurrence deploy | Preserve recurrence definitions and generated link evidence before rollback. |
| backend/migrations/0039_task_dependencies.sql | compensating | required before task dependency deploy | Preserve dependency graph and verify no orphaned tasks before rollback. |
| backend/migrations/0040_task_escalation_policies.sql | compensating | required before escalation policy deploy | Preserve escalation rules and deploy compatible defaults before rollback. |
| backend/migrations/0041_task_notification_preferences.sql | compensating | required before task notification preference deploy | Preserve notification preferences or reset safely with user/company scope. |
| backend/migrations/0042_task_in_app_notifications.sql | compensating | required before in-app notification deploy | Preserve notification delivery state before rollback. |
| backend/migrations/0043_task_mentions.sql | compensating | required before mention deploy | Preserve mentions and notification links before rollback. |
| backend/migrations/0044_task_assignment_rules.sql | compensating | required before assignment rule deploy | Preserve assignment rules and verify fallback owners before rollback. |
| backend/migrations/0045_task_attachments.sql | compensating | required before task attachment deploy | Preserve attachment metadata and storage references before rollback. |
| backend/migrations/0046_task_document_links.sql | compensating | required before task document link deploy | Preserve task-document relationships before rollback. |
| backend/migrations/0047_task_load_links.sql | compensating | required before task load link deploy | Preserve task-load relationships before rollback. |
| backend/migrations/0048_task_accounting_links.sql | compensating | required before accounting link deploy | Preserve accounting handoff links before rollback. |
| backend/migrations/0049_task_tracking_links.sql | compensating | required before tracking link deploy | Preserve tracking-related task links before rollback. |
| backend/migrations/0050_task_loadboard_links.sql | compensating | required before loadboard link deploy | Preserve STLoads-source task references without mutating STLoads board records. |
| backend/migrations/0051_task_saved_view_indexes.sql | reversible | restore point recommended before index deploy | Drop only task saved-view indexes after compatible app deploy; verify saved view query plans. |
| backend/migrations/0052_task_external_notification_deliveries.sql | compensating | required before external notification deploy | Preserve delivery attempts and audit references before rollback. |
| backend/migrations/0053_loadboard_webhook_state_columns.sql | compensating | required before webhook state deploy | Preserve webhook state and retry evidence before rollback. |
| backend/migrations/0054_customer_tender_partner_isolation.sql | compensating | required before partner isolation deploy | Verify tender partner company scope before rollback or forward fix. |
| backend/migrations/0055_customer_tender_query_indexes.sql | reversible | restore point recommended before index deploy | Drop only tender query indexes after compatible app deploy; verify tender list/export query plans. |
| backend/migrations/0056_document_virus_scan_status.sql | compensating | required before document scan deploy | Preserve scan state and block unsafe sends until scan evidence is verified. |
| backend/migrations/0057_document_links.sql | compensating | required before document link deploy | Preserve document relationships before rollback. |
| backend/migrations/0058_document_versions.sql | compensating | required before document version deploy | Preserve immutable version history before rollback. |
| backend/migrations/0059_document_duplicate_detection.sql | compensating | required before duplicate detection deploy | Preserve duplicate evidence and verify document tenant scope before rollback. |
| backend/migrations/0060_document_text_extractions.sql | compensating | required before text extraction deploy | Preserve OCR/text extraction records or safely regenerate after compatible app deploy. |
| backend/migrations/0061_carrier_create_profile.sql | compensating | required before carrier profile deploy | Preserve carrier profiles and compliance identifiers before rollback. |
| backend/migrations/0062_carrier_edit_remittance_fields.sql | compensating | required before remittance deploy | Preserve remittance fields and sensitive payment metadata before rollback. |
| backend/migrations/0063_carrier_status_controls.sql | compensating | required before carrier status deploy | Preserve carrier status, reasons, and assignment block state before rollback. |
| backend/migrations/0064_carrier_contacts_preferences.sql | compensating | required before carrier contact deploy | Preserve contacts and communication preferences before rollback. |
| backend/migrations/0065_carrier_compliance_summary.sql | compensating | required before compliance summary deploy | Preserve compliance state and assignment eligibility before rollback. |
| backend/migrations/0066_carrier_compliance_document_links.sql | compensating | required before compliance document link deploy | Preserve compliance document relationships before rollback. |
| backend/migrations/0067_location_edit_profile_fields.sql | compensating | required before location profile deploy | Preserve location profile fields, facility rules, and contacts before rollback. |
| backend/migrations/0069_assets_create.sql | compensating | required before asset profile deploy | Preserve asset records and company ownership before rollback. |
| backend/migrations/0070_assets_edit_profile_fields.sql | compensating | required before asset edit deploy | Preserve asset operational fields before rollback. |
| backend/migrations/0071_assets_status_controls.sql | compensating | required before asset status deploy | Preserve asset status reasons and dispatch block state before rollback. |
| backend/migrations/0072_carrier_insurance_verification.sql | compensating | required before insurance verification deploy | Preserve policy evidence and compliance hold state before rollback. |
| backend/migrations/0073_assets_equipment_classification.sql | compensating | required before equipment classification deploy | Preserve equipment capability classification before rollback. |
| backend/migrations/0074_carrier_authority_verification.sql | compensating | required before authority verification deploy | Preserve authority checks and override evidence before rollback. |
| backend/migrations/0075_assets_capability_flags.sql | compensating | required before asset capability deploy | Preserve asset capability flags and assignment eligibility before rollback. |
| backend/migrations/0076_carrier_packet_workflow.sql | compensating | required before carrier packet deploy | Preserve onboarding packet state and document links before rollback. |
| backend/migrations/0077_carrier_document_links.sql | compensating | required before carrier document link deploy | Preserve carrier document metadata and sensitive gates before rollback. |
| backend/migrations/0078_carrier_lanes.sql | compensating | required before carrier lane deploy | Preserve carrier lane preferences and assignment eligibility before rollback. |
| backend/migrations/0079_tracking_query_indexes.sql | reversible | restore point recommended before index deploy | Drop only tracking indexes through documented rollback SQL; verify tracking query plans and company scope. |
| backend/migrations/0080_assets_dimensions_capacity.sql | compensating | required before asset dimension deploy | Preserve capacity, dimensions, and clearance data before rollback. |
| backend/migrations/0185_asset_ownership_model.sql | compensating | required before asset ownership deploy | Preserve tenant-scoped asset ownership type, owner, lessor, lease dates, ownership notes, financial redaction evidence, and audit records before rollback or forward fix. |
| backend/migrations/0187_asset_terminal_home_base.sql | compensating | required before asset terminal deploy | Preserve tenant-scoped asset terminal, home base, yard, operating region, dispatch availability linkage, and audit records before rollback or forward fix. |
| backend/migrations/0081_carrier_lane_edit_workflow.sql | compensating | required before carrier lane workflow deploy | Preserve lane edit audit evidence and assignment impact before rollback. |
| backend/migrations/0082_load_user_preferences.sql | compensating | required before load preference deploy | Preserve user load table preferences or reset safely per user. |
| backend/migrations/0083_location_contact_index.sql | reversible | restore point recommended before index deploy | Drop only location contact indexes after compatible app deploy; verify location contact query plans. |
| backend/migrations/0084_document_expiration_tracking.sql | compensating | required before document expiration deploy | Preserve expiration state and compliance blockers before rollback. |
| backend/migrations/0085_document_retention_policy.sql | compensating | required before retention policy deploy | Preserve retention rules and legal requirements before rollback. |
| backend/migrations/0086_document_legal_hold.sql | compensating | required before legal hold deploy | Preserve legal hold records and block destructive actions during rollback. |
| backend/migrations/0087_document_lifecycle_actions.sql | compensating | required before lifecycle action deploy | Preserve lifecycle audit and prevent accidental purge during rollback. |
| backend/migrations/0088_document_external_source_capture.sql | compensating | required before external source deploy | Preserve source metadata and restricted payload boundaries before rollback. |
| backend/migrations/0089_tracking_provider_configurations.sql | compensating | required before tracking provider deploy | Preserve provider configs and credentials outside repo before rollback. |
| backend/migrations/0090_tracking_geofence_configurations.sql | compensating | required before geofence deploy | Preserve geofence rules and route visibility behavior before rollback. |
| backend/migrations/0091_tracking_customer_visibility_rules.sql | compensating | required before customer visibility deploy | Preserve visibility allowlists and denylists before rollback. |
| backend/migrations/0092_tracking_privacy_consent_policy.sql | compensating | required before privacy consent deploy | Preserve privacy consent and restricted location policy before rollback. |
| backend/migrations/0093_tracking_outbox_events.sql | compensating | required before tracking outbox deploy | Preserve outbox event state and idempotency before rollback. |
| backend/migrations/0094_document_stloads_sync.sql | compensating | required before document STLoads sync deploy | Preserve STLoads document sync links without mutating STLoads board state. |
| backend/migrations/0095_document_billing_handoff.sql | compensating | required before billing handoff deploy | Preserve billing evidence package links before rollback. |
| backend/migrations/0096_document_compliance_handoff.sql | compensating | required before compliance handoff deploy | Preserve compliance evidence and handoff records before rollback. |
| backend/migrations/0097_document_notes.sql | compensating | required before document note deploy | Preserve internal/customer-visible note separation before rollback. |
| backend/migrations/0098_document_email_ingestion.sql | compensating | required before email ingestion deploy | Preserve ingestion batches, source mailbox metadata, and audit evidence before rollback. |
| backend/migrations/0099_document_permissions.sql | compensating | required before document permission deploy | Preserve document permission rules and deny unsafe access during rollback. |
| backend/migrations/0100_document_template_seed_strategy.sql | compensating | required before template seed deploy | Preserve company template seed state or regenerate safely after compatible app deploy. |
| backend/migrations/0101_document_immutable_originals.sql | compensating | required before immutable original deploy | Preserve original document storage references and block destructive rollback. |
| backend/migrations/0102_document_storage_contract.sql | compensating | required before storage contract deploy | Preserve storage contract metadata and signed URL policy before rollback. |
| backend/migrations/0103_document_external_shares.sql | compensating | required before external share deploy | Preserve active share state and revoke unsafe shares before rollback. |
| backend/migrations/0104_document_packages.sql | compensating | required before package deploy | Preserve document package memberships before rollback. |
| backend/migrations/0105_document_split_merge_operations.sql | compensating | required before split/merge deploy | Preserve split/merge lineage and audit evidence before rollback. |
| backend/migrations/0106_document_photo_metadata.sql | compensating | required before photo metadata deploy | Preserve photo metadata and privacy restrictions before rollback. |
| backend/migrations/0107_document_photo_evidence.sql | compensating | required before photo evidence deploy | Preserve photo evidence links and chain-of-custody before rollback. |
| backend/migrations/0108_document_quality_checks.sql | compensating | required before quality check deploy | Preserve quality check results or regenerate safely after compatible app deploy. |
| backend/migrations/0109_document_review_assignments.sql | compensating | required before review assignment deploy | Preserve review ownership and SLA state before rollback. |
| backend/migrations/0110_document_visibility_policies.sql | compensating | required before visibility policy deploy | Preserve document visibility rules and deny unsafe access during rollback. |
| backend/migrations/0111_document_requests.sql | compensating | required before document request deploy | Preserve document requests and customer/carrier visibility before rollback. |
| backend/migrations/0112_document_request_reminders.sql | compensating | required before reminder deploy | Preserve reminder state and notification audit before rollback. |
| backend/migrations/0113_document_matching_confidence.sql | compensating | required before matching confidence deploy | Preserve matching evidence and conflict state before rollback. |
| backend/migrations/0114_document_matching_conflict_resolutions.sql | compensating | required before conflict resolution deploy | Preserve conflict resolution audit and evidence before rollback. |
| backend/migrations/0115_customer_create_profile_fields.sql | compensating | required before customer profile deploy | Preserve customer profile fields and company scope before rollback. |
| backend/migrations/0116_customer_edit_profile_fields.sql | compensating | required before customer edit deploy | Preserve customer edits and audit evidence before rollback. |
| backend/migrations/0117_customer_status_controls.sql | compensating | required before customer status deploy | Preserve credit hold/block status and reason evidence before rollback. |
| backend/migrations/0118_customer_contacts.sql | compensating | required before customer contact deploy | Preserve customer contacts and contact visibility restrictions before rollback. |
| backend/migrations/0119_customer_locations.sql | compensating | required before customer location deploy | Preserve customer location relationships and operating rules before rollback. |
| backend/migrations/0120_document_corrections.sql | compensating | required before correction deploy | Preserve correction audit and evidence before rollback. |
| backend/migrations/0121_document_purge_actions.sql | forward-only | required before purge action deploy | Rollback requires verified backup/restore or compensating restoration because purge workflows can remove or hide document evidence. |
| backend/migrations/0122_document_observability_events.sql | compensating | required before observability event deploy | Preserve observability evidence or forward fix event shape before rollback. |
| backend/migrations/0123_document_tags.sql | compensating | required before tag deploy | Preserve tag assignments and company scope before rollback. |
| backend/migrations/0124_document_page_operations.sql | compensating | required before page operation deploy | Preserve page operation lineage and audit evidence before rollback. |
| backend/migrations/0125_document_annotations.sql | compensating | required before annotation deploy | Preserve annotation records and visibility restrictions before rollback. |
| backend/migrations/0126_document_portal_publications.sql | compensating | required before portal publication deploy | Preserve publication state and revoke unsafe portal exposure before rollback. |
| backend/migrations/0127_document_request_templates.sql | compensating | required before request template deploy | Preserve request templates and company defaults before rollback. |
| backend/migrations/0128_document_auto_classification.sql | compensating | required before auto classification deploy | Preserve classification evidence or regenerate safely after compatible app deploy. |
| backend/migrations/0129_document_recognized_codes.sql | compensating | required before recognized code deploy | Preserve recognized code mappings and confidence evidence before rollback. |
| backend/migrations/0130_document_compliance_validation.sql | compensating | required before compliance validation deploy | Preserve validation results and compliance blockers before rollback. |
| backend/migrations/0131_document_billing_packet_readiness.sql | compensating | required before billing readiness deploy | Preserve billing packet readiness evidence before rollback. |
| backend/migrations/0132_document_claims_packet_readiness.sql | compensating | required before claims readiness deploy | Preserve claims packet evidence and legal hold state before rollback. |
| backend/migrations/0133_document_subscription_events.sql | compensating | required before subscription event deploy | Preserve subscription event state and delivery audit before rollback. |
| backend/migrations/0134_document_webhook_deliveries.sql | compensating | required before webhook delivery deploy | Preserve webhook delivery attempts and idempotency before rollback. |
| backend/migrations/0135_document_legacy_import.sql | compensating | required before legacy import deploy | Preserve import batch ids and rollback/correction plan before rollback. |
| backend/migrations/0136_document_storage_lifecycle.sql | forward-only | required before lifecycle deploy | Rollback requires verified backup/restore or compensating restoration because storage lifecycle policy can alter retention or availability. |
| backend/migrations/0137_xyz_xpress_operations_demo_pack.sql | compensating | required before demo seed deploy | Compatible app revision or cleanup migration must preserve demo isolation for `info@xyzxpressltd.com` and prevent other accounts from seeing demo data. |
| backend/migrations/0138_operations_user_preferences.sql | compensating | required before operations preference deploy | Preserve operations preferences or reset safely per user/company before rollback. |
| backend/migrations/0139_operations_exceptions.sql | compensating | required before operations exception deploy | Preserve active exceptions, ownership, SLA, and audit evidence before rollback. |
| backend/migrations/0140_operations_exception_reassignment_history.sql | compensating | required before reassignment history deploy | Preserve reassignment history and owner audit before rollback. |
| backend/migrations/0141_operations_sla_rules.sql | compensating | required before SLA rule deploy | Preserve SLA rules and customer/team overrides before rollback. |
| backend/migrations/0142_operations_activity_events.sql | compensating | required before activity event deploy | Preserve cross-module activity feed history before rollback. |
| backend/migrations/0143_operations_bulk_reviews.sql | compensating | required before bulk review deploy | Preserve bulk review evidence and blocked/skipped record details before rollback. |
| backend/migrations/0144_operations_audit_events.sql | compensating | required before operations audit deploy | Preserve operations audit history; restore from backup if audit evidence is corrupted. |
| backend/migrations/0145_operations_saved_views.sql | compensating | required before operations saved view deploy | Preserve role/user saved views or reset safely by company before rollback. |
| backend/migrations/0146_operations_reason_code_configs.sql | compensating | required before reason code deploy | Preserve reason code configs and required action mappings before rollback. |
| backend/migrations/0147_operations_handoffs.sql | compensating | required before handoff deploy | Preserve shift handoff records and next-action evidence before rollback. |
| backend/migrations/0148_operations_supervisor_reviews.sql | compensating | required before supervisor review deploy | Preserve supervisor decisions, approvals, and audit evidence before rollback. |
| backend/migrations/0149_operations_data_quality_corrections.sql | compensating | required before data quality deploy | Preserve correction records and source evidence before rollback. |
| backend/migrations/0150_operations_export_events.sql | compensating | required before export event deploy | Preserve export audit, redaction profile, selected records, retention class, and download expiry before rollback. |
| backend/migrations/0151_operations_legal_holds.sql | compensating | required before legal hold deploy | Preserve legal holds and block destructive actions during rollback. |
| backend/migrations/0152_remove_xyz_xpress_operations_demo_pack.sql | forward-only | required before demo cleanup deploy | Rollback requires reseeding through an approved demo seed migration or verified backup; production cleanup must not affect non-demo accounts. |
| backend/migrations/0153_operations_export_governance.sql | compensating | required before export governance deploy | Preserve export governance columns, constraints, and audit evidence before rollback or forward fix. |
| backend/migrations/0154_customer_location_geofences.sql | compensating | required before customer geofence deploy | Preserve tenant-scoped location coordinates, geofence state, source evidence, and coordinate visibility controls before rollback or forward fix. |
| backend/migrations/0155_customer_billing_rules.sql | compensating | required before customer billing rules deploy | Preserve tenant-scoped billing rules, invoice controls, accessorial approvals, and billing hold evidence before rollback or forward fix. |
| backend/migrations/0156_customer_credit_controls.sql | compensating | required before customer credit control deploy | Preserve customer credit status, limits, hold reasons, and load-creation gating evidence before rollback or forward fix. |
| backend/migrations/0157_customer_document_requirements.sql | compensating | required before customer document requirements deploy | Preserve closeout requirements, billing packet blockers, document labels, and customer-specific document evidence before rollback or forward fix. |
| backend/migrations/0158_customer_service_rules.sql | compensating | required before customer service rules deploy | Preserve appointment, escalation, tracking, task, and after-hours service rules before rollback or forward fix. |
| backend/migrations/0159_customer_tender_rules.sql | compensating | required before customer tender rules deploy | Preserve tender settings, auto-accept/reject rules, required references, and integration toggles before rollback or forward fix. |
| backend/migrations/0160_customer_edi_api_profiles.sql | compensating | required before customer EDI/API profile deploy | Preserve partner identifiers, supported documents, health state, failure evidence, and integration readiness before rollback or forward fix. |
| backend/migrations/0161_customer_contracts.sql | compensating | required before customer contract deploy | Preserve contract numbers, dates, approval state, linked documents, and expiration evidence before rollback or forward fix. |
| backend/migrations/0162_customer_rate_agreements.sql | compensating | required before customer rate agreement deploy | Preserve tenant-scoped contract lanes, rate rule evidence, visibility restrictions, and rate audit trail before rollback or forward fix. |
| backend/migrations/0163_customer_notes.sql | compensating | required before customer note deploy | Preserve tenant-scoped note text, visibility rules, audit references, and deletion state before rollback or forward fix. |
| backend/migrations/0164_customer_database_table_foundation.sql | compensating | required before customer foundation deploy | Preserve tenant-scoped customer foundation records, profile relationships, and audit evidence before rollback or forward fix. |
| backend/migrations/0165_customer_indexes.sql | reversible | restore point recommended before customer index deploy | Drop only added customer indexes after compatible app deploy; verify customer query plans, company scope, and mutation routes. |
| backend/migrations/0166_customer_idempotency_keys.sql | compensating | required before customer idempotency deploy | Preserve tenant-scoped idempotency reservations, replay evidence, request hashes, and audit links before rollback or forward fix. |
| backend/migrations/0167_customer_hierarchy_support.sql | compensating | required before customer hierarchy deploy | Preserve tenant-scoped parent, child, division, bill-to, shipper relationship records and circular-validation evidence before rollback or forward fix. |
| backend/migrations/0168_customer_load_defaults.sql | compensating | required before customer load defaults deploy | Preserve tenant-scoped customer load defaults, override controls, reference requirements, and New Load integration evidence before rollback or forward fix. |
| backend/migrations/0169_customer_portal_access.sql | compensating | required before customer portal access deploy | Preserve tenant-scoped portal users, customer links, visibility flags, and portal access audit evidence before rollback or forward fix. |
| backend/migrations/0170_operations_export_download_formats.sql | reversible | restore point recommended before operations export format deploy | Restore the previous Operations export format constraint after confirming no active export events use the Excel-compatible format. |
| backend/migrations/0171_customer_compliance_records.sql | compensating | required before customer compliance records deploy | Preserve tenant-scoped W-9, contract, insurance, tax exemption, data retention, legal hold, Documents link, expiration, and audit evidence before rollback or forward fix. |
| backend/migrations/0172_customer_scorecards.sql | compensating | required before customer scorecard deploy | Preserve tenant-scoped scorecard snapshots, operational metric calculations, financial redaction evidence, and audit records before rollback or forward fix. |
| backend/migrations/0173_customer_communication_preferences.sql | compensating | required before customer communication preferences deploy | Preserve tenant-scoped contact notification preferences, quiet hours, escalation paths, do-not-contact flags, and Tracking/Tasks notification evidence before rollback or forward fix. |
| backend/migrations/0174_customer_claims.sql | compensating | required before customer claims deploy | Preserve tenant-scoped customer claim workflow records, linked load/document/invoice/task evidence, financial redaction evidence, and audit records before rollback or forward fix. |
| backend/migrations/0175_shippers_create_profile.sql | compensating | required before shipper create profile deploy | Preserve tenant-scoped shipper profiles, linked customer and pickup-location setup evidence, duplicate-name decisions, and audit records before rollback or forward fix. |
| backend/migrations/0176_customer_invoice_disputes.sql | compensating | required before customer invoice disputes deploy | Preserve tenant-scoped customer invoice dispute workflow records, linked invoice/task evidence, required document evidence, financial redaction evidence, and audit records before rollback or forward fix. |
| backend/migrations/0177_customer_service_failures.sql | compensating | required before customer service failures deploy | Preserve tenant-scoped customer service failure workflow records, linked load/task/scorecard evidence, customer-facing and internal note separation, and audit records before rollback or forward fix. |
| backend/migrations/0178_customer_automation_rules.sql | compensating | required before customer automation rules deploy | Preserve tenant-scoped customer automation rules, dry-run validation evidence, enabled state, rule actions, task/document/notification settings, priority, and audit records before rollback or forward fix. |
| backend/migrations/0179_customer_approval_workflows.sql | compensating | required before customer approval workflows deploy | Preserve tenant-scoped customer approval workflows, approver decisions, approval timestamps, rejection notes, protected-change gating state, and audit records before rollback or forward fix. |
| backend/migrations/0180_customer_external_identifiers.sql | compensating | required before customer external identifiers deploy | Preserve tenant-scoped customer external identifiers, permission-gated values, company uniqueness evidence, linked system references, and audit records before rollback or forward fix. |
| backend/migrations/0181_customer_privacy_classification.sql | compensating | required before customer privacy classification deploy | Preserve tenant-scoped customer privacy classification rules, field classifications, redaction permissions, protected surfaces, and audit/search/export redaction evidence before rollback or forward fix. |
| backend/migrations/0182_customer_bulk_actions.sql | compensating | required before customer bulk actions deploy | Preserve tenant-scoped bulk action preview tokens, requested/affected/skipped customer ids, conflict summaries, action payloads, and audit evidence before rollback or forward fix. |
| backend/migrations/0183_customer_sla_calendars.sql | compensating | required before customer SLA calendars deploy | Preserve tenant-scoped customer and location SLA calendars, timezone, business-hour, holiday, quiet-hour, emergency-contact, inheritance, Tracking/Tasks/tender SLA link, and audit evidence before rollback or forward fix. |
| backend/migrations/0184_customer_scorecard_revenue.sql | compensating | required before customer performance dashboard deploy | Preserve tenant-scoped customer scorecard revenue values, financial redaction evidence, dashboard visibility state, and audit records before rollback or forward fix. |
| backend/migrations/0191_customer_notification_audit.sql | compensating | required before customer notification audit deploy | Preserve tenant-scoped customer notification audit rows, linked load/tender/document/invoice/task evidence, message redaction state, delivery state changes, and audit records before rollback or forward fix. |
| backend/migrations/0186_carrier_capacity_profile.sql | compensating | required before carrier capacity deploy | Preserve tenant-scoped carrier capacity counts, recurring capacity, seasonal capacity, preferred regions, assignment/search labels, and audit evidence before rollback or forward fix. |
| backend/migrations/0187_location_hours.sql | compensating | required before location hours deploy | Preserve tenant-scoped location operating hours, timezone, appointment, guard shack, weekend, holiday, blackout, temporary closure, and audit evidence before rollback or forward fix. |
| backend/migrations/0188_location_calendars.sql | compensating | required before location calendar deploy | Preserve tenant-scoped holidays, temporary closures, blackout dates, special operating windows, timezone, and location audit evidence before rollback or forward fix. |
| backend/migrations/0189_carrier_equipment_profile.sql | reversible | restore point recommended before carrier equipment profile deploy | Drop only added carrier equipment profile index/constraint/column after compatible app deploy; preserve tenant-scoped carrier equipment capability and assignment/search evidence before destructive rollback. |
| backend/migrations/0189_location_appointment_rules.sql | compensating | required before location appointment rules deploy | Preserve tenant-scoped appointment methods, lead times, JSON rule payloads, contact links, portal references, credentials-reference presence, setup blockers, and audit evidence before rollback or forward fix. |
| backend/migrations/0190_asset_availability_model.sql | compensating | required before asset availability deploy | Preserve tenant-scoped asset availability, hold states, planned load links, location confidence, maintenance/compliance/dispatch blockers, and assignment evidence before rollback or forward fix. |
| backend/migrations/0191_location_access_rules.sql | compensating | required before location access rules deploy | Preserve tenant-scoped dock, access, driver amenity, lumper, pallet, PPE, hazmat, truck route, reefer plugin, and audit evidence before rollback or forward fix. |
| backend/migrations/0192_asset_assignment_workflow.sql | compensating | required before asset assignment workflow deploy | Preserve tenant-scoped active and ended asset assignment records, load/driver/carrier/terminal/yard targets, status history, reason codes, creator evidence, and audit records before rollback or forward fix. |
| backend/migrations/0193_location_restricted_instructions.sql | compensating | required before location restricted instructions deploy | Preserve tenant-scoped gate code, security instruction, routing note, sensitive facility instruction, update reason, and audit evidence before rollback or forward fix. |
| backend/migrations/0194_location_geofence_confidence.sql | compensating | required before location geofence confidence deploy | Preserve tenant-scoped latitude, longitude, geofence radius, enabled state, source, confidence values, constraint validation evidence, and audit records before rollback or forward fix. |
| backend/migrations/0195_customer_master_data_governance.sql | compensating | required before customer master data governance deploy | Preserve tenant-scoped customer master data governance, source-of-truth, steward, owner, governed field, approval workflow, decision state, and audit evidence before rollback or forward fix. |
| backend/migrations/0196_customer_field_change_history.sql | compensating | required before customer field change history deploy | Preserve tenant-scoped customer field change history, previous and new values, actor, route, reason, correlation, idempotency, redaction, and audit evidence before rollback or forward fix. |
| backend/migrations/0197_customer_relationship_roles.sql | compensating | required before customer relationship roles deploy | Preserve tenant-scoped customer relationship roles, owner user/email/name/queue, task routing flags, escalation ownership, and audit evidence before rollback or forward fix. |
| backend/migrations/0197_carrier_claims_incidents.sql | compensating | required before carrier claims incidents deploy | Preserve tenant-scoped carrier claim, incident, damage, accident, service failure, linked load/document/task, owner, severity, status, amount, resolution, and audit evidence before rollback or forward fix. |
| backend/migrations/0198_shipper_operational_extensions.sql | compensating | required before shipper operational extensions deploy | Preserve tenant-scoped shipper status reasons, customer links, pickup locations, pickup rules, appointment rules, access rules, and audit evidence before rollback or forward fix. |
