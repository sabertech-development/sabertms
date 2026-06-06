# Customer Knowledge Base Attachments

Customer knowledge base attachments store tenant-scoped links in `customer_knowledge_base_attachments` from `backend/migrations/0247_customer_knowledge_base_attachments.sql`. Customer detail returns `knowledge_base_attachments`, and focused routes expose `GET /api/customers/:id/knowledge-base-attachments` and `PUT /api/customers/:id/knowledge-base-attachments`.

Each attachment links a same-company `Documents` record to the customer with an attachment type for `SOPs`, `contracts`, `routing guides`, `onboarding docs`, `compliance docs`, or `customer instructions`. The customer inspector shows Knowledge Base rows with the attachment category, Documents link, access state, and notes.

Sensitive attachments are permission-gated by `customers.knowledge_base_attachments.sensitive`, `customers.admin`, or `search.admin`. Reads without that permission return the attachment as restricted and redact sensitive file metadata, labels, and notes. Writes containing sensitive attachments return `customer_knowledge_base_attachment_sensitive_forbidden` unless the actor has the sensitive permission.

Writes require customer update permission, CSRF `customers.v1`, idempotency, duplicate protection, same-company Documents scope validation, valid attachment types, and bounded attachment count. Stable errors include `customer_knowledge_base_attachments_query_failed`, `customer_knowledge_base_attachments_update_failed`, `customer_knowledge_base_attachments_audit_failed`, `customer_knowledge_base_attachment_document_not_found`, `invalid_customer_knowledge_base_attachment_type`, `duplicate_customer_knowledge_base_attachment`, `too_many_customer_knowledge_base_attachments`, and `customer_knowledge_base_attachment_sensitive_forbidden`.

Successful changes write `customer_knowledge_base_attachments_update` audit evidence through `write_customer_knowledge_base_attachments_audit` and `customer_knowledge_base_attachments_audit_event`, including before and after attachment snapshots, Documents links, attachment type counts, sensitive attachment counts, and permission-gate evidence.
