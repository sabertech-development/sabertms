# Tracking Performance Targets

Production Tracking targets:

| Surface | Target |
| --- | --- |
| List load | 800 ms p95 |
| Filter response | 500 ms p95 |
| Sort response | 700 ms p95 |
| Mutation response | 900 ms p95 |
| Inspector hydration | 700 ms p95 |
| Map load | 1500 ms p95 |
| GPS retry response | 1000 ms p95 |
| Export generation start | 1500 ms p95 |

Volume targets:

- 25,000 active tracking loads per company.
- 1,000 tracking events per load.
- 100 row default page size maximum.
- Export capped by `LOADS_EXPORT_MAX_ROWS`.

Production readiness is blocked when the tracking route family cannot meet these targets against representative data, when query plans bypass company-scoped indexes, or when export starts require unbounded in-memory response construction.
