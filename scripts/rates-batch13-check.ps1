$ErrorActionPreference = "Stop"

function Assert-FileContains {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Needles
    )

    if (-not (Test-Path $Path)) {
        throw "Missing expected file: $Path"
    }

    $content = Get-Content -Raw -Path $Path
    foreach ($needle in $Needles) {
        if ($content -notlike "*$needle*") {
            throw "Expected '$Path' to contain '$needle'"
        }
    }
}

Assert-FileContains -Path "backend/src/api/finance_rates.rs" -Needles @(
    "integration_consumer_boundary_context",
    "finance_rate_integration_consumer_boundary_context",
    "New Load selector",
    "Quote selector",
    "EDI pricing review",
    "accounting handoff",
    "carrier payment handoff",
    "customer portal visibility",
    "carrier portal visibility",
    "reporting/export-safe analytics",
    "quoting_consumer_contract_v1",
    "load_creation_consumer_contract_v1",
    "billing_consumer_contract_v1",
    "carrier_pay_consumer_contract_v1",
    "customer_portal_consumer_contract_v1",
    "carrier_portal_consumer_contract_v1",
    "edi_consumer_contract_v1",
    "reporting_consumer_contract_v1",
    "rating_engine_consumer_contract_v1",
    "unsupported_external_mutation_paths",
    "consumer_permissions_required",
    "backwards_compatibility_required",
    "stable_errors_required",
    "server_side_redaction",
    "audit_required"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Integration and consumer boundaries",
    "New Load selector",
    "Quote selector",
    "EDI pricing review",
    "Accounting handoff",
    "Carrier payment handoff",
    "Customer portal visibility",
    "Carrier portal visibility",
    "Reporting/export-safe analytics",
    "Quoting contract v1",
    "Load creation contract v1",
    "Billing contract v1",
    "Carrier pay contract v1",
    "Customer portal contract v1",
    "Carrier portal contract v1",
    "EDI contract v1",
    "Reporting contract v1",
    "Rating engine contract v1",
    "Unsupported external mutation paths",
    "Consumer permissions",
    "Backwards compatibility",
    "Stable errors",
    "Audit required"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 13 integrations and consumer boundaries contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "integration_consumer_boundary_context",
    "New Load selector",
    "Quote selector",
    "EDI pricing review",
    "accounting handoff",
    "carrier payment handoff",
    "customer portal visibility",
    "carrier portal visibility",
    "reporting/export-safe analytics",
    "versioned API consumer contracts",
    "quoting",
    "load creation",
    "billing",
    "carrier pay",
    "customer portal",
    "carrier portal",
    "EDI",
    "reporting",
    "rating engines",
    "unsupported external mutation paths",
    "consumer permissions",
    "backwards compatibility",
    "stable errors",
    "server-side redaction",
    "no new HTTP route"
)

Write-Host "Rates Batch 13 targeted static checks passed."
