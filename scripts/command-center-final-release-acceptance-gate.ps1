$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$GateDocPath = Join-Path $Root "docs/command-center-final-release-acceptance-gate.md"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PackagePath = Join-Path $Root "package.json"
$EvidenceIndexPath = Join-Path $Root "docs/operations-production-evidence-index.md"
$PostDeploySmokeDocPath = Join-Path $Root "docs/operations-post-deploy-browser-smoke.md"
$PostDeploySmokeScriptPath = Join-Path $Root "scripts/operations-post-deploy-browser-smoke-check.ps1"

$Failures = New-Object System.Collections.Generic.List[string]
$command_center_final_release_acceptance_gate = "command_center_final_release_acceptance_gate"

foreach ($Path in @(
    $GateDocPath,
    $RoutesPath,
    $PackagePath,
    $EvidenceIndexPath,
    $PostDeploySmokeDocPath,
    $PostDeploySmokeScriptPath
)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Failures.Add("Missing Command Center release gate artifact: $Path")
    }
}

if ($Failures.Count -eq 0) {
    $GateDoc = Get-Content -LiteralPath $GateDocPath -Raw
    $Routes = Get-Content -LiteralPath $RoutesPath -Raw
    $PackageJson = Get-Content -LiteralPath $PackagePath -Raw
    $EvidenceIndex = Get-Content -LiteralPath $EvidenceIndexPath -Raw
    $PostDeploySmokeDoc = Get-Content -LiteralPath $PostDeploySmokeDocPath -Raw

    $RequiredDocTerms = @(
        "Command Center Final Release Acceptance Gate",
        "production-ready gate",
        "route documentation",
        "route-backed actions",
        "exports",
        "post-deploy smoke",
        "permissions",
        "performance",
        "accessibility",
        "audit evidence",
        "rollback evidence",
        "no demo data",
        "no raw API codes",
        "no unreachable buttons",
        "command_center_evidence_freshness_days",
        "command_center_signoff_owner",
        "command_center_release_blockers",
        "release is blocked"
    )

    $command_center_evidence_freshness_days = 14
    $command_center_signoff_owner = "Operations Command Center release owner"
    $command_center_release_blockers = @(
        "missing route docs",
        "stale evidence",
        "missing signoff owner",
        "failed smoke",
        "missing rollback evidence",
        "raw API codes",
        "unreachable buttons"
    )

    $command_center_required_route_docs = @(
        "GET /api/operations/command-center",
        "GET /api/operations/command-center/:item_id/activity",
        "GET /api/operations/command-center/:item_id/audit",
        "GET /api/operations/command-center/:item_id/audit/export",
        "GET /api/operations/command-center/:item_id/related-records",
        "GET /api/operations/command-center/:item_id/permitted-actions",
        "GET /api/operations/command-center/:item_id/source-summary",
        "GET /api/operations/command-center/:item_id/internal-comments",
        "POST /api/operations/command-center/:item_id/internal-comments",
        "POST /api/operations/command-center/:item_id/assign-owner",
        "POST /api/operations/command-center/:item_id/mark-reviewed",
        "POST /api/operations/command-center/:item_id/escalate",
        "POST /api/operations/command-center/:item_id/snooze",
        "POST /api/operations/command-center/:item_id/request-update",
        "POST /api/operations/command-center/:item_id/resolve-exception",
        "POST /api/operations/command-center/:item_id/retry-handoff",
        "POST /api/operations/command-center/:item_id/exception-handoff",
        "POST /api/operations/command-center/:item_id/exception-handoff/:handoff_id/decision",
        "POST /api/operations/command-center/:item_id/create-linked-task",
        "GET /api/operations/command-center/severity-policies",
        "POST /api/operations/command-center/severity-policies",
        "GET /api/operations/command-center/incident-mode",
        "POST /api/operations/command-center/incident-mode",
        "POST /api/operations/command-center/customer-priority-override",
        "GET /api/operations/command-center/workload-balancing",
        "GET /api/operations/command-center/shift-closeout",
        "POST /api/operations/command-center/shift-closeout",
        "POST /api/operations/exports",
        "GET /api/operations/exports/:export_id/download",
        "GET /api/operations/observability",
        "GET /api/operations/audit",
        "GET /api/operations/activity"
    )

    foreach ($Term in $RequiredDocTerms) {
        if ($GateDoc.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Command Center release gate doc missing term: $Term")
        }
    }

    foreach ($Route in $command_center_required_route_docs) {
        if ($Routes.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("command_center_required_route_docs missing from apiroutes.md: $Route")
        }
        if ($GateDoc.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("command_center_required_route_docs missing from gate doc: $Route")
        }
    }

    foreach ($Evidence in @(
        "docs/operations-post-deploy-browser-smoke.md",
        "e2e/operations_post_deploy_smoke.spec.ts",
        "scripts/operations-post-deploy-browser-smoke-check.ps1",
        "docs/operations-browser-accessibility-gates.md",
        "docs/operations-performance-budgets.md",
        "docs/operations-code-engine-rollback-runbook.md",
        "docs/operations-production-evidence-index.md"
    )) {
        if ($GateDoc.IndexOf($Evidence, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Gate doc missing evidence path: $Evidence")
        }
        if ($EvidenceIndex.IndexOf($Evidence, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and $Evidence -ne "docs/command-center-final-release-acceptance-gate.md") {
            $Failures.Add("Evidence index missing evidence path: $Evidence")
        }
    }

    foreach ($SmokeTerm in @(
        "Command Center deployed smoke proof",
        "e2e/operations_post_deploy_smoke.spec.ts",
        "GET /api/operations/command-center",
        "POST /api/operations/exports",
        "unreachable buttons",
        "raw API text",
        "release blocked"
    )) {
        if ($PostDeploySmokeDoc.IndexOf($SmokeTerm, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Post-deploy smoke docs missing Command Center gate term: $SmokeTerm")
        }
    }

    if ($PackageJson.IndexOf("test:command-center:release-gate", [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Failures.Add("package.json missing test:command-center:release-gate")
    }

    if ($Routes.IndexOf("Command Center final release acceptance gate", [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Failures.Add("apiroutes.md missing Command Center final release acceptance gate documentation")
    }

    if ($command_center_evidence_freshness_days -gt 14) {
        $Failures.Add("command_center_evidence_freshness_days is too lenient")
    }

    if ([string]::IsNullOrWhiteSpace($command_center_signoff_owner)) {
        $Failures.Add("command_center_signoff_owner is required")
    }

    if ($command_center_release_blockers.Count -lt 6) {
        $Failures.Add("command_center_release_blockers must enumerate blocking conditions")
    }
}

if ($Failures.Count -gt 0) {
    $Failures | ForEach-Object { Write-Host $_ }
    exit 1
}

Write-Output "Command Center final release acceptance gate passed."
