# Load Boards Task Dependency Labels

Document: `docs/loadboards-task-dependency-labels.md`

Load Boards task dependency labels keep remaining production work ordered so prerequisites are visible before signoff. This adds no backend route.

## Required Labels

- `depends on: dependency labels`
- `depends on: route documentation`
- `depends on: owner labels`
- `depends on: risk labels`
- `depends on: production blockers`
- `depends on: smoke coverage`
- `depends on: definition of done`
- `depends on: production smoke`

## Ordering Rules

1. Dependency labels must exist before owner, risk, scope, done, or signoff tasks are completed.
2. Owner labels must exist before risk, scope, done, or signoff tasks are production ready.
3. Risk labels must exist before v1 scope, definition of done, or signoff tasks are production ready.
4. Route documentation and smoke coverage must be recorded before release signoff.
5. Production signoff cannot complete until dependency, owner, risk, scope, and done criteria are visible.

This is governance only. It changes no request routing, persistence, permissions, middleware, or STLoads behavior.

STLoads remains the load board of record.
