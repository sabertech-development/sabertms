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
    "draft_workspace_context",
    "draft_validation_context",
    "multi_rate_entry_context",
    "finance_rate_draft_workspace_context",
    "finance_rate_draft_validation_context",
    "finance_rate_multi_rate_entry_context",
    "finance_rate_draft_save",
    "finance_rate_submit_approval",
    "rate_duplicate_or_overlap",
    "finance_rates_mutation_user",
    "x-sabertms-csrf",
    "idempotency-key",
    "restricted_cost_margin_redacted",
    "partial_success_review"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "rate-new-rate-workflow",
    "rate_draft_rows",
    "Add another rate",
    "Save all drafts",
    "Submit all for approval",
    "Duplicate from existing",
    "Attach evidence",
    "Create rate from load",
    "Create from quote",
    "Create from tender",
    "Save as draft rate",
    "row-level validation",
    "partial-success review",
    "No draft autosave",
    "x-sabertms-csrf",
    "idempotency-key"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Drafts and New Rate workflow",
    "GET /api/finance/rates?approval_state=draft",
    "draft_workspace_context",
    "draft_validation_context",
    "multi_rate_entry_context",
    "POST /api/finance/rates",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key",
    "finance_rate_draft_save",
    "finance_rate_submit_approval",
    "duplicate-from-existing handoff",
    "attach-evidence handoff",
    "partial-success review"
)

Write-Host "Rates Batch 4 targeted static checks passed."
