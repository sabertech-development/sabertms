param(
    [switch]$Live
)

$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SmokeDocPath = Join-Path $Root 'docs/finance-reporting-post-deploy-smoke.md'
$RoutePath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SmokeDocPath, $RoutePath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required Reporting smoke file: $Path"
    }
}

$SmokeDoc = Get-Content -Raw -LiteralPath $SmokeDocPath
$Routes = Get-Content -Raw -LiteralPath $RoutePath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRoutes = @(
    '/reporting',
    'GET /api/auth/session',
    'GET /api/finance/reports',
    'GET /api/finance/reports/:report_key',
    'POST /api/finance/reports/:report_key/run',
    'GET /api/finance/reports/runs/:run_id',
    'GET /api/finance/reports/runs/:run_id/export'
)

$RequiredTerms = @(
    'Finance Reporting Post-Deploy Smoke',
    'FINANCE_REPORTING_SMOKE_BASE_URL',
    'FINANCE_REPORTING_SMOKE_EMAIL',
    'FINANCE_REPORTING_SMOKE_PASSWORD',
    'environment-provided credentials only',
    'allowed permission-gated 403',
    'never write credentials, cookies, tokens, exported private data, or raw report bodies into the repository',
    'finance.reporting.run',
    'finance.reporting.export',
    'finance.v1',
    'idempotency-key'
) + $RequiredRoutes

$Missing = @()
foreach ($Term in $RequiredTerms) {
    if ($SmokeDoc.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "smoke doc: $Term"
    }
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Term"
    }
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "smoke script: $Term"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

function Join-SmokeUrl {
    param(
        [Parameter(Mandatory = $true)][string]$BaseUrl,
        [Parameter(Mandatory = $true)][string]$Path
    )

    return $BaseUrl.TrimEnd('/') + '/' + $Path.TrimStart('/')
}

function Invoke-SmokeRequest {
    param(
        [Parameter(Mandatory = $true)][string]$Method,
        [Parameter(Mandatory = $true)][string]$Path,
        [hashtable]$Headers = @{},
        [object]$Body = $null,
        # ExpectedStatus @(200, 204, 403) is the default safe status contract.
        [int[]]$ExpectedStatus = @(200, 204, 403),
        [Microsoft.PowerShell.Commands.WebRequestSession]$Session
    )

    $Uri = Join-SmokeUrl -BaseUrl $script:BaseUrl -Path $Path
    $Params = @{
        Method = $Method
        Uri = $Uri
        Headers = $Headers
        MaximumRedirection = 5
    }
    if ($Session) {
        $Params.WebSession = $Session
    }
    if ($null -ne $Body) {
        $Params.ContentType = 'application/json'
        $Params.Body = ($Body | ConvertTo-Json -Depth 8)
    }

    try {
        $Response = Invoke-WebRequest @Params
        if ($ExpectedStatus -notcontains [int]$Response.StatusCode) {
            throw "Expected $($ExpectedStatus -join ',') from $Method $Path but received $($Response.StatusCode)"
        }
        return $Response
    } catch {
        $StatusCode = $_.Exception.Response.StatusCode.value__
        if ($ExpectedStatus -contains [int]$StatusCode) {
            return $_.Exception.Response
        }
        throw
    }
}

