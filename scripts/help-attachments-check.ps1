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
    "help-attachment-uploader",
    "File name",
    "Size",
    "Type",
    "Upload progress",
    "Scan state",
    "Availability",
    "Removal state",
    "Unsupported files are blocked before upload",
    "scan pending",
    "clean",
    "blocked",
    "failed",
    "removed",
    "/api/help/requests/:request_id/attachments"
)

$BackendTerms = @(
    '"/requests/:request_id/attachments"',
    "post(create_help_request_attachment)",
    "POST /api/help/requests/:request_id/attachments",
    "HelpAttachmentCreateRequest",
    "HelpAttachmentCreateResponse",
    "file_name",
    "size_bytes",
    "content_type",
    "scan_state",
    "availability",
    "removal_state",
    "file_size_limit_enforced",
    "file_type_limit_enforced",
    "malware_scan_required",
    "storage_paths_redacted",
    "signed_urls_redacted",
    "provider_details_redacted",
    "audit_event"
)

$RouteTerms = @(
    "HELP-008",
    "Attachments And File Safety",
    "POST /api/help/requests/:request_id/attachments",
    "help_008_status: attachments_implemented",
    "scan pending",
    "storage paths redacted"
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

if ($Plan.IndexOf("### HELP-008 - Attachments And File Safety", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-008 was not removed after completion")
}

foreach ($Forbidden in @("storage path:", "signed url:", "provider detail:", "raw file location")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden attachment detail: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help attachments contract passed; task=HELP-008; route=POST /api/help/requests/:request_id/attachments"
