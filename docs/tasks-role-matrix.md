# Tasks role matrix

The Tasks role matrix defines which operator roles can read, create, assign, reassign, update, complete, cancel, reopen, escalate, comment, export, archive, manage templates, manage rules, and manage queues in Saber TMS task workflow. STLoads remains the loadboard of record; these roles authorize task workflow state only and do not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Role definitions

| Role | Scope | Default task permissions |
| --- | --- | --- |
| dispatcher | Daily operations for assigned freight, customer, carrier, tracking, and STLoads follow-up queues. | `tasks.read`, `tasks.create`, `tasks.assign`, `tasks.update`, `tasks.comment` |
| supervisor | Queue ownership, escalation review, bulk correction, archive decisions, and operational exports. | `tasks.read`, `tasks.create`, `tasks.assign`, `tasks.update`, `tasks.comment`, `tasks.escalate`, `tasks.export`, `tasks.archive`, `tasks.bulk` |
| accounting | Billing, document, claim, and settlement work queues with accounting-safe exports. | `tasks.read`, `tasks.create`, `tasks.update`, `tasks.comment`, `tasks.export` |
| compliance | Compliance, claim, audit, and exception queues with archive authority for compliance outcomes. | `tasks.read`, `tasks.create`, `tasks.update`, `tasks.comment`, `tasks.export`, `tasks.archive` |
| read_only | Operational visibility without command authority. | `tasks.read` |
| admin | Tenant administration, queue governance, templates, rules, and emergency support. | `tasks.admin` satisfies every task permission |

## Action permission matrix

| Action | dispatcher | supervisor | accounting | compliance | read_only | admin | Backend permission |
| --- | --- | --- | --- | --- | --- | --- | --- |
| read | yes | yes | yes | yes | yes | yes | `tasks.read` or `tasks.admin` |
| create | yes | yes | yes | yes | no | yes | `tasks.create` or `tasks.admin` |
| assign | yes | yes | no | no | no | yes | `tasks.assign` or `tasks.admin` |
| reassign | yes | yes | no | no | no | yes | `tasks.assign` plus `tasks.update`, or `tasks.admin` |
| update | yes | yes | yes | yes | no | yes | `tasks.update` or `tasks.admin` |
| complete | yes | yes | yes | yes | no | yes | `tasks.update` or `tasks.admin` |
| cancel | yes | yes | no | yes | no | yes | `tasks.update` or `tasks.admin` |
| reopen | yes | yes | no | yes | no | yes | `tasks.update` or `tasks.admin` |
| escalate | no | yes | no | yes | no | yes | `tasks.escalate` or `tasks.admin` |
| comment | yes | yes | yes | yes | no | yes | `tasks.comment` or `tasks.admin` |
| export | no | yes | yes | yes | no | yes | `tasks.export` or `tasks.admin` |
| archive | no | yes | no | yes | no | yes | `tasks.archive` or `tasks.admin` |
| manage templates | no | no | no | no | no | yes | `tasks.templates` or `tasks.admin` |
| manage rules | no | no | no | no | no | yes | `tasks.rules` or `tasks.admin` |
| manage queues | limited | yes | no | limited | no | yes | `tasks.assign` plus `tasks.update`, or `tasks.admin` |

Bulk review, bulk assign, bulk status, and bulk priority workflows require `tasks.bulk` plus the specific action permission, such as `tasks.assign` for bulk assignment or `tasks.update` for bulk status changes. Compatibility status aliases such as `tasks.status`, `tasks.priority`, and `tasks.due_date` may satisfy update-class commands where backend policy keeps legacy support.

## Backend enforcement

Task API routes must enforce the matching `TaskPermission` before task side effects:

| Backend enum | Permission token | Action family |
| --- | --- | --- |
| `TaskPermission::Read` | `tasks.read` | list, detail, comments list, activity, calendar, notifications read |
| `TaskPermission::Create` | `tasks.create` | task creation |
| `TaskPermission::Assign` | `tasks.assign` | assign, reassign, queue ownership changes |
| `TaskPermission::Update` | `tasks.update` | update, complete, cancel, reopen, priority, due date, status |
| `TaskPermission::Comment` | `tasks.comment` | comment creation |
| `TaskPermission::Escalate` | `tasks.escalate` | escalation creation and escalation review |
| `TaskPermission::Export` | `tasks.export` | task exports |
| `TaskPermission::Archive` | `tasks.archive` | archive and unarchive workflows |
| `TaskPermission::ManageTemplates` | `tasks.templates` | task template administration |
| `TaskPermission::ManageRules` | `tasks.rules` | task rule administration |
| `TaskPermission::Bulk` | `tasks.bulk` | bulk review gates in addition to action permission |

`tasks.admin` is the administrative override for all task permissions, and legacy `search.admin` may satisfy that override where compatibility is explicitly retained. Legacy `search.read` is read-only compatibility and must not authorize create, assign, reassign, update, complete, cancel, reopen, escalate, comment, export, archive, manage templates, manage rules, or manage queues.

## UI alignment

Align UI controls with backend permission enforcement. The `/tasks` workspace must hide or disable task command controls using the same permission names enforced by backend routes. The frontend permission helpers `tasks_command_permissions`, `task_action_buttons`, `visible_task_table_columns`, `task_comment_create_route`, `task_assignment_route`, `task_escalation_route`, and `task_bulk_review_route` are the UI contract points for this alignment.

Restricted users must not see restricted task payloads, bulk controls, export affordances, assignment controls, escalation controls, archive controls, template controls, rule controls, or queue management controls unless the matching permission is present. Disabled controls should use terse operator-safe reason text.

## Test coverage

Add permission test coverage for every role/action pair. Backend permission tests must cover each `TaskPermission` enum variant, admin fallback, legacy compatibility aliases, and route wiring. Frontend tests must cover command visibility, restricted table data, inspector actions, bulk routes, comment routes, assignment routes, escalation routes, export gates, and route targets for the role matrix.

## Production documentation

Record the matrix in production documentation. `apiroutes.md` must identify this document, note that the matrix creates no new backend route, and repeat that there is no new STLoads route and no STLoads mutation. Release readiness for Tasks must treat this matrix as the source of truth for role/action governance until a formal RBAC administration screen supersedes it.
