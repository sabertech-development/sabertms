# Customer Lane Profitability

Customer detail responses include computed Lane Profitability rows in `lane_profitability` on `GET /api/customers/:id`.

Each row shows the lane key, origin, destination, volume, average margin, accessorial impact, claims impact, dispute impact, a pricing workflow link, a contract link, and `financial_restricted`.

Financial values are permissioned. Users without rate, billing, invoice, accounting, or customer admin access receive operational lane volume and workflow links while the API and UI redact financial fields.

The browser customer inspector renders a Lane Profitability table for pricing and account teams. Pricing workflow links route users toward lane review, and contract links route users to the customer contract section.

Source data comes from company-scoped loads plus linked customer claims and invoice disputes. When durable margin or accessorial source data is not available, average margin and accessorial impact remain empty rather than displaying estimated values.
