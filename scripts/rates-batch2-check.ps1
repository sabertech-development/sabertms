$ErrorActionPreference = "Stop"

function Assert-FileContains {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Needles
    )

    if (!(Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($needle in $Needles) {
        if (!$content.Contains($needle)) {
            throw "Missing '$needle' in $Path"
        }
    }
}

Assert-FileContains -Path "backend/src/api/finance_rates.rs" -Needles @(
    "table_metadata",
    "finance_rate_table_metadata_context",
    "visible_columns",
    "redaction_state",
    "sort_support",
    "export_available",
    "empty_state_reasons",
    "row_count_limit",
    "finance.rates.export",
    "cost_amount",
    "margin_amount"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "FinanceRateTableMetadata",
    "table_metadata",
    "visible_rate_columns",
    "rate_table_density",
    "enterprise-density-control",
    "enterprise-density-compact",
    "enterprise-density-standard",
    "aria-selected",
    "aria-sort",
    "rate_tab_empty_state",
    "permission-aware-empty-action",
    "rate_cell_for_column",
    "export_available"
)

Assert-FileContains -Path "frontend/styles.css" -Needles @(
    ".enterprise-density-control",
    ".enterprise-work-table-region",
    ".enterprise-work-table th",
    "position: sticky",
    ".enterprise-density-compact",
    ".enterprise-density-standard",
    "tr[aria-selected=""true""]"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "table_metadata",
    "visible_columns",
    "redaction_state",
    "sort_support",
    "export_available",
    "row_count_limit=250",
    "density_options",
    "empty_state_reasons",
    "GET /api/finance/rates/export",
    "finance.rates.export"
)

Write-Host "Rates Batch 2 targeted static checks passed."
