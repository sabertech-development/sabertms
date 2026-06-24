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

Assert-FileContains -Path "docs/finance-scope-freeze.md" -Needles @(
    "Accounting Batch 1 - Route Inventory, Scope Contract, And Freeze Evidence Shell",
    "route inventory",
    "API contract matrix",
    "permission matrix",
    "redaction matrix",
    "audit matrix",
    "negative-path matrix",
    "export matrix",
    "database readiness",
    "observability",
    "owner signoff",
    "/accounting",
    "/accounting/invoices/:invoice_id",
    "GET /api/finance/accounting",
    "GET /api/finance/accounting/:accounting_id",
    "POST /api/finance/accounting/invoices",
    "PATCH /api/finance/accounting/invoices/:invoice_id",
    "POST /api/finance/accounting/invoices/:invoice_id/submit",
    "POST /api/finance/accounting/invoices/:invoice_id/void",
    "GET /api/finance/accounting/export",
    "finance.accounting.read",
    "finance.accounting.write",
    "finance.accounting.submit",
    "finance.accounting.void",
    "finance.accounting.export",
    "finance.accounting.restricted",
    "No fake/demo invoice rows"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Accounting Batch 1 route inventory and freeze evidence contract",
    "/accounting",
    "/accounting/invoices/:invoice_id",
    "GET /api/finance/accounting",
    "GET /api/finance/accounting/:accounting_id",
    "POST /api/finance/accounting/invoices",
    "PATCH /api/finance/accounting/invoices/:invoice_id",
    "POST /api/finance/accounting/invoices/:invoice_id/submit",
    "POST /api/finance/accounting/invoices/:invoice_id/void",
    "GET /api/finance/accounting/export",
    "finance.accounting.read",
    "finance.accounting.write",
    "finance.accounting.submit",
    "finance.accounting.void",
    "finance.accounting.export",
    "finance.accounting.restricted",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key"
)

Assert-FileContains -Path "backend/src/api/finance_accounting.rs" -Needles @(
    "finance_accounting_routes",
    'route("/", get(list_accounting))',
    'route("/export", get(export_accounting))',
    'route("/invoices", post(create_invoice))',
    'route("/invoices/:invoice_id", patch(update_invoice))',
    'route("/invoices/:invoice_id/submit", post(submit_invoice))',
    'route("/invoices/:invoice_id/void", post(void_invoice))',
    'route("/:accounting_id", get(get_accounting_invoice))',
    "FINANCE_ACCOUNTING_READ",
    "FINANCE_ACCOUNTING_WRITE",
    "FINANCE_ACCOUNTING_SUBMIT",
    "FINANCE_ACCOUNTING_VOID",
    "FINANCE_ACCOUNTING_EXPORT",
    "FINANCE_ACCOUNTING_RESTRICTED",
    "FINANCE_CSRF_TOKEN",
    "IDEMPOTENCY_HEADER"
)

Assert-FileContains -Path "frontend/src/app.rs" -Needles @(
    '"/accounting"',
    '"/accounting/invoices/:invoice_id"'
)

Assert-FileContains -Path "frontend/src/pages/accounting.rs" -Needles @(
    'read_api_route: Some("/api/finance/accounting")',
    'Request::get(&format!("/api/finance/accounting/{id}"))',
    "Invoice Queue",
    "Billing Ready",
    "Billing Hold",
    "Needs Documents",
    "Aging"
)

Write-Host "Financial Batch 1 targeted static checks passed."
