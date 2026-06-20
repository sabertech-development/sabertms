param(
    [string]$BaseUrl = "https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"
)

$ErrorActionPreference = "Stop"

$Route = "$($BaseUrl.TrimEnd('/'))/tms"
$Steps = @(
    "Sign in",
    "Confirm plan/trial",
    "Complete readiness/settings",
    "Estimate mileage",
    "Create a load",
    "View summary",
    "Push or queue",
    "View tracking",
    "Upload a document",
    "Export packet",
    "Complete a follow-up",
    "Manage plan",
    "Open support",
    "Log out"
)

Write-Output "Starter TMS live smoke route: $Route"
Write-Output "Run this smoke in a permitted production test tenant. Do not use demo loads or fake billing data."
foreach ($Step in $Steps) {
    Write-Output "[ ] $Step"
}

Write-Output "Expected support fallback: development@sabertechlogistics.com"
Write-Output "Expected STLoads target: https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/"
Write-Output "Pass only when /tms completes every listed step without forbidden customer-visible internals."
