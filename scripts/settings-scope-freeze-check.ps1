$ErrorActionPreference = "Stop"

$requiredFiles = @(
    "settings.md",
    "apiroutes.md",
    "docs/settings-scope-freeze.md",
    "frontend/src/pages/settings.rs",
    "backend/src/api/admin_settings.rs",
    "backend/src/domain/settings.rs",
    "backend/migrations/0298_admin_settings_workspace.sql"
)

foreach ($file in $requiredFiles) {
    if (-not (Test-Path $file)) {
        throw "Missing required Settings Batch 1 file: $file"
    }
}

$settingsDoc = Get-Content -Raw "docs/settings-scope-freeze.md"
$apiRoutes = Get-Content -Raw "apiroutes.md"
$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$api = Get-Content -Raw "backend/src/api/admin_settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$migration = Get-Content -Raw "backend/migrations/0298_admin_settings_workspace.sql"
$tracker = Get-Content -Raw "settings.md"

$docMarkers = @(
    "Settings Batch 1 Scope Freeze",
    "Settings is not enterprise production complete",
    "Scaffold-Removal Matrix",
    "FeaturePage",
    "expected-version stale-write guard",
    "owner signoff state",
    "GET /api/admin/settings",
    "PATCH /api/admin/settings",
    "GET /api/admin/settings/audit",
    "GET /api/admin/settings/company-profile",
    "GET /api/admin/settings/business-rules",
    "GET /api/admin/settings/numbering",
    "GET /api/admin/settings/timezones",
    "GET /api/admin/settings/document-defaults",
    "GET /api/admin/settings/notification-preferences",
    "GET /api/admin/settings/feature-flags"
)

foreach ($marker in $docMarkers) {
    if ($settingsDoc -notmatch [regex]::Escape($marker)) {
        throw "Settings scope-freeze evidence is missing marker: $marker"
    }
}

$routeMarkers = @(
    'Settings Batch 1 scope-freeze inventory',
    'browser route `/settings`',
    'route function `admin_settings_routes`',
    'GET /api/admin/settings',
    'PATCH /api/admin/settings',
    'GET /api/admin/settings/audit',
    'GET /api/admin/settings/company-profile',
    'GET /api/admin/settings/feature-flags',
    'frontend remains scaffolded through `FeaturePage`'
)

foreach ($marker in $routeMarkers) {
    if ($apiRoutes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md is missing Settings Batch 1 route marker: $marker"
    }
}

$frontendMarkers = @(
    'const SETTINGS_READ_ROUTE: &str = "/api/admin/settings"',
    'const SETTINGS_AUDIT_ROUTE: &str = "/api/admin/settings/audit"',
    "settings-specific-workspace",
    "settings-workspace-grid",
    "settings-section-nav",
    "settings-company-profile-form",
    "settings-secondary-section-library"
)

foreach ($marker in $frontendMarkers) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend scaffold evidence missing: $marker"
    }
}

$backendMarkers = @(
    'admin_settings_routes',
    '.route("/", get(get_admin_settings).patch(update_admin_settings))',
    '.route("/audit", get(list_admin_settings_audit))',
    '.route("/:section", get(get_admin_settings_section))',
    'ADMIN_CSRF_HEADER',
    'IDEMPOTENCY_HEADER',
    'admin.settings.read',
    'admin.settings.write',
    'admin_settings_risky_change_reason_required',
    'admin_settings_invalid_timezone',
    'admin_settings_unsupported_section',
    'admin_tenant_settings_audit'
)

$backendCombined = "$api`n$domain`n$migration"
foreach ($marker in $backendMarkers) {
    if ($backendCombined -notmatch [regex]::Escape($marker)) {
        throw "Settings backend inventory evidence missing: $marker"
    }
}

if ($tracker -match "## Settings Batch 1 - Scope, Inventory, And Scaffold Removal Plan") {
    throw "Settings Batch 1 is still present in settings.md after completion."
}

Write-Host "Settings Batch 1 scope inventory check passed."
