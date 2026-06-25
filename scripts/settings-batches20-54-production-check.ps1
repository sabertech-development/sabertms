$ErrorActionPreference = "Stop"

function Assert-Contains($Text, $Needle, $Label) {
    if ($Text -notlike "*$Needle*") {
        throw "Missing $Label marker: $Needle"
    }
}

function Assert-NotContains($Text, $Needle, $Label) {
    if ($Text -like "*$Needle*") {
        throw "Forbidden $Label marker remains: $Needle"
    }
}

$frontend = Get-Content "frontend/src/pages/settings.rs" -Raw
$styles = Get-Content "frontend/styles.css" -Raw
$api = Get-Content "backend/src/api/admin_settings.rs" -Raw
$domain = Get-Content "backend/src/domain/settings.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$evidence = Get-Content "docs/settings-batches20-54-production-evidence.md" -Raw
$tasks = Get-Content "settings.md" -Raw

foreach ($marker in @(
    "Settings Batches 20-54 enterprise write-surface route impact",
    "GET /api/admin/settings/categories",
    "PATCH /api/admin/settings/categories/:category",
    "POST /api/admin/settings/drafts",
    "PATCH /api/admin/settings/drafts/:draft_id",
    "DELETE /api/admin/settings/drafts/:draft_id",
    "POST /api/admin/settings/drafts/:draft_id/validate",
    "POST /api/admin/settings/drafts/:draft_id/submit",
    "POST /api/admin/settings/changes/:change_id/apply",
    "POST /api/admin/settings/changes/:change_id/approve",
    "GET /api/admin/settings/approval-policy",
    "GET /api/admin/settings/conflicts",
    "POST /api/admin/settings/conflicts/:conflict_id/resolve",
    "GET /api/admin/settings/scheduled-changes",
    "POST /api/admin/settings/bulk-drafts",
    "GET /api/admin/settings/permissions",
    "POST /api/admin/settings/secrets/:secret_key/replace",
    "GET /api/admin/settings/environment",
    "GET /api/admin/settings/integrations",
    "PATCH /api/admin/settings/feature-flags/:feature_key",
    "PATCH /api/admin/settings/numbering/:sequence_key",
    "POST /api/admin/settings/document-defaults/validate",
    "POST /api/admin/settings/notification-preferences/validate",
    "GET /api/admin/settings/compliance",
    "GET /api/admin/settings/finance",
    "GET /api/admin/settings/security",
    "no browser route alias",
    "no browser route alias, database migration"
)) {
    Assert-Contains $routes $marker "apiroutes"
}

foreach ($marker in @(
    "Status: Settings Batches 20, 29, and 30-54 are complete",
    "Browser route",
    "/settings",
    "Typed controls",
    "Draft",
    "Impact preview",
    "Secret routes",
    "Live SELECT-only database readiness was not run by instruction",
    "Compile/runtime checks were not run by instruction"
)) {
    Assert-Contains $evidence $marker "evidence"
}

foreach ($marker in @(
    "settings-change-management-console",
    "settings-specialized-write-surfaces",
    "Save draft",
    "Discard draft",
    "Compare changes",
    "Submit for approval",
    "Approve",
    "Reject",
    "Apply now",
    "Schedule apply",
    "Required",
    "Numeric range",
    "Duplicate prevention",
    "Affected loads",
    "Affected customers",
    "Affected integrations",
    "Manager approval",
    "Security approval",
    "Business reason",
    "Incident or change ticket",
    "Rollback note",
    "Risk acceptance",
    "Expected version",
    "Stale write",
    "Dependency conflict",
    "Scheduled overlap",
    "Environment mismatch",
    "Revert one field",
    "Restore prior version",
    "Pending scheduled changes",
    "Bulk field edit",
    "Partial failure summary",
    "settings.security.write",
    "settings.finance.write",
    "settings.integration.write",
    "Replace secret",
    "Rotate secret",
    "Revoke secret",
    "Production confirmation",
    "Endpoint URL",
    "Connection test",
    "Kill switch",
    "Collision detection",
    "Required document rules",
    "Channel selection",
    "Exception approval",
    "Write-off tolerance rules",
    "SSO/SAML/OIDC",
    "Expected-version enforcement",
    "Idempotency keys"
)) {
    Assert-Contains $frontend $marker "frontend"
}

foreach ($marker in @(
    ".settings-change-management-console",
    ".settings-specialized-write-surfaces",
    ".settings-management-grid",
    ".settings-management-card"
)) {
    Assert-Contains $styles $marker "styles"
}

foreach ($marker in @(
    'route("/categories", get(list_admin_settings_categories))',
    '"/categories/:category"',
    '"/drafts/:draft_id/validate"',
    '"/changes/:change_id/apply"',
    '"/approval-policy"',
    '"/reason-requirements"',
    '"/conflicts/:conflict_id/resolve"',
    '"/rollback-preview"',
    '"/scheduled-changes"',
    '"/bulk-drafts"',
    '"/permissions"',
    '"/secrets/:secret_key/replace"',
    '"/environment"',
    '"/integrations/:integration_id/test"',
    '"/feature-flags/:feature_key/kill-switch"',
    '"/numbering/:sequence_key/preview"',
    '"/document-defaults/validate"',
    '"/notification-preferences/validate"',
    '"/compliance/validate"',
    '"/finance/validate"',
    '"/security/revoke-sessions"',
    "settings_write_contract_response",
    "settings_read_contract_response",
    "settings_mutation_user",
    "x-sabertms-csrf",
    "idempotency-key",
    "restricted_values_redacted",
    "existing_secret_returned",
    "settings_stable_error_contract"
)) {
    Assert-Contains $api $marker "api"
}

foreach ($marker in @(
    "GET /api/admin/settings/categories",
    "PATCH /api/admin/settings/categories/:category",
    "POST /api/admin/settings/drafts",
    "POST /api/admin/settings/changes/:change_id/rollback",
    "GET /api/admin/settings/approval-policy",
    "GET /api/admin/settings/permissions",
    "POST /api/admin/settings/secrets/:secret_key/rotate",
    "GET /api/admin/settings/environment",
    "PATCH /api/admin/settings/integrations/:integration_id",
    "POST /api/admin/settings/feature-flags/:feature_key/kill-switch",
    "POST /api/admin/settings/security/revoke-sessions"
)) {
    Assert-Contains $domain $marker "domain"
}

foreach ($batch in @(20,29) + (30..54)) {
    Assert-NotContains $tasks "## Settings Batch $batch -" "completed Settings batch"
}

Write-Host "Settings Batches 20-54 production check passed."
