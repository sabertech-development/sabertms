$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "use_query_map",
    "use_navigate",
    "settings_section_key_from_query",
    "settings_section_url",
    "/settings?section={section_key}",
    'role="tab"',
    "aria-selected",
    "data-active=move",
    "settings-section-nav",
    "settings-editor-panel",
    "settings_section_workflow_hardening"
)) {
    if (($settings + "`n" + $routes) -notmatch [regex]::Escape($marker)) {
        throw "Settings tabbed workspace marker missing: $marker"
    }
}

foreach ($key in @(
    "company",
    "operations",
    "loads",
    "numbering",
    "timezones",
    "documents",
    "notifications",
    "compliance",
    "finance",
    "security",
    "integrations",
    "features",
    "governance"
)) {
    if ($settings -notmatch [regex]::Escape("active_section_key.get() == `"$key`"")) {
        throw "Settings tabbed workspace missing active panel for $key"
    }
}

foreach ($marker in @(
    ".settings-section-nav.enterprise-saved-view-tabs",
    '.settings-editor-panel > section[data-active="false"]',
    "@media (max-width: 900px)"
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Settings tabbed workspace style missing: $marker"
    }
}

Write-Host "Settings Batch 27 tabbed workspace check passed."
