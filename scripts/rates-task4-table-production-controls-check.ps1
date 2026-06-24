$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$RatesPage = Get-Content (Join-Path $Repo "frontend/src/pages/rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$Styles = Get-Content (Join-Path $Repo "frontend/styles.css") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Column in @(
    "Rate Ref",
    "Customer",
    "Carrier",
    "Lane",
    "Mode",
    "Equipment",
    "Service Level",
    "Rate Type",
    "Sell",
    "Cost",
    "Margin",
    "Currency",
    "Effective",
    "Expires",
    "Approval",
    "Source",
    "Version",
    "Rate Book",
    "Conflict",
    "Legal Hold",
    "Usage"
)) {
    if ($RatesPage -notmatch [regex]::Escape("`"$Column`"")) {
        $Missing += "frontend/src/pages/rates.rs: missing production column $Column"
    }
    if ($PageFrame -notmatch [regex]::Escape("`"$Column`"")) {
        $Missing += "frontend/src/page_frame.rs: missing cell mapping for $Column"
    }
}

foreach ($Marker in @(
    "available_columns",
    "visible_columns",
    "pagination_mode",
    "cursor_next",
    "cursor_previous",
    "keyboard_navigation",
    "column_picker",
    "contained_horizontal_scroll",
    "sticky_header",
    "selected_row_state",
    "finance.rates.export",
    "financial_restricted"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing table metadata marker $Marker"
    }
}

foreach ($Marker in @(
    "cursor: Option<String>",
    '"rate_reference"',
    '"rate_type"',
    '"rate_book"',
    '"conflict_state"',
    '"legal_hold_state"',
    '"usage_count"',
    '"cost_amount": if can_view_margin',
    '"margin_amount": if can_view_margin',
    '"margin_percent": if can_view_margin'
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing row/redaction marker $Marker"
    }
}

foreach ($Marker in @(
    "role=`"grid`"",
    "aria-label=`"Rates table`"",
    "tabindex=`"0`"",
    "data-keyboard-row-navigation=`"arrow-enter-space`"",
    "data-pagination-mode",
    "rate_column_picker_options",
    "rate_table_density",
    "aria-sort",
    "Export"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing table UI marker $Marker"
    }
}

foreach ($Marker in @(
    "table-layout: fixed",
    "min-width: 1280px",
    "overflow-x: auto",
    "position: sticky",
    "focus-visible"
)) {
    if ($Styles -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/styles.css: missing responsive table marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 4 rate table production controls route impact",
    "GET /api/finance/rates",
    "GET /api/finance/rates/export",
    "cursor",
    "pagination_mode=cursor",
    "finance.rates.margin",
    "finance.rates.export"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 4 route marker $Marker"
    }
}

if ($Backlog -match "### Task 4 - Implement Rate Table Production Controls") {
    $Missing += "rates.md: Task 4 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 4 table production controls contract passed."
