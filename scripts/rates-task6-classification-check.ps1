$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Marker in @(
    'route("/classification", get(get_finance_rate_classification))',
    'async fn get_finance_rate_classification',
    'finance_rate_field_classification_context',
    'finance_rate_field_classification_row',
    'GET /api/finance/rates/classification',
    'finance_rate_classification',
    '"field_classification"',
    '"classification_version"',
    '"classification_labels"',
    '"applies_to_surfaces"',
    '"restricted_fields_server_redacted"',
    '"support_only_fields_server_redacted"',
    '"raw_provider_payloads_exposed": false',
    '"private_notes_exposed": false'
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing classification marker $Marker"
    }
}

foreach ($Label in @(
    "public",
    "internal",
    "restricted",
    "finance-restricted",
    "portal-visible",
    "support-only",
    "never-exposed"
)) {
    if ($Backend -notmatch [regex]::Escape("`"$Label`"")) {
        $Missing += "backend/src/api/finance_rates.rs: missing classification label $Label"
    }
}

foreach ($Metadata in @(
    '"field"',
    '"classification"',
    '"owner"',
    '"steward"',
    '"approver"',
    '"source_of_truth"',
    '"export_eligible"',
    '"search_visible"',
    '"portal_visible"',
    '"redaction_rule"',
    '"retention_rule"',
    '"audit_rule"'
)) {
    if ($Backend -notmatch [regex]::Escape($Metadata)) {
        $Missing += "backend/src/api/finance_rates.rs: missing required metadata $Metadata"
    }
}

foreach ($Field in @(
    "rate_id",
    "rate_reference",
    "customer",
    "carrier",
    "lane",
    "origin",
    "destination",
    "mode",
    "equipment",
    "service_level",
    "rate_type",
    "sell_amount",
    "cost_amount",
    "margin_amount",
    "margin_percent",
    "currency",
    "effective_date",
    "expiration_date",
    "approval_state",
    "source",
    "version",
    "rate_book",
    "conflict_state",
    "legal_hold_state",
    "usage_count",
    "private_notes",
    "support_details",
    "provider_payload"
)) {
    if ($Backend -notmatch [regex]::Escape("`"$Field`"")) {
        $Missing += "backend/src/api/finance_rates.rs: missing field classification for $Field"
    }
}

foreach ($Surface in @(
    "list",
    "detail",
    "search",
    "lookup",
    "explain",
    "export",
    "import_review",
    "saved_views",
    "documents",
    "activity",
    "support_diagnostics",
    "portals",
    "consumer_contracts"
)) {
    if ($Backend -notmatch [regex]::Escape("`"$Surface`"")) {
        $Missing += "backend/src/api/finance_rates.rs: missing surface $Surface"
    }
}

foreach ($Marker in @(
    "Rates Task 6 data classification and field ownership route impact",
    "GET /api/finance/rates/classification",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "finance.rates.margin",
    "finance.rates.support",
    "never-exposed",
    "redaction_rule",
    "retention_rule",
    "audit_rule"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 6 route marker $Marker"
    }
}

if ($Backlog -match "### Task 6 - Implement Data Classification And Field Ownership") {
    $Missing += "rates.md: Task 6 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 6 classification contract passed."
