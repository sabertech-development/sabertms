$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$DocPath = Join-Path $Root 'docs/assets-api-versioning.md'
$RouteGuidePath = Join-Path $Root 'docs/assets-route-documentation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

foreach ($Path in @($SourcePath, $FrontendPath, $DocPath, $RouteGuidePath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Frontend = Get-Content -LiteralPath $FrontendPath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$RouteGuide = Get-Content -LiteralPath $RouteGuidePath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Contracts = @(
    'asset_list_response_v1',
    'asset_detail_response_v1',
    'asset_export_response_v1',
    'asset_section_response_v1',
    'asset_mutation_response_v1',
    'asset_legacy_compatibility_v1'
)

$SourceTerms = @(
    'ASSET_API_CONTRACT_VERSION',
    'assets.v1',
    'AssetApiVersionContract',
    'asset_api_version_contracts',
    'asset_default_contract_version',
    'contract_version',
    'supported_fields',
    'deprecated_fields',
    'backward_compatibility',
    'stable_error',
    'asset_api_versioning_contract_preserves_v1_and_legacy_payloads',
    'x-sabertms-contract-version'
) + $Contracts

$DocTerms = @(
    'Assets API Versioning',
    'Version asset API response contracts',
    'Document supported and deprecated fields',
    'Preserve backward compatibility for active integrations',
    'Add contract tests for versioned responses',
    'contract_version',
    'assets.v1',
    'asset_contract_version_missing',
    'asset_contract_version_unsupported',
    'scripts/assets-api-versioning-check.ps1'
) + $Contracts

$RouteTerms = @(
    'Asset API versioning is documented in `docs/assets-api-versioning.md`',
    'scripts/assets-api-versioning-check.ps1',
    'AssetApiVersionContract',
    'asset_api_version_contracts',
    'Version asset API response contracts',
    'Document supported and deprecated fields',
    'Preserve backward compatibility for active integrations',
    'Add contract tests for versioned responses',
    'contract_version',
    'assets.v1',
    'asset_contract_version_missing',
    'asset_contract_version_unsupported'
) + $Contracts

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) {
        throw "Missing Asset API versioning source term: $Term"
    }
}

foreach ($Term in @('ASSET_API_CONTRACT_VERSION', 'assets.v1', 'asset_default_contract_version', 'contract_version')) {
    if (-not $Frontend.Contains($Term)) {
        throw "Missing Asset API versioning frontend compatibility term: $Term"
    }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) {
        throw "Missing Asset API versioning documentation term: $Term"
    }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) {
        throw "Missing Asset API versioning route documentation term: $Term"
    }
}

foreach ($Term in @(
    'docs/assets-api-versioning.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'Version asset API response contracts',
    'Document supported and deprecated fields',
    'Preserve backward compatibility for active integrations',
    'Add contract tests for versioned responses',
    'Assets API versioning contract passed.'
)) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        throw "Missing Asset API versioning script term: $Term"
    }
}

$RouteSection = [regex]::Match($Routes, 'Asset API versioning is documented[\s\S]*?This API versioning pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Asset API versioning route documentation section.'
}

$RouteGuideMatches = [regex]::Matches($RouteGuide, '`(GET|POST|PATCH|PUT|DELETE) /api/assets[^`]+`')
$AssetRoutes = $RouteGuideMatches | ForEach-Object { $_.Value.Trim('`') } | Select-Object -Unique
if ($AssetRoutes.Count -lt 100) {
    throw "Expected complete Asset API route inventory, found $($AssetRoutes.Count) routes"
}

foreach ($Route in $AssetRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "missing Asset API route in apiroutes versioning section: $Route"
    }
}

Write-Output "Assets API versioning contract passed; route_count=$($AssetRoutes.Count)"
