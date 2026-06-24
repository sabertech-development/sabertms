$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$frontend = Join-Path $root "frontend/src/pages/accounting.rs"
$backend = Join-Path $root "backend/src/api/finance_accounting.rs"
$permissions = Join-Path $root "backend/src/api/permissions.rs"
$docs = Join-Path $root "docs/finance-scope-freeze.md"
$routes = Join-Path $root "apiroutes.md"
$plan = Join-Path $root "financial.md"

function Require-Needle {
    param(
        [string] $Path,
        [string] $Needle
    )

    $content = Get-Content -Raw -Path $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing '$Needle' in $Path"
    }
}

$frontendNeedles = @(
    "ACCOUNTING_GUARD_UI_STATES",
    "Denied action disabled",
    "Stable operator-safe error copy",
    "Support details collapsed",
    "Support details support-safe",
    "Permission denied",
    "CSRF required",
    "Idempotency required",
    "Stale version conflict",
    "Validation failed",
    "Database unavailable",
    "Audit failed",
    "Export failed"
)

$backendNeedles = @(
    "ACCOUNTING_GUARD_PERMISSIONS",
    "ACCOUNTING_RATE_LIMIT_TIERS",
    "ACCOUNTING_STABLE_ERRORS",
    "finance_invoice_guard_contract_context",
    "guard_contract",
    "FINANCE_ACCOUNTING_READ",
    "FINANCE_ACCOUNTING_WRITE",
    "FINANCE_ACCOUNTING_APPROVE",
    "FINANCE_ACCOUNTING_EXPORT",
    "FINANCE_ACCOUNTING_RESTRICTED",
    "FINANCE_ACCOUNTING_SUPPORT",
    "finance_csrf_required",
    "finance_idempotency_required",
    "finance_invoice_stale_version",
    "finance_invoice_invalid_transition",
    "finance_invoice_validation_failed",
    "finance_accounting_audit_failed",
    "finance_accounting_export_failed",
    "accounting_export",
    "accounting_support_diagnostics",
    "accounting_financial_mutation"
)

$permissionNeedles = @(
    "FINANCE_ACCOUNTING_APPROVE",
    "finance.accounting.approve",
    "FINANCE_ACCOUNTING_SUPPORT",
    "finance.accounting.support"
)

$docNeedles = @(
    "Accounting Batch 7 - Middleware, Permissions, Audit, Rate Limits, And Stable Errors",
    "finance.accounting.read",
    "finance.accounting.write",
    "finance.accounting.approve",
    "finance.accounting.export",
    "finance.accounting.restricted",
    "finance.accounting.support",
    "CSRF and idempotency",
    "accounting_export, accounting_support_diagnostics, and accounting_financial_mutation",
    "authentication_required, missing_company_scope, forbidden, finance_csrf_required, finance_idempotency_required",
    "tenant isolation",
    "restricted financial redaction",
    "support details collapsed and support-safe"
)

$routeNeedles = @(
    "Accounting Batch 7 middleware, permission, audit, rate-limit, and stable-error guard contract",
    "guard_contract",
    "finance.accounting.approve",
    "finance.accounting.support",
    "CSRF",
    "idempotency",
    "accounting_export",
    "accounting_support_diagnostics",
    "accounting_financial_mutation",
    "stable errors",
    "No new HTTP route is added"
)

foreach ($needle in $frontendNeedles) { Require-Needle -Path $frontend -Needle $needle }
foreach ($needle in $backendNeedles) { Require-Needle -Path $backend -Needle $needle }
foreach ($needle in $permissionNeedles) { Require-Needle -Path $permissions -Needle $needle }
foreach ($needle in $docNeedles) { Require-Needle -Path $docs -Needle $needle }
foreach ($needle in $routeNeedles) { Require-Needle -Path $routes -Needle $needle }

$planContent = Get-Content -Raw -Path $plan
if ($planContent.Contains("### Accounting Batch 7 - Middleware, Permissions, Audit, Rate Limits, And Stable Errors")) {
    throw "Accounting Batch 7 still exists in financial.md"
}

Write-Host "Financial Batch 7 targeted guard contract check passed."
