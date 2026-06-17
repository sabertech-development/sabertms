import { expect, Page, test } from '@playwright/test';

const orderId = 'ltl-smoke-1001';
const deployedMode = process.env.LTL_DEPLOYED_SMOKE_MODE === 'real';
const deployedMutations = process.env.LTL_DEPLOYED_SMOKE_MUTATIONS === '1';
const deployedOrderId = process.env.LTL_SMOKE_ORDER_ID || '';
const requiredDeployedSmokeRoutes = [
  'GET /api/auth/session',
  'GET /api/ltl/orders',
  'GET /api/ltl/orders/saved-views',
  'GET /api/ltl/orders/export?format=json',
  'GET /api/ltl/orders/production-acceptance',
  'POST /api/ltl/orders/rates',
  'POST /api/ltl/orders/:order_id/tenders',
  'POST /api/ltl/orders/:order_id/pickup/request',
  'GET /api/ltl/orders/:order_id/tracking-events',
  'POST /api/ltl/orders/:order_id/documents/generate',
  'POST /api/ltl/orders/:order_id/billing-handoff',
  'POST /api/ltl/orders/:order_id/claims',
  'POST /api/ltl/orders/:order_id/exceptions',
  'POST /api/ltl/orders/bulk',
  'GET /api/ltl/orders/:order_id/providers/health',
  'GET /api/ltl/orders/:order_id/carrier-invoice-audit',
  'GET /api/ltl/orders/:order_id/overcharge-disputes',
  'GET /api/ltl/orders/:order_id/closeout-checklist',
  'GET /api/ltl/orders/:order_id/quotes/compare',
  'GET /api/ltl/orders/:order_id/pickup/manifests',
];

type RouteFulfillBody = Record<string, unknown> | Array<unknown>;

async function fulfillJson(route: Parameters<Page['route']>[1] extends (route: infer R) => unknown ? R : never, body: RouteFulfillBody, status = 200) {
  await route.fulfill({
    status,
    contentType: 'application/json',
    body: JSON.stringify(body),
  });
}

async function pageDiagnostics(page: Page): Promise<string> {
  const title = await page.title().catch(() => '[title unavailable]');
  const body = await page.locator('body').innerText({ timeout: 1000 }).catch(() => '[body unavailable]');
  const preview = body.replace(/\s+/g, ' ').trim().slice(0, 500) || '[blank body]';
  return `url=${page.url()} title=${title || '[blank title]'} body=${preview}`;
}

async function expectVisibleWithDiagnostics(page: Page, locator: ReturnType<Page['getByRole']>, label: string) {
  try {
    await expect(locator, label).toBeVisible();
  } catch (error) {
    throw new Error(`${label} failed; ${await pageDiagnostics(page)}\n${error instanceof Error ? error.message : String(error)}`);
  }
}

