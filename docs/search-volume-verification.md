# Search Production-Volume Verification

Use this local-only fixture to verify Saber TMS search behavior against realistic row counts before release. Do not run it against production.

## Seed

```powershell
cd C:\broker
$env:DATABASE_URL="<postgres connection string>"
psql $env:DATABASE_URL -f backend/fixtures/search_volume_seed.sql
```

The seed is idempotent and company-scoped to `Saber Volume Test`. It inserts or updates:

```text
customers: 3000
carriers: 3000
locations: 3000
loads: 5000
local loadboard loads: 1500
load_events: 8000
contacts: 3000
documents: 3000
messages: 3000
tasks: 3000
invoices: 3000
```

## Local Server

```powershell
cd C:\broker
$env:BIND_ADDR="127.0.0.1:3001"
$env:RUN_MIGRATIONS="true"
$env:DEV_ADMIN_PASSWORD="<local admin password>"
cargo run -p broker-backend
```

Sign in as `admin` or another user whose `company_name` is `Saber Volume Test` and whose role has `search.read`, `search.loads`, `search.network`, `search.documents`, `search.accounting`, and `search.admin`.

## API Checks

Use the authenticated browser session or an HTTP client with a valid `sabertms_session` cookie.

```powershell
# Narrow indexed lookup and pagination.
curl -b cookies.txt "http://127.0.0.1:3001/api/search?q=SBR-VOL&scope=loads&limit=50"
curl -b cookies.txt "http://127.0.0.1:3001/api/search?q=SBR-VOL&scope=loads&limit=50&cursor=50"

# Normalized lookup should match compact load numbers through the normalized trigram index.
curl -b cookies.txt "http://127.0.0.1:3001/api/search?q=SBRVOL000250&scope=loads&limit=10"

# Broad filter-only search must require a narrow scope.
curl -b cookies.txt "http://127.0.0.1:3001/api/search?status=entered"

# Cursor bounds are capped by the backend query parser.
curl -b cookies.txt "http://127.0.0.1:3001/api/search?q=SBR-VOL&scope=loads&limit=50&cursor=500000"
```

Expected results:

```text
GET /api/search?q=SBR-VOL&scope=loads&limit=50 returns 50 rows and next_cursor=50.
GET /api/search?q=SBR-VOL&scope=loads&limit=50&cursor=50 returns the next page and next_cursor=100 when more rows exist.
GET /api/search?q=SBRVOL000250&scope=loads&limit=10 returns SBR-VOL-000250.
GET /api/search?status=entered returns 400 {"error":"broad_query_requires_scope"}.
GET /api/search?q=SBR-VOL&scope=loads&limit=50&cursor=500000 returns a bounded page, not an unbounded scan.
```

## Index Diagnostics

Run these directly in `psql` after seeding. The exact timing depends on the machine, but these plans should use indexed bitmap or index scans rather than sequential scans across the seeded tables.

```sql
explain (analyze, buffers)
select id, load_number
from loads
where company_name = 'Saber Volume Test'
  and regexp_replace(load_number, '[^[:alnum:]]', '', 'g') ilike '%SBRVOL000250%'
order by updated_at desc
limit 51;

explain (analyze, buffers)
select id, name
from customers
where company_name = 'Saber Volume Test'
  and name ilike '%Volume Customer 00250%'
order by updated_at desc
limit 51;

explain (analyze, buffers)
select id, phone
from contacts
where company_name = 'Saber Volume Test'
  and regexp_replace(phone, '[^[:digit:]]', '', 'g') ilike '%4695550250%'
order by updated_at desc
limit 51;
```

Record the explain output with the release notes when search indexes or provider predicates change.
