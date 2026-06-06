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
$manifest = Read-RepoFile "docs/migration-manifest.sha256"
$rollback = Read-RepoFile "docs/migration-rollback-classification.md"
$migrationPath = Join-Path $Root "backend/migrations/0246_customer_operational_playbooks.sql"
$featureDocPath = Join-Path $Root "docs/customers-operational-playbook.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer operational playbook migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer operational playbook documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_operational_playbooks",
    "dispatch_instructions text",
    "escalation_rules text",
    "after_hours_process text",
    "facility_quirks text",
    "document_process text",
    "billing_process text",
    "exception_handling text",
    "sensitive_instructions text",
    "customer_operational_playbooks_customer_unique",
    "customer_operational_playbooks_lookup_idx"
)) { Assert-Contains $migration $needle "missing migration contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/operational-playbook",
    "PUT /api/customers/:id/operational-playbook",
    "operational_playbook",
    "CustomerOperationalPlaybookRecord",
    "CustomerOperationalPlaybookRequest",
    "CustomerOperationalPlaybookResponse",
    "fetch_customer_operational_playbook",
    "upsert_customer_operational_playbook",
    "validate_customer_operational_playbook_request",
    "redact_customer_operational_playbook_sensitive_fields",
    "customer_operational_playbook_sensitive_allowed",
    "write_customer_operational_playbook_audit",
    "customer_operational_playbook_audit_event",
    "customer_operational_playbook_update",
    "customer_operational_playbook_query_failed",
    "customer_operational_playbook_update_failed",
    "customer_operational_playbook_audit_failed",
    "customer_operational_playbook_sensitive_forbidden",
    "missing_customer_operational_playbook_fields",
    "too_many_customer_operational_playbook_chars"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    '("operational-playbook", "Playbook")',
    "operational_playbook: Option<CustomerOperationalPlaybookRecord>",
    "customer_operational_playbook_table_rows",
    "dispatch instructions",
    "escalation rules",
    "after-hours process",
    "facility quirks",
    "document process",
    "billing process",
    "exception handling",
    "sensitive instructions"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/operational-playbook",
    "PUT /api/customers/:id/operational-playbook",
    "operational_playbook",
    "dispatch instructions",
    "escalation rules",
    "after-hours process",
    "facility quirks",
    "document process",
    "billing process",
    "exception handling",
    "sensitive instructions",
    "permission-gate",
    "customer_operational_playbook_update",
    "customer_operational_playbook_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0246_customer_operational_playbooks.sql" "migration manifest missing operational playbook migration"
Assert-Contains $rollback "0246_customer_operational_playbooks.sql" "rollback classification missing operational playbook migration"
Assert-NotContains $tasks "Add customer operational playbook." "completed customer operational playbook task was not removed"
Assert-Contains $tasks "1. [ ] Add customer knowledge base attachments." "customers.md was not renumbered after removing task 1"

Write-Host "customer operational playbook contract verified"
