param(
    [string]$DatabaseUrl = $env:DATABASE_URL,
    [string]$BaseUrl = "http://127.0.0.1:3000",
    [string]$BackupId = "",
    [string]$SourceDatabase = "",
    [string]$TargetDatabase = "",
    [string]$Commit = "",
    [string]$Image = "",
    [string]$Operator = "",
    [string[]]$Companies = @(),
    [int]$RtoHours = 4,
    [int]$RpoMinutes = 15,
    [switch]$BlockOnFailure,
    [string]$EvidencePath = "tracking-disaster-recovery-evidence.json"
)

$ErrorActionPreference = "Stop"

class TrackingDisasterRecoveryEvidence {
    [string]$RunId
    [string]$BaseUrl
    [string]$BackupId
    [string]$SourceDatabase
    [string]$TargetDatabase
    [string]$Commit
    [string]$Image
    [string]$Operator
    [string]$GeneratedAt
    [int]$RtoHours
    [int]$RpoMinutes
    [object[]]$TableChecks
    [object[]]$TenantBoundaryChecks
    [object[]]$RouteSmokeChecks
    [object[]]$AttachmentDocumentChecks
    [string]$restore_release_decision
}

function Validate-RestoreTable {
    param(
        [string]$TableName,
        [string]$Evidence,
        [bool]$Required = $true
    )

    [ordered]@{
        table = $TableName
        required = $Required
        evidence = $Evidence
        status = if ([string]::IsNullOrWhiteSpace($Evidence) -and $Required) { "blocked" } else { "pending-verification" }
        blocker = if ([string]::IsNullOrWhiteSpace($Evidence) -and $Required) { "row count/checksum evidence required" } else { "" }
    }
}

function Validate-TenantBoundary {
    param(
        [string]$Company,
        [string]$Surface
    )

    [ordered]@{
        company = $Company
        surface = $Surface
        status = if ([string]::IsNullOrWhiteSpace($Company)) { "blocked" } else { "pending-verification" }
        expected_result = "company-scoped restore data is readable only by the owning company"
        blocker = if ([string]::IsNullOrWhiteSpace($Company)) { "company required for tenant-boundary validation" } else { "" }
    }
}

if ([string]::IsNullOrWhiteSpace($DatabaseUrl)) {
    throw "DATABASE_URL is required"
}

$tableChecks = @(
    Validate-RestoreTable -TableName "loads" -Evidence ""
    Validate-RestoreTable -TableName "load_events" -Evidence "Tracking records, events, GPS pings, check calls, ETA changes, location updates, milestones, customer updates, exceptions, provider webhooks, mobile events, carrier portal events"
    Validate-RestoreTable -TableName "tracking_provider_configurations" -Evidence "provider settings"
    Validate-RestoreTable -TableName "tracking_geofence_configurations" -Evidence "geofences"
    Validate-RestoreTable -TableName "tracking_customer_visibility_rules" -Evidence "customer visibility rules"
    Validate-RestoreTable -TableName "tracking_privacy_consent_policies" -Evidence "privacy policy"
    Validate-RestoreTable -TableName "tracking_outbox_events" -Evidence "outbox rows"
    Validate-RestoreTable -TableName "load_documents" -Evidence "attachments and document links"
    Validate-RestoreTable -TableName "search_audit_log" -Evidence "audit logs"
)

$tenantChecks = @()
foreach ($company in $Companies) {
    $tenantChecks += Validate-TenantBoundary -Company $company -Surface "tracking records"
    $tenantChecks += Validate-TenantBoundary -Company $company -Surface "events"
    $tenantChecks += Validate-TenantBoundary -Company $company -Surface "GPS pings"
    $tenantChecks += Validate-TenantBoundary -Company $company -Surface "provider settings"
    $tenantChecks += Validate-TenantBoundary -Company $company -Surface "geofences"
    $tenantChecks += Validate-TenantBoundary -Company $company -Surface "attachments"
    $tenantChecks += Validate-TenantBoundary -Company $company -Surface "audit logs"
}
if ($tenantChecks.Count -eq 0) {
    $tenantChecks += Validate-TenantBoundary -Company "" -Surface "tenant boundaries"
}

$routeSmokeChecks = @(
    @{ route = "GET /api/loadboard/loads/tracking"; status = "pending-verification" },
    @{ route = "GET /api/loadboard/loads/:id/tracking"; status = "pending-verification" },
    @{ route = "GET /api/loadboard/loads/:id/tracking/events"; status = "pending-verification" },
    @{ route = "GET /api/loadboard/loads/tracking/dashboard"; status = "pending-verification" },
    @{ route = "GET /api/loadboard/loads/tracking/export"; status = "pending-verification" },
    @{ route = "GET /api/loadboard/loads/tracking/providers"; status = "pending-verification" },
    @{ route = "GET /api/loadboard/loads/tracking/geofences"; status = "pending-verification" },
    @{ route = "GET /api/loadboard/tracking/outbox/events"; status = "pending-verification" }
)

$attachmentDocumentChecks = @(
    @{ surface = "attachments"; expected_result = "referenced attachments resolve or have documented missing-object evidence"; status = "pending-verification" },
    @{ surface = "document links"; expected_result = "tracking event document links resolve or have documented missing-object evidence"; status = "pending-verification" }
)

$hasBlocker = ($tableChecks | Where-Object { $_.status -eq "blocked" }).Count -gt 0
$hasBlocker = $hasBlocker -or (($tenantChecks | Where-Object { $_.status -eq "blocked" }).Count -gt 0)
$decision = if ($hasBlocker) { "blocked" } else { "pending-verification" }

$evidence = [TrackingDisasterRecoveryEvidence]::new()
$evidence.RunId = [guid]::NewGuid().ToString()
$evidence.BaseUrl = $BaseUrl
$evidence.BackupId = $BackupId
$evidence.SourceDatabase = $SourceDatabase
$evidence.TargetDatabase = $TargetDatabase
$evidence.Commit = $Commit
$evidence.Image = $Image
$evidence.Operator = $Operator
$evidence.GeneratedAt = (Get-Date).ToUniversalTime().ToString("o")
$evidence.RtoHours = $RtoHours
$evidence.RpoMinutes = $RpoMinutes
$evidence.TableChecks = $tableChecks
$evidence.TenantBoundaryChecks = $tenantChecks
$evidence.RouteSmokeChecks = $routeSmokeChecks
$evidence.AttachmentDocumentChecks = $attachmentDocumentChecks
$evidence.restore_release_decision = $decision

$output = [ordered]@{
    evidence_type = "TrackingDisasterRecoveryEvidence"
    RtoHours = $RtoHours
    RpoMinutes = $RpoMinutes
    restore_release_decision = $decision
    generated_at = $evidence.GeneratedAt
    evidence = $evidence
}

$output | ConvertTo-Json -Depth 8 | Set-Content -Path $EvidencePath

Write-Output "Tracking disaster recovery validation"
Write-Output "TrackingDisasterRecoveryEvidence: $EvidencePath"
Write-Output "RTO target: $RtoHours hours"
Write-Output "RPO target: $RpoMinutes minutes"
Write-Output "restore_release_decision: $decision"
foreach ($check in $tableChecks) {
    Write-Output "$($check.status) restore row counts and company scope: $($check.table)"
}

if ($hasBlocker -and $BlockOnFailure) {
    throw "Tracking disaster recovery validation is blocked. Evidence written to $EvidencePath"
}
