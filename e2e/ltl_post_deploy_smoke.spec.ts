import { expect, Page, test } from '@playwright/test';

const orderId = 'ltl-smoke-1001';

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

test.describe('LTL post-deploy smoke', () => {
  test.beforeEach(async ({ page }) => {
    expect(process.env.PLAYWRIGHT_SKIP_WEB_SERVER, 'no local web server').toBe('1');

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
            permissions: ['ltl.orders.view', 'ltl.orders.create', 'ltl.orders.export'],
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

      if (path.includes('/documents/generate') || path.includes('/tracking-events') || path.includes('/billing-handoff')) {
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

    expect(badResponses, 'no failed LTL API responses').toEqual([]);
    expect(consoleFailures.filter((entry) => /panic|unreachable|disposed|permission-denied/i.test(entry)), 'no actionable console failures').toEqual([]);
  });
});
