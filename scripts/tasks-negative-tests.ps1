param(
    [string]$BaseUrl = "http://127.0.0.1:3000",
    [string]$Company = "",
    [string]$Role = "tasks-negative-test",
    [string]$TaskId = "",
    [string]$CrossCompanyTaskId = "",
    [string]$MissingSourceRecordId = "00000000-0000-0000-0000-000000000000",
    [string]$InvalidSourceLinkId = "not-a-valid-source-id",
    [string]$SessionCookie = "",
    [string]$UnauthorizedCookie = "",
    [string]$ReadOnlyCookie = "",
    [string]$StaleMutationBody = "",
    [string]$InvalidTransitionBody = '{"status":"not_a_valid_transition"}',
    [string]$BlockedCompletionBody = '{"status":"completed","expected_updated_at":"1970-01-01T00:00:00Z"}',
    [string]$DuplicateBulkBody = "",
    [switch]$ExecuteUnsafeMutations,
    [switch]$BlockOnFailure,
    [string]$EvidencePath = "tasks-negative-test-evidence.json"
)

$ErrorActionPreference = "Stop"

class TasksNegativeTestEvidence {
    [string]$RunId
    [string]$BaseUrl
    [string]$Company
    [string]$Role
    [string]$GeneratedAt
    [object[]]$Checks
    [string]$ReleaseDecision
}

function New-TaskHeaders {
    param(
        [string]$Cookie,
        [bool]$WithCsrf = $true,
        [bool]$WithIdempotency = $true,
        [string]$IdempotencyKey = ""
    )
    $headers = @{}
    if (![string]::IsNullOrWhiteSpace($Cookie)) {
        $headers["Cookie"] = $Cookie
    }
    $headers["x-correlation-id"] = "tasks-negative-$([guid]::NewGuid())"
    if ($WithCsrf) {
        $headers["x-sabertms-csrf"] = "tasks.v1"
    }
    if ($WithIdempotency) {
        if ([string]::IsNullOrWhiteSpace($IdempotencyKey)) {
            $IdempotencyKey = "tasks-negative-$([guid]::NewGuid())"
        }
        $headers["idempotency-key"] = $IdempotencyKey
    }
    $headers
}

function Get-StableErrorCode {
    param([string]$Content)
    if ($Content -match '"code"\s*:\s*"([^"]+)"') {
        return $Matches[1]
    }
    if ($Content -match '"error"\s*:\s*"([^"]+)"') {
        return $Matches[1]
    }
    return ""
}

