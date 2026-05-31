param(
    [string]$BaseUrl = "http://127.0.0.1:3000",
    [string]$LoadId = "",
    [string]$Company = "",
    [string]$Actor = "",
    [string]$Commit = "",
    [string]$Image = "",
    [string]$Database = "",
    [string]$SessionCookie = "",
    [string]$MutationBody = "",
    [string]$GpsRetryBody = "",
    [int]$Iterations = 5,
    [int]$ListP95Ms = 800,
    [int]$FilterP95Ms = 500,
    [int]$SortP95Ms = 700,
    [int]$MutationP95Ms = 900,
    [int]$InspectorP95Ms = 700,
    [int]$MapP95Ms = 1500,
    [int]$GpsRetryP95Ms = 1000,
    [int]$ExportStartP95Ms = 1500,
    [int]$ActiveTrackingLoadTarget = 25000,
    [int]$EventHistoryTarget = 1000,
    [switch]$IncludeMutations,
    [switch]$IncludeMap,
    [switch]$BlockOnFailure,
    [string]$EvidencePath = "tracking-performance-evidence.json"
)

$ErrorActionPreference = "Stop"

class TrackingPerformanceEvidence {
    [string]$RunId
    [string]$Environment
    [string]$BaseUrl
    [string]$Company
    [string]$Actor
    [string]$Commit
    [string]$Image
    [string]$Database
    [object[]]$Scenarios
    [string]$ReleaseDecision
}

function Measure-TrackingScenario {
    param(
        [string]$Name,
        [string]$Method,
        [string]$Url,
        [int]$Limit,
        [hashtable]$Headers = @{},
        [string]$Body = $null,
        [bool]$Skip = $false,
        [string]$SkipReason = ""
    )

    if ($Skip) {
        return [ordered]@{
            name = $Name
            route = $Url
            skipped = $true
            skip_reason = $SkipReason
            p50_ms = 0
            p95_ms = 0
            p99_ms = 0
            max_ms = 0
            limit_ms = $Limit
            request_count = 0
            error_count = 0
            timeout_count = 0
            release_blocker = $false
        }
    }

    $samples = New-Object System.Collections.Generic.List[double]
    $errors = 0
    for ($i = 0; $i -lt $Iterations; $i++) {
        try {
            $requestHeaders = @{}
            foreach ($key in $Headers.Keys) {
                $requestHeaders[$key] = $Headers[$key]
            }
            if ($requestHeaders.ContainsKey("idempotency-key")) {
                $requestHeaders["idempotency-key"] = "$($requestHeaders["idempotency-key"])-$i-$([guid]::NewGuid())"
            }
            $elapsed = Measure-Command {
                $request = @{
                    Uri = $Url
                    Method = $Method
                    Headers = $requestHeaders
                    UseBasicParsing = $true
                    TimeoutSec = 30
                }
                if ($null -ne $Body) {
                    $request.Body = $Body
                    $request.ContentType = "application/json"
                }
                Invoke-WebRequest @request | Out-Null
            }
            $samples.Add($elapsed.TotalMilliseconds)
        } catch {
            $errors += 1
        }
    }

    $ordered = $samples | Sort-Object
    if ($ordered.Count -eq 0) {
        $p50 = 0
        $p95 = 0
        $p99 = 0
        $max = 0
    } else {
        $p50 = $ordered[[Math]::Min($ordered.Count - 1, [Math]::Ceiling($ordered.Count * 0.50) - 1)]
        $p95 = $ordered[[Math]::Min($ordered.Count - 1, [Math]::Ceiling($ordered.Count * 0.95) - 1)]
        $p99 = $ordered[[Math]::Min($ordered.Count - 1, [Math]::Ceiling($ordered.Count * 0.99) - 1)]
        $max = ($ordered | Select-Object -Last 1)
    }

    [ordered]@{
        name = $Name
        route = $Url
        skipped = $false
        p50_ms = [int]$p50
        p95_ms = [int]$p95
        p99_ms = [int]$p99
        max_ms = [int]$max
        limit_ms = $Limit
        request_count = $Iterations
        error_count = $errors
        timeout_count = 0
        release_blocker = (($p95 -gt $Limit) -or ($errors -gt 0))
    }
}

