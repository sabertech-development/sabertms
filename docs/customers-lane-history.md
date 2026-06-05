# Customer Lane History

Customer detail responses include computed Lane History rows in `lane_history` on `GET /api/customers/:id`.

Each row tracks origin, destination, equipment, mode, volume, last shipment, service performance, active state, a Loads link, and a Contracts link. The browser customer inspector shows these rows in the Lane History section.

Lane history source data comes from company-scoped loads, latest load event equipment or mode details, and linked customer service failures. Service performance is the percentage of lane loads without unresolved customer service failures.

Lane records are active when the lane has open loads or recent shipment activity. The inspector supports filters for all lanes, active and inactive lanes through `lane_state=active` and `lane_state=inactive`.

Loads links route operators to the lane-filtered load workflow. Contracts links route operators to the customer contract section for lane agreement review.