function Invoke-TaskNegativeCheck {
    param(
        [string]$Id,
        [string]$Method,
        [string]$Url,
        [string]$RouteTemplate,
        [int[]]$ExpectedStatus,
        [string[]]$ExpectedErrorCode = @(),
        [hashtable]$Headers = @{},
        [string]$Body = $null,
        [bool]$Skip = $false,
        [string]$SkipReason = "",
        [string]$ExpectedResult = "",
        [string[]]$ForbiddenText = @()
    )

    if ($Skip) {
        return [ordered]@{
            id = $Id
            method = $Method
            route = $RouteTemplate
            url = $Url
            skipped = $true
            skip_reason = $SkipReason
            expected_status = ($ExpectedStatus -join ",")
            actual_status = 0
            expected_error_code = ($ExpectedErrorCode -join ",")
            stable_error_code = ""
            correlation_id = ""
            redaction_assertions = $ForbiddenText
            no_accidental_500 = $true
            expected_result = $ExpectedResult
            actual_result = "Skipped"
            pass_fail = "blocked"
            release_blocker = $true
        }
    }

    $actualStatus = 0
    $content = ""
    $correlationId = ""
    try {
        $request = @{
            Uri = $Url
            Method = $Method
            Headers = $Headers
            UseBasicParsing = $true
            TimeoutSec = 30
        }
        if ($null -ne $Body) {
            $request.Body = $Body
            $request.ContentType = "application/json"
        }
        $response = Invoke-WebRequest @request
        $actualStatus = [int]$response.StatusCode
        $content = [string]$response.Content
        $correlationId = [string]$response.Headers["x-correlation-id"]
    } catch {
        if ($_.Exception.Response) {
            $actualStatus = [int]$_.Exception.Response.StatusCode
            try {
                $reader = [System.IO.StreamReader]::new($_.Exception.Response.GetResponseStream())
                $content = $reader.ReadToEnd()
            } catch {
                $content = $_.Exception.Message
            }
        } else {
            $content = $_.Exception.Message
        }
    }

    $stableErrorCode = Get-StableErrorCode -Content $content
    $statusOk = $ExpectedStatus -contains $actualStatus
    $codeOk = $true
    if ($ExpectedErrorCode.Count -gt 0) {
        $codeOk = $ExpectedErrorCode -contains $stableErrorCode
    }
    $redactionOk = $true
    foreach ($forbidden in $ForbiddenText) {
        if (![string]::IsNullOrWhiteSpace($forbidden) -and $content.Contains($forbidden)) {
            $redactionOk = $false
        }
    }
    $no500 = $actualStatus -lt 500
    $pass = $statusOk -and $codeOk -and $redactionOk -and $no500

    [ordered]@{
        id = $Id
        method = $Method
        route = $RouteTemplate
        url = $Url
        skipped = $false
        expected_status = ($ExpectedStatus -join ",")
        actual_status = $actualStatus
        expected_error_code = ($ExpectedErrorCode -join ",")
        stable_error_code = $stableErrorCode
        correlation_id = $correlationId
        redaction_assertions = $ForbiddenText
        no_accidental_500 = $no500
        expected_result = $ExpectedResult
        actual_result = if ($pass) { "failed safely" } else { $content }
        pass_fail = if ($pass) { "passed" } else { "failed" }
        release_blocker = !$pass
    }
}

$base = $BaseUrl.TrimEnd("/")
$authorizedHeaders = New-TaskHeaders -Cookie $SessionCookie
$unauthorizedHeaders = New-TaskHeaders -Cookie $UnauthorizedCookie
$readOnlyHeaders = New-TaskHeaders -Cookie $ReadOnlyCookie
$noSessionHeaders = New-TaskHeaders -Cookie "" -WithCsrf $false -WithIdempotency $false
$duplicateBulkKey = "tasks-negative-duplicate-bulk-$([guid]::NewGuid())"
$duplicateBulkHeaders = New-TaskHeaders -Cookie $SessionCookie -IdempotencyKey $duplicateBulkKey

if ([string]::IsNullOrWhiteSpace($DuplicateBulkBody)) {
    $DuplicateBulkBody = '{"action":"complete","task_ids":["' + $TaskId + '"]}'
}

