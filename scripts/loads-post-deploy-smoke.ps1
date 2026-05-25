param(
    [string]$BaseUrl = $env:SABER_TMS_URL,
    [string]$SessionCookie = $env:SABER_TMS_COOKIE,
    [string]$LoadId = $env:SABER_TMS_SMOKE_LOAD_ID,
    [string]$Csrf = $(if ($env:SABER_TMS_CSRF) { $env:SABER_TMS_CSRF } else { "loads.v1" })
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($BaseUrl)) {
    throw "SABER_TMS_URL is required"
}

$BaseUrl = $BaseUrl.TrimEnd("/")
$authHeaders = @{}
$writeHeaders = @{ "x-sabertms-csrf" = $Csrf }

if (-not [string]::IsNullOrWhiteSpace($SessionCookie)) {
    $authHeaders["Cookie"] = $SessionCookie
    $writeHeaders["Cookie"] = $SessionCookie
}

function Invoke-SmokeRequest {
    param(
        [string]$Name,
        [string]$Method = "GET",
        [string]$Path,
        [hashtable]$Headers = @{},
        [string]$Body = $null,
        [int[]]$ExpectedStatus
    )

    $uri = "$BaseUrl$Path"
    $parameters = @{
        Method = $Method
        Uri = $uri
        Headers = $Headers
    }

    if ($null -ne $Body) {
        $parameters["Body"] = $Body
        $parameters["ContentType"] = "application/json"
    }

    try {
        $response = Invoke-WebRequest @parameters
        $status = [int]$response.StatusCode
    } catch {
        if ($_.Exception.Response -eq $null) {
            throw
        }
        $response = $_.Exception.Response
        $status = [int]$response.StatusCode
    }

    if ($ExpectedStatus -notcontains $status) {
        throw "$Name failed with HTTP $status from $uri"
    }

    $bytes = 0
    if ($response.PSObject.Properties.Name -contains "RawContentLength") {
        $bytes = $response.RawContentLength
    } elseif ($response.PSObject.Properties.Name -contains "ContentLength") {
        $bytes = $response.ContentLength
    }

    [pscustomobject]@{
        Name = $Name
        Status = $status
        Route = $Path
        Bytes = $bytes
    }
}

$results = @()
$results += Invoke-SmokeRequest -Name "Root page" -Path "/" -ExpectedStatus @(200, 302)
$results += Invoke-SmokeRequest -Name "Login page" -Path "/login" -ExpectedStatus @(200, 302)
$results += Invoke-SmokeRequest -Name "Loads page" -Path "/loads" -Headers $authHeaders -ExpectedStatus @(200, 302)
$results += Invoke-SmokeRequest -Name "Unauthenticated loads list" -Path "/api/loadboard/loads?limit=1" -ExpectedStatus @(401, 302)
$results += Invoke-SmokeRequest -Name "Authenticated session" -Path "/api/auth/session" -Headers $authHeaders -ExpectedStatus @(200)
$results += Invoke-SmokeRequest -Name "Loads list" -Path "/api/loadboard/loads?limit=25" -Headers $authHeaders -ExpectedStatus @(200)
$results += Invoke-SmokeRequest -Name "Loads filters" -Path "/api/loadboard/loads?limit=25&status=covered" -Headers $authHeaders -ExpectedStatus @(200)
$results += Invoke-SmokeRequest -Name "Loads export route" -Path "/api/loadboard/loads/export" -Headers $authHeaders -ExpectedStatus @(200, 403)
$results += Invoke-SmokeRequest -Name "Create route unauthenticated" -Method "POST" -Path "/api/loadboard/loads" -Body "{}" -ExpectedStatus @(401, 302)

if (-not [string]::IsNullOrWhiteSpace($LoadId)) {
    $results += Invoke-SmokeRequest -Name "Load detail" -Path "/api/loadboard/loads/$LoadId" -Headers $authHeaders -ExpectedStatus @(200, 404)
    $results += Invoke-SmokeRequest -Name "Inspector hydration route" -Path "/loads?selected_id=$LoadId&inspector=open" -Headers $authHeaders -ExpectedStatus @(200, 302)
    $results += Invoke-SmokeRequest -Name "Status update route unauthenticated" -Method "PATCH" -Path "/api/loadboard/loads/$LoadId/status" -Body "{}" -ExpectedStatus @(401, 302)
    $results += Invoke-SmokeRequest -Name "STLoads push route" -Method "POST" -Path "/api/loadboard/stloads/push?load_id=$LoadId" -Headers $writeHeaders -ExpectedStatus @(200, 202, 400, 403, 409, 422, 503)
}

$results | Format-Table -AutoSize
