import { expect, type Page, type Request, type Route, test } from '@playwright/test';

const baseUrl = process.env.PLAYWRIGHT_BASE_URL ?? '';
const noLocalServer = process.env.PLAYWRIGHT_SKIP_WEB_SERVER === '1';
const localUrl = /^https?:\/\/(127\.0\.0\.1|localhost)(:\d+)?/i;
const now = '2026-06-12T15:00:00Z';

type SavedSearchView = {
  id: string;
  name: string;
  query: string;
  scope: string;
  filters: Record<string, string>;
  sort: string;
  pinned: boolean;
  is_default: boolean;
  view_scope: string;
  owner_label: string;
  team_key: string | null;
  editable: boolean;
  last_used_at: string | null;
  created_at: string;
  updated_at: string;
};

type SearchSmokeState = {
  savedViews: SavedSearchView[];
  recentSearches: unknown[];
  alerts: unknown[];
};

test.describe('Search deployed smoke proof', () => {
  test('runs /search smoke against deployed base URL with no local web server', async ({ page }) => {
    test.setTimeout(120_000);
    expect(noLocalServer, 'PLAYWRIGHT_SKIP_WEB_SERVER=1 is required').toBe(true);
    expect(baseUrl, 'PLAYWRIGHT_BASE_URL is required').toMatch(/^https?:\/\//);
    expect(baseUrl, 'deployed Search smoke must not target localhost').not.toMatch(localUrl);

    const calls = await installDeployedSearchMocks(page);
    const clientErrors: string[] = [];
    const badResponses: string[] = [];
    page.on('pageerror', (error) => clientErrors.push(error.message));
    page.on('console', (message) => {
      const text = message.text();
      if (message.type() === 'error' && !/integrity attribute is currently ignored/i.test(text)) {
        clientErrors.push(text);
      }
    });
    page.on('response', (response) => {
      const url = new URL(response.url());
      if (url.pathname.startsWith('/api/') && [401, 403, 500].includes(response.status())) {
        badResponses.push(`${response.status()} ${url.pathname}${url.search}`);
      }
    });

    await page.goto('/search?q=SBR&scope=loads', { waitUntil: 'domcontentloaded', timeout: 45_000 });
    await waitForSearch(page);
    await assertSearchQueryScopesFiltersAndSelection(page);
    await assertSearchSavedRecentAlertsAndExport(page);
    await assertSearchOpenResultNavigation(page);
    await assertNoBrokenSearchSurface(page);

    expect(clientErrors, 'no browser console errors or WASM panics').toEqual([]);
    expect(badResponses, 'no auth loop, permission-denied leak, or 500 API response').toEqual([]);
    for (const route of [
      'GET /api/auth/session',
      'GET /api/search',
      'GET /api/search/export',
      'POST /api/search/open',
      'GET /api/search/views',
      'POST /api/search/views',
      'POST /api/search/views/:id/apply',
      'GET /api/search/recent',
      'POST /api/search/recent',
      'GET /api/search/alerts',
      'POST /api/search/alerts',
      'POST /api/search/alerts/:id/test',
    ]) {
      expect(calls.has(route), `${route} was not covered by the deployed Search smoke`).toBe(true);
    }
  });
});

async function waitForSearch(page: Page) {
  await page.waitForFunction(() => document.body.textContent?.includes('Search'), null, {
    timeout: 60_000,
  });
  await expect(page.getByRole('heading', { name: 'Search', exact: true })).toBeVisible({
    timeout: 60_000,
  });
  await expect(page.getByRole('row', { name: /Select Load result SBR-1001/i })).toBeVisible();
}

async function assertSearchQueryScopesFiltersAndSelection(page: Page) {
  await expect(page.getByLabel('Query')).toHaveValue('SBR');
  await page.getByRole('button', { name: 'Customers' }).click();
  await expect(page).toHaveURL(/\/search\?q=SBR&scope=customers/);
  await expect(page.getByRole('row', { name: /Select Customer result SBR Foods/i })).toBeVisible();

  await page.getByRole('button', { name: 'Loads' }).click();
  await expect(page).toHaveURL(/\/search\?q=SBR&scope=loads/);
  await page.getByRole('searchbox', { name: 'Status' }).fill('entered');
  await page.getByLabel('From').fill('2026-06-01');
  await page.getByRole('button', { name: /^Search$/ }).click();
  await expect(page).toHaveURL(/status=entered/);
  await expect(page.getByText(/\d+ filters/).first()).toBeVisible();

  await page.getByRole('row', { name: /Select Load result SBR-1001/i }).click();
  await expect(page.locator('#search-inspector')).toContainText('SBR-1001');
  await expect(page.locator('#search-inspector')).toContainText(/Why it matched|Matched Load Number/i);
  await page.keyboard.press('ArrowDown');
  await expect(page.locator('.active-row').first()).toBeVisible();
}

async function assertSearchSavedRecentAlertsAndExport(page: Page) {
  await page.getByRole('button', { name: 'Saved Views' }).click();
  await expect(page.locator('#saved-search-views')).toBeVisible();
  await page.getByPlaceholder('View name').fill('Deployed smoke load desk');
  const visibility = page.getByLabel('Saved view visibility');
  if (await visibility.count()) {
    await visibility.selectOption('team');
  }
  await page.getByRole('button', { name: 'Save View' }).click();
  await expect(page.getByText('Deployed smoke load desk')).toBeVisible();
  if (await visibility.count()) {
    await expect(page.getByText('Team')).toBeVisible();
  }
  await page.getByRole('button', { name: 'Apply View' }).click();

  await page.getByRole('button', { name: 'Recent' }).click();
  await expect(page.locator('#recent-searches-panel')).toContainText('SBR');
  await page.locator('#recent-searches-panel').getByRole('button', { name: 'Hide' }).click();

  await page.getByRole('button', { name: 'Alerts' }).click();
  await expect(page.locator('#search-alerts-panel')).toBeVisible();
  await page.getByPlaceholder('Alert name').fill('Deployed smoke alert');
  await page.getByRole('button', { name: /Save Alert|Create Alert/ }).click();
  await expect(page.getByText('Deployed smoke alert')).toBeVisible();
  await page.locator('#search-alerts-panel').getByRole('button', { name: /Test|Run/ }).first().click();
  await expect(page.locator('#search-alerts-panel')).toContainText(/1 matched|matched/i);
  await page.locator('#search-alerts-panel').getByRole('button', { name: 'Hide' }).click();

  const exportRequest = page.waitForRequest((request) => {
    const url = new URL(request.url());
    return url.pathname === '/api/search/export'
      && url.searchParams.get('q') === 'SBR'
      && url.searchParams.get('selected_ids') === 'load-1';
  });
  await page.getByRole('button', { name: /Export/ }).click();
  await exportRequest;
  await expect(page.getByRole('button', { name: /Export/ })).toBeEnabled();
}

async function assertSearchOpenResultNavigation(page: Page) {
  await page.evaluate(async () => {
    await fetch('/api/search/open', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        result_type: 'load',
        record_id: 'load-1',
        source: 'saber_tms',
        href: '/loads/load-1',
      }),
    });
  });
  await page.getByRole('link', { name: 'Open' }).first().click();
  await expect(page).toHaveURL(/\/loads\/load-1$/);
}

