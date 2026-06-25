# Reporting Row Drilldown

The `/reporting` inspector shows route-backed related-record links for the selected report run. Links preserve the selected run context in operator copy and route users to existing browser surfaces rather than raw API URLs.

## Browser Routes

Supported related browser routes include `/loads`, `/customers`, `/carriers`, `/documents`, `/accounting`, and `/audit` where the selected report family makes those records relevant.

## Safety

Drilldown links are hidden for financially restricted runs when the operator lacks restricted finance permission. The browser links do not embed cross-company ids or restricted values. Destination pages remain responsible for their own tenant scope, permission, and redaction checks.

## API Source

The drilldown panel is derived from `GET /api/finance/reports/runs/:run_id` run metadata and does not add a new backend route.
