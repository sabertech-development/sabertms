# Load Boards Posting Rules

Load Boards posting rules define whether a load can be posted to STLoads automatically, requires operator approval, requires manager approval, or is never postable. STLoads remains the load board of record; Saber TMS owns the local posting-rule decision, reason evidence, approval workflow, and audit trail.

## Decision Categories

| Decision | Backend value | Meaning | Allowed next action |
| --- | --- | --- | --- |
| Post automatically | `auto_post` | The load meets all company, customer, lane, equipment, rate, document, and safety requirements for automatic STLoads handoff. | Queue or push through the documented STLoads route. |
| Operator approval required | `operator_approval_required` | The load is eligible but needs dispatcher/operator review before posting. | Show `Review before posting`, then allow queue or push after approval evidence is recorded. |
| Manager approval required | `manager_approval_required` | The load has margin, customer, lane, exposure, exception, or policy risk that requires manager approval. | Block queue, push, requeue, and bulk publish until manager approval is recorded. |
| Never postable | `never_postable` | The load must not be published to STLoads because of customer rules, restricted freight, missing required data, compliance limits, fraud risk, or closed/cancelled state. | Keep STLoads actions disabled and show the operator-safe reason. |

## Required Fields

The backend read model must expose the decision and reason evidence without requiring the browser to invent posting policy.

| Field | Purpose |
| --- | --- |
| `posting_rule_decision` | One of `auto_post`, `operator_approval_required`, `manager_approval_required`, or `never_postable`. |
| `posting_rule_label` | Plain English label for the decision. |
| `posting_rule_reasons` | Operator-safe reasons that explain the decision without raw provider codes. |
| `approval_required_role` | Empty, `operator`, or `manager` depending on the decision. |
| `approval_status` | Current local approval state such as `Not required`, `Needs review`, `Approved`, or `Rejected`. |
| `approval_route` | Saber route used to record approval when one is required. |
| `blocked_actions` | STLoads actions that must stay disabled until the decision changes. |

## Route Surface

- `/load-boards`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Rule Inputs

Posting rules must consider:

- Customer posting policy.
- Customer contract restrictions.
- Lane restrictions.
- Equipment restrictions.
- Freight type restrictions.
- Pickup and delivery readiness.
- Required documents.
- Rate visibility policy.
- Margin guardrails.
- Carrier and fraud safety flags.
- Company exposure limits.
- Load status, cancellation, closure, or duplicate posting evidence.

## Enforcement Expectations

- Reads are company scoped and permission checked before returning posting-rule evidence.
- Queue, push, requeue, and bulk publish actions must enforce the current decision before writing any handoff intent.
- Duplicate posting prevention must block multiple active STLoads posts for the same Saber load before writing handoff intent.
- Active STLoads post states include `queued`, `pending`, `posting`, `waiting`, `posted`, `published`, `accepted`, `synced`, `booked`, `covered`, and `carrier_booked`.
- Duplicate prevention returns `duplicate_stloads_post_blocked` and audits `stloads_duplicate_posting_blocked`.
- Explicit `POST /api/loadboard/stloads/requeue?load_id={load_id}` is allowed as the requeue workflow.
- Approved repost workflow requires `approved_repost=true` and a non-empty `repost_approval_id`.
- Browser-origin mutations require `x-sabertms-csrf: loads.v1`.
- Unsafe actions require `idempotency-key`.
- Every posting-rule approval, rejection, override attempt, queue, push, requeue, and bulk publish attempt writes sanitized `search_audit_log` evidence.
- Operator copy must be operator-safe and plain English.
- No demo data, fake posting decisions, placeholder reasons, or invented approvals may render.
- No direct STLoads database writes are allowed.

## Enforcement Gate

Posting rule enforcement runs before queue, before push, before requeue, and before bulk publish. The gate must run after authentication, company scope, permission, CSRF, idempotency-key validation, and stale-write validation with `expected_updated_at`, but before handoff intent, STLoads queue records, webhook-facing state, or external side effects are created.

| Decision | Queue | Push | Requeue | Bulk publish |
| --- | --- | --- | --- | --- |
| `auto_post` | Allow | Allow | Allow when existing board state is eligible | Allow |
| `operator_approval_required` | Block until operator approval is recorded | Block until operator approval is recorded | Block until operator approval is recorded | Block item and continue eligible rows only when partial bulk is explicitly allowed |
| `manager_approval_required` | Block until manager approval is recorded | Block until manager approval is recorded | Block until manager approval is recorded | Block item and require manager approval evidence |
| `never_postable` | Block | Block | Block | Block |

