$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$ReadinessPath = Join-Path $Root 'docs/finance-reporting-production-readiness.md'
$SmokeDocPath = Join-Path $Root 'docs/finance-reporting-post-deploy-smoke.md'
$MetricPath = Join-Path $Root 'docs/finance-reporting-metric-dictionary.md'
$RolePath = Join-Path $Root 'docs/finance-reporting-role-matrix.md'
$RoutePath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'
$SmokeScriptPath = Join-Path $Root 'scripts/finance-reporting-post-deploy-smoke.ps1'

foreach ($Path in @($ReadinessPath, $SmokeDocPath, $MetricPath, $RolePath, $RoutePath, $PackagePath, $SmokeScriptPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required Reporting readiness file: $Path"
    }
}

$Readiness = Get-Content -Raw -LiteralPath $ReadinessPath
$SmokeDoc = Get-Content -Raw -LiteralPath $SmokeDocPath
$MetricDoc = Get-Content -Raw -LiteralPath $MetricPath
$RoleDoc = Get-Content -Raw -LiteralPath $RolePath
$Routes = Get-Content -Raw -LiteralPath $RoutePath
$Package = Get-Content -Raw -LiteralPath $PackagePath
$SmokeScript = Get-Content -Raw -LiteralPath $SmokeScriptPath

$ReportingRoutes = @(
    '/reporting',
    'GET /api/auth/session',
    'GET /api/finance/reports',
    'GET /api/finance/reports/:report_key',
    'POST /api/finance/reports/:report_key/run',
    'GET /api/finance/reports/runs/:run_id',
    'GET /api/finance/reports/runs/:run_id/export'
)

$Permissions = @(
    'finance.reporting.read',
    'finance.reporting.run',
    'finance.reporting.export',
    'finance.reporting.restricted',
    'finance.reporting.admin',
    'finance.reporting.audit_review'
)

$StableErrors = @(
    'authentication_required',
    'missing_company_scope',
    'forbidden',
    'finance_csrf_required',
    'finance_idempotency_required',
    'finance_report_idempotency_conflict',
    'finance_report_not_found',
    'finance_report_run_not_found',
    'finance_report_invalid_date_range',
    'finance_report_date_range_too_broad',
    'finance_report_restricted',
    'finance_report_export_not_permitted',
    'finance_report_export_format_unsupported',
    'finance_report_expired_export_blocked',
    'finance_report_rate_limited',
    'finance_report_timeout',
    'finance_report_row_limit_exceeded',
    'finance_report_source_row_limit_exceeded',
    'finance_report_run_failed',
    'finance_report_export_failed',
    'finance_report_audit_failed',
    'database_unconfigured'
)

$RedactionFields = @(
    'revenue_amount',
    'cost_amount',
    'margin_amount',
    'margin_percent',
    'fuel_amount',
    'ifta_tax_due',
    'filters',
    'redacted_fields'
)

$ExportTerms = @(
    'csv',
    'xlsx',
    'pdf',
    'finance_report_export_format_unsupported',
    'Content-Type',
    'Content-Disposition',
    'X-SaberTMS-Redaction-State',
    'mandatory export audit'
)

