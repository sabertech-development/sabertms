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
    "operational_queue_workflow_context",
    "finance_rate_operational_queue_workflow_context",
    "rate owner workload queue",
    "team queue",
    "renewal calendar",
    "expiring-soon alerts",
    "renewal-due alerts",
    "wrong-rate dispute flow",
    "contract renewal workflow",
    "rate request workflow",
    "pricing review task creation",
    "duplicate as draft",
    "create from load",
    "create from quote",
    "create from tender",
    "owner_reassignment_watchers",
    "renewal_state",
    "blocked_reasons",
    "task_links",
    "dispute_links",
    "safe_next_actions",
    "bulk_renew_preview",
    "bulk_expire_preview",
    "bulk_replace_preview",
    "bulk_owner_assignment_preview",
    "task_workflow_permissions_required",
    "closed_period_protection",
    "server_side_redaction"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Operational queues and workflows",
    "Rate owner workload queue",
    "Team queue",
    "Renewal calendar",
    "Expiring-soon alerts",
    "Renewal-due alerts",
    "Wrong-rate dispute flow",
    "Contract renewal workflow",
    "Rate request workflow",
    "Pricing review task creation",
    "Duplicate as draft",
    "Create from load",
    "Create from quote",
    "Create from tender",
    "Owner / reassignment / watchers",
    "Bulk renew preview",
    "Bulk expire preview",
    "Bulk replace preview",
    "Bulk owner assignment preview",
    "Closed-period protection",
    "Workflow redaction"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 12 operational queues and user workflows contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "operational_queue_workflow_context",
    "rate owner workload queue",
    "team queue",
    "renewal calendar",
    "wrong-rate dispute flow",
    "contract renewal workflow",
    "rate request workflow",
    "pricing review task creation",
    "duplicate as draft",
    "create from load",
    "create from quote",
    "create from tender",
    "bulk renew",
    "bulk expire",
    "bulk replace",
    "owner assignment",
    "task/workflow permissions",
    "closed-period protection",
    "server-side redaction",
    "no new HTTP route"
)

Write-Host "Rates Batch 12 targeted static checks passed."
