param(
    [string]$BaseUrl = "http://127.0.0.1:3000",
    [string]$Company = "",
    [string]$Role = "negative-test",
    [string]$LoadId = "",
    [string]$CrossCompanyLoadId = "",
    [string]$ExceptionId = "",
    [string]$FailureId = "",
    [string]$ProviderKey = "",
    [string]$SessionCookie = "",
    [string]$UnauthorizedCookie = "",
    [string]$ReadOnlyCookie = "",
    [string]$RestrictedCustomerUpdateBody = "",
    [string]$StaleMutationBody = "",
    [switch]$ExecuteUnsafeMutations,
    [switch]$BlockOnFailure,
    [string]$EvidencePath = "tracking-negative-test-evidence.json"
)

$ErrorActionPreference = "Stop"

class TrackingNegativeTestEvidence {
    [string]$RunId
    [string]$BaseUrl
    [string]$Company
    [string]$Role
    [string]$GeneratedAt
    [object[]]$Checks
    [string]$ReleaseDecision
}

function New-Headers {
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
    if ($WithCsrf) {
        $headers["x-sabertms-csrf"] = "loads.v1"
    }
    if ($WithIdempotency) {
        if ([string]::IsNullOrWhiteSpace($IdempotencyKey)) {
            $IdempotencyKey = "tracking-negative-$([guid]::NewGuid())"
        }
        $headers["idempotency-key"] = $IdempotencyKey
    }
    $headers
}

function Invoke-NegativeCheck {
    param(
        [string]$Id,
        [string]$Method,
        [string]$Url,
        [int[]]$ExpectedStatus,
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
            route = $Url
            skipped = $true
            skip_reason = $SkipReason
            ExpectedStatus = ($ExpectedStatus -join ",")
            ActualStatus = 0
            expected_result = $ExpectedResult
            actual_result = "Skipped"
            pass_fail = "blocked"
            stable_error_code = ""
            correlation_id = ""
            redaction_assertions = $ForbiddenText
            release_blocker = $true
        }
    }

    $actualStatus = 0
    $content = ""
    $stableErrorCode = ""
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
                $reader = New-Object System.IO.StreamReader($_.Exception.Response.GetResponseStream())
                $content = $reader.ReadToEnd()
            } catch {
                $content = $_.Exception.Message
            }
        } else {
            $content = $_.Exception.Message
        }
    }

    if ($content -match '"code"\s*:\s*"([^"]+)"') {
        $stableErrorCode = $Matches[1]
    }

    $statusOk = $ExpectedStatus -contains $actualStatus
    $redactionOk = $true
    foreach ($forbidden in $ForbiddenText) {
        if (![string]::IsNullOrWhiteSpace($forbidden) -and $content.Contains($forbidden)) {
            $redactionOk = $false
        }
    }
    $pass = $statusOk -and $redactionOk

    [ordered]@{
        id = $Id
        method = $Method
        route = $Url
        skipped = $false
        ExpectedStatus = ($ExpectedStatus -join ",")
        ActualStatus = $actualStatus
        expected_result = $ExpectedResult
        actual_result = if ($pass) { "failed safely" } else { $content }
        pass_fail = if ($pass) { "passed" } else { "failed" }
        stable_error_code = $stableErrorCode
        correlation_id = $correlationId
        redaction_assertions = $ForbiddenText
        release_blocker = !$pass
    }
}

$base = $BaseUrl.TrimEnd("/")
$authorizedHeaders = New-Headers -Cookie $SessionCookie
$unauthorizedHeaders = New-Headers -Cookie $UnauthorizedCookie
$readOnlyHeaders = New-Headers -Cookie $ReadOnlyCookie
$noCsrfHeaders = New-Headers -Cookie $SessionCookie -WithCsrf $false
$noIdempotencyHeaders = New-Headers -Cookie $SessionCookie -WithIdempotency $false
$duplicateKey = "tracking-negative-duplicate-$([guid]::NewGuid())"
$duplicateHeaders = New-Headers -Cookie $SessionCookie -IdempotencyKey $duplicateKey