$ReadinessTerms = @(
    'Production Readiness Criteria',
    'UI',
    'API',
    'Report math',
    'Export formats',
    'Redaction',
    'Audit',
    'Governance',
    'Retention',
    'Legal hold',
    'Observability',
    'Performance',
    'Accessibility',
    'Release owner signoff',
    'Required Release Evidence',
    'Commit',
    'Image/deploy id',
    'Migration set',
    'Smoke role',
    'Company scope',
    'Route results',
    'Export result',
    'Redaction state',
    'Failures',
    'Owner signoff',
    'Final Acceptance Checklist',
    'UI evidence',
    'API evidence',
    'Data correctness evidence',
    'Export evidence',
    'Permission evidence',
    'Redaction evidence',
    'Audit evidence',
    'Retention evidence',
    'Legal hold evidence',
    'Observability evidence',
    'Performance evidence',
    'Accessibility evidence',
    'Route docs evidence',
    'Smoke test evidence',
    'Owner signoff evidence',
    'Release Blockers',
    'missing evidence',
    'stale evidence',
    'unresolved bugs',
    'accepted risks',
    'deferred work',
    'placeholder math',
    'advertised export format is invalid',
    'export audit is not mandatory',
    'restricted fields leak through catalog, run detail, run history, idempotency replay, export, logs, audit filters, or error responses',
    'live smoke has not been run against the deployed environment with a real company-scoped smoke account',
    'scripts/finance-reporting-production-ready-check.ps1',
    'scripts/finance-reporting-post-deploy-smoke.ps1',
    'docs/finance-reporting-post-deploy-smoke.md',
    'npm run test:reporting:ready',
    'npm run test:reporting:e2e',
    'npm run test:e2e:post-deploy:reporting'
)

$SmokeTerms = @(
    'Finance Reporting Post-Deploy Smoke',
    'environment-provided credentials only',
    'FINANCE_REPORTING_SMOKE_BASE_URL',
    'FINANCE_REPORTING_SMOKE_EMAIL',
    'FINANCE_REPORTING_SMOKE_PASSWORD',
    'allowed permission-gated 403',
    'POST /api/auth/login',
    'GET /api/finance/reports',
    'POST /api/finance/reports/:report_key/run',
    'GET /api/finance/reports/runs/:run_id/export',
    'never write credentials, cookies, tokens, exported private data, or raw report bodies into the repository'
)

$MetricTerms = @(
    'loads',
    'documents',
    'finance_accounting_invoices',
    'finance_carrier_payments',
    'finance_fuel_transactions',
    'finance_ifta_periods',
    'search_audit_log',
    'source_lineage',
    'input_row_count',
    'included_row_count',
    'excluded_row_count',
    'exclusion_reasons'
)

$PackageTerms = @(
    '"test:reporting:ready"',
    '"test:reporting:e2e"',
    '"test:e2e:post-deploy:reporting"',
    'scripts/finance-reporting-production-ready-check.ps1',
    'e2e/reporting_smoke.spec.ts',
    'scripts/finance-reporting-post-deploy-smoke.ps1'
)

$ScriptTerms = @(
    'param(',
    '[switch]$Live',
    'FINANCE_REPORTING_SMOKE_BASE_URL',
    'FINANCE_REPORTING_SMOKE_EMAIL',
    'FINANCE_REPORTING_SMOKE_PASSWORD',
    'Invoke-WebRequest',
    'WebRequestSession',
    'x-sabertms-csrf',
    'finance.v1',
    'idempotency-key',
    'finance.reporting.run',
    'finance.reporting.export',
    'ExpectedStatus @(200, 204, 403)',
    'Reporting post-deploy smoke contract passed.'
)

$Missing = @()

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

Require-Terms -Name 'readiness doc' -Content $Readiness -Terms ($ReportingRoutes + $Permissions + $StableErrors + $RedactionFields + $ExportTerms + $ReadinessTerms)
Require-Terms -Name 'post-deploy smoke doc' -Content $SmokeDoc -Terms ($ReportingRoutes + $SmokeTerms)
Require-Terms -Name 'metric dictionary' -Content $MetricDoc -Terms $MetricTerms
Require-Terms -Name 'role matrix' -Content $RoleDoc -Terms $Permissions
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($ReportingRoutes + $Permissions + $StableErrors + $RedactionFields + $ExportTerms + $ReadinessTerms)
Require-Terms -Name 'package.json' -Content $Package -Terms $PackageTerms
Require-Terms -Name 'post-deploy smoke script' -Content $SmokeScript -Terms ($ReportingRoutes + $ScriptTerms)

$ForbiddenTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

foreach ($Term in $ForbiddenTerms) {
    if ($SmokeDoc.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "post-deploy smoke doc forbidden term: $Term"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Finance Reporting production readiness contract passed; route_count=$($ReportingRoutes.Count)"
