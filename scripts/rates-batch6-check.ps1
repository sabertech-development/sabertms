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
    "validate_finance_rate_import",
    "import_finance_rates",
    "import_review_context",
    "import_batch_history_context",
    "import_row_inspector_context",
    "finance_rate_import_review_context",
    "finance_rate_import_batch_history_context",
    "finance_rate_import_row_inspector_context",
    "apply_token_state",
    "partial_success",
    "accepted_rows",
    "rejected_rows",
    "duplicate_rows",
    "overlap_conflicts",
    "finance_rate_approval_queue_context",
    "approval_sla",
    "required_approver_role",
    "evidence_status",
    "next_approval_action",
    "finance_rate_self_approval_blocked",
    "finance_rate_stale_version",
    "finance_rate_import_validate",
    "finance_rate_import"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "rate-import-review-control-room",
    "Validate import",
    "Apply import",
    "Review duplicate",
    "Review conflict",
    "Rejected rows download",
    "accepted rows",
    "rejected rows",
    "warning rows",
    "duplicate rows",
    "overlap conflicts",
    "missing required fields",
    "permission-restricted values",
    "Approve",
    "Reject",
    "Request changes",
    "Submit",
    "Refresh approvals",
    "approval_sla",
    "next_approval_action"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 6 import review and approval queue contract",
    "POST /api/finance/rates/import/validate",
    "POST /api/finance/rates/import",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "PATCH /api/finance/rates/:rate_id",
    "import_review_context",
    "import_batch_history_context",
    "import_row_inspector_context",
    "approval_context",
    "approval_sla",
    "required_approver_role",
    "evidence_status",
    "next_approval_action",
    "self-approval",
    "stale-version",
    "permission-restricted values",
    "No rejected-row export route is added"
)

Write-Host "Rates Batch 6 targeted static checks passed."
