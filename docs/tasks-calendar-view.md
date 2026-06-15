# Tasks calendar view

Saber TMS task calendar data is a read-only projection of local task workflow dates. STLoads remains the loadboard of record; the calendar must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

## Routes

GET /api/tasks/calendar

/tasks?view=calendar

`GET /api/tasks/calendar` returns company-scoped calendar entries for the authenticated operator. Entries include task due dates, due today, overdue, upcoming, SLA windows, appointments, recurring tasks, and escalation deadlines, plus shift handoff timestamps. Every task-backed entry links to the task inspector with `/tasks?selected_id={task_id}&inspector=open`.

## Requirements

Show task due dates, follow-ups, appointments, recurring tasks, escalations, and handoffs on calendar and agenda views.

Show task due dates, follow-ups, recurring tasks, escalations, and handoffs on a calendar layout.

Group entries into route-owned `agenda_bucket` and `due_bucket` values for `overdue`, `due_today`, and `upcoming`, plus route-owned `sla_window` values for SLA risk, business-hours windows, recurring tasks, escalation deadlines, and shift handoffs.

Keep grouping timezone safe by using the route-provided `calendar_timezone` and `business_calendar_key`; calendar calculations must stay aligned with Tasks business-hours SLA rules.

Filter calendar entries by owner, queue, status, priority, type, and related entity.

Link calendar entries to the task inspector.

Keep calendar data scoped by company and permissions.

Return an empty state with no placeholder events when no due dates, appointments, recurring tasks, escalation deadlines, or handoffs match the selected filters.

## Visual Contract

The `/tasks?view=calendar` browser mode must stay inside the existing Tasks workspace. It should use compact toolbar/filter state, dense calendar rows or grid cells, terse labels, and route-owned empty/loading/error states. It must not render placeholder events, demo rows, or STLoads stand-in records.
