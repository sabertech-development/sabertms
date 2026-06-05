Customer account health is a computed `account_health` object returned by
`GET /api/customers/:id`. It adds no separate mutation route and no database
migration because health scoring is calculated from existing customer source
records at read time.

Health scoring starts from a neutral score and applies weighted factors for
credit state, service SLA, tender performance, claims, disputes, missing setup,
communication failures, and volume trend. Each factor includes a status, score
impact, evidence, `source_href`, and `source_record_ids` so operators can trace
the health score back to source records.

The `/customers` browser route shows Account Health in the inspector and an
Account Health table with factor status, score impact, source records, and
evidence. Source links point to billing, scorecard, claims, invoice disputes,
data quality, notification audit, and related customer sections.

Account health is read-only. The model does not send notifications, mutate
loads, deploy to IBM, publish to STLoads, or create external side effects.
