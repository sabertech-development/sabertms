$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-inspection-checklist-templates.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteDocsPath = Join-Path $Root 'docs/assets-route-documentation.md'
$AcceptancePath = Join-Path $Root 'docs/assets-acceptance-criteria.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0325_asset_inspection_checklist_templates.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$RouteGuide = Get-Content -Raw -LiteralPath $RouteDocsPath
$Acceptance = Get-Content -Raw -LiteralPath $AcceptancePath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }

$RequiredTerms = @(
    'Asset inspection checklist templates are documented in `docs/assets-inspection-checklist-templates.md`',
    'asset_inspection_checklist_templates',
    'AssetInspectionChecklistTemplateRecord',
    'AssetInspectionChecklistTemplateView',
    'AssetInspectionChecklistTemplateMutationRequest',
    'validate_asset_inspection_checklist_template_request',
    'asset_inspection_checklist_template_audit_event',
    'asset_inspection_checklist_template_updated',
    'asset_inspection_checklist_template_audit_failed',
    'asset type scope',
    'terminal scope',
    'jurisdiction scope',
    'customer requirement scope',
    'required checklist items',
    'pass/fail fields',
    'photo required',
    'notes required',
    'template version',
    'supersedes_template_id',
    'GET /api/assets/inspection-templates',
    'POST /api/assets/inspection-templates',
    'PATCH /api/assets/inspection-templates/:template_id',
    'Inspection Templates',
    'Assets inspection checklist templates contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredTerms) {
    if (
        $Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $RouteDocs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $RouteGuide.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Acceptance.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Backend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0
    ) {
        $Missing += "inspection checklist template term: $Term"
    }
}

foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'git push')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -and
        $Docs.IndexOf('adds no IBM deployment route, STLoads mutation route, build step, commit, or git push', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "forbidden inspection checklist template docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets inspection checklist templates contract passed.'
