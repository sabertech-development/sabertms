# Load Boards Carrier Response Workflow

Load Boards carrier response workflow defines how the Load Boards tab handles STLoads offers, counteroffers, accept, reject, expired responses, duplicate carrier interest, and operator follow-up state. Carrier response workflow remains the operator-facing contract for marketplace response decisions. STLoads remains the load board of record for marketplace response state; Saber TMS owns operator review, local audit, follow-up tasks, and safe handoff intent.

## Route Surface

- `/load-boards`
- `GET /api/loadboard/stloads/carrier-responses`
- `GET /api/loadboard/stloads/carrier-responses/:id`
- `POST /api/loadboard/stloads/carrier-responses/:id/accept`
- `POST /api/loadboard/stloads/carrier-responses/:id/reject`
- `POST /api/loadboard/stloads/carrier-responses/:id/counter`
- `POST /api/loadboard/stloads/carrier-responses/:id/question`
- `POST /api/loadboard/stloads/carrier-responses/:id/expire`
- `POST /api/loadboard/stloads/carrier-responses/:id/assign-owner`
- `POST /api/loadboard/stloads/carrier-responses/:id/convert-load-work`
- `POST /api/dashboard/actions/create-task`
- `POST /api/loadboard/stloads/webhooks/status`

The full workflow supports view, accept, reject, counter, ask question, expire, assign owner, and convert carrier response into load work where permitted.

## Response States

| State | Operator label | Meaning | Next action |
| --- | --- | --- | --- |
| new_offer | New offer | A carrier has offered on a posted STLoads load. | Review carrier, rate, expiration, and load fit. |
| counteroffer_received | Counteroffer received | A carrier changed price, terms, equipment, timing, or accessorial expectations. | Review the counteroffer and decide accept, reject, or counter. |
| accepted | Accepted | The offer was accepted through the STLoads handoff path. | Confirm booking evidence and update local follow-up if required. |
| rejected | Rejected | The offer was rejected through the STLoads handoff path. | Keep the posting active or create a follow-up task. |
| expired | Expired | The carrier response expired before action. | Create follow-up or leave closed with audit evidence. |
| duplicate_interest | Duplicate interest | The same carrier or related carrier contact submitted overlapping interest for the same load. | Keep one response active and mark the duplicate for review. |
| follow_up_needed | Follow up needed | An operator must call, message, verify, or decide before the response can move forward. | Create or update a local Saber task. |

Normal operators see `New offer`, `Counteroffer received`, `Accepted`, `Rejected`, `Expired`, `Duplicate interest`, and `Follow up needed`. No computer-speak should appear in the standard table, inspector, or action results.

## Table Columns

The carrier response table uses a compact operator workflow layout. Every column must render plain English, operator-safe values from backend-owned response fields. No raw provider codes, No placeholder values, and no invented rows are allowed.

| Column | Backend field | Required behavior |
| --- | --- | --- |
| Carrier | `carrier_name` | Shows the carrier or carrier contact display name available to the operator. Missing carrier data renders `Carrier pending`, not a raw null or provider code. |
| Offer amount | `offer_amount` | Shows the carrier offer amount only when the operator is allowed to view rate information. Restricted users see `Restricted`. |
| Response type | `response_type` | Maps response states to `New offer`, `Counteroffer received`, `Accepted`, `Rejected`, `Expired`, `Duplicate interest`, or `Follow up needed`. |
| Response time | `response_time` | Shows when the response was received or last updated using the operator's display timezone. |
| Expiration | `expires_at` | Shows response deadline, `Expired`, or `No expiration` in plain English. |
| Related load | `related_load` | Shows load number, lane summary, and a safe link back to the Saber load record. |
| Related message | `related_message` | Shows the latest sanitized message summary or `No message` without raw provider payloads. |
| Next action | `next_action` | Shows the next allowed action such as `Review`, `Accept`, `Reject`, `Counter`, `Create follow-up`, or `No action`. |

## Inspector Details

The carrier response inspector hydrates from `GET /api/loadboard/stloads/carrier-responses/:id` after a table row is selected. The inspector must stay compact, operator-safe, and linked to the right Saber records.

