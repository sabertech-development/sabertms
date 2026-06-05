param(
    [switch]$AllowNonAdminHealth403
)

$ErrorActionPreference = 'Stop'

# Do not store smoke credentials, cookies, bearer tokens, screenshots, or provider payloads in repo.
# Required environment:
# PUBLIC_BASE_URL, SMOKE_EMAIL, SMOKE_PASSWORD
# Optional environment:
# SMOKE_COMPANY, SMOKE_EXPECT_DEMO

$RequiredEnv = @('PUBLIC_BASE_URL', 'SMOKE_EMAIL', 'SMOKE_PASSWORD')
$MissingEnv = @()
foreach ($Name in $RequiredEnv) {
    if ([string]::IsNullOrWhiteSpace([Environment]::GetEnvironmentVariable($Name))) {
        $MissingEnv += $Name
    }
}

if ($MissingEnv.Count -gt 0) {
    throw "Missing required smoke environment variables: $($MissingEnv -join ', ')"
}

$BaseUrl = [Environment]::GetEnvironmentVariable('PUBLIC_BASE_URL').TrimEnd('/')
$SmokeEmail = [Environment]::GetEnvironmentVariable('SMOKE_EMAIL')
$SmokePassword = [Environment]::GetEnvironmentVariable('SMOKE_PASSWORD')
$SmokeCompany = [Environment]::GetEnvironmentVariable('SMOKE_COMPANY')
$SmokeExpectDemo = [Environment]::GetEnvironmentVariable('SMOKE_EXPECT_DEMO')
$Session = New-Object Microsoft.PowerShell.Commands.WebRequestSession
$Results = New-Object System.Collections.Generic.List[object]

function Join-SmokeUrl {
    param([Parameter(Mandatory = $true)][string]$Path)

    if ($Path.StartsWith('/')) {
        return "$BaseUrl$Path"
    }

    return "$BaseUrl/$Path"
}

function Assert-SmokeBodySafe {
    param(
        [string]$Name,
        [string]$Body
    )

    $Forbidden = @(
        'postgres://',
        'password=',
        'authorization:',
        'bearer ',
        'stack backtrace',
        'sqlx::',
        'database_url',
        'private key'
    )

    foreach ($Fragment in $Forbidden) {
        if ($Body.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
            throw "$Name returned restricted diagnostic text: $Fragment"
        }
    }
}

function Invoke-SmokeRequest {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string]$Method,
        [Parameter(Mandatory = $true)][string]$Path,
        [int[]]$ExpectedStatus = @(200),
        [object]$Body = $null
    )

    $Parameters = @{
        Uri = Join-SmokeUrl $Path
        Method = $Method
        WebSession = $Session
        UseBasicParsing = $true
        MaximumRedirection = 0
        ErrorAction = 'Stop'
    }

    if ($null -ne $Body) {
        $Parameters.ContentType = 'application/json'
        $Parameters.Body = ($Body | ConvertTo-Json -Depth 8)
    }

    try {
        $Response = Invoke-WebRequest @Parameters
        $Status = [int]$Response.StatusCode
        $Content = [string]$Response.Content
    } catch {
        $HttpResponse = $_.Exception.Response
        if ($null -eq $HttpResponse) {
            throw "$Name failed without an HTTP response"
        }
        $Status = [int]$HttpResponse.StatusCode
        $Content = ''
        try {
            $Reader = New-Object System.IO.StreamReader($HttpResponse.GetResponseStream())
            $Content = $Reader.ReadToEnd()
        } catch {
            $Content = ''
        }
    }

    if ($ExpectedStatus -notcontains $Status) {
        throw "$Name returned HTTP $Status, expected $($ExpectedStatus -join '/')"
    }

    Assert-SmokeBodySafe -Name $Name -Body $Content
    $Results.Add([pscustomobject]@{
        Name = $Name
        Method = $Method
        Path = $Path
        Status = $Status
    }) | Out-Null

    return @{
        Status = $Status
        Content = $Content
    }
}

