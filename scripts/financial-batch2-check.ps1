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

Assert-FileContains -Path "frontend/src/pages/accounting.rs" -Needles @(
    "Receivables",
    "Overdue",
    "Disputes",
    "Pending Approval",
    "Paid",
    "Adjustments",
    "Export readiness",
    "Lifecycle State",
    "Blockers",
    "Audit Summary",
    "Disputes",
    "Payments",
    "Adjustments",
    "Safe Next Actions",
    "Support Details (collapsed)",
    'read_api_route: Some("/api/finance/accounting")',
    "No fake/demo invoice rows"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    '("Finance", "Accounting")',
    "Search invoices",
    "Customer",
    "Invoice number",
    "Date range",
    "Due date",
    "Amount range",
    "Dispute state",
    "Payment state",
    "Refresh",
    "Create Invoice",
    "Submit",
    "Void",
    "Export",
    "View Audit",
    "Support Details"
)

Assert-FileContains -Path "docs/finance-scope-freeze.md" -Needles @(
    "Accounting Batch 2 - Enterprise Accounting Workspace UI/UX Cleanup",
    "compact summary metrics",
    "route-backed table",
    "status, customer, invoice number, date range, due date, amount range, dispute state, payment state, and search text",
    "right inspector",
    "support details collapsed",
    "restricted financial fields render as redacted",
    "No fake/demo invoice rows"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Accounting Batch 2 enterprise workspace UI/UX contract",
    "/accounting",
    "GET /api/finance/accounting",
    "compact summary metrics",
    "route-backed table",
    "right inspector",
    "support details collapsed",
    "restricted financial fields render as redacted",
    "no new HTTP route"
)

Write-Host "Financial Batch 2 targeted static checks passed."
