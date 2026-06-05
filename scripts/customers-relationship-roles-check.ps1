$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0197_customer_relationship_roles.sql'
$DocsPath = Join-Path $Root 'docs/customers-relationship-roles.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'
$ManifestPath = Join-Path $Root 'docs/migration-manifest.sha256'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$Manifest = Get-Content -Raw -LiteralPath $ManifestPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'create table if not exists customer_relationship_roles',
    'customer_id uuid not null references customers(id) on delete cascade',
    'role_type text not null',
    'owner_user_id uuid',
    'owner_email text',
    'owner_name text',
    'owner_queue text',
    'routes_tasks boolean not null default false',
    'escalation_owner boolean not null default false',
    'broker_rep',
    'sales_rep',
    'operations_owner',
    'billing_owner',
    'executive_sponsor',
    'customer_relationship_roles_company_customer_role_unique',
    'idx_customer_relationship_roles_task_routing',
    'idx_customer_relationship_roles_escalation'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer relationship roles migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/relationship-roles',
    'PUT /api/customers/:id/relationship-roles',
    'CustomerRelationshipRoleRecord',
    'CustomerRelationshipRoleRequest',
    'CustomerRelationshipRolesRequest',
    'CustomerRelationshipRolesResponse',
    'relationship_roles: Vec<CustomerRelationshipRoleRecord>',
    'validate_customer_relationship_roles_request',
    'normalize_customer_relationship_role',
    'apply_customer_relationship_role_task_defaults',
    'customer_task_relationship_role_type',
    'fetch_customer_relationship_roles',
    'replace_customer_relationship_roles',
    'write_customer_relationship_roles_audit',
    'customer_relationship_roles_audit_event',
    'customer_relationship_roles_update',
    'customer_relationship_roles_query_failed',
    'customer_relationship_roles_update_failed',
    'customer_relationship_roles_audit_failed',
    'customer_relationship_roles_contract_supports_required_roles_routing_and_audit',
    'customer_relationship_roles_validation_and_task_routing_use_expected_owner_roles'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer relationship roles backend: $Fragment"
    }
}

foreach ($Fragment in @(
    '("relationship-roles", "Roles")',
    'CustomerRelationshipRoleRecord',
    'relationship_roles: Vec<CustomerRelationshipRoleRecord>',
    'customer_relationship_role_table_rows',
    'customer_relationship_role_owner',
    'customer_relationship_role_routing',
    'Broker rep',
    'Sales rep',
    'Operations owner',
    'Billing owner',
    'Escalation owner',
    'Executive sponsor',
    'GET /api/customers/:id/relationship-roles',
    'PUT /api/customers/:id/relationship-roles'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer relationship roles frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Relationship Roles',
    'backend/migrations/0197_customer_relationship_roles.sql',
    'GET /api/customers/:id/relationship-roles',
    'PUT /api/customers/:id/relationship-roles',
    'POST /api/customers/:id/tasks',
    'Broker rep',
    'Sales rep',
    'Operations owner',
    'Billing owner',
    'Escalation owner',
    'Executive sponsor',
    'customer_relationship_roles_update',
    'scripts/customers-relationship-roles-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer relationship roles docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/relationship-roles',
    'PUT /api/customers/:id/relationship-roles',
    'relationship roles',
    'broker rep',
    'sales rep',
    'operations owner',
    'billing owner',
    'escalation owner',
    'executive sponsor',
    'customer_relationship_roles_update',
    'customer_relationship_roles_query_failed',
    'customer_relationship_roles'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs relationship roles: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes relationship roles: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0197_customer_relationship_roles.sql',
    'compensating',
    'required before customer relationship roles deploy',
    'Preserve tenant-scoped customer relationship roles'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer relationship roles rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0197_customer_relationship_roles.sql',
    'docs/customers-relationship-roles.md',
    'Customers relationship roles contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer relationship roles script: $Fragment"
    }
}

if ($Manifest.IndexOf('backend/migrations/0197_customer_relationship_roles.sql', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customer relationship roles migration manifest entry'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers relationship roles contract passed.'
