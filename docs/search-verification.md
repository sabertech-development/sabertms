# Search End-To-End Verification

Use this checklist before pushing Saber TMS search changes to Code Engine. The automated Playwright gate covers the core operator path; the manual checklist remains for database-backed and exploratory verification.

## Prerequisites

For the mocked browser regression path:

```powershell
cd C:\broker
npm install
npx playwright install chromium
npm run test:e2e:search
```

The Playwright flow serves the Leptos frontend with `trunk serve`, mocks the authenticated backend API contracts, and verifies login, `/search`, query execution, scope filtering, row selection, detail navigation, saved view create/apply, export link generation, panel open/close behavior, and the STLoads warning state without requiring live STLoads downtime.

1. Build the frontend locally.

   ```powershell
   cd C:\broker\frontend
   trunk build --config Trunk.toml
   ```

2. Run the backend locally against a database with one authenticated operator and records for loads, customers, carriers, locations, contacts, saved views, and alerts.

   ```powershell
   cd C:\broker
   $env:BIND_ADDR="127.0.0.1:3001"
   $env:DATABASE_URL="<postgres connection string>"
   $env:RUN_MIGRATIONS="true"
   cargo run -p broker-backend
   ```

3. Open `http://127.0.0.1:3001/search`.

4. Use an operator with these permissions:

   ```text
   search.read
   search.loads
   search.network
   search.documents
   search.accounting
   search.admin
   ```

## Workflow Cases

### SV-01 Unauthenticated users are sent to login

1. Clear the `sabertms_session` cookie.
2. Open `/search?q=SBR&scope=loads`.
3. Expected: the browser lands on `/login`.
4. Expected API result: `GET /api/search?q=SBR&scope=loads` returns `401 {"error":"authentication_required"}` when called without a valid session.

### SV-02 Authenticated user searches loads

1. Log in as the operator.
2. Open `/search?q=SBR&scope=loads`.
3. Expected: the URL remains `/search?q=SBR&scope=loads`.
4. Expected: the result count updates through the page header.
5. Expected: at least one load row appears with type `Load`, a status chip, a reference, an updated timestamp, and an `Open` link to `/loads/:load_id`.

### SV-03 Authenticated user searches customers

1. Search for a known customer name, legal name, DBA, contact, city, state, external id, or account owner.
2. Select the `Customers` scope tab.
3. Expected: the URL includes `scope=customers`.
4. Expected: at least one result has type `Customer` and includes operator-safe matched fields such as Legal Name, DBA, Account Owner, Primary Contact, City, or State when those fields matched.
5. Expected: restricted external identifiers can match a customer but appear only as `Matched external identifier`, not as raw identifier values.
6. Expected: opening the result navigates to `/customers/:customer_id`.

### SV-04 Authenticated user searches carriers

1. Search for a known carrier name, MC number, or DOT number.
2. Select the `Carriers` scope tab.
3. Expected: the URL includes `scope=carriers`.
4. Expected: at least one result has type `Carrier`.
5. Expected: opening the result navigates to `/carriers/:carrier_id`.

### SV-05 Authenticated user searches locations

1. Search for a known city, state, postal code, or location name.
2. Select the `Locations` scope tab.
3. Expected: the URL includes `scope=locations`.
4. Expected: at least one result has type `Location`.
5. Expected: opening the result navigates to `/locations/:location_id`.

### SV-06 Authenticated user searches contacts

1. Search for a known contact name, email, phone, or role.
2. Select the `Contacts` scope tab.
3. Expected: the URL includes `scope=contacts`.
4. Expected: at least one result has type `Contact`.
5. Expected: opening the result navigates to `/contact-log/:contact_id`.

### SV-07 Scope tabs update the URL

1. Start at `/search?q=SBR`.
2. Click `Loads`, `Network`, `Customers`, `Carriers`, `Locations`, and `Contacts`.
3. Expected: each tab updates the `scope` query parameter.
4. Expected: clicking `All` removes the explicit `scope` parameter.
5. Expected: the active tab styling follows the selected scope.

### SV-08 Saved views lifecycle

1. Search with a query, scope, status, date range, limit, and sort.
2. Open `Saved Views`.
3. Enter a view name and click `Save View`.
4. Expected: `POST /api/search/views` returns success and the view appears in the panel.
5. Click `Apply View`.
6. Expected: the `/search` URL is rebuilt from the saved view without a stale cursor.
7. Enter a replacement name and click `Rename View`.
8. Expected: `PUT /api/search/views/:id` returns success and the panel shows the new name.
9. Click `Delete View`.
10. Expected: `DELETE /api/search/views/:id` returns success and the view disappears.

### SV-09 Search alerts lifecycle

1. Search with a query, scope, status, date range, and limit.
2. Open `Alerts`.
3. Enter an alert name and click `Create Alert`.
4. Expected: `POST /api/search/alerts` returns success and the alert appears.
5. Click `Apply`.
6. Expected: the `/search` URL is rebuilt from the alert filters without a stale cursor.
7. Click `Disable`, then `Enable`.
8. Expected: each action calls `PUT /api/search/alerts/:id` and the enabled state changes.
9. Enter a replacement name and click `Rename`.
10. Expected: `PUT /api/search/alerts/:id` returns success and the panel shows the new name.
11. Click `Test`.
12. Expected: `POST /api/search/alerts/:id/test` returns a matched count and updates `last_checked_at`.
13. Click `Delete`.
14. Expected: `DELETE /api/search/alerts/:id` returns success and the alert disappears.

### SV-10 Top command search opens a selected result

1. Use the top command search input.
2. Enter a query that returns a known result.
3. Wait for the preview panel.
4. Use ArrowDown or ArrowUp to select a result.
5. Press Enter.
6. Expected: the browser navigates to the selected result `href`.
7. Repeat with Shift+Enter.
8. Expected: the browser navigates to `/search?q={query}` instead of opening the selected preview row.

### SV-11 Keyboard navigation works

1. Open `/search?q=SBR&scope=loads`.
2. Press `/`.
3. Expected: the main search input receives focus.
4. Press ArrowDown and ArrowUp.
5. Expected: the active row changes without leaving the search page.
6. Tab to the active row.
7. Expected: the row has visible focus and `tabindex="0"`.
8. Press Enter while a result is selected.
9. Expected: the browser navigates to the selected result `href`.
10. Press Escape before opening a result.
11. Expected: the current selection clears.

## Regression Gate

Run these before a push or deployment:

```powershell
cd C:\broker
cargo fmt
cargo test --workspace
cargo check --workspace

cd C:\broker\frontend
trunk build --config Trunk.toml
```

Do not deploy if any workflow above fails.