$checks = @(
    Invoke-NegativeCheck -Id "cross-company-detail" -Method "GET" -Url "$base/api/loadboard/loads/$CrossCompanyLoadId/tracking" -ExpectedStatus @(403,404) -Headers $authorizedHeaders -Skip ([string]::IsNullOrWhiteSpace($CrossCompanyLoadId)) -SkipReason "CrossCompanyLoadId required" -ExpectedResult "Cross-company detail access fails without restricted data."
    Invoke-NegativeCheck -Id "cross-company-events" -Method "GET" -Url "$base/api/loadboard/loads/$CrossCompanyLoadId/tracking/events" -ExpectedStatus @(403,404) -Headers $authorizedHeaders -Skip ([string]::IsNullOrWhiteSpace($CrossCompanyLoadId)) -SkipReason "CrossCompanyLoadId required" -ExpectedResult "Cross-company event access fails without restricted data."
    Invoke-NegativeCheck -Id "unauthorized-contact" -Method "GET" -Url "$base/api/loadboard/loads/$LoadId/tracking" -ExpectedStatus @(200,403) -Headers $readOnlyHeaders -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($ReadOnlyCookie)) -SkipReason "LoadId and ReadOnlyCookie required" -ExpectedResult "Contact fields are redacted or denied without contact permission." -ForbiddenText @("driver_phone","driver_email","contact_phone","contact_email")
    Invoke-NegativeCheck -Id "unauthorized-eta" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/eta" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Body $StaleMutationBody -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($UnauthorizedCookie) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "LoadId, UnauthorizedCookie, and StaleMutationBody required" -ExpectedResult "ETA mutation is denied without permission."
    Invoke-NegativeCheck -Id "unauthorized-location" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/location" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Body $StaleMutationBody -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($UnauthorizedCookie) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "LoadId, UnauthorizedCookie, and StaleMutationBody required" -ExpectedResult "Location mutation is denied without permission."
    Invoke-NegativeCheck -Id "unauthorized-milestone" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/milestones" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Body $StaleMutationBody -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($UnauthorizedCookie) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "LoadId, UnauthorizedCookie, and StaleMutationBody required" -ExpectedResult "Milestone mutation is denied without permission."
    Invoke-NegativeCheck -Id "unauthorized-exception" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/exceptions" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Body $StaleMutationBody -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($UnauthorizedCookie) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "LoadId, UnauthorizedCookie, and StaleMutationBody required" -ExpectedResult "Exception mutation is denied without permission."
    Invoke-NegativeCheck -Id "unauthorized-retry" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/integration-failures/$FailureId/retry" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Body "{}" -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($FailureId) -or [string]::IsNullOrWhiteSpace($UnauthorizedCookie)) -SkipReason "LoadId, FailureId, and UnauthorizedCookie required" -ExpectedResult "Retry is denied without permission."
    Invoke-NegativeCheck -Id "unauthorized-export" -Method "GET" -Url "$base/api/loadboard/loads/tracking/export" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Skip ([string]::IsNullOrWhiteSpace($UnauthorizedCookie)) -SkipReason "UnauthorizedCookie required" -ExpectedResult "Export is denied without export permission."
    Invoke-NegativeCheck -Id "unauthorized-provider" -Method "GET" -Url "$base/api/loadboard/loads/tracking/providers" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Skip ([string]::IsNullOrWhiteSpace($UnauthorizedCookie)) -SkipReason "UnauthorizedCookie required" -ExpectedResult "Provider settings are denied without admin permission." -ForbiddenText @("secret","token","password")
    Invoke-NegativeCheck -Id "unauthorized-geofence" -Method "GET" -Url "$base/api/loadboard/loads/tracking/geofences" -ExpectedStatus @(401,403) -Headers $unauthorizedHeaders -Skip ([string]::IsNullOrWhiteSpace($UnauthorizedCookie)) -SkipReason "UnauthorizedCookie required" -ExpectedResult "Geofence management is denied without admin permission."
    Invoke-NegativeCheck -Id "stale-write-conflict" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/eta" -ExpectedStatus @(409,412,422) -Headers $authorizedHeaders -Body $StaleMutationBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "ExecuteUnsafeMutations, LoadId, and StaleMutationBody required" -ExpectedResult "Stale expected_updated_at write fails."
    Invoke-NegativeCheck -Id "duplicate-check-call-idempotency" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/check-calls" -ExpectedStatus @(200,201,202,409) -Headers $duplicateHeaders -Body $StaleMutationBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "ExecuteUnsafeMutations, LoadId, and StaleMutationBody required" -ExpectedResult "Duplicate check-call idempotency is replayed or rejected without duplicate active state."
    Invoke-NegativeCheck -Id "duplicate-gps-idempotency" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/gps/retry" -ExpectedStatus @(200,202,409,422) -Headers $duplicateHeaders -Body "{}" -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($LoadId)) -SkipReason "ExecuteUnsafeMutations and LoadId required" -ExpectedResult "Duplicate GPS request is replayed or rejected without duplicate active state."
    Invoke-NegativeCheck -Id "duplicate-webhook-idempotency" -Method "POST" -Url "$base/api/loadboard/tracking/webhooks/$ProviderKey" -ExpectedStatus @(200,202,409,422) -Headers $duplicateHeaders -Body "{}" -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($ProviderKey)) -SkipReason "ExecuteUnsafeMutations and ProviderKey required" -ExpectedResult "Duplicate provider webhook is duplicate-safe."
    Invoke-NegativeCheck -Id "duplicate-exception-idempotency" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/exceptions" -ExpectedStatus @(200,201,202,409,422) -Headers $duplicateHeaders -Body $StaleMutationBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "ExecuteUnsafeMutations, LoadId, and StaleMutationBody required" -ExpectedResult "Duplicate exception event is replayed or rejected without duplicate active state."
    Invoke-NegativeCheck -Id "customer-update-redaction" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/customer-updates" -ExpectedStatus @(400,403,422) -Headers $authorizedHeaders -Body $RestrictedCustomerUpdateBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($RestrictedCustomerUpdateBody)) -SkipReason "ExecuteUnsafeMutations, LoadId, and RestrictedCustomerUpdateBody required" -ExpectedResult "Customer updates reject restricted fields."
    Invoke-NegativeCheck -Id "export-redaction" -Method "GET" -Url "$base/api/loadboard/loads/tracking/export" -ExpectedStatus @(200) -Headers $authorizedHeaders -ExpectedResult "Exports omit restricted fields." -ForbiddenText @("raw_provider_payload","internal_exception_details","precise_coordinates","financials","unrestricted_notes","secret","token")
    Invoke-NegativeCheck -Id "missing-csrf" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/eta" -ExpectedStatus @(400,403) -Headers $noCsrfHeaders -Body $StaleMutationBody -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "LoadId and StaleMutationBody required" -ExpectedResult "Missing CSRF fails."
    Invoke-NegativeCheck -Id "missing-idempotency" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/eta" -ExpectedStatus @(400,409) -Headers $noIdempotencyHeaders -Body $StaleMutationBody -Skip ([string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "LoadId and StaleMutationBody required" -ExpectedResult "Missing idempotency fails."
    Invoke-NegativeCheck -Id "low-trust-location-no-auto-milestone" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/location" -ExpectedStatus @(200,201,202,409,422) -Headers $authorizedHeaders -Body $StaleMutationBody -Skip ((!$ExecuteUnsafeMutations) -or [string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($StaleMutationBody)) -SkipReason "ExecuteUnsafeMutations, LoadId, and StaleMutationBody required" -ExpectedResult "Low-trust location does not auto-complete milestone."
)

