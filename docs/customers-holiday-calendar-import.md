# Customer Holiday Calendar Import

Customer holiday calendar import is implemented through `POST /api/customers/:id/holiday-calendar-import/preview` and `POST /api/customers/:id/holiday-calendar-import`.

The import supports customer and location holidays by merging accepted holiday dates into existing `customer_sla_calendars.holiday_dates`. Customer-scope rows update or create the customer-level SLA calendar. Location-scope rows update or create a location-level SLA calendar only after the location is verified as linked to the customer in the authenticated company.

Preview changes before import. The preview route validates every row and returns accepted holidays, rejected holidays, duplicate dates, invalid dates, timezone conflicts, inactive calendars, customer holiday counts, and location holiday counts without mutating calendars.

Execute requires the same validation, CSRF `customers.v1`, an `idempotency-key`, customer update/admin permission, company scope, and no rejected rows. Accepted rows are merged into `holiday_dates`; existing customer and location calendar fields such as business hours, weekend days, quiet hours, emergency contact windows, inheritance, and Tracking/Tasks/tender SLA flags are preserved.

Audit imported calendar changes. Execution inserts a `customer_holiday_calendar_imports` row and writes `customer_holiday_calendar_import_execute` audit evidence with before and after calendar snapshots, customer and location holidays, duplicate dates, invalid dates, timezone conflicts, inactive calendars, accepted count, rejected count, idempotency key, and correlation id.

Stable errors include `missing_customer_holiday_calendar_import_timezone`, `invalid_customer_holiday_calendar_import_timezone`, `invalid_customer_holiday_calendar_import_date`, `duplicate_customer_holiday_calendar_import_date`, `customer_holiday_calendar_timezone_conflict`, `customer_holiday_calendar_inactive`, `customer_holiday_calendar_location_not_found`, `too_many_customer_holiday_calendar_import_rows`, `customer_holiday_calendar_import_preview_failed`, `customer_holiday_calendar_import_failed`, and `customer_holiday_calendar_import_audit_failed`.
