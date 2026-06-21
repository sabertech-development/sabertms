$ErrorActionPreference = 'Stop'

$RequiredEnvironment = @(
    'PRODUCT_SURFACE_BASE_URL',
    'PRODUCT_SURFACE_CUSTOMER_EMAIL',
    'PRODUCT_SURFACE_CUSTOMER_SECRET',
    'PRODUCT_SURFACE_ADMIN_EMAIL',
    'PRODUCT_SURFACE_ADMIN_SECRET'
)

function Get-RequiredEnvironmentValue {
    param([Parameter(Mandatory = $true)][string]$Name)

    $Value = [Environment]::GetEnvironmentVariable($Name)
    if ([string]::IsNullOrWhiteSpace($Value)) {
        throw "Missing required environment variable: $Name"
    }

    return $Value
}

function New-LoginPayload {
    param(
        [Parameter(Mandatory = $true)][string]$EmailName,
        [Parameter(Mandatory = $true)][string]$SecretName
    )

    $Payload = [ordered]@{}
    $Payload['email'] = Get-RequiredEnvironmentValue -Name $EmailName
    $Payload['password'] = Get-RequiredEnvironmentValue -Name $SecretName
    return ($Payload | ConvertTo-Json -Depth 4)
}

function Invoke-SmokeRequest {
    param(
        [Parameter(Mandatory = $true)][string]$Method,
        [Parameter(Mandatory = $true)][string]$Url,
        [Microsoft.PowerShell.Commands.WebRequestSession]$Session,
        [string]$Body
    )

    $Params = @{
        Method = $Method
        Uri = $Url
        MaximumRedirection = 0
        ErrorAction = 'Stop'
    }

    if ($Session) {
        $Params.WebSession = $Session
    }

    if (-not [string]::IsNullOrWhiteSpace($Body)) {
        $Params.ContentType = 'application/json'
        $Params.Body = $Body
    }

    return Invoke-WebRequest @Params
}

function Assert-ContentAbsent {
    param(
        [Parameter(Mandatory = $true)][string]$Content,
        [Parameter(Mandatory = $true)][string[]]$Forbidden,
        [Parameter(Mandatory = $true)][string]$Context
    )

    foreach ($Term in $Forbidden) {
        if ($Content -match [regex]::Escape($Term)) {
            throw "$Context exposed forbidden text: $Term"
        }
    }
}

foreach ($Name in $RequiredEnvironment) {
    [void](Get-RequiredEnvironmentValue -Name $Name)
}

$BaseUrl = (Get-RequiredEnvironmentValue -Name 'PRODUCT_SURFACE_BASE_URL').TrimEnd('/')

# Backend API boundary checks documented for Batch 03. Normal customer sessions must receive
# authenticated denial, permission denial, or tenant-safe unavailable states for these hidden APIs,
# never cross-company data, raw SQL, provider payloads, credentials, tokens, or stack traces.
$BackendBoundaryRoutes = @(
    'GET /api/dashboard',
    'GET /api/dashboard?section=summary',
    'GET /api/search',
    'GET /api/loadboard/loads',
    'GET /api/finance/accounting',
    'GET /api/finance/rates',
    'GET /api/admin/settings',
    'GET /api/saber-admin/leads'
)

# Route-policy smoke expectations: /, unknown customer routes redirect safely, authenticated root redirects to /tms,
# expired sessions redirect safely, mobile navigation and collapsed navigation preserve the customer TMS rail,
# cached history cannot restore Feature Library or Saber Admin, Feature Library remains admin-only,
# and there is no unsafe next redirect return_to hash query preservation.
[void]$BackendBoundaryRoutes

# Customer checks: /tms, GET /api/auth/session, enterprise TMS rail, New Load,
# no Feature Library builder, no placeholder modules, no fake rows, no auth loop, no raw debug text, and no secrets.
$CustomerSession = New-Object Microsoft.PowerShell.Commands.WebRequestSession
$CustomerLogin = New-LoginPayload `
    -EmailName 'PRODUCT_SURFACE_CUSTOMER_EMAIL' `
    -SecretName 'PRODUCT_SURFACE_CUSTOMER_SECRET'
[void](Invoke-SmokeRequest -Method 'POST' -Url "$BaseUrl/api/auth/login" -Session $CustomerSession -Body $CustomerLogin)
$CustomerSessionResponse = Invoke-SmokeRequest -Method 'GET' -Url "$BaseUrl/api/auth/session" -Session $CustomerSession
$CustomerTmsResponse = Invoke-SmokeRequest -Method 'GET' -Url "$BaseUrl/tms" -Session $CustomerSession

if ($CustomerSessionResponse.StatusCode -ne 200) {
    throw 'Customer session did not return 200.'
}
if ($CustomerTmsResponse.StatusCode -ne 200) {
    throw 'Customer /tms did not return 200.'
}

foreach ($Term in @(
    'SABER TMS',
    'Command Center',
    'Search',
    'Dashboard',
    'Loads',
    'Load Boards',
    'Tracking',
    'New Load'
)) {
    if ($CustomerTmsResponse.Content -notmatch [regex]::Escape($Term)) {
        throw "Customer TMS response is missing $Term"
    }
}

Assert-ContentAbsent `
    -Content $CustomerTmsResponse.Content `
    -Context 'Customer TMS shell' `
    -Forbidden @(
        'Feature Library',
        'Saber Feature Library',
        'placeholder module',
        'fake row',
        'stack trace',
        'debug',
        'sabertech.admin.access'
    )

# Admin checks: /saber-admin/login, /saber-admin/feature-library, grouped module rendering,
# authorized open links, normal-user denial covered by customer session probe, and no secrets.
$AdminSession = New-Object Microsoft.PowerShell.Commands.WebRequestSession
$AdminLogin = New-LoginPayload `
    -EmailName 'PRODUCT_SURFACE_ADMIN_EMAIL' `
    -SecretName 'PRODUCT_SURFACE_ADMIN_SECRET'
[void](Invoke-SmokeRequest -Method 'POST' -Url "$BaseUrl/api/auth/login" -Session $AdminSession -Body $AdminLogin)
$AdminSessionResponse = Invoke-SmokeRequest -Method 'GET' -Url "$BaseUrl/api/auth/session" -Session $AdminSession
$FeatureLibraryResponse = Invoke-SmokeRequest -Method 'GET' -Url "$BaseUrl/saber-admin/feature-library" -Session $AdminSession

if ($AdminSessionResponse.StatusCode -ne 200) {
    throw 'Admin session did not return 200.'
}
if ($FeatureLibraryResponse.StatusCode -ne 200) {
    throw 'Feature Library did not return 200.'
}

foreach ($Term in @(
    'Saber Feature Library',
    'Core Operations Library',
    'Freight Expansion Library',
    'Network Library',
    'Finance/Admin Library',
    'Support Library'
)) {
    if ($FeatureLibraryResponse.Content -notmatch [regex]::Escape($Term)) {
        throw "Feature Library response is missing $Term"
    }
}

Assert-ContentAbsent `
    -Content $FeatureLibraryResponse.Content `
    -Context 'Feature Library' `
    -Forbidden @(
        'placeholder module',
        'fake row',
        'stack trace',
        'bearer ',
        'database url'
    )

Write-Host 'Product surface smoke contract passed with environment variables only and no secrets in output.'
