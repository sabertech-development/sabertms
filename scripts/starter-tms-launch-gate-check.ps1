$ErrorActionPreference = "Stop"

$RequiredFiles = @(
    "docs/starter-tms-production-launch-gate.md",
    "docs/starter-push-incident-runbook.md",
    "docs/starter-production-seed-data-policy.md",
    "scripts/starter-tms-live-smoke.ps1",
    "scripts/starter-tms-launch-gate-check.ps1",
    "apiroutes.md"
)

$ForbiddenCustomerVisibleTerms = @(
    "raw API labels",
    "provider payload",
    "webhook",
    "stack trace",
    "SQL",
    "Stripe secret",
    "price id",
    "internal entitlement",
    "Feature Library",
    "direct /loads",
    "direct /load-boards",
    "direct /documents",
    "direct /tasks",
    "IBM",
    "Docker",
    "commit",
    "git push",
    "deployment",
    "margin",
    "cost",
    "carrier-private note",
    "admin",
    "enterprise-only task",
    "route contract"
)

$PerformanceChecks = @(
    "initial /tms load",
    "panel switching",
    "created-load summary",
    "upload controls",
    "packet export",
    "mobile rendering"
)

$RequiredFragments = @(
    "Starter Production Launch Gate",
    "environment variables",
    "database migrations",
    "Stripe billing configuration",
    "SAFER/FMSCA broker validation configuration",
    "STLoads production target",
    "development@sabertechlogistics.com",
    "file upload/scanning/storage configuration",
    "observability",
    "error monitoring",
    "backups",
    "rollback",
    "final acceptance criteria",
    "forbidden customer-visible terms",
    "performance checks"
)

$Missing = @()
foreach ($File in $RequiredFiles) {
    if (-not (Test-Path $File)) {
        $Missing += "missing file: $File"
    }
}

$Combined = ""
foreach ($File in $RequiredFiles | Where-Object { Test-Path $_ }) {
    $Combined += "`n" + (Get-Content -Raw $File)
}

foreach ($Fragment in $RequiredFragments) {
    if ($Combined -notlike "*$Fragment*") {
        $Missing += "missing launch gate fragment: $Fragment"
    }
}

foreach ($Term in $ForbiddenCustomerVisibleTerms) {
    if ($Combined -notlike "*$Term*") {
        $Missing += "missing forbidden customer-visible terms check: $Term"
    }
}

foreach ($Check in $PerformanceChecks) {
    if ($Combined -notlike "*$Check*") {
        $Missing += "missing performance checks item: $Check"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Starter TMS launch gate contract passed."
