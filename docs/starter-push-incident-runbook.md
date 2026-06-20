# Starter Push Incident Runbook

Use this runbook for Saber Launch Push incidents affecting `GET /api/starter-tms/stloads`, `POST /api/starter-tms/stloads/push`, `queue`, `requeue`, `withdraw`, or `close`.

## Incident Steps

1. Triage severity and customer impact from customer-safe symptoms only.
2. disable push safely by using the Starter/STLoads emergency-stop or provider disable control; do not expose direct load board links to customers.
3. verify the configured STLoads target is exactly `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`.
4. If the target is missing, different, local, staging, preview, demo, or ambiguous, keep push disabled and fail closed.
5. Inspect redacted push audit evidence for company, load id, bid number, broker contact, action, idempotency key, stable error, and timestamp.
6. Do not inspect or share raw STLoads payloads, provider credentials, carrier-private notes, margin, cost, SQL, stack traces, IBM, Docker, commit, git push, or deployment behavior with customers.
7. retry/requeue safely only through `POST /api/starter-tms/stloads/requeue` with CSRF and idempotency.
8. withdraw/close safely only through `POST /api/starter-tms/stloads/withdraw` or `POST /api/starter-tms/stloads/close` with CSRF and idempotency.
9. contact STLoads support with redacted evidence and the approved production target only.
10. Communicate customer-safe status through `development@sabertechlogistics.com`.
11. Restore service only after target verification, redacted audit review, successful safe retry/requeue or clear customer-safe explanation, and smoke verification.
12. restore service without changing the production Code Engine target.

## Rollback And Recovery

- Keep create load, tracking, documents, follow-ups, plan, and support available when push is disabled.
- Use customer-safe labels: Ready to post, Queue to STLoads, Posted, Push failed, Retry, Withdraw, Close, Missing broker contact, and Missing bid number.
- If restore fails, leave push disabled, document the stable error, and route customers to `development@sabertechlogistics.com`.