function Convert-SmokeJson {
    param(
        [string]$Name,
        [string]$Content
    )

    try {
        return $Content | ConvertFrom-Json
    } catch {
        throw "$Name did not return valid JSON"
    }
}

Invoke-SmokeRequest -Name 'GET /api/health' -Method 'GET' -Path '/api/health' | Out-Null
Invoke-SmokeRequest -Name 'GET /' -Method 'GET' -Path '/' | Out-Null
Invoke-SmokeRequest -Name 'GET /login' -Method 'GET' -Path '/login' | Out-Null

Invoke-SmokeRequest `
    -Name 'POST /api/auth/login' `
    -Method 'POST' `
    -Path '/api/auth/login' `
    -Body @{ email = $SmokeEmail; password = $SmokePassword } | Out-Null

$SessionResponse = Invoke-SmokeRequest `
    -Name 'GET /api/auth/session' `
    -Method 'GET' `
    -Path '/api/auth/session'
$SessionJson = Convert-SmokeJson -Name 'GET /api/auth/session' -Content $SessionResponse.Content

if ($true -ne $SessionJson.authenticated) {
    throw 'Smoke login did not produce an authenticated session.'
}

if (-not [string]::IsNullOrWhiteSpace($SmokeCompany)) {
    $ActualCompany = [string]$SessionJson.user.company_name
    if ($ActualCompany -ne $SmokeCompany) {
        throw "Smoke account company mismatch. Expected '$SmokeCompany', got '$ActualCompany'."
    }
}

$IsDemoAccount = $SmokeEmail.Trim().ToLowerInvariant() -eq 'info@xyzxpressltd.com'
$DemoExpected = $SmokeExpectDemo -and $SmokeExpectDemo.Trim().ToLowerInvariant() -eq 'true'
if ($IsDemoAccount -ne $DemoExpected) {
    throw 'SMOKE_EXPECT_DEMO must be true only for info@xyzxpressltd.com and false or empty for normal accounts.'
}

$HealthExpected = if ($AllowNonAdminHealth403) { @(200, 403) } else { @(200) }
Invoke-SmokeRequest -Name 'GET /api/dashboard/health' -Method 'GET' -Path '/api/dashboard/health' -ExpectedStatus $HealthExpected | Out-Null
Invoke-SmokeRequest -Name 'GET /api/operations/command-center' -Method 'GET' -Path '/api/operations/command-center?limit=75' | Out-Null
Invoke-SmokeRequest -Name 'GET /api/operations/preferences' -Method 'GET' -Path '/api/operations/preferences' | Out-Null
Invoke-SmokeRequest -Name 'GET /api/operations/observability' -Method 'GET' -Path '/api/operations/observability' -ExpectedStatus @(200, 403) | Out-Null
Invoke-SmokeRequest -Name 'GET /api/operations/activity' -Method 'GET' -Path '/api/operations/activity?limit=10' -ExpectedStatus @(200, 403) | Out-Null
Invoke-SmokeRequest -Name 'GET /api/operations/audit' -Method 'GET' -Path '/api/operations/audit?limit=10' -ExpectedStatus @(200, 403) | Out-Null

$BrowserRoutes = @(
    '/operations',
    '/dashboard',
    '/loads',
    '/tasks',
    '/tracking',
    '/edi',
    '/documents',
    '/load-boards',
    '/customers',
    '/shippers',
    '/assets',
    '/carriers',
    '/locations',
    '/document-templates'
)

foreach ($Route in $BrowserRoutes) {
    $RouteResponse = Invoke-SmokeRequest -Name "GET $Route" -Method 'GET' -Path $Route
    if ([string]::IsNullOrWhiteSpace($RouteResponse.Content)) {
        throw "$Route returned a blank browser shell."
    }
}

$Results |
    Select-Object Name, Method, Path, Status |
    Format-Table -AutoSize

Write-Output 'Operations authenticated post-deploy smoke passed.'
