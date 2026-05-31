param(
    [string]$BaseUrl = "http://127.0.0.1:3000",
    [int]$ListP95Ms = 800,
    [int]$DashboardP95Ms = 800,
    [int]$ExportStartP95Ms = 1500
)

$ErrorActionPreference = "Stop"

$targets = @(
    @{ Name = "tracking-list"; Url = "$BaseUrl/api/loadboard/loads/tracking?limit=100"; Limit = $ListP95Ms },
    @{ Name = "tracking-dashboard"; Url = "$BaseUrl/api/loadboard/loads/tracking/dashboard"; Limit = $DashboardP95Ms },
    @{ Name = "tracking-export"; Url = "$BaseUrl/api/loadboard/loads/tracking/export"; Limit = $ExportStartP95Ms }
)

foreach ($target in $targets) {
    $elapsed = Measure-Command {
        try {
            Invoke-WebRequest -Uri $target.Url -Method GET -UseBasicParsing | Out-Null
        } catch {
            throw "$($target.Name) failed: $($_.Exception.Message)"
        }
    }
    if ($elapsed.TotalMilliseconds -gt $target.Limit) {
        throw "$($target.Name) exceeded target: $([int]$elapsed.TotalMilliseconds)ms > $($target.Limit)ms"
    }
}

Write-Output "Tracking performance targets passed"
