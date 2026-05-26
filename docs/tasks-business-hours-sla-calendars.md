# Tasks business-hours SLA calendars

Tasks business-hours SLA calendars define how due soon and overdue state is calculated for the enterprise Tasks workspace. They are local Saber TMS task workflow rules and add no STLoads board mutation route.

## Calendar Rules

- Calculate due soon and overdue states using company operating hours rather than raw wall-clock hours.
- Support weekends by excluding configured non-working weekdays from business-minute calculations.
- Support holidays by excluding configured company holiday dates from business-minute calculations.
- Support timezone rules by evaluating operating-hour boundaries in the company or customer calendar timezone.
- Support customer-specific SLA calendars where required by overriding company operating hours, due-soon thresholds, holidays, or timezone settings for that customer.
- Recalculate SLA state when calendar settings change by using a stable calendar recalculation key that includes calendar owner, timezone offset, operating hours, weekend days, holidays, and version.

## Affected Routes

```text
GET /api/dashboard/tasks
GET /api/tasks
GET /api/tasks/service-level-widgets
GET /api/dashboard/export?section=tasks
```

`GET /api/dashboard/tasks` remains the browser table source for `/tasks` and returns task `sla_state` values that must honor the active business-hours calendar. `GET /api/tasks` must use the same SLA interpretation for list filters and route-owned task results. `GET /api/tasks/service-level-widgets` must count overdue and due-soon work using the same calendar rules. `GET /api/dashboard/export?section=tasks` must export the same SLA state the operator sees in the task board.

## Verification

Tests must cover weekend, holiday, timezone, and after-hours boundaries. Tests must also cover customer-specific SLA calendars where the customer threshold differs from the company default and must verify recalculation keys change when calendar settings change.

STLoads remains the loadboard of record. Business-hours SLA calendars can classify Saber TMS follow-up tasks that reference STLoads source metadata, but they must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.
