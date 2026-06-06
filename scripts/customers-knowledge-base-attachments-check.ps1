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
$migrationPath = Join-Path $Root "backend/migrations/0247_customer_knowledge_base_attachments.sql"
$featureDocPath = Join-Path $Root "docs/customers-knowledge-base-attachments.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer knowledge base attachments migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer knowledge base attachments documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_knowledge_base_attachments",
    "document_id uuid not null references documents(id) on delete restrict",
    "attachment_type text not null",
    "sensitive boolean not null default false",
    "customer_knowledge_base_attachments_unique",
    "customer_knowledge_base_attachments_customer_idx",
    "customer_knowledge_base_attachments_document_idx"
)) { Assert-Contains $migration $needle "missing migration contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/knowledge-base-attachments",
    "PUT /api/customers/:id/knowledge-base-attachments",
    "knowledge_base_attachments",
    "CustomerKnowledgeBaseAttachmentRecord",
    "CustomerKnowledgeBaseAttachmentRequest",
    "CustomerKnowledgeBaseAttachmentsRequest",
    "CustomerKnowledgeBaseAttachmentsResponse",
    "fetch_customer_knowledge_base_attachments",
    "replace_customer_knowledge_base_attachments",
    "validate_customer_knowledge_base_attachments_request",
    "validate_customer_knowledge_base_attachment_documents",
    "redact_customer_knowledge_base_attachment_sensitive_fields",
    "customer_knowledge_base_attachment_sensitive_allowed",
    "write_customer_knowledge_base_attachments_audit",
    "customer_knowledge_base_attachments_audit_event",
    "customer_knowledge_base_attachments_update",
    "customer_knowledge_base_attachments_query_failed",
    "customer_knowledge_base_attachments_update_failed",
    "customer_knowledge_base_attachments_audit_failed",
    "customer_knowledge_base_attachment_sensitive_forbidden",
    "customer_knowledge_base_attachment_document_not_found",
    "invalid_customer_knowledge_base_attachment_type",
    "duplicate_customer_knowledge_base_attachment",
    "too_many_customer_knowledge_base_attachments"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    '("knowledge-base-attachments", "Knowledge Base")',
    "knowledge_base_attachments: Vec<CustomerKnowledgeBaseAttachmentRecord>",
    "customer_knowledge_base_attachment_table_rows",
    "SOPs",
    "contracts",
    "routing guides",
    "onboarding docs",
    "compliance docs",
    "customer instructions",
    "Documents",
    "sensitive attachments"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/knowledge-base-attachments",
    "PUT /api/customers/:id/knowledge-base-attachments",
    "knowledge_base_attachments",
    "SOPs",
    "contracts",
    "routing guides",
    "onboarding docs",
    "compliance docs",
    "customer instructions",
    "Documents",
    "sensitive attachments",
    "permission-gate",
    "customer_knowledge_base_attachments_update",
    "customer_knowledge_base_attachments_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0247_customer_knowledge_base_attachments.sql" "migration manifest missing knowledge base attachments migration"
Assert-Contains $rollback "0247_customer_knowledge_base_attachments.sql" "rollback classification missing knowledge base attachments migration"
Assert-NotContains $tasks "Add customer knowledge base attachments." "completed customer knowledge base attachments task was not removed"
Assert-Contains $tasks "1. [ ] Add customer record locking behavior." "customers.md was not renumbered after removing task 1"

Write-Host "customer knowledge base attachments contract verified"