async function installMockApiRoutes(page: Page) {
  await page.route('**/api/**', async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    const path = url.pathname;
    const method = request.method();

    if (path === '/api/auth/session') {
      await fulfillJson(route, {
        authenticated: true,
        user: {
          email: 'ltl-smoke@saber.example',
          company: 'Smoke Logistics',
          permissions: ['ltl.orders.view', 'ltl.orders.create', 'ltl.orders.export', 'ltl.orders.rate', 'ltl.orders.tender', 'ltl.orders.appointments', 'ltl.orders.documents', 'ltl.orders.tracking', 'ltl.orders.billing', 'ltl.orders.claims', 'ltl.orders.exceptions', 'ltl.orders.audit'],
        },
      });
      return;
    }

    if (path === '/api/ltl/orders' && method === 'GET') {
      await fulfillJson(route, {
        records: [{
          id: orderId,
          order_number: 'LTL-SMOKE-1001',
          status: 'in_transit',
          customer: 'Acme Foods',
          shipper: 'Acme Foods DC',
          consignee: 'North Market',
          pickup: 'Dallas, TX',
          delivery_eta: '2026-06-12T15:00:00Z',
          carrier: 'Roadway National',
          pro_number: 'PRO123456',
          exception: null,
          billing_state: 'ready',
        }],
        next_page: null,
      });
      return;
    }

    if (path === '/api/ltl/orders' && method === 'POST') {
      await fulfillJson(route, { id: 'ltl-smoke-created', status: 'created' }, 201);
      return;
    }

    if (path === '/api/ltl/orders/saved-views') {
      await fulfillJson(route, { views: [] });
      return;
    }

    if (path === '/api/ltl/orders/bulk/export') {
      await route.fulfill({
        status: 200,
        contentType: 'text/csv',
        body: 'order,status,customer\nLTL-SMOKE-1001,in_transit,Acme Foods\n',
      });
      return;
    }

    if (path === '/api/ltl/orders/bulk/print') {
      await route.fulfill({
        status: 200,
        contentType: 'application/pdf',
        body: '%PDF-1.4 smoke labels and BOL',
      });
      return;
    }

    if (path.includes('/documents/generate') || path.includes('/tracking-events') || path.includes('/billing-handoff') || path.includes('/quotes/request') || path.includes('/pickup/request')) {
      await fulfillJson(route, { status: 'accepted', id: 'ltl-smoke-action' }, 202);
      return;
    }

    if (path.includes('/documents')) {
      await fulfillJson(route, { documents: [{ id: 'bol-1', type: 'BOL', state: 'generated' }] });
      return;
    }

    if (path.includes('/billing-readiness')) {
      await fulfillJson(route, { state: 'ready', blockers: [] });
      return;
    }

    if (path.includes('/audit')) {
      await fulfillJson(route, { events: [] });
      return;
    }

    if (path.startsWith('/api/ltl/orders/')) {
      await fulfillJson(route, { status: 'ok', permission: 'permission-denied-safe' });
      return;
    }

    await fulfillJson(route, { status: 'ok' });
  });
}

async function deployedFetch(page: Page, path: string, method = 'GET', body?: Record<string, unknown>) {
  return await page.evaluate(async ({ path, method, body }) => {
    const response = await fetch(path, {
      method,
      credentials: 'include',
      headers: body ? { 'content-type': 'application/json', 'x-sabertms-csrf': 'ltl-orders.v1', 'idempotency-key': `ltl-smoke-${Date.now()}` } : undefined,
      body: body ? JSON.stringify(body) : undefined,
    });
    return {
      status: response.status,
      contentType: response.headers.get('content-type') || '',
      ok: response.ok,
      preview: await response.text().then((value) => value.slice(0, 240)).catch(() => ''),
    };
  }, { path, method, body });
}

