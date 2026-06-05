Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$backend = Join-Path $root "backend/src/api/customers.rs"
$frontend = Join-Path $root "frontend/src/pages/customers.rs"
$routeDocs = Join-Path $root "docs/customers-route-documentation.md"
$apiRoutes = Join-Path $root "apiroutes.md"
$featureDocs = Join-Path $root "docs/customers-lane-profitability.md"
$tasks = Join-Path $root "customers.md"

function Require-Text {
    param(
        [string]$Path,
        [string]$Pattern,
        [string]$Label
    )
    $content = Get-Content $Path -Raw
    if (-not $content.Contains($Pattern)) {
        throw "$Label missing '$Pattern' in $Path"
    }
}

function Require-Regex {
    param(
        [string]$Path,
        [string]$Pattern,
        [string]$Label
    )
    $content = Get-Content $Path -Raw
    if (-not [regex]::IsMatch($content, $Pattern, "Singleline")) {
        throw "$Label missing pattern '$Pattern' in $Path"
    }
}

Require-Text $backend "CustomerLaneProfitabilityRecord" "backend lane profitability record"
Require-Text $backend "pub lane_profitability: Vec<CustomerLaneProfitabilityRecord>" "backend detail response field"
Require-Text $backend "fetch_customer_lane_profitability" "backend profitability query"
Require-Text $backend "redact_customer_lane_profitability" "backend financial redaction"
Require-Text $backend "customer_lane_profitability_financial_allowed" "backend financial permission gate"
Require-Text $backend "customer_lane_profitability_query_failed" "backend stable error"
Require-Text $backend "customer_lane_profitability_contract_links_pricing_contracts_and_redacts" "backend contract test"
Require-Text $backend "pricing_workflow_href" "backend pricing workflow link"
Require-Text $backend "contract_href" "backend contract workflow link"
Require-Text $backend "financial_restricted" "backend restricted flag"
Require-Text $backend "average_margin" "backend average margin field"
Require-Text $backend "accessorial_impact" "backend accessorial impact field"
Require-Text $backend "claims_impact" "backend claims impact field"
Require-Text $backend "dispute_impact" "backend dispute impact field"

Require-Text $frontend "CustomerLaneProfitabilityRecord" "frontend lane profitability record"
Require-Text $frontend "lane_profitability: Vec<CustomerLaneProfitabilityRecord>" "frontend detail response field"
Require-Text $frontend '("lane-profitability", "Lane Profitability")' "frontend detail tab"
Require-Text $frontend "customer_lane_profitability_table_rows" "frontend lane profitability table"
Require-Text $frontend "customer_lane_profitability_financial_label" "frontend financial label"
Require-Text $frontend "pricing workflow" "frontend pricing workflow label"
Require-Text $frontend "contract" "frontend contract label"

Require-Text $featureDocs "Lane Profitability" "feature docs title"
Require-Text $featureDocs "lane_profitability" "feature docs response field"
Require-Text $featureDocs "volume" "feature docs volume"
Require-Text $featureDocs "average margin" "feature docs average margin"
Require-Text $featureDocs "accessorial impact" "feature docs accessorial impact"
Require-Text $featureDocs "claims impact" "feature docs claims impact"
Require-Text $featureDocs "dispute impact" "feature docs dispute impact"
Require-Text $featureDocs "pricing workflow" "feature docs pricing workflow"
Require-Text $featureDocs "contract" "feature docs contract workflow"
Require-Text $featureDocs "redact financial fields" "feature docs redaction"
Require-Text $featureDocs "permissioned" "feature docs permissioning"

Require-Text $routeDocs "lane_profitability" "route docs response field"
Require-Text $routeDocs "customer_lane_profitability_query_failed" "route docs stable error"
Require-Text $routeDocs "financial lane profitability" "route docs dependency"
Require-Text $apiRoutes "Customer lane profitability" "apiroutes summary"
Require-Text $apiRoutes "GET /api/customers/:id" "apiroutes route"
Require-Text $apiRoutes "redact financial fields" "apiroutes redaction"

Require-Regex $tasks "(?m)^1\. \[ \] Add customer lane history\." "customers.md renumbered next task"
if ((Get-Content $tasks -Raw).Contains("Add customer lane profitability")) {
    throw "customers.md still contains completed lane profitability task"
}

Write-Host "Customer lane profitability contract checks passed."
