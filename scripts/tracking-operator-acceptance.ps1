param(
    [string]$BaseUrl = "http://127.0.0.1:3000",
    [string]$Company = "",
    [string]$Tester = "",
    [string]$LoadId = "",
    [string]$ExceptionId = "",
    [string]$FailureId = "",
    [string]$SessionCookie = "",
    [string[]]$PassedSteps = @(),
    [string[]]$FailedSteps = @(),
    [string[]]$RequiredSignoffs = @(
        "dispatcher-signoff",
        "tracking-specialist-signoff",
        "supervisor-signoff",
        "admin-signoff",
        "engineering-signoff",
        "business-signoff"
    ),
    [string[]]$CompletedSignoffs = @(),
    [switch]$BusinessSignoffRequired,
    [switch]$BlockOnMissingSignoff,
    [string]$EvidencePath = "tracking-operator-acceptance-evidence.json"
)

$ErrorActionPreference = "Stop"

class TrackingAcceptanceEvidence {
    [string]$RunId
    [string]$BaseUrl
    [string]$Company
    [string]$Tester
    [string]$GeneratedAt
    [bool]$BusinessSignoffRequired
    [object[]]$Steps
    [string[]]$RequiredSignoffs
    [string[]]$CompletedSignoffs
    [string[]]$MissingSignoffs
    [string]$ReleaseDecision
}

function New-AcceptanceStep {
    param(
        [string]$Id,
        [string]$Role,
        [string]$Workflow,
        [string]$RouteEvidence,
        [string]$ExpectedResult,
        [bool]$RequiresLoad = $false,
        [bool]$RequiresException = $false,
        [bool]$RequiresFailure = $false
    )

    $blocked = ($RequiresLoad -and [string]::IsNullOrWhiteSpace($LoadId)) `
        -or ($RequiresException -and [string]::IsNullOrWhiteSpace($ExceptionId)) `
        -or ($RequiresFailure -and [string]::IsNullOrWhiteSpace($FailureId))

    $status = if ($FailedSteps -contains $Id) {
        "failed"
    } elseif ($PassedSteps -contains $Id) {
        "passed"
    } elseif ($blocked) {
        "blocked"
    } else {
        "pending"
    }

    [ordered]@{
        id = $Id
        role = $Role
        workflow = $Workflow
        route_evidence = $RouteEvidence
        expected_result = $ExpectedResult
        actual_result = ""
        status = $status
        blocker = if ($blocked) { "Required identifier missing for acceptance evidence" } else { "" }
        pass_fail = $status
    }
}

$base = $BaseUrl.TrimEnd("/")
$headers = @{}
if (![string]::IsNullOrWhiteSpace($SessionCookie)) {
    $headers["Cookie"] = $SessionCookie
}

