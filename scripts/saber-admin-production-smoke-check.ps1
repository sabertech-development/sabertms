param(
    [switch]$Live
)

$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/saber-admin-production-smoke-tests.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredSmokeDocs = @(
    'Saber Tech Admin Production Smoke Tests',
    '/saber-admin/login',
    '/saber-admin',
    'POST /api/auth/login',
    'GET /api/auth/session',
    'GET /api/saber-admin/leads',
    'GET /api/saber-admin/lead-metrics',
    'GET /api/saber-admin/leads/export',
    'GET /api/saber-admin/leads/:id',
    'GET /api/saber-admin/leads/:id/usage',
    'GET /api/saber-admin/audit',
    'PATCH /api/saber-admin/leads/:id/workflow',
    'POST /api/saber-admin/leads/:id/notes',
    'POST /api/saber-admin/leads/:id/follow-ups',
    'PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete',
    'POST /api/saber-admin/leads/:id/contact-events',
    'GET /api/saber-admin/system-health',
    'internal admin login',
    'admin navigation',
    'lead list',
    'lead detail',
    'note creation',
    'contact event creation',
    'follow-up scheduling',
    'lead update',
    'export denial',
    'export allow',
    'suppression',
    'audit trail',
    'forbidden access for a non-admin user',
    'no panics',
    'failed-resource loops',
    'raw 403 spam',
    'auth redirect loops',
    'no demo or placeholder lead data',
    'scripts/saber-admin-production-smoke-check.ps1',
    'environment-provided credentials only',
    'Never store admin credentials in repo',
    'SABER_ADMIN_SMOKE_BASE_URL',
    'SABER_ADMIN_SMOKE_EMAIL',
    'SABER_ADMIN_SMOKE_PASSWORD',
    'SABER_ADMIN_SMOKE_LEAD_ID',
    'SABER_ADMIN_SMOKE_MUTATION'
)

$RequiredRouteDocs = @(
    'Saber Tech admin production smoke coverage',
    'docs/saber-admin-production-smoke-tests.md',
    'scripts/saber-admin-production-smoke-check.ps1',
    'saber_admin_production_smoke_coverage_is_repeatable_and_route_documented',
    '/saber-admin',
    'GET /api/auth/session',
    'GET /api/saber-admin/leads',
    'GET /api/saber-admin/lead-metrics',
    'GET /api/saber-admin/leads/export',
    'GET /api/saber-admin/leads/:id',
    'GET /api/saber-admin/leads/:id/usage',
    'GET /api/saber-admin/audit',
    'PATCH /api/saber-admin/leads/:id/workflow',
    'POST /api/saber-admin/leads/:id/notes',
    'POST /api/saber-admin/leads/:id/follow-ups',
    'PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete',
    'POST /api/saber-admin/leads/:id/contact-events',
    'GET /api/saber-admin/system-health',
    'forbidden access for a non-admin user',
    'raw 403 spam',
    'placeholder lead data'
)

