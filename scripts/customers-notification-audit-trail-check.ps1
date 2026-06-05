$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0191_customer_notification_audit.sql'
$DocsPath = Join-Path $Root 'docs/customers-notification-audit-trail.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$CustomersTasksPath = Join-Path $Root 'customers.md'
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$CustomersTasks = Get-Content -Raw -LiteralPath $CustomersTasksPath

$Missing = @()

foreach ($Fragment in @(
    'GET /api/customers/:id/notifications',
    'CustomerNotificationAuditRecord',
    'CustomerNotificationAuditResponse',
    'notification_audit',
    'fetch_customer_notification_audit',
    'redact_customer_notification_audit',
    'customer_notification_content_allowed',
    'CUSTOMER_NOTIFICATION_CONTENT',
    'customers.notifications.read_content',
    'customer_notifications_query_failed',
    'message_content_redacted',
    'delivery_state',
    'state_changed_at',
    'load_id',
    'tender_id',
    'document_id',
    'invoice_id',
    'task_id',
    'automation_rule_id',
    'customer_notification_audit_route_contract_records_links_redaction_and_delivery_state'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer notification audit backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'create table if not exists customer_notification_audit',
    "channel in ('email', 'portal', 'edi', 'sms', 'automated_update')",
    "delivery_state in ('queued', 'sent', 'delivered', 'failed', 'suppressed', 'bounced', 'read')",
    'customer_notification_audit_customer_idx',
    'customer_notification_audit_delivery_state_idx',
    'customer_notification_audit_load_idx',
    'customer_notification_audit_tender_idx',
    'customer_notification_audit_document_idx',
    'customer_notification_audit_invoice_idx',
    'customer_notification_audit_task_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer notification audit migration: $Fragment"
    }
}

foreach ($Fragment in @(
    '("notification-audit", "Notification Audit")',
    'notification_audit: Vec<CustomerNotificationAuditRecord>',
    'customer_notification_audit_table_rows',
    'customer_notification_message_summary',
    'message_content_redacted',
    'Restricted',
    'Load, Tender, Document, Invoice, Task, Automation',
    'GET /api/customers/:id/notifications'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer notification audit frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Notification Audit Trail',
    'customer_notification_audit',
    'email',
    'portal',
    'EDI',
    'SMS',
    'automated customer updates',
    'message_content_redacted: true',
    'loads, tenders, documents, invoices, tasks, and automation rules',
    'delivery state changes',
    'scripts/customers-notification-audit-trail-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer notification audit docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/notifications',
    'customer_notifications_query_failed',
    'customers.notifications.read_content',
    'customer_notification_audit table',
    'message content redaction policy'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer notification audit route docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer notification audit trail',
    'docs/customers-notification-audit-trail.md',
    'scripts/customers-notification-audit-trail-check.ps1',
    'GET /api/customers/:id/notifications',
    'notification_audit',
    'message_content_redacted: true',
    'customer_notification_audit',
    'adds no IBM deployment route, external publication route, or STLoads mutation path'
)) {
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer notification audit apiroutes: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0191_customer_notification_audit.sql',
    'docs/customers-notification-audit-trail.md',
    'Customers notification audit trail contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer notification audit script: $Fragment"
    }
}

if ($CustomersTasks.IndexOf('Add customer notification audit trail.', [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing += 'completed customer notification audit trail task still present in customers.md'
}

if ($CustomersTasks.IndexOf('1. [ ] Add customer disaster recovery validation.', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customers.md was not renumbered to customer disaster recovery validation as task 1'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers notification audit trail contract passed.'