$steps = @(
    New-AcceptanceStep -Id "active-tracking-review" -Role "Dispatcher" -Workflow "active tracking review" -RouteEvidence "GET /api/auth/session; GET /api/loadboard/loads/tracking?limit=100" -ExpectedResult "Company-scoped backend rows load with no demo or placeholder data."
    New-AcceptanceStep -Id "stale-tracking-resolution" -Role "Dispatcher" -Workflow "stale tracking resolution" -RouteEvidence "GET /api/loadboard/loads/tracking?tracking_state=stale&limit=100" -ExpectedResult "Stale rows show blocker, next action, and permission-correct controls."
    New-AcceptanceStep -Id "create-check-call" -Role "Dispatcher" -Workflow "Create check call" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/check-calls" -ExpectedResult "Check call writes one audited event and refreshes row state." -RequiresLoad $true
    New-AcceptanceStep -Id "update-eta" -Role "Dispatcher" -Workflow "Update ETA" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/eta" -ExpectedResult "ETA persists with source, reason, stale-write protection, and audit evidence." -RequiresLoad $true
    New-AcceptanceStep -Id "update-location" -Role "Dispatcher" -Workflow "Update location" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/location" -ExpectedResult "Location persists with trust score evidence and restricted coordinate handling." -RequiresLoad $true
    New-AcceptanceStep -Id "mark-milestone" -Role "Dispatcher" -Workflow "Mark milestone" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/milestones" -ExpectedResult "Milestone writes in order and preserves low-trust blockers." -RequiresLoad $true
    New-AcceptanceStep -Id "customer-update" -Role "Dispatcher" -Workflow "Send customer-safe update" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/customer-updates" -ExpectedResult "Customer update redacts restricted fields and writes delivery/audit evidence." -RequiresLoad $true
    New-AcceptanceStep -Id "create-related-task" -Role "Dispatcher" -Workflow "Create related task" -RouteEvidence "tracking task creation action link" -ExpectedResult "Related task carries tracking context without mutating STLoads board records." -RequiresLoad $true
    New-AcceptanceStep -Id "exception-escalation" -Role "Tracking specialist" -Workflow "Exception escalation" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/exceptions" -ExpectedResult "Exception opens with severity, owner, customer impact, and audit evidence." -RequiresLoad $true
    New-AcceptanceStep -Id "exception-resolution" -Role "Tracking specialist" -Workflow "Exception resolution" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve" -ExpectedResult "Resolution records actor, reason, timestamp, and leaves original history intact." -RequiresLoad $true -RequiresException $true
    New-AcceptanceStep -Id "gps-provider-retry" -Role "Tracking specialist" -Workflow "Retry GPS/provider integration" -RouteEvidence "POST /api/loadboard/loads/:id/tracking/gps/retry; POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry" -ExpectedResult "Retry is permission-gated, idempotent, audited, and secret-safe." -RequiresLoad $true -RequiresFailure $true
    New-AcceptanceStep -Id "export-current-view" -Role "Supervisor" -Workflow "Export current view" -RouteEvidence "GET /api/loadboard/loads/tracking/export" -ExpectedResult "Export starts within target, respects caps, writes audit evidence, and excludes restricted fields."
    New-AcceptanceStep -Id "supervisor-override-review" -Role "Supervisor" -Workflow "Override and suppression review" -RouteEvidence "GET /api/loadboard/loads/tracking/manual-overrides" -ExpectedResult "Supervisor actions require reason, permission, audit event, and customer-impact review."
    New-AcceptanceStep -Id "provider-health-review" -Role "Admin" -Workflow "provider health" -RouteEvidence "GET /api/loadboard/loads/tracking/provider-health" -ExpectedResult "Provider health loads without secrets, raw tokens, or unrestricted payloads."
    New-AcceptanceStep -Id "provider-settings-review" -Role "Admin" -Workflow "provider settings visibility" -RouteEvidence "GET /api/loadboard/loads/tracking/providers" -ExpectedResult "Provider settings are company-scoped, permission-gated, and secret references are masked."
    New-AcceptanceStep -Id "outbox-review" -Role "Admin" -Workflow "outbox" -RouteEvidence "GET /api/loadboard/tracking/outbox/events" -ExpectedResult "Outbox rows are company-scoped and secret-safe."
    New-AcceptanceStep -Id "privacy-policy-review" -Role "Admin" -Workflow "privacy policy" -RouteEvidence "GET /api/loadboard/loads/tracking/privacy-policy" -ExpectedResult "Privacy settings reflect retention, consent, contact, and precise-location policy."
    New-AcceptanceStep -Id "verify-audit-evidence" -Role "Admin" -Workflow "Verify audit evidence" -RouteEvidence "route-specific audit rows and export package evidence" -ExpectedResult "Each mutation has actor, company, route, operation, correlation id, result, and timestamp."
)

$missingSignoffs = @()
foreach ($signoff in $RequiredSignoffs) {
    if ($CompletedSignoffs -notcontains $signoff) {
        $missingSignoffs += $signoff
    }
}

$hasFailed = ($steps | Where-Object { $_.status -eq "failed" }).Count -gt 0
$hasBlocked = ($steps | Where-Object { $_.status -eq "blocked" }).Count -gt 0
$hasPending = ($steps | Where-Object { $_.status -eq "pending" }).Count -gt 0
$missingRequiredSignoff = $BusinessSignoffRequired -and ($missingSignoffs.Count -gt 0)

$evidence = [TrackingAcceptanceEvidence]::new()
$evidence.RunId = [guid]::NewGuid().ToString()
$evidence.BaseUrl = $BaseUrl
$evidence.Company = $Company
$evidence.Tester = $Tester
$evidence.GeneratedAt = (Get-Date).ToUniversalTime().ToString("o")
$evidence.BusinessSignoffRequired = [bool]$BusinessSignoffRequired
$evidence.Steps = $steps
$evidence.RequiredSignoffs = $RequiredSignoffs
$evidence.CompletedSignoffs = $CompletedSignoffs
$evidence.MissingSignoffs = $missingSignoffs
$evidence.ReleaseDecision = if ($hasFailed -or $hasBlocked -or $hasPending -or $missingRequiredSignoff) { "blocked" } else { "passed" }

$output = [ordered]@{
    evidence_type = "TrackingAcceptanceEvidence"
    BusinessSignoffRequired = [bool]$BusinessSignoffRequired
    generated_at = $evidence.GeneratedAt
    evidence = $evidence
}

$output | ConvertTo-Json -Depth 8 | Set-Content -Path $EvidencePath

Write-Output "Tracking operator acceptance: $base"
Write-Output "TrackingAcceptanceEvidence: $EvidencePath"
Write-Output "Release decision: $($evidence.ReleaseDecision)"

foreach ($step in $steps) {
    Write-Output "$($step.status) $($step.id) - $($step.workflow) - expected result: $($step.expected_result)"
}

if (($hasFailed -or $hasBlocked -or $hasPending -or $missingRequiredSignoff) -and $BlockOnMissingSignoff) {
    throw "Tracking operator acceptance is blocked. Evidence written to $EvidencePath"
}
