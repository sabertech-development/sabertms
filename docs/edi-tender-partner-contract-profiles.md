# EDI Tender Partner Contract Profiles

partner-specific EDI contract profiles define how Saber TMS validates and responds to each trading partner without changing the loadboard ownership boundary. STLoads remains the loadboard of record.

## Profile Scope

Each trading partner profile records the partner id, profile id, active version, status, effective date, message types, parser version, validator version, code mappings, validation overrides, response rules, acknowledgment requirements, and audit owner.

Profiles cover inbound 204 tenders, outbound 990 responses, 214 shipment status updates, 997 acknowledgments, and 999 acknowledgments. A profile cannot be used until it has a validated version and an active partner profile assignment.

## Segment Contract

Required segments and optional segments are defined per trading partner and message type.

Inbound 204 tenders require envelope segments, transaction set control segments, tender identity, shipper and consignee parties, pickup and delivery dates, lane locations, equipment requirements when supplied by the partner contract, reference numbers, and closeout control segments.

Outbound 990 responses require envelope segments, response identity, accept or reject disposition, mapped reason codes when rejected, linked tender control numbers, and closeout control segments.

214 shipment status updates require envelope segments, shipment identity, status event segments, event location, event date and time, equipment identity when applicable, and closeout control segments.

997 acknowledgments and 999 acknowledgments require envelope validation, functional group references, transaction references, acceptance state, rejection state, accepted-with-errors state, and linked control numbers.

## Mapping And Overrides

Code mappings translate partner-specific status codes, rejection reasons, equipment codes, accessorial codes, service levels, location codes, unit codes, and appointment codes into Saber TMS canonical values.

Validation overrides define partner-specific required fields, allowed optional fields, date and time tolerances, timezone rules, equipment requirements, reference number requirements, duplicate handling, commodity rules, weight tolerances, and route exceptions.

## Response And Acknowledgment Rules

Response rules define whether a valid tender can auto-accept, requires manual review, must be rejected, needs capacity review, needs pricing review, or requires a retry. Response rules also define outbound 990 timing, retry limits, deadline behavior, and manual override requirements.

Acknowledgment requirements define whether 997 acknowledgments or 999 acknowledgments are mandatory, optional, blocked by validation, expected within a partner window, retryable, late, missing, accepted, accepted with errors, or rejected.

## Versioning And Activation

version partner profiles by immutable profile version. Draft versions can be edited. Active versions cannot be edited. A replacement version must pass validation before profile activation.

Profile rollback restores the prior active version, records the rollback source version, and marks the rolled-back version as inactive. Profile creation, profile update, profile activation, and profile rollback are audit events.

## Runtime Validation

Saber TMS validates incoming and outgoing messages against the active partner profile before tender workflow actions are allowed. Incoming tenders cannot be accepted from the wrong message type contract, unversioned profile, inactive profile, missing required segments, invalid code mappings, failed validation overrides, or missing acknowledgment requirements.

Outbound responses and acknowledgments cannot be sent until the active partner profile confirms the required segments, optional segments, code mappings, validation overrides, response rules, and acknowledgment requirements for the trading partner.

## Audit

Audit records must audit profile creation, update, activation, and rollback with actor, company, trading partner, profile id, from version, to version, reason, changed fields, validation result, route context, and timestamp. Audit records are company-scoped and partner-scoped.

## Route Ownership

Existing runtime routes use the active partner profile contract:

- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `GET /api/loadboard/loads/tenders/partners/health`
- `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`

Partner profile administration is documented here as a contract requirement. Runtime admin routes should be added only when profile storage and permissions are implemented.
