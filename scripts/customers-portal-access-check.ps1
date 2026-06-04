$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-portal-access.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$MigrationPath = Join-Path $Root 'backend/migrations/0169_customer_portal_access.sql'
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'Customer Portal Access',
    'customer_portal_users',
    'Portal user email',
    'Visible loads',
    'Visible documents',
    'Visible invoices',
    'Visible tenders',
    'Visible tracking',
    'GET /api/customers/:id/portal-access',
    'PUT /api/customers/:id/portal-access',
    'permission checks',
    'customer_portal_access_update',
    '0169_customer_portal_access.sql',
    'no IBM deployment route',
    'no STLoads mutation path'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-portal-access.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'create table if not exists customer_portal_users',
    'customer_id uuid not null references customers(id) on delete cascade',
    'email text not null',
    'visible_loads',
    'visible_documents',
    'visible_invoices',
    'visible_tenders',
    'visible_tracking',
    'customer_portal_users_company_customer_email_idx',
    'on customer_portal_users(company_name, customer_id, lower(email))',
    'customer_portal_users_status_check'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/portal-access',
    'PUT /api/customers/:id/portal-access',
    'CustomerPortalUserRecord',
    'CustomerPortalAccessRequest',
    'CustomerPortalAccessResponse',
    'validate_customer_portal_access_request',
    'fetch_customer_portal_access',
    'replace_customer_portal_access',
    'write_customer_portal_access_audit',
    'customer_portal_access_audit_event',
    'customer_portal_access_update',
    'invalid_customer_portal_user_email',
    'duplicate_customer_portal_user_email',
    'invalid_customer_portal_user_status',
    'customer_portal_access_query_failed',
    'customer_portal_access_update_failed',
    'customer_portal_access_audit_failed',
    'portal_access'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend/src/api/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerPortalUserRecord',
    'portal_access: Vec<CustomerPortalUserRecord>',
    'Portal Access',
    'customer_portal_access_table_rows',
    'customer_portal_visible_records',
    'visible_loads',
    'visible_documents',
    'visible_invoices',
    'visible_tenders',
    'visible_tracking',
    'GET /api/customers/:id/portal-access',
    'PUT /api/customers/:id/portal-access'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend/src/pages/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/portal-access',
    'PUT /api/customers/:id/portal-access',
    'docs/customers-portal-access.md',
    'scripts/customers-portal-access-check.ps1',
    'customer_portal_access_update'
)) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/portal-access',
    'PUT /api/customers/:id/portal-access',
    'customer_portal_access_update'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-route-documentation.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0169_customer_portal_access.sql',
    'compensating',
    'customer portal access'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/migration-rollback-classification.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'docs/customers-portal-access.md',
    'backend/migrations/0169_customer_portal_access.sql',
    'frontend/src/pages/customers.rs',
    'Customers portal access contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "scripts/customers-portal-access-check.ps1: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Host "Missing: $_" }
    throw "Customers portal access contract failed with $($Missing.Count) missing item(s)."
}

Write-Host 'Customers portal access contract passed.'
