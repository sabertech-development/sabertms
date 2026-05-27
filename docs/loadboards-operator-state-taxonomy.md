# Load Boards operator state taxonomy

Taxonomy document: `docs/loadboards-operator-state-taxonomy.md`

Load Boards operator state taxonomy defines the canonical visible state names for `/load-boards`, related Load Boards API messages, support diagnostics, and route documentation.

STLoads remains the load board of record. This taxonomy governs local Saber TMS display state only and does not create, publish, withdraw, close, requeue, book, chat, export, or mutate STLoads records.

Backend contract:

- `load_board_operator_state_taxonomy(`
- `load_board_operator_state_label(`

## Canonical States

Use only these canonical state labels in normal operator surfaces:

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

## Mapping Rules

Ready covers records eligible for review or posting with no active blocker.

Needs review covers held, mismatched, drifted, missing-data, or manual-review states that are not a completed failure.

Waiting covers queued, pending, posting, or waiting-for-STLoads states.

Posted covers published, accepted, synced, or posted board states.

Booked covers carrier-booked, covered, assigned, or booked states.

Failed covers failed, error, rejected, or sync-error states.

Retry available covers retryable failures and retry-later states.

Withdrawn covers withdrawn, removed, or withdraw-queued states.

Closed covers closed, complete, or completed states.

Stale covers stale, expired, or out-of-order states.

Disabled covers not-permitted, not-eligible, emergency-stop, or explicitly disabled states.

## Route Impact

This adds no backend route. It standardizes visible labels for existing Load Boards routes and the `/load-boards` browser surface.
