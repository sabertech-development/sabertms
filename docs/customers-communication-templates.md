# Customer communication templates

Customer communication templates store customer-specific approved language for
tracking updates, tender responses, document requests, billing notices, and
escalation notices. Templates are stored in `customer_communication_templates`
and are scoped by `company_name` and `customer_id`.

## Routes

`GET /api/customers/:id/communication-templates` returns customer-specific
templates. Restricted merge fields and restricted content are redacted unless
the operator has notification-content, billing, credit, invoice, or admin
permission.

`PUT /api/customers/:id/communication-templates` replaces the customer template
set with CSRF and idempotency protection. Template fields include key, name,
type, channel, subject template, body template, merge fields, restricted merge
fields, approval status, active state, and notes.

## Approval

The approval before template activation contract is required. Templates cannot be active
unless `approval_status` is `approved`. Approved templates record the approving
actor and approval timestamp. Draft, pending approval, rejected, and retired
templates remain inactive.

## Redaction

Restricted merge fields cover sensitive values such as billing, credit, invoice,
private contact, financial, or internal escalation values. Operators without the
required permission cannot save restricted merge fields and receive
`customer_communication_template_restricted_field_forbidden`. Read responses
redact restricted template subject, body, and restricted merge field names when
permission is missing.

## Audit

Successful writes record `customer_communication_templates_update` with before
and after templates, active count, approval count, template types, restricted
merge field count, actor, company, idempotency key, and correlation id.

## Non-Goals

This workflow stores templates only. It does not send customer messages, publish
to STLoads, deploy to IBM, or mutate external notification providers.
