$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$backend = Join-Path $root 'backend/src/api/ltl_orders.rs'
$frontend = Join-Path $root 'frontend/src/pages/ltl_orders.rs'
$apiRoutes = Join-Path $root 'apiroutes.md'
$tasks = Join-Path $root 'enterpriseproduction.md'
$packageJson = Join-Path $root 'package.json'
$migration = Join-Path $root 'backend/migrations/0395_ltl_provider_operations.sql'
$classification = Join-Path $root 'docs/migration-rollback-classification.md'
$manifest = Join-Path $root 'docs/migration-manifest.sha256'

function Assert-FileContains {
    param(
        [string] $Path,
        [string[]] $Terms
    )

    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required Batch 14 artifact: $Path"
    }

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($term in $Terms) {
        if (-not $content.Contains($term)) {
            throw "Missing '$term' in $Path"
        }
    }
}

function Assert-FileDoesNotContain {
    param(
        [string] $Path,
        [string[]] $Terms
    )

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($term in $Terms) {
        if ($content.Contains($term)) {
            throw "Unexpected remaining Batch 14 task marker '$term' in $Path"
        }
    }
}

Assert-FileContains -Path $migration -Terms @(
    'ltl_provider_accounts',
    'ltl_provider_operations',
    'ltl_provider_inbound_events',
    'credential_secret_ref',
    'credential_state in',
    'operation_family in',
    'operation_state in',
    'failure_class is null or failure_class in',
    'ltl_provider_operations_duplicate_key_uidx',
    'ltl_provider_inbound_event_uidx',
    'Rollback: export tenant-scoped provider account rows'
)

Assert-FileContains -Path $backend -Terms @(
    'get_ltl_provider_credentials',
    'upsert_ltl_provider_credentials',
    'validate_ltl_provider_credentials',
    'get_ltl_provider_capabilities',
    'record_ltl_provider_outage',
    'record_ltl_provider_maintenance_window',
    'upsert_ltl_provider_account_mapping',
    'dispatch_ltl_provider_edi',
    'send_ltl_provider_edi_204',
    'acknowledge_ltl_provider_tender',
    'reject_ltl_provider_tender',
    'send_ltl_provider_api_tender',
    'retry_ltl_provider_api_tender',
    'cancel_ltl_provider_tender',
    'timeout_ltl_provider_tender',
    'reconcile_ltl_provider_tender_status',
    'list_ltl_provider_retry_queue',
    'preview_ltl_provider_retry',
    'execute_ltl_provider_retry',
    'dead_letter_ltl_provider_retry',
    'record_ltl_provider_manual_recovery',
    'replay_ltl_provider_operation',
    'record_ltl_provider_incident',
    'ingest_ltl_provider_inbound_event',
    'poll_ltl_provider_events',
    'sync_ltl_provider_tracking',
    'reconcile_ltl_provider_status',
    'ingest_ltl_provider_document',
    'ingest_ltl_provider_label',
    'ingest_ltl_provider_pod',
    'ingest_ltl_provider_webhook',
    'upsert_ltl_provider_governance_transaction',
    'record_ltl_provider_operation_transaction',
    'ltl_provider_secret_reference',
    'ltl_provider_payload_hash',
    'ltl_provider_payload_contains_secret',
    'ltl_provider_signature_state',
    'ltl_provider_event_is_stale',
    'record_ltl_provider_tender_side_effect',
    'record_ltl_provider_tracking_side_effect',
    'record_ltl_provider_document_side_effect',
    'ltl_provider_secret_reference_required',
    'ltl_provider_credentials_missing',
    'ltl_provider_capability_disabled',
    'ltl_provider_outage_active',
    'ltl_provider_duplicate_event',
    'ltl_provider_event_stale',
    'ltl_provider_attachment_unsafe',
    'ltl_provider_webhook_signature_invalid',
    'ltl_provider_retry_parent_not_found',
    'credential_secret_ref',
    'raw_provider_payload'
)

Assert-FileContains -Path $frontend -Terms @(
    'LTL_ORDER_PROVIDER_CREDENTIALS_ROUTE_SUFFIX',
    'LTL_ORDER_PROVIDER_CAPABILITIES_ROUTE_SUFFIX',
    'LTL_ORDER_PROVIDER_OUTAGES_ROUTE_SUFFIX',
    'LTL_ORDER_PROVIDER_DOCUMENT_INGEST_ROUTE_SUFFIX',
    'ltl_order_provider_credentials_route',
    'ltl_order_provider_credentials_validate_route',
    'ltl_order_provider_api_tender_route',
    'ltl_order_provider_retry_queue_action_route',
    'ltl_order_provider_events_inbound_route',
    'ltl_order_provider_document_ingest_route',
    'ltl_order_provider_label_ingest_route',
    'ltl_order_provider_pod_ingest_route',
    'ltl_order_provider_webhook_route',
    'ltl_provider_operations_route_coverage',
    'ltl_provider_operations_stable_errors',
    'ltl_provider_operations_redacted_fields',
    'ltl_provider_operations_cover_credentials_dispatch_retry_tracking_and_ingestion_routes'
)

Assert-FileContains -Path $apiRoutes -Terms @(
    'Provider credentials route: GET/PUT /api/ltl/orders/:order_id/providers/credentials',
    'Provider EDI dispatch route: POST /api/ltl/orders/:order_id/providers/edi/dispatch',
    'Provider API tender send route: POST /api/ltl/orders/:order_id/providers/api/tender/send',
    'Provider retry preview route: POST /api/ltl/orders/:order_id/providers/retry-queue/preview',
    'Provider inbound event route: POST /api/ltl/orders/:order_id/providers/events/inbound',
    'Provider webhook route: POST /api/ltl/orders/:order_id/providers/webhooks/:provider_key',
    'LTL provider operations APIs are implemented',
    'ltl.orders.provider_operations',
    'ltl_provider_webhook_signature_invalid',
    'ltl_provider_retry_parent_not_found',
    'credential_secret_ref',
    'raw provider payloads'
)

Assert-FileContains -Path $classification -Terms @(
    'backend/migrations/0395_ltl_provider_operations.sql',
    'required before LTL provider operations deploy'
)

Assert-FileContains -Path $manifest -Terms @(
    'backend/migrations/0395_ltl_provider_operations.sql'
)

Assert-FileContains -Path $packageJson -Terms @(
    '"test:ltl:batch14": "powershell -ExecutionPolicy Bypass -File scripts/ltl-batch14-provider-operations-check.ps1"'
)

Assert-FileDoesNotContain -Path $tasks -Terms @(
    'Batch 14 - LTL provider credentials',
    '408. [ ] Add LTL provider credential',
    '409. [ ] Add LTL provider EDI/API tender dispatch APIs',
    '410. [ ] Add LTL provider retry queue and failure recovery',
    '411. [ ] Add LTL provider tracking, status, and document ingestion'
)

Write-Host 'LTL Batch 14 provider operations checks passed.'