| Section | Backend field | Required behavior |
| --- | --- | --- |
| Response history | `response_history` | Shows received, reviewed, countered, accepted, rejected, expired, duplicate, and follow-up state changes in time order. |
| Message thread link | `message_thread_route` | Links to the sanitized STLoads or Saber message context when available. Missing message context renders `No message thread`. |
| Carrier profile link | `carrier_profile_route` | Links to the carrier profile or carrier safety record available to the operator. Restricted users see `Restricted`. |
| Load link | `load_route` | Links back to the related Saber load with load number and lane summary. |
| Task link | `task_route` | Links to an existing operator follow-up task or offers `Create follow-up` through `POST /api/dashboard/actions/create-task`. |
| Decision audit | `decision_audit` | Shows who reviewed, accepted, rejected, countered, dismissed, or escalated the response and when. |

Inspector data requires company scope and permission before hydration. The inspector writes sanitized `search_audit_log` evidence for sensitive response views and action attempts. No raw provider payloads, credentials, tokens, SQL errors, stack traces, unrestricted internal ids, or computer-speak may appear in the normal inspector.

## Workflow Rules

- Carrier response reads are company scoped and permission checked before returning rows.
- The list route returns response id, load id, load number, carrier name, response type, offer amount, response time, expiration, related message, follow-up state, and next action.
- The detail route returns response summary, carrier history, response history, message context, related load, duplicate-interest evidence, and decision audit.
- Accept, reject, and counter actions require `x-sabertms-csrf: loads.v1`, `idempotency-key`, company scope, permission, rate limiting, and sanitized `search_audit_log` evidence.
- Ask question, expire, assign owner, and convert-to-load-work actions require `x-sabertms-csrf: loads.v1`, `idempotency-key`, company scope, permission, stale response row-version validation, notification evidence, and sanitized `search_audit_log` evidence.
- Every response action links the response to load, carrier, contact, rate, lane, documents, tasks, and audit history so follow-up work has complete local context.
- Permission denial returns operator-safe copy without mutating STLoads or creating local load work.
- Tests cover permission denial, stale response handling, notifications, conversion behavior, and audit events.
- Stale response checks block decisions when the submitted row version does not match the current response version.
- Convert-to-load-work creates local Saber load work, task context, and audit evidence without directly writing STLoads database tables.
- Notifications use `loadboard_carrier_response_received`, `loadboard_carrier_response_action_required`, and `loadboard_carrier_response_converted_to_load_work`.
- Audit events are `loadboard_carrier_response_viewed`, `loadboard_carrier_response_accepted`, `loadboard_carrier_response_rejected`, `loadboard_carrier_response_countered`, `loadboard_carrier_response_question_asked`, `loadboard_carrier_response_expired`, `loadboard_carrier_response_owner_assigned`, and `loadboard_carrier_response_converted`.
- Expired responses cannot be accepted without a fresh STLoads response or explicit operator counter workflow.
- Duplicate carrier interest must not create duplicate bookings; one response remains the active decision record and the duplicate stays visible for audit.
- Operator follow-up state is local Saber workflow state and uses `POST /api/dashboard/actions/create-task` when a task is needed.
- Webhook updates from `POST /api/loadboard/stloads/webhooks/status` may update local response read state, but raw provider payloads stay out of the normal operator view.

## Boundary Rules

- STLoads remains the load board of record.
- Saber TMS records local review state, response intent, task links, decision audit, and reconciliation notes.
- No direct STLoads database writes are allowed.
- No Load Boards response action can bypass the documented STLoads handoff routes.
- No demo rows, fake responses, placeholder carrier offers, or invented interest records may render.
- Operator copy must be plain English and operator-safe.

## Required Evidence

Production completion requires focused tests proving:

- Carrier offers, counteroffers, accepted responses, rejected responses, expired responses, duplicate carrier interest, and follow-up-needed rows all normalize to operator-safe labels.
- The normal table and inspector do not expose raw STLoads codes, raw payloads, SQL errors, stack traces, credentials, tokens, cookies, or API keys.
- Accept, reject, and counter actions enforce company scope, permission, CSRF, idempotency, rate limiting, and audit logging.
- View, ask-question, expire, assign-owner, and convert-to-load-work actions enforce company scope, permission, CSRF when mutating, idempotency when mutating, stale response handling, notifications, and audit events.
- Follow-up task creation stays local to Saber TMS and does not mutate STLoads board records.
- Code Engine smoke checks still pass after the workflow is enabled.
