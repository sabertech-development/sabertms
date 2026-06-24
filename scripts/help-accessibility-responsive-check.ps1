$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$StylesPath = Join-Path $Root "frontend/styles.css"
$RoutesPath = Join-Path $Root "apiroutes.md"
$DocsPath = Join-Path $Root "docs/help-scope-readiness.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($HelpPagePath, $HelpApiPath, $StylesPath, $RoutesPath, $DocsPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Styles = Get-Content -LiteralPath $StylesPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Docs = Get-Content -LiteralPath $DocsPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$FrontendTerms = @(
    "help-accessibility-panel",
    "Keyboard navigation",
    "Screen-reader labels",
    "Color-independent status labels",
    "Reduced motion",
    "No horizontal body blowout",
    "Inspector scroll bounded",
    "Table overflow contained",
    "Safe accessible reasons"
)

$BackendTerms = @(
    "HelpAccessibilityStatus",
    "accessible_status_text",
    "disabled_accessible_reason",
    "color_independent_status_label",
    "denied_disabled_state_safe_reason"
)

$StyleTerms = @(
    ":focus-visible",
    "prefers-reduced-motion",
    "overflow-x: hidden",
    "max-width: 100%",
    "overflow: auto",
    "max-height"
)

$RouteTerms = @(
    "HELP-016",
    "Accessibility, Responsive Layout, And Premium Visual QA",
    "help_016_status: accessibility_responsive_implemented",
    "no new route is added"
)

$DocTerms = @(
    "HELP-016",
    "accessible, responsive",
    "premium Saber TMS surfaces",
    "browser smoke not run by instruction"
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
Require-Terms -Name "frontend styles" -Content $Styles -Terms $StyleTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms
Require-Terms -Name "help readiness docs" -Content $Docs -Terms $DocTerms

if ($Plan.IndexOf("### HELP-016 - Accessibility, Responsive Layout, And Premium Visual QA", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-016 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help accessibility and responsive contract passed; task=HELP-016"
