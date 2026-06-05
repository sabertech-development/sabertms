$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0178_customer_automation_rules.sql'
$DocsPath = Join-Path $Root 'docs/customers-automation-rules.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'create table if not exists customer_automation_rules',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'rule_key text not null',
    'rule_type text not null',
    'enabled boolean not null default false',
    'dry_run_required boolean not null default true',
    'dry_run_passed boolean not null default false',
    'condition_summary text not null',
    'action_summary text not null',
    'priority integer not null default 100',
    'escalation_minutes integer',
    'document_types text[] not null default',
    'notification_channels text[] not null default',
    'customer_automation_rules_type_check',
    'customer_automation_rules_dry_run_required_check',
    'customer_automation_rules_company_customer_key_idx',
    'customer_automation_rules_company_customer_type_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer automation rules migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerAutomationRuleRecord',
    'CustomerAutomationRuleRequest',
    'CustomerAutomationRulesRequest',
    'CustomerAutomationRulesResponse',
    'CustomerAutomationDryRunResponse',
    'GET /api/customers/:id/automation-rules',
    'POST /api/customers/:id/automation-rules/dry-run',
    'PUT /api/customers/:id/automation-rules',
    'validate_customer_automation_rules_request',
    'normalize_customer_automation_rule_type',
    'customer_automation_dry_run_response',
    'customer_require_archive_permission',
    'fetch_customer_automation_rules',
    'replace_customer_automation_rules',
    'write_customer_automation_rules_audit',
    'customer_automation_rules_audit_event',
    'customer_automation_rules_update',
    'customer_automation_dry_run_required',
    'customer_automation_rules_query_failed',
    'customer_automation_rules_update_failed',
    'customer_automation_rules_audit_failed',
    'customer_automation_rules_validation_requires_dry_run_before_enable',
    'customer_automation_rules_route_contract_requires_admin_dry_run_and_audit'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer automation rules backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerAutomationRuleRecord',
    'automation_rules: Vec<CustomerAutomationRuleRecord>',
    '("automation", "Automation")',
    'customer_automation_rule_table_rows',
    'customer_automation_rule_state',
    'customer_automation_rule_action',
    'customer_automation_rule_evidence',
    'missing_customer_automation_rule_key',
    'duplicate_customer_automation_rule_key',
    'invalid_customer_automation_rule_type',
    'missing_customer_automation_condition',
    'missing_customer_automation_action',
    'invalid_customer_automation_priority',
    'invalid_customer_automation_escalation',
    'customer_automation_dry_run_required',
    'too_many_customer_automation_rules',
    'GET /api/customers/:id/automation-rules',
    'POST /api/customers/:id/automation-rules/dry-run',
    'PUT /api/customers/:id/automation-rules'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer automation rules frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Automation Rules',
    'backend/migrations/0178_customer_automation_rules.sql',
    'GET /api/customers/:id/automation-rules',
    'POST /api/customers/:id/automation-rules/dry-run',
    'PUT /api/customers/:id/automation-rules',
    'auto-created tasks',
    'customer updates',
    'load blocking',
    'tender handling',
    'document requirements',
    'escalation',
    'customer admin permission',
    'dry-run validation',
    'customer_automation_rules_update',
    'scripts/customers-automation-rules-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer automation rules docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/automation-rules',
    'POST /api/customers/:id/automation-rules/dry-run',
    'PUT /api/customers/:id/automation-rules',
    'customer_automation_rules_update',
    'dry-run validation',
    'customer automation rules'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs automation rules: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes automation rules: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0178_customer_automation_rules.sql',
    'compensating',
    'required before customer automation rules deploy',
    'Preserve tenant-scoped customer automation rules'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer automation rules rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0178_customer_automation_rules.sql',
    'docs/customers-automation-rules.md',
    'Customers automation rules contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer automation rules script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers automation rules contract passed.'
