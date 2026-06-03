import { expect, type Page, test } from '@playwright/test';

const operatorPermissions = [
  'search.read',
  'search.loads',
  'search.network',
  'search.documents',
  'search.accounting',
  'search.admin',
];

type SavedSearchView = {
  id: string;
  name: string;
  query: string;
  scope: string;
  filters: Record<string, string>;
  sort: string;
  pinned: boolean;
  is_default: boolean;
  last_used_at: string | null;
  created_at: string;
  updated_at: string;
};

const now = '2026-05-23T15:00:00Z';

test.describe('Saber TMS search operator workflow', () => {
  test('covers login, query, scope filtering, selection, details, saved views, export, and panels', async ({ page }) => {
    await installSearchApiMocks(page);

    await page.goto('/login');
    await page.getByLabel('Email or username').fill('operator@saber.test');
    await page.getByLabel('Password').fill('correct-horse');
    await page.locator('form.login-panel').getByRole('button', { name: 'Sign in' }).click();
    await expect(page).toHaveURL(/\/dashboard$/);

    await page.goto('/search?q=SBR&scope=loads');
    await expect(page.getByRole('heading', { name: 'Search' })).toBeVisible();
    await expect(page.getByLabel('Query')).toHaveValue('SBR');
    await expect(page.getByRole('row', { name: /Select Load result SBR-1001/ })).toBeVisible();
    await expect(page.getByText('Dallas TX to Miami FL')).toBeVisible();

    await page.getByRole('button', { name: 'Customers' }).click();
    await expect(page).toHaveURL(/\/search\?q=SBR&scope=customers/);
    await expect(page.getByRole('row', { name: /Select Customer result SBR Foods/ })).toBeVisible();

    await page.getByRole('button', { name: 'Loads' }).click();
    await expect(page).toHaveURL(/\/search\?q=SBR&scope=loads/);
    const loadRow = page.getByRole('row', { name: /Select Load result SBR-1001/ });
    await loadRow.click();
    await expect(page.getByRole('heading', { name: 'SBR-1001' })).toBeVisible();

    await page.getByRole('button', { name: 'Saved Views' }).click();
    await expect(page.locator('#saved-search-views')).toBeVisible();
    await page.getByPlaceholder('View name').fill('Morning load desk');
    await page.getByRole('button', { name: 'Save View' }).click();
    await expect(page.getByText('Morning load desk')).toBeVisible();
    await page.getByRole('button', { name: 'Apply View' }).click();
    await expect(page).toHaveURL(/\/search\?q=SBR&scope=loads/);

    await page.getByRole('button', { name: 'Alerts' }).click();
    await expect(page.locator('#search-alerts-panel')).toBeVisible();

    const exportButton = page.locator('.grid-tools').getByRole('button', { name: 'Export' });
    await expectToolbarButtonIsClickable(page, exportButton, 'Export');
    const exportRequestPromise = page.waitForRequest((request) => {
      const url = new URL(request.url());
      return url.pathname === '/api/search/export'
        && url.searchParams.get('q') === 'SBR'
        && url.searchParams.get('scope') === 'loads'
        && url.searchParams.get('selected_ids') === 'load-1';
    });
    await exportButton.click();
    await exportRequestPromise;
    await expect(exportButton).toHaveText('Export');

    await page.locator('#search-alerts-panel').getByRole('button', { name: 'Hide' }).click();
    await expect(page.locator('#search-alerts-panel')).toHaveAttribute('aria-hidden', 'true');

    await page.getByRole('button', { name: 'Keys' }).click();
    await expect(page.locator('#search-keyboard-help')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.locator('#search-keyboard-help')).toBeHidden();

    await page.getByRole('link', { name: 'Open' }).first().click();
    await expect(page).toHaveURL(/\/loads\/load-1$/);
  });

  test('shows the STLoads warning path without live STLoads downtime', async ({ page }) => {
    await installSearchApiMocks(page, { stloadsWarning: true });

    await page.goto('/search?q=SBR&scope=loadboard');
    await expect(page.getByText('STLoads unavailable')).toBeVisible();
    await expect(page.getByRole('row', { name: /Select Loadboard result STLoads SBR-1001/ })).toBeVisible();
  });
});

async function expectToolbarButtonIsClickable(page: Page, button: ReturnType<Page['locator']>, label: string) {
  await expect(button).toBeVisible();
  const box = await button.boundingBox();
  expect(box).not.toBeNull();

  const hitText = await page.evaluate(({ x, y }) => {
    const hit = document.elementFromPoint(x, y);
    return hit?.closest('button')?.textContent?.trim() ?? '';
  }, {
    x: box!.x + box!.width / 2,
    y: box!.y + box!.height / 2,
  });

  expect(hitText).toBe(label);
}