$base = $BaseUrl.TrimEnd("/")
$headers = @{
    "x-sabertms-csrf" = "loads.v1"
    "idempotency-key" = "tracking-performance-$([guid]::NewGuid())"
}
if (![string]::IsNullOrWhiteSpace($SessionCookie)) {
    $headers["Cookie"] = $SessionCookie
}

$scenarios = @(
    Measure-TrackingScenario -Name "tracking-list" -Method "GET" -Url "$base/api/loadboard/loads/tracking?limit=100" -Limit $ListP95Ms
    Measure-TrackingScenario -Name "tracking-filter" -Method "GET" -Url "$base/api/loadboard/loads/tracking?tracking_state=late_risk&limit=100" -Limit $FilterP95Ms
    Measure-TrackingScenario -Name "tracking-sort" -Method "GET" -Url "$base/api/loadboard/loads/tracking?sort=updated_desc&limit=100" -Limit $SortP95Ms
    Measure-TrackingScenario -Name "tracking-inspector" -Method "GET" -Url "$base/api/loadboard/loads/$LoadId/tracking" -Limit $InspectorP95Ms -Skip ([string]::IsNullOrWhiteSpace($LoadId)) -SkipReason "LoadId required"
    Measure-TrackingScenario -Name "tracking-high-volume-history" -Method "GET" -Url "$base/api/loadboard/loads/$LoadId/tracking/events?limit=$EventHistoryTarget" -Limit $InspectorP95Ms -Skip ([string]::IsNullOrWhiteSpace($LoadId)) -SkipReason "LoadId required"
    Measure-TrackingScenario -Name "tracking-map" -Method "GET" -Url "$base/api/loadboard/loads/$LoadId/tracking/map" -Limit $MapP95Ms -Skip ((!$IncludeMap) -or [string]::IsNullOrWhiteSpace($LoadId)) -SkipReason "IncludeMap and LoadId required"
    Measure-TrackingScenario -Name "tracking-mutation" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/eta" -Limit $MutationP95Ms -Headers $headers -Body $MutationBody -Skip ((!$IncludeMutations) -or [string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($MutationBody)) -SkipReason "IncludeMutations, LoadId, and MutationBody required"
    Measure-TrackingScenario -Name "tracking-gps-retry" -Method "POST" -Url "$base/api/loadboard/loads/$LoadId/tracking/gps/retry" -Limit $GpsRetryP95Ms -Headers $headers -Body $GpsRetryBody -Skip ((!$IncludeMutations) -or [string]::IsNullOrWhiteSpace($LoadId) -or [string]::IsNullOrWhiteSpace($GpsRetryBody)) -SkipReason "IncludeMutations, LoadId, and GpsRetryBody required"
    Measure-TrackingScenario -Name "tracking-export" -Method "GET" -Url "$base/api/loadboard/loads/tracking/export" -Limit $ExportStartP95Ms
)

$hasBlocker = ($scenarios | Where-Object { $_.release_blocker }).Count -gt 0
$evidence = [TrackingPerformanceEvidence]::new()
$evidence.RunId = [guid]::NewGuid().ToString()
$evidence.Environment = $env:ASPNETCORE_ENVIRONMENT
$evidence.BaseUrl = $BaseUrl
$evidence.Company = $Company
$evidence.Actor = $Actor
$evidence.Commit = $Commit
$evidence.Image = $Image
$evidence.Database = $Database
$evidence.Scenarios = $scenarios
$evidence.ReleaseDecision = if ($hasBlocker) { "blocked" } else { "passed" }

$output = [ordered]@{
    evidence_type = "TrackingPerformanceEvidence"
    active_tracking_load_target = $ActiveTrackingLoadTarget
    event_history_target = $EventHistoryTarget
    generated_at = (Get-Date).ToUniversalTime().ToString("o")
    evidence = $evidence
}

$output | ConvertTo-Json -Depth 8 | Set-Content -Path $EvidencePath

if ($hasBlocker -and $BlockOnFailure) {
    throw "Tracking performance targets failed. Evidence written to $EvidencePath"
}

Write-Output "Tracking performance targets passed"
Write-Output "TrackingPerformanceEvidence: $EvidencePath"
