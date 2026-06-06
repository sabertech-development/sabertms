param()

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)

function Read-RepoFile([string]$RelativePath) {
    Get-Content -Raw -Path (Join-Path $Root $RelativePath)
}
function Assert-Contains([string]$Content, [string]$Needle, [string]$Message) {
    if (-not $Content.Contains($Needle)) { throw $Message }
}
function Assert-NotContains([string]$Content, [string]$Needle, [string]$Message) {
    if ($Content.Contains($Needle)) { throw $Message }
}

$backend = Read-RepoFile "backend/src/api/customers.rs"
$frontend = Read-RepoFile "frontend/src/pages/customers.rs"
$routeDocs = Read-RepoFile "docs/customers-route-documentation.md"
$apiRoutes = Read-RepoFile "apiroutes.md"
$tasks = Read-RepoFile "customers.md"
$featureDocPath = Join-Path $Root "docs/customers-api-versioning.md"

if (-not (Test-Path $featureDocPath)) { throw "missing customer API versioning documentation" }
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "CUSTOMER_API_CONTRACT_VERSION",
    "customers.v1",
    "CustomerApiContractMetadata",
    "customer_api_contract_metadata",
    "customer_api_supported_response_fields",
    "customer_api_deprecated_response_fields",
    "customer_api_backward_compatibility_rules",
    "contract_version",
    "contract",
    "CustomerListResponse",
    "CustomerDetailResponse",
    "CustomerCreateResponse",
    "CustomerUpdateResponse",
    "version customer API response contracts",
    "document supported and deprecated fields",
    "preserve backward compatibility for active integrations",
    "new nullable fields may be added",
    "do not remove or rename existing fields within customers.v1"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    "CUSTOMER_API_CONTRACT_VERSION",
    "customers.v1",
    "CustomerApiContractMetadata",
    "contract_version",
    "contract",
    "customer_detail_contract_version",
    "older supported clients may omit contract_version",
    "preserve backward compatibility"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "customers.v1",
    "contract_version",
    "contract",
    "supported fields",
    "deprecated fields",
    "backward compatibility",
    "GET /api/customers",
    "GET /api/customers/:id",
    "POST /api/customers",
    "PATCH /api/customers/:id",
    "new nullable fields may be added",
    "do not remove or rename existing fields within customers.v1"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-NotContains $tasks "Add customer API versioning." "completed customer API versioning task was not removed"
Assert-Contains $tasks "1. [ ] Add customer sandbox record policy." "customers.md was not renumbered after removing task 1"

Write-Host "customer API versioning contract verified"