async function installSearchApiMocks(page: Page, options: { stloadsWarning?: boolean } = {}) {
  let savedViews: SavedSearchView[] = [];

  await page.route('**/api/auth/session', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        authenticated: true,
        user: {
          email: 'operator@saber.test',
          permissions: operatorPermissions,
        },
      }),
    });
  });

  await page.route('**/api/auth/login', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({ authenticated: true }),
    });
  });

  await page.route('**/api/search/views', async (route, request) => {
    if (request.method() === 'POST') {
      const body = await request.postDataJSON();
      const view = {
        id: `view-${savedViews.length + 1}`,
        name: body.name,
        query: body.query,
        scope: body.scope,
        filters: body.filters ?? {},
        sort: body.sort,
        pinned: Boolean(body.pinned),
        is_default: Boolean(body.is_default),
        last_used_at: null,
        created_at: now,
        updated_at: now,
      };
      savedViews = [view, ...savedViews];
      await route.fulfill({ contentType: 'application/json', body: JSON.stringify(view) });
      return;
    }

    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({ views: savedViews }),
    });
  });

  await page.route('**/api/search/views/*/apply', async (route) => {
    if (savedViews[0]) {
      savedViews[0] = { ...savedViews[0], last_used_at: now };
    }
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify(savedViews[0] ?? {}) });
  });

  await page.route(/.*\/api\/search\/views\/[^/]+$/, async (route) => {
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify(savedViews[0] ?? {}) });
  });

  await page.route('**/api/search/alerts', async (route, request) => {
    if (request.method() === 'POST') {
      await route.fulfill({
        contentType: 'application/json',
        body: JSON.stringify({
          id: 'alert-1',
          name: 'Morning alert',
          query: 'SBR',
          scope: 'loads',
          filters: {},
          enabled: true,
          last_checked_at: null,
          created_at: now,
          updated_at: now,
        }),
      });
      return;
    }

    await route.fulfill({ contentType: 'application/json', body: JSON.stringify({ alerts: [] }) });
  });

  await page.route('**/api/search/alerts/*', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({ matched_count: 1, checked_at: now }),
    });
  });

  await page.route('**/api/search/recent', async (route) => {
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify({ searches: [] }) });
  });

  await page.route('**/api/search/recent/*', async (route) => {
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify({}) });
  });

  await page.route('**/api/search/open', async (route) => {
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify({ recorded: true }) });
  });

  await page.route('**/api/search/export**', async (route) => {
    await route.fulfill({
      headers: {
        'content-type': 'text/csv; charset=utf-8',
        'content-disposition': 'attachment; filename="saber-search-loads.csv"',
      },
      body: 'type,title,reference\nload,SBR-1001,SBR-1001\n',
    });
  });

  await page.route('**/api/loadboard/stloads/push**', async (route) => {
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify({ status: 'queued' }) });
  });

  await page.route(/.*\/api\/search(\?.*)?$/, async (route, request) => {
    const url = new URL(request.url());
    const scope = url.searchParams.get('scope') ?? 'all';
    const warning = options.stloadsWarning
      ? [{
          code: 'stloads_unavailable',
          source: 'stloads',
          message: 'STLoads is unavailable; showing Saber TMS results only.',
        }]
      : [];

    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        contract_version: 'search.v1',
        meta: {
          result_types: ['load', 'customer', 'loadboard_post'],
          sources: ['saber_tms', 'stloads'],
          action_methods: ['GET', 'POST'],
          action_kinds: ['primary', 'secondary'],
          error_codes: ['stloads_unavailable'],
        },
        results: [resultForScope(scope)],
        next_cursor: null,
        warnings: warning,
      }),
    });
  });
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

  if (scope === 'loadboard') {
    return searchResult({
      id: 'loadboard-1',
      title: 'STLoads SBR-1001',
      result_type: 'loadboard_post',
      status: 'posted',
      reference: 'SBR-1001',
      summary: 'Posted loadboard lane',
      href: '/load-boards/loadboard-1',
      source: 'stloads',
      match_reason: 'Matched STLoads Load: SBR-1001',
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
    actions: [{
      label: 'Push to STLoads',
      href: '/api/loadboard/stloads/push?load_id=load-1',
      method: 'POST',
      permission: 'search.loads',
      kind: 'secondary',
    }],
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
      counts: [{ label: 'events', value: 2 }],
    },
    score: 0.98,
    matched_fields: [{ label: 'Load Number', value: 'SBR-1001' }],
    actions: [],
    ...overrides,
  };
}
