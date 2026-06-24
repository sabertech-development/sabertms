$ErrorActionPreference = "Stop"

$repo = Split-Path -Parent $PSScriptRoot
$backend = Get-Content (Join-Path $repo "backend/src/api/finance_rates.rs") -Raw
$frontend = Get-Content (Join-Path $repo "frontend/src/page_frame.rs") -Raw
$routes = Get-Content (Join-Path $repo "apiroutes.md") -Raw

$requiredBackend = @(
  "selected_rate_inspector",
  "finance_rate_inspector_sections_context",
  "finance_rate_action_availability_context",
  "finance_rate_disabled_action_reasons",
  "finance_rate_version_history_summary",
  "finance_rate_documents_evidence_summary",
  "finance_rate_activity_audit_summary",
  "finance_rate_support_details_summary",
  "support_details_collapsed_by_default",
  "restricted_cost_margin_carrier_pay_benchmark_redacted"
)

$requiredFrontend = @(
  "rate-inspector-section-grid",
  "rate-inspector-section",
  "rate-action-group",
  "rate-support-details-collapsed",
  "rate_inspector_sections",
  "rate_action_groups",
  "disabled_reason",
  "Support Details",
  "Activity/Audit",
  "Documents/Evidence"
)

$requiredRoutes = @(
  "selected_rate_inspector",
  "action_availability",
  "disabled_reasons",
  "version_history_summary",
  "documents_evidence_summary",
  "activity_audit_summary",
  "support_details_summary",
  "support_details_collapsed_by_default",
  "restricted_cost_margin_carrier_pay_benchmark_redacted"
)

foreach ($item in $requiredBackend) {
  if ($backend -notlike "*$item*") {
    throw "Missing backend Batch 3 contract: $item"
  }
}

foreach ($item in $requiredFrontend) {
  if ($frontend -notlike "*$item*") {
    throw "Missing frontend Batch 3 contract: $item"
  }
}

foreach ($item in $requiredRoutes) {
  if ($routes -notlike "*$item*") {
    throw "Missing apiroutes Batch 3 contract: $item"
  }
}

Write-Output "Rates Batch 3 static contract passed."
