$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocPath = Join-Path $Root 'docs/tasks-escalation-policies.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$MigrationPath = Join-Path $Root 'backend/migrations/0378_task_customer_escalation_rules.sql'
$PackagePath = Join-Path $Root 'package.json'

$Doc = Get-Content -Raw -LiteralPath $DocPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$PackageJson = Get-Content -Raw -LiteralPath $PackagePath

Write-Output 'Tasks customer-specific escalation rules validation'

$RequiredDocTerms = @(
    'Tasks escalation policies',
    'GET /api/tasks/escalation-policies',
    'POST /api/tasks/escalation-policies',
    'PATCH /api/tasks/escalation-policies/:id',
    'DELETE /api/tasks/escalation-policies/:id',
    'POST /api/tasks/escalations/run-due',
    'GET /api/tasks/:id/escalations',
    'POST /api/tasks/:id/escalations',
    'VIP, strategic, restricted, and high-risk customer escalation paths',
    'customer tier, customer risk, customer id, response windows, notification recipients, and supervisor routing',
    'task_escalation_created',
    'task_escalation_duplicate',
    'restricted_visibility',
    'STLoads remains the loadboard of record'
)

$RequiredRouteTerms = @(
    'Tasks customer-specific escalation rules:',
    'GET /api/tasks/escalation-policies',
    'POST /api/tasks/escalation-policies',
    'PATCH /api/tasks/escalation-policies/:id',
    'DELETE /api/tasks/escalation-policies/:id',
    'POST /api/tasks/escalations/run-due',
    'GET /api/tasks/:id/escalations',
    'POST /api/tasks/:id/escalations',
    'docs/tasks-escalation-policies.md',
    'backend/migrations/0378_task_customer_escalation_rules.sql',
    'match_customer_tier',
    'response_window_minutes',
    'restricted_visibility',
    'invalid_task_customer_escalation_rule',
    'invalid_task_customer_escalation_response_window',
    'invalid_task_customer_escalation_recipients'
)

$RequiredMigrationTerms = @(
    'alter table task_escalation_policies',
    'match_customer_id uuid',
    'match_customer_tier text',
    'match_customer_risk text',
    'response_window_minutes integer',
    'notification_recipient_user_ids uuid[]',
    'supervisor_user_id uuid references users(id)',
    'restricted_visibility boolean',
    'create table if not exists task_customer_escalation_profiles',
    'customer_tier text not null',
    'customer_risk text not null',
    'task_escalation_policies_customer_idx',
    'task_customer_escalation_profiles_company_customer_idx',
    'task_customer_escalation_profiles_tier_risk_idx'
)

$RequiredPackageTerms = @(
    '"test:tasks:customer-escalation"',
    'scripts/tasks-customer-escalation-rules-check.ps1'
)

$Missing = @()
foreach ($Term in $RequiredDocTerms) {
    if ($Doc.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "doc: $Term"
    }
}

foreach ($Term in $RequiredRouteTerms) {
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Term"
    }
}

foreach ($Term in $RequiredMigrationTerms) {
    if ($Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration: $Term"
    }
}

foreach ($Term in $RequiredPackageTerms) {
    if ($PackageJson.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "package.json: $Term"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Tasks customer-specific escalation rules validation passed.'
