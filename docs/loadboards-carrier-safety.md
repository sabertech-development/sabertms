# Load Boards Carrier Safety

Fraud and carrier safety indicators define how the Load Boards tab surfaces carrier risk before an operator accepts a carrier response or creates follow-up work. STLoads remains the load board of record; Saber TMS owns local safety review, indicator display, task follow-up, and audit evidence.

## Route Surface

- `GET /api/loadboard/stloads/carrier-responses`
- `GET /api/loadboard/stloads/carrier-responses/:id`
- `GET /api/loadboard/stloads/handoffs`
- `POST /api/loadboard/stloads/carrier-responses/:id/accept`
- `POST /api/dashboard/actions/create-task`

## Indicator Fields

| Indicator | Backend field | Operator behavior |
| --- | --- | --- |
| Blocked carrier | `blocked_carrier` | Shows `Blocked carrier` when the carrier is blocked by company policy, customer policy, fraud review, or compliance review. |
| Do-not-use carrier | `do_not_use_carrier` | Shows `Do not use` when a carrier is marked do-not-use. |
| Insurance status | `insurance_status` | Shows `Insurance valid`, `Insurance expired`, `Insurance missing`, or `Insurance review required`. |
| Authority status | `authority_status` | Shows `Authority active`, `Authority inactive`, `Authority pending`, or `Authority review required`. |
| Carrier identity state | `carrier_identity_state` | Shows `Identity verified`, `Identity mismatch`, `Identity pending`, or `Identity review required`. |
| Carrier risk flags | `carrier_risk_flags` | Shows operator-safe risk labels such as `Fraud review`, `Double-broker risk`, `Payment risk`, `Claims risk`, or `Safety review`. |

Required aggregate fields:

- `carrier_safety_state`
- `carrier_safety_reasons`
- `fraud_review_required`
- `blocked_actions`
- `carrier_profile_route`
- `task_route`

## Display Rules

- The list and inspector must render plain English, operator-safe labels.
- No raw provider payloads, credentials, tokens, SQL errors, stack traces, unrestricted internal ids, or carrier monitoring vendor payloads may appear in the normal operator view.
- Missing safety data renders `Safety review required`, not a blank, fake, or placeholder status.
- Carrier safety indicators must not create demo carrier rows or invented risk flags.
- Restricted safety details require the matching safety/admin permission; ordinary operators see only the operator-safe state and next action.

## Evidence And Audit

- Carrier response reads and detail hydration remain company scoped and permission checked.
- Sensitive carrier safety views and unsafe response attempts write sanitized `search_audit_log` evidence.
- A carrier response with blocked carriers, do-not-use carriers, invalid insurance status, inactive authority status, failed carrier identity state, or high carrier risk flags must show `fraud_review_required` or `carrier_safety_state` that prevents silent acceptance.
- Local follow-up uses `POST /api/dashboard/actions/create-task` and does not mutate STLoads board records.

## Acceptance Blocking

Carrier safety blocking prevents unsafe carrier responses from being accepted unless an authorized override is recorded before the accept action runs. Unsafe carrier responses include Blocked carrier, Do not use, Insurance expired, Authority inactive, Identity mismatch, Fraud review, missing safety evidence, or any high-risk carrier safety state returned by the backend.

Required backend fields:

- `carrier_safety_acceptance_state`
- `carrier_safety_acceptance_blockers`
- `authorized_override_id`
- `authorized_override_reason`
- `authorized_override_actor`
- `authorized_override_at`
- `carrier_safety_state`
- `carrier_safety_reasons`

Acceptance behavior:

- If safety passes, `POST /api/loadboard/stloads/carrier-responses/:id/accept` records `carrier_safety_accept_allowed` in sanitized `search_audit_log` before creating accept handoff intent.
- If safety fails and no authorized override is present, the accept route records `carrier_safety_accept_blocked`, returns an operator-safe reason, and creates No STLoads side effect.
- If safety fails and an authorized override is present, the accept route records `carrier_safety_override_recorded`, includes override evidence in audit, and then proceeds through the normal acceptance guardrails.
- Override evidence must include `authorized_override_id`, `authorized_override_reason`, `authorized_override_actor`, and `authorized_override_at`.
- Ordinary operators can create a local follow-up task, but cannot silently accept unsafe carrier responses.

## Boundary

STLoads remains the load board of record. Saber TMS safety indicators explain local carrier review status and allowed operator next steps; they must not directly write STLoads database tables or bypass documented STLoads handoff routes.
