param(
    [string]$BaseUrl = "http://127.0.0.1:3000",
    [string]$Company = "",
    [string]$Revision = "",
    [string]$SessionCookie = "",
    [int]$RouteErrorCount = 0,
    [int]$QueryLatencyP95Ms = 0,
    [int]$MutationFailureCount = 0,
    [int]$StaleTrackingCount = 0,
    [int]$NoGpsCount = 0,
    [int]$ProviderFailureCount = 0,
    [int]$CustomerUpdateFailureCount = 0,
    [int]$StloadsVisibilityFailureCount = 0,
    [int]$ExportFailureCount = 0,
    [int]$OutboxBacklogCount = 0,
    [int]$ManualOverrideCount = 0,
    [int]$CustomerVisibilityRejectionCount = 0,
    [string]$BackendOwner = "",
    [string]$DatabaseOwner = "",
    [string]$IntegrationOwner = "",
    [string]$OperationsOwner = "",
    [string]$CustomerSuccessOwner = "",
    [switch]$FirstHourReviewWindow,
    [switch]$FirstDayReviewWindow,
    [switch]$BlockOnCritical,
    [string]$EvidencePath = "tracking-post-deploy-monitoring-evidence.json"
)

$ErrorActionPreference = "Stop"

class TrackingPostDeployMonitoringEvidence {
    [string]$RunId
    [string]$BaseUrl
    [string]$Company
    [string]$Revision
    [string]$GeneratedAt
    [object[]]$Findings
    [string]$post_deploy_release_decision
}

function New-MonitoringFinding {
    param(
        [string]$SignalId,
        [string]$Window,
        [string]$Route,
        [string]$Owner,
        [string]$MetricName,
        [int]$MetricValue,
        [int]$WarnThreshold,
        [int]$CriticalThreshold,
        [string]$Action
    )

    $severity = if ($MetricValue -ge $CriticalThreshold) {
        "critical"
    } elseif ($MetricValue -ge $WarnThreshold) {
        "high"
    } else {
        "normal"
    }

    [ordered]@{
        signal_id = $SignalId
        review_window = $Window
        route_or_workflow = $Route
        company = $Company
        revision = $Revision
        severity = $severity
        first_detected_time = (Get-Date).ToUniversalTime().ToString("o")
        owner = $Owner
        metric_name = $MetricName
        metric_value = $MetricValue
        action = $Action
        current_status = if ($severity -eq "normal") { "clear" } else { "open" }
        resolution = if ($severity -eq "normal") { "No action required" } else { "" }
        correlation_id = ""
        release_blocker = ($severity -eq "critical") -or [string]::IsNullOrWhiteSpace($Owner)
    }
}

$base = $BaseUrl.TrimEnd("/")
$headers = @{}
if (![string]::IsNullOrWhiteSpace($SessionCookie)) {
    $headers["Cookie"] = $SessionCookie
}

$window = if ($FirstDayReviewWindow) {
    "First day"
} else {
    "First hour"
}