$checks = @(
    Invoke-TaskNegativeCheck -Id "unauthorized-access" -Method "GET" -Url "$base/api/tasks" -RouteTemplate "/api/tasks" -ExpectedStatus @(401,403) -ExpectedErrorCode @("authentication_required","forbidden","task_permission_denied") -Headers $noSessionHeaders -ExpectedResult "Unauthenticated list access fails with an expected error envelope." -ForbiddenText @("stack trace","database_url","bearer ")
    Invoke-TaskNegativeCheck -Id "cross-company-access" -Method "GET" -Url "$base/api/tasks/$CrossCompanyTaskId" -RouteTemplate "/api/tasks/{task_id}" -ExpectedStatus @(403,404) -ExpectedErrorCode @("forbidden","not_found","task_permission_denied") -Headers $authorizedHeaders -Skip ([string]::IsNullOrWhiteSpace($CrossCompanyTaskId)) -SkipReason "CrossCompanyTaskId required" -ExpectedResult "Cross-company task detail fails tenant-safely." -ForbiddenText @("cross_company_title","private_note","raw_provider_payload")
    Invoke-TaskNegativeCheck -Id "stale-update-conflict" -Method "PATCH" -Url "$base/api/tasks/$TaskId" -RouteTemplate "/api/tasks/{task_id}" -ExpectedStatus @(409,412,422) -ExpectedErrorCode @("stale_task_update_conflict","task_validation_failed","invalid_expected_updated_at") -Headers $authorizedHeaders -Body $StaleMutationBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($TaskId) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "ExecuteUnsafeMutations, TaskId, and StaleMutationBody required" -ExpectedResult "Stale update fails with correlation-safe conflict metadata."
    Invoke-TaskNegativeCheck -Id "invalid-transition" -Method "PATCH" -Url "$base/api/tasks/$TaskId" -RouteTemplate "/api/tasks/{task_id}" -ExpectedStatus @(400,409,422) -ExpectedErrorCode @("invalid_task_status","task_validation_failed","invalid_task_transition") -Headers $authorizedHeaders -Body $InvalidTransitionBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($TaskId)) -SkipReason "ExecuteUnsafeMutations and TaskId required" -ExpectedResult "Invalid transitions fail without changing task status."
    Invoke-TaskNegativeCheck -Id "duplicate-bulk-submit" -Method "POST" -Url "$base/api/tasks/bulk/review" -RouteTemplate "/api/tasks/bulk/review" -ExpectedStatus @(200,201,202,400,409,422) -ExpectedErrorCode @() -Headers $duplicateBulkHeaders -Body $DuplicateBulkBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($TaskId)) -SkipReason "ExecuteUnsafeMutations and TaskId required" -ExpectedResult "Duplicate bulk submit is idempotent, rejected, or previewed without accidental 500."
    Invoke-TaskNegativeCheck -Id "missing-source-record" -Method "POST" -Url "$base/api/tasks" -RouteTemplate "/api/tasks" -ExpectedStatus @(400,404,409,422) -ExpectedErrorCode @("task_source_record_not_found","not_found","task_validation_failed","invalid_task_source_record") -Headers $authorizedHeaders -Body ('{"entity_type":"load","entity_id":"' + $MissingSourceRecordId + '","title":"Missing source negative test","task_type":"follow_up"}') -Skip (!$ExecuteUnsafeMutations) -SkipReason "ExecuteUnsafeMutations required" -ExpectedResult "Missing source record fails without creating a dangling task."
    Invoke-TaskNegativeCheck -Id "invalid-source-link" -Method "POST" -Url "$base/api/tasks" -RouteTemplate "/api/tasks" -ExpectedStatus @(400,404,422) -ExpectedErrorCode @("invalid_task_source_record","task_validation_failed","invalid_entity_id","task_source_link_invalid") -Headers $authorizedHeaders -Body ('{"entity_type":"load","entity_id":"' + $InvalidSourceLinkId + '","title":"Invalid source link negative test","task_type":"follow_up"}') -Skip (!$ExecuteUnsafeMutations) -SkipReason "ExecuteUnsafeMutations required" -ExpectedResult "Invalid source link fails validation before persistence."
    Invoke-TaskNegativeCheck -Id "restricted-export" -Method "GET" -Url "$base/api/dashboard/export?section=tasks" -RouteTemplate "/api/dashboard/export?section=tasks" -ExpectedStatus @(200,403) -ExpectedErrorCode @() -Headers $readOnlyHeaders -Skip ([string]::IsNullOrWhiteSpace($ReadOnlyCookie)) -SkipReason "ReadOnlyCookie required" -ExpectedResult "Restricted export denies or redacts unsafe fields." -ForbiddenText @("raw_provider_payload","private_note","internal_note","margin","token","password","secret","cross_company")
    Invoke-TaskNegativeCheck -Id "blocked-completion" -Method "PATCH" -Url "$base/api/tasks/$TaskId" -RouteTemplate "/api/tasks/{task_id}" -ExpectedStatus @(400,409,422) -ExpectedErrorCode @("task_completion_blocked","task_required_checklist_incomplete","task_validation_failed","stale_task_update_conflict") -Headers $authorizedHeaders -Body $BlockedCompletionBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($TaskId)) -SkipReason "ExecuteUnsafeMutations and TaskId required" -ExpectedResult "Blocked completion fails with stable error envelope."
    Invoke-TaskNegativeCheck -Id "comment-permission-denial" -Method "POST" -Url "$base/api/tasks/$TaskId/comments" -RouteTemplate "/api/tasks/{task_id}/comments" -ExpectedStatus @(401,403) -ExpectedErrorCode @("authentication_required","forbidden","task_permission_denied") -Headers $unauthorizedHeaders -Body '{"body":"negative test comment"}' -Skip ([string]::IsNullOrWhiteSpace($TaskId) -or [string]::IsNullOrWhiteSpace($UnauthorizedCookie)) -SkipReason "TaskId and UnauthorizedCookie required" -ExpectedResult "Comment creation is denied without permission."
    Invoke-TaskNegativeCheck -Id "activity-cross-company-safe" -Method "GET" -Url "$base/api/tasks/$CrossCompanyTaskId/activity" -RouteTemplate "/api/tasks/{task_id}/activity" -ExpectedStatus @(403,404) -ExpectedErrorCode @("forbidden","not_found","task_permission_denied") -Headers $authorizedHeaders -Skip ([string]::IsNullOrWhiteSpace($CrossCompanyTaskId)) -SkipReason "CrossCompanyTaskId required" -ExpectedResult "Cross-company activity access fails without leakage." -ForbiddenText @("private_note","raw_provider_payload","cross_company")
    Invoke-TaskNegativeCheck -Id "escalation-permission-denial" -Method "POST" -Url "$base/api/tasks/$TaskId/escalations" -RouteTemplate "/api/tasks/{task_id}/escalations" -ExpectedStatus @(401,403) -ExpectedErrorCode @("authentication_required","forbidden","task_permission_denied") -Headers $unauthorizedHeaders -Body '{"condition_key":"negative_test"}' -Skip ([string]::IsNullOrWhiteSpace($TaskId) -or [string]::IsNullOrWhiteSpace($UnauthorizedCookie)) -SkipReason "TaskId and UnauthorizedCookie required" -ExpectedResult "Escalation is denied without permission."
    Invoke-TaskNegativeCheck -Id "dashboard-bulk-denial" -Method "POST" -Url "$base/api/dashboard/bulk" -RouteTemplate "/api/dashboard/bulk" -ExpectedStatus @(401,403,409,422) -ExpectedErrorCode @() -Headers $unauthorizedHeaders -Body $DuplicateBulkBody -Skip ([string]::IsNullOrWhiteSpace($UnauthorizedCookie)) -SkipReason "UnauthorizedCookie required" -ExpectedResult "Dashboard task bulk mutation is denied or duplicate-safe without accidental 500."
)