$Missing = @()
foreach ($Fragment in $RequiredSmokeDocs) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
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
        [int[]]$ExpectedStatus = @(200),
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
    $script:BaseUrl = $env:SABER_ADMIN_SMOKE_BASE_URL
    $Email = $env:SABER_ADMIN_SMOKE_EMAIL
    $Password = $env:SABER_ADMIN_SMOKE_PASSWORD
    $LeadId = $env:SABER_ADMIN_SMOKE_LEAD_ID
    $ExpectedCompany = $env:SABER_ADMIN_SMOKE_EXPECT_COMPANY
    $RunMutations = $env:SABER_ADMIN_SMOKE_MUTATION -eq '1'

    foreach ($Required in @('SABER_ADMIN_SMOKE_BASE_URL', 'SABER_ADMIN_SMOKE_EMAIL', 'SABER_ADMIN_SMOKE_PASSWORD')) {
        if ([string]::IsNullOrWhiteSpace((Get-Item "Env:$Required" -ErrorAction SilentlyContinue).Value)) {
            throw "$Required is required for live Saber Tech admin smoke. Use environment-provided credentials only."
        }
    }

    if ($RunMutations -and [string]::IsNullOrWhiteSpace($LeadId)) {
        throw 'SABER_ADMIN_SMOKE_LEAD_ID is required when SABER_ADMIN_SMOKE_MUTATION=1.'
    }

    $Session = New-Object Microsoft.PowerShell.Commands.WebRequestSession
    Invoke-SmokeRequest -Method 'GET' -Path '/saber-admin/login' -Session $Session | Out-Null
    Invoke-SmokeRequest -Method 'POST' -Path '/api/auth/login' -Session $Session -Body @{
        email = $Email
        password = $Password
    } | Out-Null

    $SessionResponse = Invoke-SmokeRequest -Method 'GET' -Path '/api/auth/session' -Session $Session
    $SessionJson = $SessionResponse.Content | ConvertFrom-Json
    if (-not $SessionJson.authenticated) {
        throw 'GET /api/auth/session did not return an authenticated Saber Tech admin session.'
    }
    if ($SessionJson.user.permissions -notcontains 'sabertech.admin.access') {
        throw 'Smoke session does not include sabertech.admin.access.'
    }
    if ($ExpectedCompany -and $SessionJson.user.company_name -ne $ExpectedCompany) {
        throw "Expected smoke company $ExpectedCompany but received $($SessionJson.user.company_name)."
    }

    Invoke-SmokeRequest -Method 'GET' -Path '/saber-admin' -Session $Session | Out-Null
    Invoke-SmokeRequest -Method 'GET' -Path '/api/saber-admin/leads?limit=25' -Session $Session | Out-Null
    Invoke-SmokeRequest -Method 'GET' -Path '/api/saber-admin/lead-metrics' -Session $Session | Out-Null
    Invoke-SmokeRequest -Method 'GET' -Path '/api/saber-admin/system-health' -Session $Session | Out-Null
    Invoke-SmokeRequest -Method 'GET' -Path '/api/saber-admin/audit?limit=25' -Session $Session | Out-Null
    Invoke-SmokeRequest -Method 'GET' -Path '/api/saber-admin/leads/export?format=csv&reason=production-smoke' -Session $Session | Out-Null
    Invoke-SmokeRequest -Method 'GET' -Path '/api/saber-admin/leads/export?format=xls&reason=production-smoke' -Session $Session | Out-Null

    if ($LeadId) {
        Invoke-SmokeRequest -Method 'GET' -Path "/api/saber-admin/leads/$LeadId" -Session $Session | Out-Null
        Invoke-SmokeRequest -Method 'GET' -Path "/api/saber-admin/leads/$LeadId/usage" -Session $Session | Out-Null
    }

    if ($RunMutations) {
        $MutationHeaders = @{
            'x-sabertms-csrf' = 'saber-admin.v1'
        }
        Invoke-SmokeRequest -Method 'POST' -Path "/api/saber-admin/leads/$LeadId/notes" -Session $Session -Headers ($MutationHeaders + @{ 'idempotency-key' = [guid]::NewGuid().ToString() }) -Body @{
            body = 'Production smoke note'
        } | Out-Null
        Invoke-SmokeRequest -Method 'POST' -Path "/api/saber-admin/leads/$LeadId/contact-events" -Session $Session -Headers ($MutationHeaders + @{ 'idempotency-key' = [guid]::NewGuid().ToString() }) -Body @{
            contacted_at = (Get-Date).ToUniversalTime().ToString('o')
            contact_method = 'internal_review'
            outcome = 'production_smoke'
            contacted_by = 'Saber Tech smoke'
            note_body = 'Production smoke contact event'
        } | Out-Null
        Invoke-SmokeRequest -Method 'POST' -Path "/api/saber-admin/leads/$LeadId/follow-ups" -Session $Session -Headers ($MutationHeaders + @{ 'idempotency-key' = [guid]::NewGuid().ToString() }) -Body @{
            owner = $Email
            due_at = (Get-Date).ToUniversalTime().AddDays(1).ToString('o')
            priority = 'normal'
            reminder_state = 'pending'
            reason = 'Production smoke follow-up scheduling'
            allow_duplicate = $true
        } | Out-Null
        Invoke-SmokeRequest -Method 'PATCH' -Path "/api/saber-admin/leads/$LeadId/workflow" -Session $Session -Headers ($MutationHeaders + @{ 'idempotency-key' = [guid]::NewGuid().ToString() }) -Body @{
            mark_contacted = $true
            reason = 'Production smoke workflow update'
        } | Out-Null
    }

    if ($env:SABER_ADMIN_SMOKE_EXPORT_DENY_EMAIL -and $env:SABER_ADMIN_SMOKE_EXPORT_DENY_PASSWORD) {
        $DenySession = New-Object Microsoft.PowerShell.Commands.WebRequestSession
        Invoke-SmokeRequest -Method 'POST' -Path '/api/auth/login' -Session $DenySession -Body @{
            email = $env:SABER_ADMIN_SMOKE_EXPORT_DENY_EMAIL
            password = $env:SABER_ADMIN_SMOKE_EXPORT_DENY_PASSWORD
        } | Out-Null
        Invoke-SmokeRequest -Method 'GET' -Path '/api/saber-admin/leads/export?format=csv&reason=production-smoke-denial' -Session $DenySession -ExpectedStatus @(401, 403) | Out-Null
    }
}

Write-Output 'Saber Tech admin production smoke check passed.'
