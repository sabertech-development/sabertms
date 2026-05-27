# Load Boards operator language review

Review document: `docs/loadboards-operator-language-review.md`

Load Boards operator language review defines the plain English copy contract for the normal `/load-boards` workspace and related Load Boards API responses.

STLoads remains the load board of record. This review governs Saber TMS operator copy only and does not create, publish, withdraw, close, requeue, book, chat, export, or mutate STLoads records.

## Scope

The review covers:

- statuses
- actions
- filters
- errors
- confirmations
- empty states

All normal operator-facing text must be operator-safe and plain English.

## Blocked language

No computer-speak may appear in normal operator views. The UI and normal API response messages must avoid:

- route names
- database names
- provider codes
- raw validation keys
- SQL errors
- stack traces
- credentials
- tokens
- cookies
- authorization headers
- raw provider payloads
- internal table names

Raw codes may remain in restricted audit evidence or admin/support diagnostics when redacted and permission-gated.

## Required operator copy

Use plain English states such as:

- Ready
- Needs review
- Waiting
- Posted
- Booked
- Failed
- Retry available
- Withdrawn
- Closed
- Stale
- Disabled

Actions must use operator language such as `Post`, `Queue`, `Retry`, `Resolve`, `Dismiss`, `Withdraw`, `Close`, `Requeue`, `Refresh`, and `Export`. Disabled actions must explain the reason in plain English.

Filters must use visible business labels, not backend field names. Empty states must say what is absent and what the operator can do next, without fake rows or placeholder data.

Confirmations must describe the business action and affected load count. They must not show endpoint paths, SQL names, provider raw states, or validation keys.

## Review checklist

Before release, review these surfaces:

1. Saved views and filter labels.
2. Handoff table status, queue, result, and action labels.
3. Webhook event status, result, and message labels.
4. Sync error reason and retry labels.
5. Inspector summary, technical, retry, and diagnostics labels.
6. Confirmation dialogs for post, withdraw, close, retry, resolve, dismiss, requeue, bulk actions, and diagnostics export.
7. Empty states for no handoffs, no webhook events, no sync errors, no selected record, no filters matched, and unavailable dependency.
8. Error banners for permission, rate limit, backend unavailable, stale data, provider unavailable, validation failure, and audit failure.

## Route impact

This adds no backend route. It documents language requirements for existing Load Boards routes and the `/load-boards` browser surface.
