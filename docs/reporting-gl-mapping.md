# Reporting GL Coding And Account Mapping Coverage

Task 43 adds reporting visibility for GL coding and account mapping.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/gl-mapping`

## Accounting Contract

The GL mapping contract covers GL account, department, cost center, entity, location, product/service code, and external accounting code visibility where permission allows.

## Mapped Records

Invoice line items, adjustments, credits, payments, and write-offs map to accounting dimensions. Run snapshots preserve mapping state, dimension set, mapped record type, export reconciliation state, unmapped reason, and permission state.

## Redaction And Exports

Internal GL mappings are redacted without restricted permission. Export governance reconciles mapped and unmapped accounting dimensions to accounting exports and sync reconciliation evidence.

## Targeted Evidence

- `scripts/reporting-task43-gl-mapping-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_43_gl_mapping`
