# Customer SLA Calendars

Customer SLA calendars define customer-owned business-time rules for customer update, task, and tender response SLA calculations. They add no IBM deployment route, external publication route, or STLoads mutation path.

## Routes

| Route | Purpose |
| --- | --- |
| `GET /api/customers/:id/sla-calendars` | Return customer-level and location-level calendars for a company-scoped customer. |
| `PUT /api/customers/:id/sla-calendars` | Replace the customer calendar set with CSRF, idempotency, validation, and audit evidence. |

## Calendar Fields

Each calendar stores `calendar_scope`, optional `location_id`, `timezone`, `business_hours`, `weekend_days`, `holiday_dates`, `quiet_hours`, `emergency_contact_windows`, inheritance state, and target flags for `applies_to_tracking_sla`, `applies_to_task_sla`, and `applies_to_tender_sla`.

The customer-level calendar is the inheritance root. Location-level calendars must reference a customer location owned by the same authenticated company and may set `inherits_from_customer=true` to link back to the customer-level calendar.

## Validation

The backend validates scope, timezone, business-hour object shape, weekend day names, quiet-hour object shape, emergency-contact window array shape, customer/location inheritance, duplicate location calendars, and selected customer-location ownership.

Stable errors include `missing_customer_sla_calendar_scope`, `invalid_customer_sla_calendar_scope`, `missing_customer_sla_calendar_timezone`, `invalid_customer_sla_calendar_timezone`, `invalid_customer_sla_business_hours`, `invalid_customer_sla_weekend_days`, `invalid_customer_sla_holiday_dates`, `invalid_customer_sla_quiet_hours`, `invalid_customer_sla_emergency_contact_window`, `invalid_customer_sla_calendar_inheritance`, `customer_sla_calendar_location_not_found`, and `too_many_customer_sla_calendars`.

## SLA Links

Tracking customer-update SLAs, Tasks business-hours SLA calendars, and tender response SLA rules must read the same calendar source. Calendar changes audit `links_to_tracking_sla`, `links_to_task_sla`, `links_to_tender_sla`, affected location ids, inheritance state, before/after calendar snapshots, idempotency key, and correlation id.

Run `scripts/customers-sla-calendars-check.ps1` with the customer route documentation gate before release review.
