Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$backend = Join-Path $root "backend/src/api/customers.rs"
$frontend = Join-Path $root "frontend/src/pages/customers.rs"
$routeDocs = Join-Path $root "docs/customers-route-documentation.md"
$apiRoutes = Join-Path $root "apiroutes.md"
$featureDocs = Join-Path $root "docs/customers-lane-history.md"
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

Require-Text $backend "CustomerLaneHistoryRecord" "backend lane history record"
Require-Text $backend "pub lane_history: Vec<CustomerLaneHistoryRecord>" "backend detail response field"
Require-Text $backend "fetch_customer_lane_history" "backend lane history query"
Require-Text $backend "customer_lane_history_query_failed" "backend stable error"
Require-Text $backend "customer_lane_history_active_flag" "backend active/inactive classifier"
Require-Text $backend "customer_lane_history_contract_links_loads_contracts_and_service_performance" "backend contract test"
Require-Text $backend "origin" "backend origin field"
Require-Text $backend "destination" "backend destination field"
Require-Text $backend "equipment" "backend equipment field"
Require-Text $backend "mode" "backend mode field"
Require-Text $backend "volume" "backend volume field"
Require-Text $backend "last_shipment_at" "backend last shipment field"
Require-Text $backend "service_performance" "backend service performance field"
Require-Text $backend "loads_href" "backend loads link"
Require-Text $backend "contracts_href" "backend contracts link"
Require-Text $backend "active" "backend active flag"

Require-Text $frontend "CustomerLaneHistoryRecord" "frontend lane history record"
Require-Text $frontend "lane_history: Vec<CustomerLaneHistoryRecord>" "frontend detail response field"
Require-Text $frontend '("lane-history", "Lane History")' "frontend detail tab"
Require-Text $frontend "customer_lane_history_table_rows" "frontend lane history table"
Require-Text $frontend "customer_lane_history_filter_from_query" "frontend active/inactive filter"
Require-Text $frontend "customer_lane_history_section_view" "frontend lane history section"
Require-Text $frontend "Active lanes" "frontend active filter label"
Require-Text $frontend "Inactive lanes" "frontend inactive filter label"
Require-Text $frontend "Loads" "frontend loads link label"
Require-Text $frontend "Contracts" "frontend contracts link label"
Require-Text $frontend "service performance" "frontend service performance label"

Require-Text $featureDocs "Lane History" "feature docs title"
Require-Text $featureDocs "lane_history" "feature docs response field"
Require-Text $featureDocs "origin" "feature docs origin"
Require-Text $featureDocs "destination" "feature docs destination"
Require-Text $featureDocs "equipment" "feature docs equipment"
Require-Text $featureDocs "mode" "feature docs mode"
Require-Text $featureDocs "volume" "feature docs volume"
Require-Text $featureDocs "last shipment" "feature docs last shipment"
Require-Text $featureDocs "service performance" "feature docs service performance"
Require-Text $featureDocs "Loads" "feature docs loads link"
Require-Text $featureDocs "Contracts" "feature docs contracts link"
Require-Text $featureDocs "active and inactive lanes" "feature docs active inactive filters"

Require-Text $routeDocs "lane_history" "route docs response field"
Require-Text $routeDocs "customer_lane_history_query_failed" "route docs stable error"
Require-Text $routeDocs "customer lane history from loads" "route docs dependency"
Require-Text $apiRoutes "Customer lane history" "apiroutes summary"
Require-Text $apiRoutes "active and inactive lanes" "apiroutes active inactive filters"

Require-Regex $tasks "(?m)^1\. \[ \] Add customer lane preferences\." "customers.md renumbered next task"
if ((Get-Content $tasks -Raw).Contains("Add customer lane history")) {
    throw "customers.md still contains completed lane history task"
}

Write-Host "Customer lane history contract checks passed."
