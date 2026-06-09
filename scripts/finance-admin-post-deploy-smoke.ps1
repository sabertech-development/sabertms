param(
    [switch]$Live
)

$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/finance-admin-post-deploy-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$BrowserRoutes = @(
    '/rates',
    '/reporting',
    '/accounting',
    '/factoring',
    '/carrier-payments',
    '/ifta',
    '/fuel',
    '/settings',
    '/integrations',
    '/compliance',
    '/audit',
    '/search-quality'
)

$ReadRoutes = @(
    'GET /api/auth/session',
    'GET /api/finance/rates',
    'GET /api/finance/reports',
    'GET /api/finance/accounting',
    'GET /api/finance/factoring',
    'GET /api/finance/carrier-payments',
    'GET /api/finance/ifta',
    'GET /api/finance/fuel',
    'GET /api/admin/settings',
    'GET /api/admin/integrations',
    'GET /api/admin/compliance',
    'GET /api/admin/audit',
    'GET /api/admin/search-quality'
)

$ExportRoutes = @(
    'GET /api/finance/rates/export',
    'GET /api/finance/accounting/export',
    'GET /api/finance/factoring/export',
    'GET /api/finance/carrier-payments/export',
    'GET /api/finance/fuel/export',
    'GET /api/admin/search-quality/export',
    'POST /api/admin/audit/export',
    'POST /api/admin/compliance/evidence/export'
)

$RequiredSmokeDocs = @(
    'Finance and Admin Post-Deploy Smoke',
    'authenticated session',
    'core read APIs',
    'export smoke checks',
    'environment-provided credentials only',
    'FINANCE_ADMIN_SMOKE_BASE_URL',
    'FINANCE_ADMIN_SMOKE_EMAIL',
    'FINANCE_ADMIN_SMOKE_PASSWORD',
    'allowed permission-gated 403',
    'header-only',
    'no demo data',
    'no raw route/debug text',
    'no blank page',
    'console panic',
    'failure triage',
    'scripts/finance-admin-post-deploy-smoke.ps1'
) + $BrowserRoutes + $ReadRoutes + $ExportRoutes

$RequiredRouteDocs = @(
    'Finance/Admin post-deploy smoke coverage',
    'docs/finance-admin-post-deploy-smoke.md',
    'scripts/finance-admin-post-deploy-smoke.ps1',
    'authenticated smoke checks',
    'allowed permission-gated 403',
    'header-only',
    'failure triage'
) + $BrowserRoutes + $ReadRoutes + $ExportRoutes

$RequiredScriptTerms = @(
    'FINANCE_ADMIN_SMOKE_BASE_URL',
    'FINANCE_ADMIN_SMOKE_EMAIL',
    'FINANCE_ADMIN_SMOKE_PASSWORD',
    'GET /api/auth/session',
    'Invoke-WebRequest',
    'WebRequestSession',
    'ExpectedStatus @(200, 204, 403)',
    'docs/finance-admin-post-deploy-smoke.md',
    'apiroutes.md',
    'Finance/Admin post-deploy smoke contract passed.'
) + $ReadRoutes + $ExportRoutes

$ForbiddenSmokeTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredSmokeDocs) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "finance/admin smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "finance/admin smoke script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenSmokeTerms) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden finance/admin smoke docs term: $Fragment"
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

if ($Live) {
    $script:BaseUrl = $env:FINANCE_ADMIN_SMOKE_BASE_URL
    $Email = $env:FINANCE_ADMIN_SMOKE_EMAIL
    $Password = $env:FINANCE_ADMIN_SMOKE_PASSWORD
    $ExpectedCompany = $env:FINANCE_ADMIN_SMOKE_EXPECT_COMPANY
    $RunBrowser = $env:FINANCE_ADMIN_SMOKE_BROWSER -eq '1'
    $RunExports = $env:FINANCE_ADMIN_SMOKE_EXPORTS -eq '1'

    foreach ($Required in @('FINANCE_ADMIN_SMOKE_BASE_URL', 'FINANCE_ADMIN_SMOKE_EMAIL', 'FINANCE_ADMIN_SMOKE_PASSWORD')) {
        if ([string]::IsNullOrWhiteSpace((Get-Item "Env:$Required" -ErrorAction SilentlyContinue).Value)) {
            throw "$Required is required for live Finance/Admin smoke. Use environment-provided credentials only."
        }
    }

    $Session = New-Object Microsoft.PowerShell.Commands.WebRequestSession
    Invoke-SmokeRequest -Method 'POST' -Path '/api/auth/login' -Session $Session -ExpectedStatus @(200) -Body @{
        email = $Email
        password = $Password
    } | Out-Null

    $SessionResponse = Invoke-SmokeRequest -Method 'GET' -Path '/api/auth/session' -Session $Session -ExpectedStatus @(200)
    $SessionJson = $SessionResponse.Content | ConvertFrom-Json
    if (-not $SessionJson.authenticated) {
        throw 'GET /api/auth/session did not return an authenticated Finance/Admin smoke session.'
    }
    if ([string]::IsNullOrWhiteSpace($SessionJson.user.company_name)) {
        throw 'GET /api/auth/session did not return a non-empty company scope.'
    }
    if ($ExpectedCompany -and $SessionJson.user.company_name -ne $ExpectedCompany) {
        throw "Expected smoke company $ExpectedCompany but received $($SessionJson.user.company_name)."
    }

    if ($RunBrowser) {
        foreach ($Path in $BrowserRoutes) {
            Invoke-SmokeRequest -Method 'GET' -Path $Path -Session $Session -ExpectedStatus @(200, 403) | Out-Null
        }
    }

    foreach ($Route in $ReadRoutes | Where-Object { $_ -ne 'GET /api/auth/session' }) {
        $Parts = $Route.Split(' ', 2)
        Invoke-SmokeRequest -Method $Parts[0] -Path $Parts[1] -Session $Session -ExpectedStatus @(200, 204, 403) | Out-Null
    }

    if ($RunExports) {
        $AdminHeaders = @{
            'x-sabertms-csrf' = 'admin.v1'
            'idempotency-key' = [guid]::NewGuid().ToString()
        }
        foreach ($Route in $ExportRoutes) {
            $Parts = $Route.Split(' ', 2)
            $Headers = @{}
            $Body = $null
            if ($Parts[0] -eq 'POST') {
                $Headers = $AdminHeaders
                $Body = @{
                    reason = 'Finance/Admin post-deploy smoke export'
                    format = 'csv'
                }
            }
            Invoke-SmokeRequest -Method $Parts[0] -Path $Parts[1] -Session $Session -Headers $Headers -Body $Body -ExpectedStatus @(200, 204, 403) | Out-Null
        }
    }
}

Write-Output 'Finance/Admin post-deploy smoke contract passed.'
