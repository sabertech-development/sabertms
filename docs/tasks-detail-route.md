# Tasks detail route

Tasks detail route provides a direct URL load and reload-safe API bundle for a single Saber TMS task.

STLoads remains the loadboard of record. This route reads local Saber TMS task workflow state and does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## API

- `GET /api/tasks/:id/detail`

The route requires an authenticated Saber session, company scope, Tasks read permission, and the Tasks read rate-limit bucket. It returns the selected task summary, source links, checklist, comments, attachments, audit activity, available actions, plain-English states, the browser direct route, and the reload route.

## Direct URL Load And Reload

The browser detail URL is `/tasks/{task_id}`. Reloading that URL must request `GET /api/tasks/:id/detail` and render the returned bundle without relying on a previously loaded table row or inspector cache.

The route includes `direct_route` and `reload_route` fields so browser navigation, copied links, tab restore, and supervisor handoff links all use the same backend contract.

## Source Navigation

Source links are generated from the task source type and source id. Supported source kinds include task, load, tracking, document, EDI tender, loadboard, LTL order, customer, carrier, shipper, location, asset, invoice, and claim.

Restricted source records return a restricted link state instead of exposing the target route. Deleted, archived, merged, or unavailable source records return the `task_source_record_deleted` plain-English state while preserving task history.

## Plain-English States

The response must cover:

- active task detail ready
- missing task through `not_found`
- restricted task through `task_detail_forbidden`
- archived task through `task_archived_read_only`
- permission denial through `task_detail_update_denied` or `task_detail_comment_denied`
- deleted source record through `task_source_record_deleted`

Operators should see clear text explaining what is viewable, what is unavailable, and which action is safest.

## Bundled Sections

The route returns:

- summary
- source links
- checklist
- comments
- attachments
- audit
- available actions

Available actions include assign, comment, attach, complete, and archive. Disabled actions include a stable disabled reason such as permission denial, archived or terminal task, or source record unavailable.

## Release Evidence

Before release signoff, verify direct URL load, reload, source navigation, missing task, restricted task, archived task, permissions, deleted source record, and route documentation.

Run `npm run test:tasks:detail` before release signoff. Expected output is `Tasks detail route validation passed.`
