$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$ConfigPath = Join-Path $Root 'docs/operations-production-configuration-validation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$ConfigSourcePath = Join-Path $Root 'backend/src/config.rs'
$MainSourcePath = Join-Path $Root 'backend/src/main.rs'

$ConfigDocs = Get-Content -Raw -LiteralPath $ConfigPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ConfigSource = Get-Content -Raw -LiteralPath $ConfigSourcePath
$MainSource = Get-Content -Raw -LiteralPath $MainSourcePath

$RequiredConfigDocs = @(
    'Operations Production Configuration Validation',
    'AppConfig::validate_operations_production_startup',
    'AppConfig::operations_production_error_message',
    'DATABASE_URL',
    'DATABASE_SCHEMA',
    'RUN_MIGRATIONS=true',
    'COOKIE_SECURE=true',
    'PUBLIC_BASE_URL',
    'LOADBOARD_BASE_URL',
    'DATABASE_SECRET_REF',
    'SESSION_SECRET_REF',
    'STLOADS_SECRET_REF',
    'STLOADS_PROVIDER_ENABLED',
    'CODE_ENGINE_APP_NAME',
    'CODE_ENGINE_PROJECT',
    'CODE_ENGINE_REGION',
    'x-sabertms-csrf: dashboard.v1',
    'x-sabertms-csrf: loads.v1',
    'x-sabertms-csrf: tasks.v1',
    'release is blocked'
)

$RequiredRouteDocs = @(
    'docs/operations-production-configuration-validation.md',
    'scripts/operations-production-configuration-check.ps1',
    'operations_production_configuration_validation_has_startup_gate',
    'validate_operations_production_startup',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/observability'
)

$RequiredConfigSource = @(
    'validate_operations_production_startup',
    'operations_production_error_message',
    'PUBLIC_BASE_URL',
    'DATABASE_SECRET_REF',
    'SESSION_SECRET_REF',
    'STLOADS_SECRET_REF',
    'STLOADS_PROVIDER_ENABLED',
    'CODE_ENGINE_APP_NAME',
    'CODE_ENGINE_PROJECT',
    'CODE_ENGINE_REGION',
    'production public URL must be HTTPS',
    'production secret reference is required',
    'Code Engine runtime setting is required'
)

$RequiredMainSource = @(
    'validate_operations_production_startup',
    'operations_production_error_message',
    'std::process::exit(78)'
)

$ForbiddenOutputTerms = @(
    'actual-pass',
    'raw-secret',
    'raw-stloads',
    'postgres://actual-user'
)

$Missing = @()
foreach ($Fragment in $RequiredConfigDocs) {
    if ($ConfigDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "configuration docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredConfigSource) {
    if ($ConfigSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "config source: $Fragment"
    }
}

foreach ($Fragment in $RequiredMainSource) {
    if ($MainSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "main source: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenOutputTerms) {
    if ($ConfigSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0 -and
        $ConfigSource.IndexOf("!message.contains(`"$Fragment`")", [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "redaction assertion missing for: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations production configuration check passed.'
