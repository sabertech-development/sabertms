# Tracking Role Matrix

| Action | Permission |
| --- | --- |
| View tracking | `loads.tracking.read` |
| View contact details | `loads.tracking.contact` |
| View precise map/location | `loads.tracking.map` |
| Create check call | `loads.tracking.check_call` |
| Update ETA | `loads.tracking.eta` |
| Update location | `loads.tracking.location` |
| Mark milestone | `loads.tracking.milestone` |
| Manage exceptions | `loads.tracking.exception` |
| Send customer update | `loads.tracking.customer_update` |
| Retry integrations | `loads.tracking.retry` |
| Export tracking | `loads.tracking.export` |
| Manage providers/geofences/privacy | `loads.tracking.admin` |

`loads.tracking.admin` grants all Tracking tab actions. Restricted UI controls must render disabled when the session lacks the matching permission, and backend routes must enforce the same permission policy.
