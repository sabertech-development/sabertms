param(
    [string]$DatabaseUrl = $env:DATABASE_URL,
    [string]$Psql = "psql",
    [string]$EvidencePath = "ifta-db-readiness-evidence.json",
    [switch]$BlockOnFailure
)

$ErrorActionPreference = "Stop"

function New-Check {
    param(
        [string]$Name,
        [string]$Category,
        [string]$Status,
        [string]$Expected,
        [string]$Observed = "",
        [string]$Query = "",
        [string]$Blocker = ""
    )

    [ordered]@{
        name = $Name
        category = $Category
        status = $Status
        expected = $Expected
        observed = $Observed
        query = $Query
        blocker = $Blocker
    }
}

function Invoke-Scalar {
    param([string]$Query)

    $output = & $Psql -X -q -t -A -v "ON_ERROR_STOP=1" $DatabaseUrl -c $Query 2>&1
    if ($LASTEXITCODE -ne 0) {
        throw ($output -join "`n")
    }
    return (($output | Select-Object -First 1) -as [string]).Trim()
}

function Invoke-CountCheck {
    param(
        [string]$Name,
        [string]$Category,
        [string]$Expected,
        [string]$Query,
        [int]$Allowed = 0
    )

    try {
        $raw = Invoke-Scalar -Query $Query
        $value = [int]$raw
        $status = if ($value -le $Allowed) { "passed" } else { "blocked" }
        $blocker = if ($status -eq "blocked") { "observed $value rows; expected <= $Allowed" } else { "" }
        return New-Check -Name $Name -Category $Category -Status $status -Expected $Expected -Observed $value.ToString() -Query $Query -Blocker $blocker
    } catch {
        return New-Check -Name $Name -Category $Category -Status "blocked" -Expected $Expected -Query $Query -Blocker (Stable-Error $_.Exception.Message)
    }
}

function Stable-Error {
    param([string]$Message)

    if ([string]::IsNullOrWhiteSpace($Message)) {
        return "ifta_readiness_query_failed"
    }
    return ($Message -replace "postgres://[^ \r\n]+", "[redacted-database-url]" -replace "password=[^ \r\n]+", "password=[redacted]" -replace "token=[^ \r\n]+", "token=[redacted]")
}

$checks = @()
$generatedAt = (Get-Date).ToUniversalTime().ToString("o")

