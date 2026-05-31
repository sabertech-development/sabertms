param(
    [string]$BaseUrl = "http://127.0.0.1:3000"
)

$ErrorActionPreference = "Stop"

$steps = @(
    "Open Tracking and verify backend records only",
    "Filter stale tracking",
    "Create check call",
    "Update ETA",
    "Update location",
    "Mark milestone",
    "Create and resolve exception",
    "Send customer-safe update",
    "Create related task",
    "Retry GPS/provider integration",
    "Export current view",
    "Verify audit evidence",
    "Admin reviews provider health, overrides, outbox, privacy"
)

Write-Output "Tracking operator acceptance: $BaseUrl"
foreach ($step in $steps) {
    Write-Output "[ ] $step"
}

Write-Output "Record pass/fail evidence for dispatcher, tracking specialist, supervisor, and admin before production signoff."
