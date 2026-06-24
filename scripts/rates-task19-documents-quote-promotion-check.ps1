$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/promote-quote", post(promote_finance_rate_quote))',
    '"/:rate_id/documents"',
    'async fn get_finance_rate_documents',
    'async fn link_finance_rate_document',
    'async fn promote_finance_rate_quote',
    'FinanceRateDocumentMutation',
    'FinanceRateQuotePromotionRequest',
    'finance_rate_document_reference_required',
    'finance_rate_source_quote_required',
    'finance_rate_quote_promotion_approval_required',
    'rate_sheet',
    'customer_agreement',
    'carrier_agreement',
    'email_approval',
    'quote_source',
    'import_source_file',
    'approval_note',
    'redaction_state',
    'retention_state',
    'legal_hold_state',
    'evidence_required_approval_blockers',
    'missing_evidence_blocks_approval',
    'source_quote_preserved',
    'original_quote_preserved',
    'approval_required_before_reusable',
    'no_silent_contract_conversion'
)

$frontendMarkers = @(
    'Contract and document evidence',
    'Evidence-required approval blockers',
    'Rate sheet',
    'Email evidence',
    'Quote-to-rate promotion',
    'Original quote preserved',
    'No silent contract conversion',
    'Usage limits'
)

$routeMarkers = @(
    'Rates Task 19 documents evidence and quote-to-rate promotion route impact',
    'GET /api/finance/rates/:rate_id/documents',
    'POST /api/finance/rates/:rate_id/documents',
    'POST /api/finance/rates/promote-quote',
    'evidence_required_approval_blockers=true',
    'missing evidence blocks approval',
    'original quote preservation',
    'no_silent_contract_conversion=true',
    'finance_rate_quote_promotion_approval_required'
)

foreach ($marker in $backendMarkers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in $frontendMarkers) {
    if ($frontend -notlike "*$marker*") {
        throw "Missing frontend marker: $marker"
    }
}

foreach ($marker in $routeMarkers) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 19 - Implement Documents, Evidence, And Quote-To-Rate Promotion*") {
    throw "Task 19 still present in rates.md"
}

Write-Host "Rates Task 19 documents and quote promotion check passed."