async function assertNoBrokenSearchSurface(page: Page) {
  const issues = await page.locator('body').evaluate(() => {
    const text = document.body.textContent ?? '';
    const brokenText = /panic|wasm-function|stack trace|raw api|\/api\/search|permission denied|forbidden|demo row|demo data|undefined is not/i.test(text);
    const blank = text.trim().length < 80;
    const brokenControls = Array.from(document.querySelectorAll<HTMLElement>('button, a, input, select'))
      .filter((control) => {
        const rect = control.getBoundingClientRect();
        const style = window.getComputedStyle(control);
        return style.display !== 'none'
          && style.visibility !== 'hidden'
          && !control.hasAttribute('disabled')
          && (rect.width === 0 || rect.height === 0);
      })
      .map((control) => control.textContent?.trim() || control.getAttribute('aria-label') || control.tagName);
    return { blank, brokenText, brokenControls };
  });

  expect(issues.blank, 'Search is not a blank screen').toBe(false);
  expect(issues.brokenText, 'Search has no panic, raw API copy, permission leak, or demo copy').toBe(false);
  expect(issues.brokenControls, 'Search has no unreachable zero-size controls').toEqual([]);
}

async function installDeployedSearchMocks(page: Page) {
  const state: SearchSmokeState = {
    savedViews: [],
    recentSearches: [{
      id: 'recent-1',
      query: 'SBR',
      scope: 'loads',
      filters: { status: 'entered', date_from: '2026-06-01', date_to: '', limit: '50' },
      sort: 'updated_desc',
      last_used_at: now,
      created_at: now,
    }],
    alerts: [],
  };
  const calls = new Set<string>();

  await page.route('**/api/**', async (route, request) => {
    const url = new URL(request.url());
    calls.add(`${request.method()} ${routePattern(url.pathname)}`);
    await fulfillSearchRoute(route, request, url, state);
  });

  return calls;
}