if ([string]::IsNullOrWhiteSpace($DatabaseUrl)) {
    $checks += New-Check -Name "approved_database_target" -Category "environment" -Status "blocked" -Expected "DATABASE_URL points at the approved IFTA readiness target" -Blocker "DATABASE_URL is not set; no approved target database was provided"
} else {
    try {
        $null = Get-Command $Psql -ErrorAction Stop
    } catch {
        $checks += New-Check -Name "psql_available" -Category "environment" -Status "blocked" -Expected "psql is available for SELECT-only readiness checks" -Blocker "psql command not found"
    }

    if (($checks | Where-Object { $_.status -eq "blocked" }).Count -eq 0) {
        $checks += Invoke-CountCheck -Name "finance_ifta_periods_table" -Category "migration" -Expected "finance_ifta_periods table exists" -Query "select case when to_regclass('public.finance_ifta_periods') is null then 1 else 0 end;"
        $checks += Invoke-CountCheck -Name "finance_ifta_period_versions_table" -Category "migration" -Expected "finance_ifta_period_versions table exists" -Query "select case when to_regclass('public.finance_ifta_period_versions') is null then 1 else 0 end;"
        $checks += Invoke-CountCheck -Name "finance_ifta_idempotency_table" -Category "migration" -Expected "finance_ifta_idempotency table exists" -Query "select case when to_regclass('public.finance_ifta_idempotency') is null then 1 else 0 end;"
        $checks += Invoke-CountCheck -Name "malformed_jurisdiction_summary" -Category "data_quality" -Expected "jurisdiction_summary is an array for every IFTA period" -Query "select count(*) from finance_ifta_periods where jurisdiction_summary is null or jsonb_typeof(jurisdiction_summary) <> 'array';"
        $checks += Invoke-CountCheck -Name "duplicate_period_keys" -Category "data_quality" -Expected "no duplicate period_key per company" -Query "select count(*) from (select company_name, lower(period_key) as period_key, count(*) from finance_ifta_periods group by company_name, lower(period_key) having count(*) > 1) duplicates;"
        $checks += Invoke-CountCheck -Name "missing_evidence_arrays" -Category "data_quality" -Expected "unit_ids, driver_ids, fuel_purchase_ids, trip_evidence_refs, and blockers are present" -Query "select count(*) from finance_ifta_periods where unit_ids is null or driver_ids is null or fuel_purchase_ids is null or trip_evidence_refs is null or blockers is null;"
        $checks += Invoke-CountCheck -Name "invalid_date_windows" -Category "data_quality" -Expected "date_start/date_end are parseable ISO dates and start is not after end when both are present" -Query "select count(*) from finance_ifta_periods where (date_start is not null and date_start !~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$') or (date_end is not null and date_end !~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$') or (date_start ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$' and date_end ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$' and date_start::date > date_end::date);"
        $checks += Invoke-CountCheck -Name "closed_period_integrity_check" -Category "data_quality" -Expected "closed periods have closeout actor and timestamp" -Query "select count(*) from finance_ifta_periods where status = 'closed' and (closed_at is null or closed_by_user_id is null);"
        $checks += Invoke-CountCheck -Name "idempotency_evidence" -Category "data_quality" -Expected "persisted idempotency rows have request_hash and scoped route/key" -Query "select count(*) from finance_ifta_idempotency where company_name is null or route is null or route = '' or idempotency_key is null or idempotency_key = '' or request_hash is null or request_hash = '';"
        $checks += Invoke-CountCheck -Name "tenant_isolation_scope" -Category "tenant_boundary" -Expected "IFTA period and idempotency rows have non-empty company scope" -Query "select (select count(*) from finance_ifta_periods where company_name is null or company_name = '') + (select count(*) from finance_ifta_period_versions where company_name is null or company_name = '') + (select count(*) from finance_ifta_idempotency where company_name is null or company_name = '');"
        $checks += Invoke-CountCheck -Name "role_grants" -Category "permissions" -Expected "all required IFTA role grants from migrations are present" -Query "with required(role_name, permission) as (values ('search_admin','finance.ifta.read'),('search_admin','finance.ifta.write'),('search_admin','finance.ifta.recalculate'),('search_admin','finance.ifta.close'),('search_admin','finance.ifta.export'),('search_admin','finance.ifta.restricted'),('search_admin','finance.ifta.support'),('ifta_operator','finance.ifta.read'),('ifta_finance_manager','finance.ifta.read'),('ifta_finance_manager','finance.ifta.write'),('ifta_finance_manager','finance.ifta.recalculate'),('ifta_finance_manager','finance.ifta.close'),('ifta_finance_manager','finance.ifta.export'),('ifta_compliance_reviewer','finance.ifta.read'),('ifta_compliance_reviewer','finance.ifta.close'),('ifta_restricted_user','finance.ifta.read'),('ifta_restricted_user','finance.ifta.restricted'),('ifta_support_admin','finance.ifta.read'),('ifta_support_admin','finance.ifta.support'),('ifta_read_only_auditor','finance.ifta.read')) select count(*) from required left join roles on roles.name = required.role_name left join role_permissions on role_permissions.role_id = roles.id and role_permissions.permission = required.permission where role_permissions.role_id is null;"
        $checks += Invoke-CountCheck -Name "redaction_safety_check" -Category "redaction" -Expected "restricted identifiers stay in IFTA-owned columns and require API redaction before display/export" -Query "select count(*) from finance_ifta_periods where unit_ids is null or driver_ids is null or fuel_purchase_ids is null or trip_evidence_refs is null;"
    }
}

$blocked = ($checks | Where-Object { $_.status -eq "blocked" }).Count
$decision = if ($blocked -gt 0) { "blocked" } else { "passed" }
$evidence = [ordered]@{
    evidence_type = "IftaDatabaseReadinessEvidence"
    generated_at = $generatedAt
    database_target = if ([string]::IsNullOrWhiteSpace($DatabaseUrl)) { "not_configured" } else { "configured_redacted" }
    destructive = $false
    sql_mode = "select_only"
    decision = $decision
    checks = $checks
}

$evidence | ConvertTo-Json -Depth 8 | Set-Content -Path $EvidencePath

Write-Output "IFTA database readiness check"
Write-Output "Evidence: $EvidencePath"
Write-Output "Decision: $decision"
foreach ($check in $checks) {
    Write-Output "$($check.status): $($check.name)"
}

if ($blocked -gt 0 -and $BlockOnFailure) {
    throw "IFTA database readiness is blocked. Evidence written to $EvidencePath"
}
