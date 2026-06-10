$ErrorActionPreference = "Stop"

$sourcePath = "frontend/src/pages/carriers.rs"
$docPath = "docs/carriers-task-consolidation-review.md"
$routesPath = "apiroutes.md"

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (!(Test-Path -LiteralPath $path)) {
        throw "carrier_task_consolidation_missing_file: $path"
    }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routesDoc = Get-Content -LiteralPath $routesPath -Raw

function Assert-Contains {
    param(
        [string]$Content,
        [string]$Needle,
        [string]$ErrorCode
    )

    if (!$Content.Contains($Needle)) {
        throw $ErrorCode
    }
}

$controls = @(
    "carrier_task_consolidation_duplicate_scope_review",
    "carrier_task_consolidation_merge_acceptance_criteria",
    "carrier_task_consolidation_preserve_route_requirements",
    "carrier_task_consolidation_preserve_permission_audit_testing",
    "carrier_task_consolidation_preserve_fraud_payment_compliance_readiness",
    "carrier_task_consolidation_renumbered_list",
    "carrier_task_consolidation_route_impact"
)

$stableErrors = @(
    "carrier_task_consolidation_duplicate_scope_unreviewed",
    "carrier_task_consolidation_acceptance_criteria_lost",
    "carrier_task_consolidation_route_requirements_lost",
    "carrier_task_consolidation_permission_audit_testing_lost",
    "carrier_task_consolidation_readiness_requirement_lost",
    "carrier_task_consolidation_renumbering_missing",
    "carrier_task_consolidation_route_impact_missing"
)

$auditOperations = @(
    "carrier_task_consolidation_duplicate_scope_reviewed",
    "carrier_task_consolidation_acceptance_criteria_preserved",
    "carrier_task_consolidation_routes_preserved",
    "carrier_task_consolidation_permission_audit_testing_preserved",
    "carrier_task_consolidation_readiness_preserved",
    "carrier_task_consolidation_renumbering_reviewed",
    "carrier_task_consolidation_route_impact_documented"
)

$sourceTerms = @(
    "CarrierTaskConsolidationPolicy",
    "CarrierTaskConsolidationReview",
    "carrier_task_consolidation_policies",
    "carrier_task_consolidation_reviews",
    "carrier_task_consolidation_review_is_complete",
    "carrier_task_consolidation_rows",
    "carrier_task_consolidation_contract_preserves_routes_permissions_audit_testing_and_readiness",
    "review_key",
    "review_area",
    "reviewed_scope",
    "merge_decision",
    "preserved_requirements",
    "renumbering_rule",
    "production_blocker",
    "route_impact"
)

$reviewAreas = @(
    "duplicate and overlapping scope review",
    "merged repeated requirements",
    "route requirements preserved",
    "permission, audit, and testing requirements preserved",
    "fraud/payment, compliance, and production-readiness requirements preserved",
    "renumbering review"
)

$taskTerms = @(
    "Review all Carrier tasks for duplicate or overlapping scope",
    "Merge repeated requirements without losing acceptance criteria",
    "Preserve route, permission, audit, testing, fraud/payment, compliance, and production-readiness requirements",
    "Renumber the task list after consolidation"
)

$routes = @(
    "/carriers",
    "/carriers/:carrier_id",
    "/carriers/:carrier_id/performance",
    "GET /api/carriers",
    "GET /api/carriers/export",
    "POST /api/carriers",
    "POST /api/carriers/import",
    "POST /api/carriers/import/validate",
    "GET /api/carriers/:id",
    "PATCH /api/carriers/:id",
    "GET /api/carriers/:id/contacts",
    "POST /api/carriers/:id/contacts",
    "PATCH /api/carriers/:id/contacts/:contact_id",
    "GET /api/carriers/:id/documents",
    "POST /api/carriers/:id/documents",
    "GET /api/carriers/:id/compliance",
    "PUT /api/carriers/:id/compliance",
    "GET /api/carriers/:id/insurance",
    "PUT /api/carriers/:id/insurance",
    "GET /api/carriers/:id/authority",
    "PUT /api/carriers/:id/authority",
    "GET /api/carriers/:id/lanes",
    "POST /api/carriers/:id/lanes",
    "PATCH /api/carriers/:id/lanes/:lane_id",
    "GET /api/carriers/:id/performance",
    "GET /api/carriers/:id/rates",
    "PUT /api/carriers/:id/rates",
    "GET /api/carriers/:id/packet",
    "PUT /api/carriers/:id/packet",
    "GET /api/carriers/:id/onboarding",
    "POST /api/carriers/:id/onboarding/actions",
    "GET /api/carriers/:id/approval",
    "POST /api/carriers/:id/approval",
    "GET /api/carriers/:id/block",
    "POST /api/carriers/:id/block",
    "POST /api/carriers/:id/block/restore",
    "POST /api/carriers/:id/restore",
    "GET /api/carriers/:id/load-history",
    "GET /api/carriers/:id/tender-history",
    "GET /api/carriers/:id/communication-history",
    "GET /api/carriers/:id/tasks",
    "POST /api/carriers/:id/tasks",
    "GET /api/carriers/:id/duplicate-candidates",
    "POST /api/carriers/:id/duplicate-review",
    "POST /api/carriers/:id/merge",
    "GET /api/carriers/:id/claims-incidents",
    "PUT /api/carriers/:id/claims-incidents"
)

foreach ($term in $sourceTerms + $controls + $stableErrors + $auditOperations + $reviewAreas + $taskTerms) {
    Assert-Contains -Content $source -Needle $term -ErrorCode "carrier_task_consolidation_source_missing:$term"
}

foreach ($term in @("Carrier Task Consolidation Review") + $controls + $stableErrors + $auditOperations + $reviewAreas + $taskTerms + @($sourceTerms | Select-Object -First 6)) {
    Assert-Contains -Content $doc -Needle $term -ErrorCode "carrier_task_consolidation_doc_missing:$term"
}

foreach ($term in $controls + $stableErrors + $auditOperations + $reviewAreas + $taskTerms + @("Carrier task consolidation review is documented", "docs/carriers-task-consolidation-review.md", "scripts/carriers-task-consolidation-check.ps1", "CarrierTaskConsolidationPolicy", "carrier_task_consolidation_rows")) {
    Assert-Contains -Content $routesDoc -Needle $term -ErrorCode "carrier_task_consolidation_routes_doc_missing:$term"
}

foreach ($route in $routes) {
    Assert-Contains -Content $doc -Needle $route -ErrorCode "carrier_task_consolidation_doc_route_missing:$route"
    Assert-Contains -Content $routesDoc -Needle $route -ErrorCode "carrier_task_consolidation_apiroutes_route_missing:$route"
}

if ($routes.Count -ne 47) {
    throw "carrier_task_consolidation_route_count_changed:$($routes.Count)"
}

$routeSectionPattern = "Carrier task consolidation review is documented[\s\S]*?This task consolidation review pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\."
if ($routesDoc -notmatch $routeSectionPattern) {
    throw "carrier_task_consolidation_apiroutes_section_missing"
}

Write-Output "Carriers task consolidation contract passed; route_count=$($routes.Count)"