function Assert-SafeResponse {
    param(
        [Parameter(Mandatory = $true)]$Response,
        [Parameter(Mandatory = $true)][string]$Route
    )

    $Text = ''
    if ($Response -and $Response.Content) {
        $Text = [string]$Response.Content
    }

    foreach ($Unsafe in @('stack trace', 'SELECT ', 'INSERT ', 'UPDATE ', 'DELETE ', 'postgres://', 'authorization', 'cookie', 'token', 'password', 'provider payload', 'raw report body')) {
        if ($Text.IndexOf($Unsafe, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
            throw "Unsafe Reporting smoke response for $Route contained $Unsafe"
        }
    }
}

if ($Live) {
    $script:BaseUrl = $env:FINANCE_REPORTING_SMOKE_BASE_URL
    $Email = $env:FINANCE_REPORTING_SMOKE_EMAIL
    $Password = $env:FINANCE_REPORTING_SMOKE_PASSWORD
    $ExpectedCompany = $env:FINANCE_REPORTING_SMOKE_EXPECT_COMPANY
    $ReportKey = if ($env:FINANCE_REPORTING_SMOKE_REPORT_KEY) { $env:FINANCE_REPORTING_SMOKE_REPORT_KEY } else { 'audit_activity' }
    $DateTo = if ($env:FINANCE_REPORTING_SMOKE_DATE_TO) { $env:FINANCE_REPORTING_SMOKE_DATE_TO } else { [DateTime]::UtcNow.ToString('yyyy-MM-dd') }
    $DateFrom = if ($env:FINANCE_REPORTING_SMOKE_DATE_FROM) { $env:FINANCE_REPORTING_SMOKE_DATE_FROM } else { [DateTime]::UtcNow.AddDays(-7).ToString('yyyy-MM-dd') }

    foreach ($Required in @('FINANCE_REPORTING_SMOKE_BASE_URL', 'FINANCE_REPORTING_SMOKE_EMAIL', 'FINANCE_REPORTING_SMOKE_PASSWORD')) {
        if ([string]::IsNullOrWhiteSpace((Get-Item "Env:$Required" -ErrorAction SilentlyContinue).Value)) {
            throw "$Required is required for live Reporting smoke. Use environment-provided credentials only."
        }
    }

    $Session = New-Object Microsoft.PowerShell.Commands.WebRequestSession
    Invoke-SmokeRequest -Method 'POST' -Path '/api/auth/login' -Session $Session -ExpectedStatus @(200) -Body @{
        email = $Email
        password = $Password
    } | Out-Null

    $SessionResponse = Invoke-SmokeRequest -Method 'GET' -Path '/api/auth/session' -Session $Session -ExpectedStatus @(200)
    Assert-SafeResponse -Response $SessionResponse -Route 'GET /api/auth/session'
    $SessionJson = $SessionResponse.Content | ConvertFrom-Json
    if (-not $SessionJson.authenticated) {
        throw 'GET /api/auth/session did not return an authenticated Reporting smoke session.'
    }
    if ([string]::IsNullOrWhiteSpace($SessionJson.user.company_name)) {
        throw 'GET /api/auth/session did not return a non-empty company scope.'
    }
    if ($ExpectedCompany -and $SessionJson.user.company_name -ne $ExpectedCompany) {
        throw "Expected Reporting smoke company $ExpectedCompany but received $($SessionJson.user.company_name)."
    }

    $Permissions = @($SessionJson.user.permissions)

    $Catalog = Invoke-SmokeRequest -Method 'GET' -Path '/api/finance/reports' -Session $Session -ExpectedStatus @(200, 403)
    Assert-SafeResponse -Response $Catalog -Route 'GET /api/finance/reports'

    $Detail = Invoke-SmokeRequest -Method 'GET' -Path "/api/finance/reports/$ReportKey" -Session $Session -ExpectedStatus @(200, 403, 404)
    Assert-SafeResponse -Response $Detail -Route 'GET /api/finance/reports/:report_key'

    $RunId = $null
    if ($Permissions -contains 'finance.reporting.run') {
        $RunHeaders = @{
            'x-sabertms-csrf' = 'finance.v1'
            'idempotency-key' = [guid]::NewGuid().ToString()
        }
        $Run = Invoke-SmokeRequest -Method 'POST' -Path "/api/finance/reports/$ReportKey/run" -Session $Session -Headers $RunHeaders -ExpectedStatus @(200, 403) -Body @{
            date_from = $DateFrom
            date_to = $DateTo
            filters = @{}
        }
        Assert-SafeResponse -Response $Run -Route 'POST /api/finance/reports/:report_key/run'
        if ([int]$Run.StatusCode -eq 200 -and $Run.Content) {
            $RunJson = $Run.Content | ConvertFrom-Json
            $RunId = $RunJson.run.run_id
        }
    }

    if ($RunId) {
        $RunDetail = Invoke-SmokeRequest -Method 'GET' -Path "/api/finance/reports/runs/$RunId" -Session $Session -ExpectedStatus @(200, 403)
        Assert-SafeResponse -Response $RunDetail -Route 'GET /api/finance/reports/runs/:run_id'
    }

    if ($RunId -and ($Permissions -contains 'finance.reporting.export')) {
        $Export = Invoke-SmokeRequest -Method 'GET' -Path "/api/finance/reports/runs/$RunId/export?format=csv" -Session $Session -ExpectedStatus @(200, 403)
        if ([int]$Export.StatusCode -eq 200) {
            $ContentType = [string]$Export.Headers['Content-Type']
            if ($ContentType.IndexOf('text/csv', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
                throw "Expected CSV content type from Reporting export but received $ContentType"
            }
        } else {
            Assert-SafeResponse -Response $Export -Route 'GET /api/finance/reports/runs/:run_id/export'
        }
    }
}

Write-Output 'Reporting post-deploy smoke contract passed.'
