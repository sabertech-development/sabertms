$ErrorActionPreference = "Stop"

function Assert-FileContains {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Needles
    )

    if (-not (Test-Path $Path)) {
        throw "Missing expected file: $Path"
    }

    $content = Get-Content -Raw -Path $Path
    foreach ($needle in $Needles) {
        if ($content -notlike "*$needle*") {
            throw "Expected '$Path' to contain '$needle'"
        }
    }
}

Assert-FileContains -Path "backend/src/api/finance_rates.rs" -Needles @(
    "recovery_retention_governance_observability_context",
    "finance_rate_recovery_retention_governance_observability_context",
    "hard-delete blocks",
    "archive",
    "expire",
    "supersede",
    "restore",
    "legal hold",
    "rollback",
    "bad-import recovery",
    "support runbook",
    "data-quality queue",
    "observability summaries",
    "retention state",
    "used rates hard-delete blocked",
    "approved rates hard-delete blocked",
    "imported rates hard-delete blocked",
    "disputed rates hard-delete blocked",
    "evidence-linked rates hard-delete blocked",
    "closed-period rates hard-delete blocked",
    "route_health",
    "import_failures",
    "approval_bottlenecks",
    "export_failures",
    "slow_queries",
    "permission_denials",
    "conflict_counts",
    "rating_no_match_events",
    "stale_edit_conflicts",
    "rollback_events",
    "redaction_decisions",
    "governance_permissions_required",
    "support_diagnostics_permission_required",
    "legal_hold_checks_required",
    "audit_export_permission_required",
    "retention_policy_required",
    "safe_redaction_required"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Recovery, retention, governance, and observability",
    "Hard-delete blocks",
    "Archive",
    "Expire",
    "Supersede",
    "Restore",
    "Legal hold",
    "Rollback",
    "Bad-import recovery",
    "Support runbook",
    "Data-quality queue",
    "Observability summaries",
    "Retention state",
    "Used rates protected",
    "Approved rates protected",
    "Imported rates protected",
    "Disputed rates protected",
    "Evidence-linked rates protected",
    "Closed-period rates protected",
    "Governance permissions",
    "Support diagnostics permission",
    "Audit export permission",
    "Safe redaction"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 14 recovery, retention, governance, and observability contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "recovery_retention_governance_observability_context",
    "hard-delete blocks",
    "archive",
    "expire",
    "supersede",
    "restore",
    "legal hold",
    "rollback",
    "bad-import recovery",
    "support runbook",
    "data-quality queue",
    "observability summaries",
    "retention state",
    "used, approved, imported, disputed, evidence-linked, or closed-period rates",
    "route health",
    "import failures",
    "approval bottlenecks",
    "export failures",
    "slow queries",
    "permission denials",
    "conflict counts",
    "rating no-match events",
    "stale edit conflicts",
    "rollback events",
    "redaction decisions",
    "governance permissions",
    "support diagnostics permission",
    "legal-hold checks",
    "audit export permission",
    "retention policy",
    "safe redaction",
    "no new HTTP route"
)

Write-Host "Rates Batch 14 targeted static checks passed."
