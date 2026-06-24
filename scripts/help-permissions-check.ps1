$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($HelpPagePath, $HelpApiPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$FrontendTerms = @(
    "help-permission-panel",
    "Denied actions",
    "Safe explanation",
    "Redacted field",
    "Restricted fields redacted",
    "Support/admin only",
    "Permission required"
)

$BackendTerms = @(
    "HelpPermissionPolicy",
    "help_permission_policy",
    "can_view_articles",
    "can_view_internal_articles",
    "can_view_requests",
    "can_mutate_requests",
    "can_access_attachments",
    "can_view_known_issues",
    "can_view_status",
    "can_view_support_admin_fields",
    "stable_denied_response",
    "authenticated_sessions_required",
    "tenant_company_scope_required",
    "request_ownership_required",
    "csrf_required_for_mutations",
    "idempotency_required_for_retryable_writes",
    "rate_limits_enforced"
)

$RouteTerms = @(
    "HELP-012",
    "Middleware, Permissions, And Visibility Matrix",
    "help_012_status: permissions_matrix_implemented",
    "stable denied responses"
)

$Missing = New-Object System.Collections.Generic.List[string]
function Require-Terms {
    param([string]$Name, [string]$Content, [string[]]$Terms)
    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing.Add("${Name}: $Term")
        }
    }
}

Require-Terms -Name "frontend help page" -Content $HelpPage -Terms $FrontendTerms
Require-Terms -Name "backend help api" -Content $HelpApi -Terms $BackendTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms

if ($Plan.IndexOf("### HELP-012 - Middleware, Permissions, And Visibility Matrix", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-012 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help permissions contract passed; task=HELP-012"
