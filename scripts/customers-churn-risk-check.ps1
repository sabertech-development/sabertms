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
$doc = "docs/customers-churn-risk.md"
$routeDoc = "docs/customers-route-documentation.md"
$apiRoutes = "apiroutes.md"

@($backend, $frontend, $doc, $routeDoc, $apiRoutes) | ForEach-Object {
    Require-File $_
}

@(
    "CustomerChurnRiskRecord",
    "CustomerChurnRiskReasonRecord",
    "churn_risk: CustomerChurnRiskRecord",
    "customer_churn_risk_model",
    "customer_churn_risk_reason",
    "customer_churn_risk_score_from_reasons",
    "declining volume",
    "poor service",
    "disputes",
    "claims",
    "failed tenders",
    "account inactivity",
    "account_owner_task_ids",
    "source_record_ids",
    "source_href",
    "customer_churn_risk_mapping_calculates_at_risk_reasons"
) | ForEach-Object { Require-Token $backend $_ }

@(
    "churn_risk: CustomerChurnRiskRecord",
    "CustomerChurnRiskRecord",
    "CustomerChurnRiskReasonRecord",
    "customer_churn_risk_table_rows",
    "Churn Risk",
    "customer_churn_risk_state_label",
    "customer_churn_risk_reason_label",
    "declining volume",
    "poor service",
    "disputes",
    "claims",
    "failed tenders",
    "account inactivity",
    "account owner tasks",
    "source_href"
) | ForEach-Object { Require-Token $frontend $_ }

@(
    "churn_risk",
    "Churn Risk",
    "declining volume",
    "poor service",
    "disputes",
    "claims",
    "failed tenders",
    "account inactivity",
    "account owner tasks",
    "source records",
    "churn risk mapping"
) | ForEach-Object {
    Require-Token $doc $_
    Require-Token $routeDoc $_
    Require-Token $apiRoutes $_
}

Write-Host "Customer churn risk checks passed."
