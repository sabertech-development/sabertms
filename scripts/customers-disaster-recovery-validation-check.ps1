$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$DocsPath = Join-Path $Root 'docs/customers-disaster-recovery-validation.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$CustomersTasksPath = Join-Path $Root 'customers.md'
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$CustomersTasks = Get-Content -Raw -LiteralPath $CustomersTasksPath

$Missing = @()

foreach ($Fragment in @(
    'CustomerDisasterRecoveryValidationCheck',
    'customer_disaster_recovery_validation_checks',
    'customer_disaster_recovery_validation_contract_covers_restore_routes_tenant_isolation_redaction_gaps_and_signoff',
    'customer_list_after_restore',
    'customer_detail_sections_after_restore',
    'customer_import_export_after_restore',
    'customer_audit_after_restore',
    'customer_recovery_signoff',
    'tenant isolation checklist',
    'redaction checklist',
    'recovery gaps',
    'backup id',
    'RTO/RPO',
    'production_blocker'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer disaster recovery frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers',
    'GET /api/customers/:id',
    'GET /api/customers/:id/contacts',
    'GET /api/customers/:id/locations',
    'GET /api/customers/:id/billing-rules',
    'GET /api/customers/:id/documents/requirements',
    'GET /api/customers/:id/service-rules',
    'GET /api/customers/:id/tender-rules',
    'GET /api/customers/:id/contracts',
    'GET /api/customers/:id/notes',
    'GET /api/customers/:id/activity',
    'POST /api/customers/import/validate',
    'POST /api/customers/import',
    'GET /api/customers/export'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer disaster recovery frontend route: $Fragment"
    }
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer disaster recovery docs route: $Fragment"
    }
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer disaster recovery route docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Disaster Recovery Validation',
    'backup id',
    'restore target',
    'RTO result',
    'RPO result',
    'customer list, detail, contacts, locations, billing rules, document requirements, service rules, tender rules, contracts, notes, audit events, imports, and exports',
    'Tenant isolation',
    'Redaction',
    'billing fields',
    'credit fields',
    'external identifiers',
    'sensitive notes',
    'notification message content',
    'audit payloads',
    'recovery gap',
    'owner, severity, affected company, affected route, affected data class, business impact',
    'Production signoff is blocked',
    'scripts/customers-disaster-recovery-validation-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer disaster recovery docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer disaster recovery validation',
    'docs/customers-disaster-recovery-validation.md',
    'scripts/customers-disaster-recovery-validation-check.ps1',
    'customer_disaster_recovery_validation_checks',
    'tenant isolation',
    'redaction',
    'recovery gaps',
    'signoff',
    'adds no backend route, IBM deployment route, external publication route, or STLoads mutation path'
)) {
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer disaster recovery apiroutes: $Fragment"
    }
}

foreach ($Fragment in @(
    'docs/customers-disaster-recovery-validation.md',
    'frontend/src/pages/customers.rs',
    'Customers disaster recovery validation contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer disaster recovery script: $Fragment"
    }
}

if ($CustomersTasks.IndexOf('Add customer disaster recovery validation.', [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing += 'completed customer disaster recovery validation task still present in customers.md'
}

if ($CustomersTasks.IndexOf('1. [ ] Add customer master data governance.', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customers.md was not renumbered to customer master data governance as task 1'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers disaster recovery validation contract passed.'