$findings = @(
    New-MonitoringFinding -SignalId "tracking-route-error-rate" -Window $window -Route "tracking route family" -Owner $BackendOwner -MetricName "route_error_count" -MetricValue $RouteErrorCount -WarnThreshold 1 -CriticalThreshold 5 -Action "Inspect route logs, status codes, auth failures, and recent deploy changes."
    New-MonitoringFinding -SignalId "tracking-query-latency" -Window $window -Route "GET /api/loadboard/loads/tracking" -Owner $DatabaseOwner -MetricName "query_latency_p95_ms" -MetricValue $QueryLatencyP95Ms -WarnThreshold 800 -CriticalThreshold 1500 -Action "Inspect query plans, database CPU, indexes, and migration health."
    New-MonitoringFinding -SignalId "tracking-mutation-failures" -Window $window -Route "tracking mutation routes" -Owner $BackendOwner -MetricName "mutation_failure_count" -MetricValue $MutationFailureCount -WarnThreshold 1 -CriticalThreshold 3 -Action "Inspect ETA, location, milestone, check-call, exception, retry, customer-update writes."
    New-MonitoringFinding -SignalId "tracking-stale-spike" -Window $window -Route "GET /api/loadboard/loads/tracking?tracking_state=stale" -Owner $OperationsOwner -MetricName "stale_tracking_count" -MetricValue $StaleTrackingCount -WarnThreshold 25 -CriticalThreshold 100 -Action "Assign operator review, check provider intake, and confirm stale queues."
    New-MonitoringFinding -SignalId "tracking-no-gps-spike" -Window $window -Route "GET /api/loadboard/loads/tracking?tracking_state=no_gps" -Owner $OperationsOwner -MetricName "no_gps_count" -MetricValue $NoGpsCount -WarnThreshold 25 -CriticalThreshold 100 -Action "Review provider health and dispatch manual check calls."
    New-MonitoringFinding -SignalId "tracking-provider-failures" -Window $window -Route "GET /api/loadboard/loads/tracking/provider-health" -Owner $IntegrationOwner -MetricName "provider_failure_count" -MetricValue $ProviderFailureCount -WarnThreshold 1 -CriticalThreshold 5 -Action "Inspect provider health, webhooks, mobile/carrier intake, retries, and dead letters."
    New-MonitoringFinding -SignalId "tracking-customer-update-failures" -Window $window -Route "POST /api/loadboard/loads/:id/tracking/customer-updates" -Owner $CustomerSuccessOwner -MetricName "customer_update_failure_count" -MetricValue $CustomerUpdateFailureCount -WarnThreshold 1 -CriticalThreshold 3 -Action "Review templates, visibility rules, customer endpoints, and safe error details."
    New-MonitoringFinding -SignalId "tracking-stloads-visibility-failures" -Window $window -Route "STLoads visibility and reconciliation" -Owner $IntegrationOwner -MetricName "stloads_visibility_failure_count" -MetricValue $StloadsVisibilityFailureCount -WarnThreshold 1 -CriticalThreshold 3 -Action "Inspect STLoads handoffs, visibility errors, reconciliation, and affected loads."
    New-MonitoringFinding -SignalId "tracking-export-failures" -Window $window -Route "GET /api/loadboard/loads/tracking/export" -Owner $BackendOwner -MetricName "export_failure_count" -MetricValue $ExportFailureCount -WarnThreshold 1 -CriticalThreshold 3 -Action "Inspect export caps, audit writes, row counts, and route logs."
    New-MonitoringFinding -SignalId "tracking-outbox-backlog" -Window $window -Route "GET /api/loadboard/tracking/outbox/events" -Owner $IntegrationOwner -MetricName "outbox_backlog_count" -MetricValue $OutboxBacklogCount -WarnThreshold 25 -CriticalThreshold 100 -Action "Inspect pending/retry/dead-letter age and provider delivery state."
    New-MonitoringFinding -SignalId "tracking-manual-override-volume" -Window "First day" -Route "GET /api/loadboard/loads/tracking/manual-overrides" -Owner $OperationsOwner -MetricName "manual_override_count" -MetricValue $ManualOverrideCount -WarnThreshold 10 -CriticalThreshold 25 -Action "Review override reasons, actors, and customer impact."
    New-MonitoringFinding -SignalId "tracking-customer-visibility-rejections" -Window "First day" -Route "customer visibility workflow" -Owner $CustomerSuccessOwner -MetricName "customer_visibility_rejection_count" -MetricValue $CustomerVisibilityRejectionCount -WarnThreshold 1 -CriticalThreshold 5 -Action "Review customer visibility rules, rejected fields, and customer impact."
)

$criticalOpen = ($findings | Where-Object { $_.severity -eq "critical" -and $_.current_status -eq "open" }).Count -gt 0
$missingOwners = ($findings | Where-Object { [string]::IsNullOrWhiteSpace($_.owner) }).Count -gt 0
$decision = if ($criticalOpen -or $missingOwners) { "blocked" } else { "accepted" }

$evidence = [TrackingPostDeployMonitoringEvidence]::new()
$evidence.RunId = [guid]::NewGuid().ToString()
$evidence.BaseUrl = $BaseUrl
$evidence.Company = $Company
$evidence.Revision = $Revision
$evidence.GeneratedAt = (Get-Date).ToUniversalTime().ToString("o")
$evidence.Findings = $findings
$evidence.post_deploy_release_decision = $decision

$output = [ordered]@{
    evidence_type = "TrackingPostDeployMonitoringEvidence"
    FirstHourReviewWindow = [bool]$FirstHourReviewWindow
    FirstDayReviewWindow = [bool]$FirstDayReviewWindow
    post_deploy_release_decision = $decision
    generated_at = $evidence.GeneratedAt
    evidence = $evidence
}

$output | ConvertTo-Json -Depth 8 | Set-Content -Path $EvidencePath

Write-Output "Tracking post-deploy monitoring: $base"
Write-Output "TrackingPostDeployMonitoringEvidence: $EvidencePath"
Write-Output "post_deploy_release_decision: $decision"
foreach ($finding in $findings) {
    Write-Output "$($finding.severity) $($finding.signal_id) owner=$($finding.owner) metric=$($finding.metric_value)"
}

if (($criticalOpen -or $missingOwners) -and $BlockOnCritical) {
    throw "Tracking post-deploy monitoring is blocked. Evidence written to $EvidencePath"
}
