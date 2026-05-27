# Load Boards Public Board Acceptance Criteria

Document: `docs/loadboards-public-board-acceptance-criteria.md`

Load Boards public board acceptance criteria define the required gates before Saber TMS creates public board exposure on STLoads. This adds no backend route.

## Route Surface

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`

## Required Gates

| Area | Required acceptance |
| --- | --- |
| Customer contracts | Customer contract allows public board exposure. |
| Carrier safety | Carrier safety is clear before accepting public board activity. |
| Company reputation | Posting details protect company reputation. |
| Operator clarity | Operator has clear contacts, documents, and next action. |

Any failed gate blocks public board action and returns plain English operator copy. Blocked decisions create no STLoads side effect.

## Blocking Reasons

- `Customer contract blocks public board posting`
- `Carrier safety review required`
- `Appointment window needs review`
- `Operator needs contact clarity`
- `Operator needs document clarity`

STLoads remains the load board of record.
