$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$backend = Get-Content -LiteralPath (Join-Path $root 'backend/src/api/assets.rs') -Raw
$frontend = Get-Content -LiteralPath (Join-Path $root 'frontend/src/pages/assets.rs') -Raw
$routes = Get-Content -LiteralPath (Join-Path $root 'apiroutes.md') -Raw
$docs = Get-Content -LiteralPath (Join-Path $root 'docs/assets-incident-workflow.md') -Raw
$migration = Get-Content -LiteralPath (Join-Path $root 'backend/migrations/0308_asset_incidents.sql') -Raw

$requiredDocs = @(
    'Assets Accident And Incident Workflow',
    'accident date',
    'location',
    'driver',
    'load',
    'police report',
    'severity',
    'injuries',
    'tow state',
    'claim linkage',
    'resolution',
    'incident documents',
    'Permission-gate sensitive incident details',
    'Audit incident updates'
)

$requiredImplementation = @(
    'AssetIncidentRecord',
    'AssetIncidentListResponse',
    'AssetIncidentMutationResponse',
    'AssetIncidentCreateRequest',
    'AssetIncidentUpdateRequest',
    'asset_incidents',
    'validate_asset_incident_create_request',
    'validate_asset_incident_update_request',
    'asset_can_view_sensitive_incidents',
    'asset_incident_audit_event',
    'asset_incident_created',
    'asset_incident_updated',
    'asset_incident_audit_failed',
    'GET /api/assets/:id/incidents',
    'POST /api/assets/:id/incidents',
    'PATCH /api/assets/:id/incidents/:incident_id',
    'Incidents'
)

$requiredRoutes = @(
    'Asset accident and incident workflow is documented in `docs/assets-incident-workflow.md`',
    'scripts/assets-incident-workflow-check.ps1',
    'accident date, location, driver, load, police report, severity, injuries, tow state, claim linkage, and resolution',
    'permission-gate sensitive incident details',
    'asset_incidents',
    'asset_incident_audit_event',
    'GET /api/assets/:id/incidents',
    'POST /api/assets/:id/incidents',
    'PATCH /api/assets/:id/incidents/:incident_id',
    '/assets?selected_id={asset_id}'
)

foreach ($term in $requiredDocs) {
    if ($docs.IndexOf($term, [StringComparison]::Ordinal) -lt 0) {
        throw "Missing incident workflow documentation term: $term"
    }
}

$implementationCorpus = "$backend`n$frontend`n$migration"
foreach ($term in $requiredImplementation) {
    if ($implementationCorpus.IndexOf($term, [StringComparison]::Ordinal) -lt 0) {
        throw "Missing incident workflow implementation term: $term"
    }
}

foreach ($term in $requiredRoutes) {
    if ($routes.IndexOf($term, [StringComparison]::Ordinal) -lt 0) {
        throw "Missing incident workflow route inventory term: $term"
    }
}

Write-Host 'Assets incident workflow contract passed.'
