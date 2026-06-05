Customer churn risk is a computed `churn_risk` object returned by
`GET /api/customers/:id`. It adds no separate mutation route and no database
migration because churn risk mapping is calculated from existing customer source
records at read time.

Churn risk mapping scores declining volume, poor service, disputes, claims,
failed tenders, and account inactivity. Each reason includes severity, score
impact, evidence, `source_href`, and `source_record_ids` so operators can trace
the at-risk state back to source records.

The model returns score, risk state, `at_risk`, `at_risk_reason`, reason rows,
and `account_owner_task_ids`. Account owner tasks link at-risk customers to open
retention or account-owner work already present in the customer task list.

The `/customers` browser route shows Churn Risk in the inspector and a Churn
Risk table with reasons, source records, score impact, and account owner tasks.
The model is read-only and does not send notifications, mutate loads, deploy to
IBM, publish to STLoads, or create external side effects.
