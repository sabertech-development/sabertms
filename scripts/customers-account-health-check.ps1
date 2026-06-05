$ErrorActionPreference = "Stop"

function Require-File {
    param([string]$Path)
    if (-not (Test-Path $Path)) {
        throw "Missing required file: $Path"
    }
}

function Require-Token {
    param([string]$Path, [string]$Token)
    $content = Get-Content -Raw $Path
    if (-not $content.Contains($Token)) {
        throw "Missing token '$Token' in $Path"
    }
}

$backend = "backend/src/api/customers.rs"
$frontend = "frontend/src/pages/customers.rs"
$doc = "docs/customers-account-health.md"
$routeDoc = "docs/customers-route-documentation.md"
$apiRoutes = "apiroutes.md"

@($backend, $frontend, $doc, $routeDoc, $apiRoutes) | ForEach-Object {
    Require-File $_
}

@(
    "CustomerAccountHealthRecord",
    "CustomerAccountHealthFactorRecord",
    "account_health: CustomerAccountHealthRecord",
    "customer_account_health_model",
    "customer_account_health_factor",
    "customer_account_health_score_from_signals",
    "credit state",
    "service SLA",
    "tender performance",
    "claims",
    "disputes",
    "missing setup",
    "communication failures",
    "volume trend",
    "source_record_ids",
    "source_href",
    "customer_account_health_scoring_calculates_weighted_factors"
) | ForEach-Object { Require-Token $backend $_ }

@(
    "account_health: CustomerAccountHealthRecord",
    "CustomerAccountHealthRecord",
    "CustomerAccountHealthFactorRecord",
    "customer_account_health_table_rows",
    "Account Health",
    "customer_account_health_status_label",
    "customer_account_health_factor_label",
    "credit state",
    "service SLA",
    "tender performance",
    "claims",
    "disputes",
    "missing setup",
    "communication failures",
    "volume trend",
    "source_href"
) | ForEach-Object { Require-Token $frontend $_ }

@(
    "account_health",
    "Account Health",
    "credit state",
    "service SLA",
    "tender performance",
    "claims",
    "disputes",
    "missing setup",
    "communication failures",
    "volume trend",
    "source records",
    "health scoring"
) | ForEach-Object {
    Require-Token $doc $_
    Require-Token $routeDoc $_
    Require-Token $apiRoutes $_
}

Write-Host "Customer account health checks passed."
