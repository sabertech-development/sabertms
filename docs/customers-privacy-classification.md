# Customer Privacy Classification

Customer privacy classification defines the production redaction contract for customer fields. The classification contract is stored in `customer_privacy_classification_rules` by `backend/migrations/0181_customer_privacy_classification.sql` and is exposed through `GET /api/customers/:id` and `GET /api/customers/:id/privacy-classification`.

Supported classifications are public, internal, sensitive, financial, contact, and credential-adjacent. Each rule names the customer field, the surfaces it applies to, the permission required to view the value, the redacted placeholder, and whether audit, search, and export evidence must be redacted.

The backend classification helpers are used by customer list, detail, export, audit, activity, and search-facing summaries. Restricted contact, financial, sensitive, and credential-adjacent fields remain redacted when permission is missing. Customer detail returns `privacy_classifications` so frontend and release review can show which fields are protected and why.

This feature adds no IBM deployment route, external publication route, or STLoads mutation path. Run `scripts/customers-privacy-classification-check.ps1` after changing classification storage, helper rules, route documentation, frontend rendering, audit redaction, search redaction, export redaction, or rollback classification.
