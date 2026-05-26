# Tasks Templates

Tasks templates Create reusable templates for common operational tasks. Templates are company-scoped Saber TMS task blueprints, not loadboard records.

## Routes

```text
GET /api/tasks/templates
POST /api/tasks/templates
PATCH /api/tasks/templates/:id
DELETE /api/tasks/templates/:id
POST /api/tasks/templates/:id/create-task
```

Template definitions include title pattern, task type, default priority, default queue, due offset, and required related entity rules. Template management requires `tasks.templates`, `tasks.admin`, or `search.admin`, company scope, the `x-sabertms-csrf: tasks.v1` header for writes, and the Tasks write rate-limit bucket.

## Validation

Prevent templates from creating invalid tasks by validating the title pattern, task type, priority, queue, due offset, and required related entity rule before saving or using a template. A template-created task must provide the required related entity type and id when the template declares one.

## Usage Audit

Audit template usage and management through task audit events. Template definition changes use `task_template_create`, `task_template_update`, and `task_template_delete`; task creation from a template uses `task_created_from_template`.

## STLoads Boundary

STLoads remains the loadboard of record. Task templates may create local Saber TMS follow-up tasks for STLoads exceptions, but they must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