$hasBlocker = ($checks | Where-Object { $_.release_blocker }).Count -gt 0
$evidence = [TasksNegativeTestEvidence]::new()
$evidence.RunId = [guid]::NewGuid().ToString()
$evidence.BaseUrl = $BaseUrl
$evidence.Company = $Company
$evidence.Role = $Role
$evidence.GeneratedAt = (Get-Date).ToUniversalTime().ToString("o")
$evidence.Checks = $checks
$evidence.ReleaseDecision = if ($hasBlocker) { "blocked" } else { "passed" }

$output = [ordered]@{
    evidence_type = "TasksNegativeTestEvidence"
    generated_at = $evidence.GeneratedAt
    evidence = $evidence
}

$output | ConvertTo-Json -Depth 8 | Set-Content -Path $EvidencePath

Write-Output "Tasks negative tests: $base"
Write-Output "TasksNegativeTestEvidence: $EvidencePath"
Write-Output "Release decision: $($evidence.ReleaseDecision)"
foreach ($check in $checks) {
    Write-Output "$($check.pass_fail) $($check.id) expected_status=$($check.expected_status) actual_status=$($check.actual_status) code=$($check.stable_error_code)"
}

if ($hasBlocker) {
    Write-Output "Task negative tests failed or are blocked. Evidence written to $EvidencePath"
    if ($BlockOnFailure) {
        throw "Task negative tests failed or are blocked"
    }
} else {
    Write-Output "Tasks negative tests passed"
}