Block before handoff intent means:

- No STLoads side effect is attempted.
- No local outbound STLoads event is created.
- No remote board state is changed.
- The response returns an operator-safe reason from `posting_rule_reasons`.
- The action is recorded as `posting_rule_blocked` in sanitized `search_audit_log`.

Allowed actions are recorded as `posting_rule_enforced` before the normal queue, push, requeue, or bulk publish audit record. Override attempts without the required approval are recorded as `posting_rule_override_denied`. The UI must use `blocked_actions` and `approval_status` to disable controls before submit, but the backend remains the authority.

STLoads remains the load board of record. Saber TMS enforces local posting policy and records local audit evidence; it must not bypass the STLoads handoff route or directly write STLoads database tables.

## Duplicate Posting Prevention

Backend contract: `StloadsDuplicatePostingDecision`, `StloadsDuplicatePostingAction`, `stloads_duplicate_posting_decision(`, and `stloads_active_post_state_for_load(`.

`POST /api/loadboard/stloads/push?load_id={load_id}` and `POST /api/loadboard/stloads/queue?load_id={load_id}` must check the latest local STLoads event for the load before creating a new handoff event. If the latest STLoads state is active, the action is blocked with `duplicate_stloads_post_blocked` and no `stloads_push_queued` event is written.

The only allowed exceptions are:

- Explicit requeue through `POST /api/loadboard/stloads/requeue?load_id={load_id}`.
- Approved repost with `approved_repost=true` and `repost_approval_id`.

Allowed reposts and requeues still use the documented STLoads handoff routes and still write normal sanitized audit evidence. STLoads remains the load board of record.

## Rate Visibility Policy

Rate visibility policy defines how the Load Boards tab decides whether a STLoads posting includes a visible rate, no rate, a masked rate, a minimum visible rate, or a customer-specific display rule. The backend must provide the decision so the browser does not invent rate behavior.

| Policy | Backend value | Posting behavior |
| --- | --- | --- |
| Posting with rate | `post_with_rate` | Publish the permitted visible rate amount to STLoads when the user and customer policy allow it. |
| Posting without rate | `post_without_rate` | Publish the load without a visible rate when policy requires rate privacy or rate is not ready. |
| Masked rate | `masked_rate` | Show an operator-safe masked value in Saber and send only the allowed masked/hidden rate state to STLoads. |
| Minimum visible rate | `minimum_visible_rate` | Publish the minimum permitted visible rate, not the internal target, margin, or customer contract rate. |
| Customer-specific rate display | `customer_specific_rate` | Apply customer-specific rate display rules before queue, push, requeue, or bulk publish. |

Required backend fields:

- `rate_visibility_policy`
- `rate_display_mode`
- `visible_rate_amount`
- `minimum_visible_rate`
- `customer_rate_display_rule`
- `rate_visibility_reasons`
- `rate_visibility_blocked_actions`

Posting with rate requires the operator to have rate visibility permission such as `loads.financials` or an admin-equivalent permission. Restricted users can see the posting decision label but not internal rate math, margin, customer contract rate, or unmasked pricing. Posting without rate, Masked rate, Minimum visible rate, and Customer-specific rate display must all render operator-safe explanations.

Queue, push, requeue, and bulk publish actions must apply rate visibility before creating handoff intent. If the rate display decision is incomplete, disallowed, below `minimum_visible_rate`, missing customer policy, or conflicts with the posting rule, the action records `rate_visibility_blocked` in sanitized `search_audit_log` and returns a plain English reason. If the rate policy is valid, the action records `rate_visibility_applied` before the normal posting-rule and handoff audit entries.

STLoads remains the load board of record. Saber TMS controls local rate visibility policy and audit evidence; it must not expose internal rate calculations or bypass the documented STLoads handoff route.

## Margin Guardrails

Margin guardrails run before posting any visible rate to STLoads. They apply when the rate visibility policy is Posting with rate or Minimum visible rate, and they must run before queue, push, requeue, or bulk publish creates handoff intent.

Required backend fields:

- `margin_guardrail_state`
- `minimum_margin_amount`
- `minimum_margin_percent`
- `projected_margin_amount`
- `projected_margin_percent`
- `margin_guardrail_reasons`
- `margin_guardrail_blocked_actions`

