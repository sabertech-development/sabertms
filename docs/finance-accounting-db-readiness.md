# Finance Accounting Database Readiness

Status: blocked_without_approved_database_target

Rerun command:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/financial-accounting-db-readiness.ps1
```

Scope:
- SELECT-only checks only.
- No fake/demo rows.
- No destructive writes.
- No database URL, credential, token, raw SQL error, restricted financial value, or cross-company data may be printed.

Readiness checks:
- Migration/table presence for Accounting invoice data.
- Migration/table presence for Accounting invoice version data.
- Export/audit evidence through `search_audit_log`.
- Duplicate invoice numbers per company.
- Invalid date windows.
- Missing customer/load links.
- Orphan payments.
- Orphan adjustments.
- Invalid amount signs.
- Bad currency values.
- Dispute integrity.
- Paid/closed invoice immutability.
- Role grants.
- Tenant company scope.
- Restricted-field redaction safety.

Current blocker:
- DATABASE_URL is not configured for an approved Accounting SELECT-only readiness target in this workspace.

Owner:
- Database owner.
- Finance/accounting owner.
- Security/compliance owner for redaction and role-grant review.

Remediation:
- Provide an approved company-scoped production-readiness database target through environment configuration.
- Run the readiness script.
- Attach the sanitized output to this evidence file.
- Resolve any failed check before Accounting production freeze.
