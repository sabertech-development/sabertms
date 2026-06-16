# Tasks Mobile And Tablet Action Bar

The `/tasks` workspace renders a selected-task action bar inside the task inspector so high-use actions stay reachable on tablet and mobile widths. The bar is route-owned by the selected task and never exposes raw API labels as visible button text.

## Actions

The action bar includes assign, reassign, update status, block, unblock, comment, attach evidence, escalate, complete, and archive. Buttons use stable touch targets, wrap into multiple rows, and show disabled states instead of hiding unavailable actions.

## Routes

```text
PATCH /api/tasks/:id/assignment
PATCH /api/tasks/:id/status
POST /api/tasks/:id/comments
POST /api/tasks/:id/attachments
POST /api/tasks/:id/escalations
POST /api/tasks/:id/archive
POST /api/dashboard/actions/assign
POST /api/dashboard/actions/status
```

Each mutation button carries route, audit, mutation, and idempotency metadata for the existing task-owned or compatibility mutation route. The bar does not add a new backend route.

## Responsive Contract

Tablet layout keeps the action bar in a five-column grid when space allows. Mobile layout uses two columns, 44px or larger touch targets, wrapping labels, and no horizontal-only action dependency. Destructive archive styling is visually distinct, disabled buttons stay focus-safe with a readable reason in the button title, and busy buttons keep the same dimensions while using `aria-busy`.

## STLoads Boundary

STLoads remains the loadboard of record. The action bar can operate on local Saber TMS task workflow state only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records.