Visible-rate posting is allowed only when the projected margin meets both the configured minimum margin amount and minimum margin percent, unless an authorized manager approval is already recorded. Operators without `loads.financials` can see the margin decision label and operator-safe reasons, but not internal customer rate, carrier cost, projected margin amount, projected margin percent, or detailed rate math.

If the margin guardrail passes, queue, push, requeue, or bulk publish records `margin_guardrail_applied` in sanitized `search_audit_log` before creating STLoads handoff intent. If the guardrail fails, the action records `margin_guardrail_blocked`, returns an operator-safe reason, and creates No STLoads side effect. If an operator attempts to override a failed margin guardrail without manager approval, the action records `margin_guardrail_override_denied`.

Failed visible-rate margin guardrails move the posting decision to Manager approval required. Posting without rate or Masked rate may continue only when the customer-specific rate display rule allows it and the posting rule does not otherwise block the load.

STLoads remains the load board of record. Saber TMS enforces local margin policy and audit evidence; it must not expose internal margin calculations or bypass the documented STLoads handoff route.

## Customer Contract Guardrails

Customer contract guardrails run before publishing rate, lane, equipment, or accessorial details to STLoads. They apply before queue, push, requeue, or bulk publish creates handoff intent, and they prevent a customer-specific contract rule from being exposed or violated in public board data.

Required backend fields:

- `customer_contract_guardrail_state`
- `customer_contract_rate_rule`
- `customer_contract_lane_rule`
- `customer_contract_equipment_rule`
- `customer_contract_accessorial_rule`
- `customer_contract_guardrail_reasons`
- `customer_contract_blocked_actions`

Protected publish details include visible rate, rate display mode, origin lane, destination lane, pickup and delivery windows when contract-restricted, equipment type, temperature requirements, hazmat indicators, accessorial expectations, and customer-specific posting instructions. Contract rules must be evaluated before rate visibility, margin, or posting-rule approval can create a STLoads handoff.

If the customer contract guardrail passes, queue, push, requeue, or bulk publish records `customer_contract_guardrail_applied` in sanitized `search_audit_log` before creating STLoads handoff intent. If a contract rule blocks publication, the action records `customer_contract_guardrail_blocked`, returns an operator-safe reason, and creates No STLoads side effect. If an operator attempts to override a customer contract block without required authorization, the action records `customer_contract_override_denied`.

Blocked customer contract guardrails move the posting decision to Manager approval required unless the customer rule marks the load Never postable. Operator-facing reasons must be plain English and must not expose private customer contract text, rate math, or internal legal notes.

STLoads remains the load board of record. Saber TMS enforces customer contract publishing rules locally and must not bypass the documented STLoads handoff route or directly write STLoads database tables.

## Company Policy Guardrails

Company policy guardrails run before queue, push, requeue, or bulk publish creates handoff intent. These rules enforce Saber-level policy across customers and loads, including minimum margin, maximum exposure, restricted lanes, restricted equipment, and approval-required customers.

Required backend fields:

- `company_policy_guardrail_state`
- `company_minimum_margin_rule`
- `company_maximum_exposure_rule`
- `company_restricted_lane_rule`
- `company_restricted_equipment_rule`
- `company_approval_required_customer_rule`
- `company_policy_guardrail_reasons`
- `company_policy_blocked_actions`

Company policy guardrails must evaluate:

- Minimum margin for the company even when customer contract rules pass.
- Maximum exposure by customer, lane, region, office, or operator group.
- Restricted lanes that require approval or are never postable.
- Restricted equipment that requires approval or is never postable.
- Approval-required customers whose loads cannot post without manager approval.

If company policy passes, queue, push, requeue, or bulk publish records `company_policy_guardrail_applied` in sanitized `search_audit_log` before creating STLoads handoff intent. If a policy blocks publication, the action records `company_policy_guardrail_blocked`, returns an operator-safe reason, and creates No STLoads side effect. If an operator attempts to override without required approval, the action records `company_policy_override_denied`.

Blocked company policy guardrails move the posting decision to Manager approval required unless the policy marks the load Never postable. Operator-facing reasons must be plain English and must not expose private company rule internals, financial thresholds hidden from the operator, or raw policy identifiers.

STLoads remains the load board of record. Saber TMS enforces company policy locally and must not bypass the documented STLoads handoff route or directly write STLoads database tables.