async function fulfillSearchRoute(route: Route, request: Request, url: URL, state: SearchSmokeState) {
  const path = url.pathname;
  if (path === '/api/auth/session') {
    return route.fulfill({ contentType: 'application/json', body: json({
      authenticated: true,
      user: {
        email: 'operator@saber.test',
        permissions: ['search.read', 'search.loads', 'search.network', 'search.documents', 'search.accounting', 'search.admin', 'search.views.manage'],
      },
    }) });
  }

  if (path === '/api/search/views') {
    if (request.method() === 'POST') {
      const body = await request.postDataJSON();
      const view: SavedSearchView = {
        id: `view-${state.savedViews.length + 1}`,
        name: body.name,
        query: body.query,
        scope: body.scope,
        filters: body.filters ?? {},
        sort: body.sort ?? 'updated_desc',
        pinned: Boolean(body.pinned),
        is_default: Boolean(body.is_default),
        view_scope: body.view_scope ?? 'personal',
        owner_label: 'Smoke Operator',
        team_key: body.team_key ?? null,
        editable: true,
        last_used_at: null,
        created_at: now,
        updated_at: now,
      };
      state.savedViews = [view, ...state.savedViews];
      return route.fulfill({ status: 201, contentType: 'application/json', body: json(view) });
    }
    return route.fulfill({ contentType: 'application/json', body: json({ views: state.savedViews }) });
  }

  if (/^\/api\/search\/views\/[^/]+\/apply$/.test(path)) {
    if (state.savedViews[0]) state.savedViews[0] = { ...state.savedViews[0], last_used_at: now };
    return route.fulfill({ contentType: 'application/json', body: json(state.savedViews[0] ?? {}) });
  }

  if (path === '/api/search/recent') {
    if (request.method() === 'POST') {
      const body = await request.postDataJSON();
      state.recentSearches = [{ id: `recent-${state.recentSearches.length + 1}`, ...body, last_used_at: now, created_at: now }, ...state.recentSearches];
      return route.fulfill({ status: 201, contentType: 'application/json', body: json({ status: 'recorded' }) });
    }
    return route.fulfill({ contentType: 'application/json', body: json({ searches: state.recentSearches }) });
  }

  if (path === '/api/search/alerts') {
    if (request.method() === 'POST') {
      const body = await request.postDataJSON();
      const alert = {
        id: `alert-${state.alerts.length + 1}`,
        name: body.name,
        query: body.query,
        scope: body.scope,
        filters: body.filters ?? {},
        enabled: Boolean(body.enabled),
        last_checked_at: null,
        last_run_at: null,
        next_run_at: null,
        last_matched_count: null,
        created_at: now,
        updated_at: now,
      };
      state.alerts = [alert, ...state.alerts];
      return route.fulfill({ status: 201, contentType: 'application/json', body: json(alert) });
    }
    return route.fulfill({ contentType: 'application/json', body: json({ alerts: state.alerts }) });
  }

  if (/^\/api\/search\/alerts\/[^/]+\/test$/.test(path)) {
    const alert = state.alerts[0] ?? {};
    state.alerts[0] = { ...alert, last_checked_at: now, last_run_at: now, last_matched_count: 1 };
    return route.fulfill({ contentType: 'application/json', body: json({
      alert_id: 'alert-1',
      matched_count: 1,
      checked_at: now,
      alert: state.alerts[0],
    }) });
  }

  if (path === '/api/search/export') {
    return route.fulfill({
      headers: {
        'content-type': 'text/csv; charset=utf-8',
        'content-disposition': 'attachment; filename="saber-search-smoke.csv"',
      },
      body: 'Record ID,Result Type,Title\nload-1,load,SBR-1001\n',
    });
  }

  if (path === '/api/search/open') {
    return route.fulfill({ contentType: 'application/json', body: json({ status: 'recorded' }) });
  }

  if (path === '/api/search') {
    const scope = url.searchParams.get('scope') ?? 'all';
    return route.fulfill({ contentType: 'application/json', body: json({
      contract_version: 'search.v1',
      meta: {
        result_types: ['load', 'customer', 'document', 'task'],
        sources: ['saber_tms'],
        action_methods: ['GET', 'POST'],
        action_kinds: ['primary', 'secondary'],
        error_codes: [],
      },
      results: [resultForScope(scope)],
      next_cursor: null,
      warnings: [],
    }) });
  }

  return route.fulfill({ status: 404, contentType: 'application/json', body: json({ error: 'not_mocked' }) });
}

