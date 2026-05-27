param(
    [string]$BaseUrl = $env:SABER_TMS_URL,
    [string]$Cookie = $env:SABER_TMS_COOKIE
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($BaseUrl)) {
    throw "SABER_TMS_URL is required"
}

$BaseUrl = $BaseUrl.TrimEnd("/")
$headers = @{}
if (-not [string]::IsNullOrWhiteSpace($Cookie)) {
    $headers["Cookie"] = $Cookie
}

function Assert-Status {
    param(
        [string]$Name,
        [string]$Path,
        [int[]]$AllowedStatus = @(200, 401, 403)
    )

    $uri = "$BaseUrl$Path"
    try {
        $response = Invoke-WebRequest -Uri $uri -Headers $headers -UseBasicParsing -TimeoutSec 30
        $status = [int]$response.StatusCode
    } catch {
        if ($_.Exception.Response -eq $null) {
            throw "$Name failed without HTTP status: $($_.Exception.Message)"
        }
        $status = [int]$_.Exception.Response.StatusCode
    }

    if ($AllowedStatus -notcontains $status) {
        throw "$Name returned HTTP $status"
    }

    Write-Host "$Name HTTP $status"
}

Write-Host "Load Boards post-deploy smoke checks"
Write-Host "No mutation route is called by this script."

Assert-Status -Name "Load Boards page load" -Path "/load-boards" -AllowedStatus @(200, 302, 401, 403)
Assert-Status -Name "health route" -Path "/api/loadboard/stloads/health"
Assert-Status -Name "handoffs route" -Path "/api/loadboard/stloads/handoffs?limit=25"
Assert-Status -Name "sync errors route" -Path "/api/loadboard/stloads/errors?limit=25"
Assert-Status -Name "webhook events route" -Path "/api/loadboard/stloads/events?limit=25"
Assert-Status -Name "safe read-only filtered query" -Path "/api/loadboard/loads?archive_scope=all&limit=10&stloads_state=posted"

Write-Host "Load Boards post-deploy smoke checks completed"