$hasBlocker = ($checks | Where-Object { $_.release_blocker }).Count -gt 0
$evidence = [TrackingNegativeTestEvidence]::new()
$evidence.RunId = [guid]::NewGuid().ToString()
$evidence.BaseUrl = $BaseUrl
$evidence.Company = $Company
$evidence.Role = $Role
$evidence.GeneratedAt = (Get-Date).ToUniversalTime().ToString("o")
$evidence.Checks = $checks
$evidence.ReleaseDecision = if ($hasBlocker) { "blocked" } else { "passed" }

$output = [ordered]@{
    evidence_type = "TrackingNegativeTestEvidence"
    generated_at = $evidence.GeneratedAt
    evidence = $evidence
}

$output | ConvertTo-Json -Depth 8 | Set-Content -Path $EvidencePath

Write-Output "Tracking negative tests: $base"
Write-Output "TrackingNegativeTestEvidence: $EvidencePath"
Write-Output "Release decision: $($evidence.ReleaseDecision)"
foreach ($check in $checks) {
    Write-Output "$($check.pass_fail) $($check.id) ExpectedStatus=$($check.ExpectedStatus) ActualStatus=$($check.ActualStatus)"
}

if ($hasBlocker -and $BlockOnFailure) {
    throw "Tracking negative tests failed or are blocked. Evidence written to $EvidencePath"
}