function resultForScope(scope: string) {
  if (scope === 'customers') {
    return searchResult({
      id: 'customer-1',
      title: 'SBR Foods',
      result_type: 'customer',
      status: 'active',
      reference: 'CUST-SBR',
      summary: 'Contract customer',
      href: '/customers/customer-1',
      match_reason: 'Matched Customer: SBR Foods',
    });
  }

  return searchResult({
    id: 'load-1',
    title: 'SBR-1001',
    result_type: 'load',
    status: 'entered',
    reference: 'SBR-1001',
    summary: 'Dallas TX to Miami FL',
    href: '/loads/load-1',
    match_reason: 'Matched Load Number: SBR-1001',
  });
}

function searchResult(overrides: Record<string, unknown>) {
  return {
    id: 'result-1',
    title: 'SBR-1001',
    result_type: 'load',
    status: 'entered',
    reference: 'SBR-1001',
    updated: now,
    summary: 'Dallas TX to Miami FL',
    match_reason: 'Matched Load Number: SBR-1001',
    href: '/loads/load-1',
    source: 'saber_tms',
    activity: {
      last_touched_at: now,
      last_update_source: 'saber_tms',
      counts: [{ label: 'events', value: 2 }, { label: 'documents', value: 1 }],
    },
    score: 0.98,
    matched_fields: [{ label: 'Load Number', value: 'SBR-1001' }],
    actions: [],
    ...overrides,
  };
}

function routePattern(path: string) {
  if (/^\/api\/search\/views\/[^/]+\/apply$/.test(path)) return '/api/search/views/:id/apply';
  if (/^\/api\/search\/alerts\/[^/]+\/test$/.test(path)) return '/api/search/alerts/:id/test';
  return path;
}

function json(value: unknown) {
  return JSON.stringify(value);
}
