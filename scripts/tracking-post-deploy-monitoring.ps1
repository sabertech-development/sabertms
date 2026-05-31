param(
    [string]$BaseUrl = "http://127.0.0.1:3000"
)

$signals = @(
    "route error rate",
    "query latency",
    "mutation failures",
    "stale tracking spike",
    "no GPS spike",
    "GPS provider failures",
    "customer update failures",
    "STLoads visibility failures",
    "export failures",
    "outbox pending retry dead-letter"
)

Write-Output "Tracking post-deploy monitoring: $BaseUrl"
Write-Output "First hour"
foreach ($signal in $signals) {
    Write-Output "[ ] $signal"
}
Write-Output "First day"
Write-Output "[ ] provider health trend"
Write-Output "[ ] manual override volume"
Write-Output "[ ] customer visibility/privacy audit review"