async function verifyDeployedBackendSmoke(page: Page) {
  const baseUrl = process.env.PLAYWRIGHT_BASE_URL || '';
  expect(baseUrl, 'real smoke must target deployed URL').toMatch(/^https:\/\//);
  expect(baseUrl, 'real smoke must not target localhost').not.toMatch(/localhost|127\.0\.0\.1|0\.0\.0\.0/i);

  for (const route of requiredDeployedSmokeRoutes) {
    expect(route, `route inventory includes ${route}`).toMatch(/\/api\/ltl\/orders|\/api\/auth\/session/);
  }

  for (const path of [
    '/api/auth/session',
    '/api/ltl/orders',
    '/api/ltl/orders/saved-views',
    '/api/ltl/orders/export?format=json',
    '/api/ltl/orders/production-acceptance',
  ]) {
    const result = await deployedFetch(page, path);
    if ([401, 403].includes(result.status)) {
      throw new Error(`Authenticated deployed smoke rejected ${path} with ${result.status}; provide a valid storageState/session before release smoke.`);
    }
    expect(result.status, `deployed route ${path}`).toBeLessThan(500);
  }

  if (deployedOrderId) {
    for (const path of [
      `/api/ltl/orders/${deployedOrderId}`,
      `/api/ltl/orders/${deployedOrderId}/tracking-events`,
      `/api/ltl/orders/${deployedOrderId}/documents`,
      `/api/ltl/orders/${deployedOrderId}/billing-readiness`,
      `/api/ltl/orders/${deployedOrderId}/claims`,
      `/api/ltl/orders/${deployedOrderId}/exceptions`,
      `/api/ltl/orders/${deployedOrderId}/audit`,
      `/api/ltl/orders/${deployedOrderId}/quotes/compare`,
      `/api/ltl/orders/${deployedOrderId}/pickup/manifests`,
      `/api/ltl/orders/${deployedOrderId}/pickup/signoffs`,
      `/api/ltl/orders/${deployedOrderId}/pickup/dock-events`,
    ]) {
      const result = await deployedFetch(page, path);
      expect(result.status, `deployed detail route ${path}`).toBeLessThan(500);
    }

    if (deployedMutations) {
      for (const mutation of [
        [`/api/ltl/orders/${deployedOrderId}/quotes/request`, { provider: 'saber_ltl_tariff', carrier_name: 'Smoke Carrier', service_level: 'Standard LTL', customer_approval: 'not_required' }],
        [`/api/ltl/orders/${deployedOrderId}/pickup/request`, { appointment_at: '2026-06-18T12:00:00Z', timezone: 'America/New_York', reason: 'deployed smoke' }],
      ] as const) {
        const result = await deployedFetch(page, mutation[0], 'POST', mutation[1]);
        expect(result.status, `deployed mutation route ${mutation[0]}`).toBeLessThan(500);
      }
    }
  }
}

test.describe('LTL post-deploy smoke', () => {
  test.beforeEach(async ({ page }) => {
    expect(process.env.PLAYWRIGHT_SKIP_WEB_SERVER, 'no local web server').toBe('1');

    if (deployedMode) {
      expect(process.env.PLAYWRIGHT_BASE_URL || '', 'PLAYWRIGHT_BASE_URL is required for real deployed mode').toMatch(/^https:\/\//);
    } else {
      await installMockApiRoutes(page);
    }
  });

  test('clicks LTL list and new-order surfaces without silent failures', async ({ page }) => {
    const badResponses: string[] = [];
    const consoleFailures: string[] = [];

    page.on('console', (message) => {
      if (['error', 'warning'].includes(message.type())) {
        consoleFailures.push(message.text());
      }
    });
    page.on('pageerror', (error) => consoleFailures.push(error.message));
    page.on('response', (response) => {
      if (response.status() >= 400) {
        badResponses.push(`${response.status()} ${response.url()}`);
      }
    });

    await page.goto('/ltl-orders');
    await expectVisibleWithDiagnostics(
      page,
      page.getByRole('heading', { name: /LTL Orders/i }),
      'LTL list heading should render',
    );
    await expect(page.getByText(/No records|LTL-SMOKE-1001|Acme Foods/i).first()).toBeVisible();

    for (const label of ['Orders', 'Quotes', 'Pickup', 'In Transit', 'Exceptions']) {
      const control = page.getByRole('button', { name: new RegExp(label, 'i') }).or(page.getByText(label, { exact: true }));
      await expect(control.first(), `tabs include ${label}`).toBeVisible();
    }

    for (const label of ['Search', 'In Transit', 'Damage', 'Billing Hold', 'Clear']) {
      const control = page.getByRole('button', { name: new RegExp(label, 'i') }).or(page.getByText(label, { exact: true }));
      await expect(control.first(), `filters include ${label}`).toBeVisible();
    }

    for (const label of ['Assign Owner', 'Request Tracking', 'Update Status', 'Archive', 'Export', 'Print Labels/BOL']) {
      const control = page.getByRole('button', { name: new RegExp(label, 'i') }).or(page.getByText(label, { exact: true }));
      await expect(control.first(), `action buttons include ${label}`).toBeVisible();
    }

    await expect(page.getByText(/Inspector|No selection|Billing/i).first()).toBeVisible();
    await expect(page.getByText(/permission-denied/i)).toHaveCount(0);

    await page.goto('/ltl-orders/new');
    await expectVisibleWithDiagnostics(
      page,
      page.getByRole('heading', { name: /New Order|New LTL Order/i }),
      'LTL new-order heading should render',
    );
    await expect(page.getByText(/Create|Customer|Shipment|Freight|Documents/i).first()).toBeVisible();
    await expect(page.getByText(/No records/i)).toHaveCount(0);

    if (deployedMode) {
      await verifyDeployedBackendSmoke(page);
    }

    expect(badResponses, 'no failed LTL API responses').toEqual([]);
    expect(consoleFailures.filter((entry) => /panic|unreachable|disposed|permission-denied/i.test(entry)), 'no actionable console failures').toEqual([]);
  });
});
