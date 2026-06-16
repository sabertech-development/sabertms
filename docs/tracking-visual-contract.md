# Tracking Visual Contract

Tracking must match the production Saber visual contract so dispatch, customer service, carrier operations, billing, and management can scan the page without raw technical language or layout instability.

Make timelines, status chips, cards, tables, filters, inspector, empty states, and action bars match the production Saber visual contract. Remove raw API text, raw provider labels, debug payload labels, overlapping tables, clipped dates, weak outlines, and computer-speak.

Route coverage:
- Browser route: /tracking
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/tracking/dashboard`
- `GET /api/loadboard/loads/tracking/provider-health`

Visual checks cover desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, timeline density, and no raw API text states. Timeline density must preserve readable event spacing, stable timestamps, and visible milestone grouping without clipping dates or overlapping row content.

Required UI language:
- Provider labels must be translated into safe operator language.
- Empty states must explain the next safe action without exposing raw route names.
- Error states must name the business problem and recovery action.
- Action bars must keep primary, secondary, disabled, loading, selected, and error states visually distinct.

Audit evidence includes `tracking_visual_contract_checked` when release validation captures desktop, tablet, focus, loading, selected, disabled, error, and no raw API text evidence. This evidence is release documentation only and must not create production write traffic.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
