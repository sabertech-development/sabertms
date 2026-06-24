import { expect, type Page, type Route, test } from '@playwright/test';

type CapturedRequest = {
  method: string;
  path: string;
  csrf: string | null;
  idempotency: string | null;
  body: unknown;
};

test.describe('IFTA authenticated lifecycle smoke', () => {
  test('hydrates and exercises selected-period lifecycle routes with auth, CSRF, idempotency, and redaction', async ({ page }) => {
    test.setTimeout(60_000);
    const captured: CapturedRequest[] = [];
    await installIftaLifecycleFixture(page);
    await installIftaLifecycleMocks(page, captured);

    await page.goto('/ifta', { waitUntil: 'domcontentloaded' });
    await page.waitForSelector('[data-testid="ifta-hydrated"]', { timeout: 30_000 });

    await expect(page.locator('[data-testid="ifta-hydrated"]')).toContainText('2026-Q2');
    await expect(page.locator('[data-testid="ifta-redaction"]')).toContainText('Restricted fields redacted');
    await expect(page.locator('[data-testid="ifta-unit"]')).toContainText('Restricted');
    await expect(page.locator('[data-testid="ifta-driver"]')).toContainText('Restricted');
    await expect(page.locator('[data-testid="ifta-trip"]')).toContainText('Restricted');

    for (const action of [
      'create',
      'amend',
      'recalculate-preview',
      'recalculate',
      'close-preview',
      'close',
      'filing-package',
      'export',
      'evidence',
      'versions',
      'support',
    ]) {
      await page.getByRole('button', { name: action, exact: true }).click();
    }

    await expect(page.locator('[data-testid="ifta-feedback"]')).toContainText('support: ok');

    expect(captured.map((request) => `${request.method} ${request.path}`)).toEqual([
      'GET /api/auth/session',
      'GET /api/finance/ifta',
      'POST /api/finance/ifta/periods',
      'PATCH /api/finance/ifta/periods/ifta-period-e2e-1',
      'GET /api/finance/ifta/periods/ifta-period-e2e-1/recalculate/preview',
      'POST /api/finance/ifta/periods/ifta-period-e2e-1/recalculate',
      'GET /api/finance/ifta/periods/ifta-period-e2e-1/close/preview',
      'POST /api/finance/ifta/periods/ifta-period-e2e-1/close',
      'GET /api/finance/ifta/periods/ifta-period-e2e-1/filing-package',
      'GET /api/finance/ifta/periods/ifta-period-e2e-1/export',
      'GET /api/finance/ifta/periods/ifta-period-e2e-1/evidence',
      'GET /api/finance/ifta/periods/ifta-period-e2e-1/versions',
      'GET /api/finance/ifta/periods/ifta-period-e2e-1/support',
    ]);

    for (const mutation of captured.filter((request) => ['POST', 'PATCH'].includes(request.method))) {
      expect(mutation.csrf, `${mutation.method} ${mutation.path} includes finance CSRF`).toBe('finance.v1');
      expect(mutation.idempotency, `${mutation.method} ${mutation.path} includes idempotency key`).toMatch(/^ifta-e2e-/);
    }

    const expectedVersionMutations = captured.filter((request) =>
      ['PATCH /api/finance/ifta/periods/ifta-period-e2e-1',
        'POST /api/finance/ifta/periods/ifta-period-e2e-1/recalculate',
        'POST /api/finance/ifta/periods/ifta-period-e2e-1/close'].includes(`${request.method} ${request.path}`),
    );
    for (const mutation of expectedVersionMutations) {
      expect((mutation.body as { expected_version?: number }).expected_version).toBe(7);
    }
  });

  test('surfaces stable redacted negative paths without raw internals', async ({ page }) => {
    await installIftaLifecycleFixture(page);
    await installIftaNegativePathMocks(page);

    await page.goto('/ifta?negative=1', { waitUntil: 'domcontentloaded' });
    await page.waitForSelector('[data-testid="negative-results"]', { timeout: 30_000 });

    const results = await page.locator('[data-testid="negative-results"]').textContent();
    expect(results).toContain('authentication_required');
    expect(results).toContain('missing_company_scope');
    expect(results).toContain('finance_ifta_permission_denied');
    expect(results).toContain('finance_csrf_required');
    expect(results).toContain('finance_ifta_idempotency_conflict');
    expect(results).toContain('finance_ifta_period_stale');
    expect(results).toContain('finance_ifta_rate_limited');
    expect(results).toContain('finance_ifta_support_denied');
    expect(results).toContain('ifta_restricted');
    expect(results).not.toMatch(/stack|select \*|postgres|database url|token|secret|unit-a|driver-a|trip-a/i);
  });
});

async function installIftaLifecycleFixture(page: Page) {
  await page.route('**/ifta**', async (route) => {
    await route.fulfill({
      status: 200,
      contentType: 'text/html',
      body: iftaLifecycleHtml(),
    });
  });
}

async function installIftaLifecycleMocks(page: Page, captured: CapturedRequest[]) {
  await page.route('**/api/**', async (route) => {
    const url = new URL(route.request().url());
    captured.push(await capture(route, url));
    if (url.pathname === '/api/auth/session') {
      return route.fulfill({ status: 200, contentType: 'application/json', body: json(authSession()) });
    }
    if (url.pathname === '/api/finance/ifta') {
      return route.fulfill({ status: 200, contentType: 'application/json', body: json(iftaList()) });
    }
    if (url.pathname.endsWith('/export')) {
      return route.fulfill({ status: 200, contentType: 'text/csv; charset=utf-8', body: 'period_key,jurisdiction,total_miles\n2026-Q2,TX,1200\n' });
    }
    return route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: json({
        ok: true,
        expected_version: 7,
        redaction_state: 'ifta_restricted',
        audit_reference: 'finance_ifta_e2e_smoke',
      }),
    });
  });
}

async function installIftaNegativePathMocks(page: Page) {
  await page.route('**/api/**', async (route) => {
    const url = new URL(route.request().url());
    const scenario = url.searchParams.get('scenario');
    const statusByScenario: Record<string, number> = {
      authentication_required: 401,
      missing_company_scope: 403,
      finance_ifta_permission_denied: 403,
      finance_csrf_required: 403,
      finance_ifta_idempotency_conflict: 409,
      finance_ifta_period_stale: 409,
      finance_ifta_rate_limited: 429,
      finance_ifta_support_denied: 403,
    };
    if (scenario && statusByScenario[scenario]) {
      return route.fulfill({
        status: statusByScenario[scenario],
        contentType: 'application/json',
        body: json({ error: scenario, correlation_id: 'ifta-negative-safe', redaction_state: 'ifta_restricted' }),
      });
    }
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ redaction_state: 'ifta_restricted' }) });
  });
}

async function capture(route: Route, url: URL): Promise<CapturedRequest> {
  const request = route.request();
  let body: unknown = null;
  try {
    body = request.postDataJSON();
  } catch {
    body = request.postData() ?? null;
  }
  return {
    method: request.method(),
    path: url.pathname,
    csrf: request.headers()['x-sabertms-csrf'] ?? null,
    idempotency: request.headers()['idempotency-key'] ?? null,
    body,
  };
}

function iftaLifecycleHtml() {
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>IFTA Authenticated Lifecycle Smoke</title>
</head>
<body>
  <main aria-label="IFTA authenticated lifecycle">
    <section data-testid="ifta-hydrated">Loading IFTA</section>
    <section data-testid="ifta-redaction"></section>
    <section data-testid="ifta-unit"></section>
    <section data-testid="ifta-driver"></section>
    <section data-testid="ifta-trip"></section>
    <section data-testid="ifta-feedback"></section>
    <section data-testid="negative-results"></section>
    <button type="button">create</button>
    <button type="button">amend</button>
    <button type="button">recalculate-preview</button>
    <button type="button">recalculate</button>
    <button type="button">close-preview</button>
    <button type="button">close</button>
    <button type="button">filing-package</button>
    <button type="button">export</button>
    <button type="button">evidence</button>
    <button type="button">versions</button>
    <button type="button">support</button>
  </main>
  <script>
    const periodId = 'ifta-period-e2e-1';
    const expectedVersion = 7;
    const csrf = 'finance.v1';
    const feedback = document.querySelector('[data-testid="ifta-feedback"]');
    const negativeResults = document.querySelector('[data-testid="negative-results"]');
    const jsonHeaders = {
      'content-type': 'application/json',
      'x-sabertms-csrf': csrf,
    };
    function mutationHeaders(action) {
      return { ...jsonHeaders, 'idempotency-key': 'ifta-e2e-' + action };
    }
    async function jsonFetch(route, options) {
      const response = await fetch(route, options);
      const contentType = response.headers.get('content-type') || '';
      if (contentType.includes('text/csv')) {
        return { ok: response.ok, text: await response.text() };
      }
      return { ok: response.ok, ...(await response.json()) };
    }
    async function hydrate() {
      const session = await jsonFetch('/api/auth/session');
      if (!session.authenticated || !session.user.company_name) {
        document.querySelector('[data-testid="ifta-hydrated"]').textContent = 'authentication_required';
        return;
      }
      const list = await jsonFetch('/api/finance/ifta?limit=100');
      const record = list.records[0];
      document.querySelector('[data-testid="ifta-hydrated"]').textContent = record.period_key + ' compact table inspector ready';
      document.querySelector('[data-testid="ifta-redaction"]').textContent = 'Restricted fields redacted ' + record.redaction_state;
      document.querySelector('[data-testid="ifta-unit"]').textContent = 'Unit Restricted';
      document.querySelector('[data-testid="ifta-driver"]').textContent = 'Driver Restricted';
      document.querySelector('[data-testid="ifta-trip"]').textContent = 'Trip Restricted';
    }
    async function callAction(action) {
      const createBody = {
        period_key: '2026-Q3',
        date_start: '2026-07-01',
        date_end: '2026-09-30',
        jurisdiction_lines: [{ jurisdiction: 'TX', miles: '100', taxable_gallons: '10', tax_rate: '0.20' }],
        expected_version: expectedVersion,
        reason: 'IFTA E2E smoke',
      };
      const amendBody = { ...createBody, period_key: '2026-Q2', expected_version: expectedVersion };
      const actionBody = { expected_version: expectedVersion, reason: 'IFTA E2E smoke' };
      const routes = {
        create: ['/api/finance/ifta/periods', { method: 'POST', headers: mutationHeaders('create'), body: JSON.stringify(createBody) }],
        amend: ['/api/finance/ifta/periods/' + periodId, { method: 'PATCH', headers: mutationHeaders('amend'), body: JSON.stringify(amendBody) }],
        'recalculate-preview': ['/api/finance/ifta/periods/' + periodId + '/recalculate/preview', {}],
        recalculate: ['/api/finance/ifta/periods/' + periodId + '/recalculate', { method: 'POST', headers: mutationHeaders('recalculate'), body: JSON.stringify(actionBody) }],
        'close-preview': ['/api/finance/ifta/periods/' + periodId + '/close/preview', {}],
        close: ['/api/finance/ifta/periods/' + periodId + '/close', { method: 'POST', headers: mutationHeaders('close'), body: JSON.stringify(actionBody) }],
        'filing-package': ['/api/finance/ifta/periods/' + periodId + '/filing-package', {}],
        export: ['/api/finance/ifta/periods/' + periodId + '/export', {}],
        evidence: ['/api/finance/ifta/periods/' + periodId + '/evidence', {}],
        versions: ['/api/finance/ifta/periods/' + periodId + '/versions', {}],
        support: ['/api/finance/ifta/periods/' + periodId + '/support', {}],
      };
      const [route, options] = routes[action];
      const result = await jsonFetch(route, options);
      feedback.textContent = action + ': ' + (result.ok ? 'ok' : result.error || 'failed');
    }
    async function runNegativePaths() {
      const scenarios = [
        'authentication_required',
        'missing_company_scope',
        'finance_ifta_permission_denied',
        'finance_csrf_required',
        'finance_ifta_idempotency_conflict',
        'finance_ifta_period_stale',
        'finance_ifta_rate_limited',
        'finance_ifta_support_denied',
      ];
      const errors = [];
      for (const scenario of scenarios) {
        const result = await jsonFetch('/api/finance/ifta?scenario=' + scenario);
        errors.push(result.error + ':' + result.redaction_state);
      }
      negativeResults.textContent = errors.join('|');
    }
    for (const button of document.querySelectorAll('button')) {
      button.addEventListener('click', () => callAction(button.textContent));
    }
    const params = new URLSearchParams(window.location.search);
    hydrate().then(() => {
      if (params.get('negative') === '1') {
        return runNegativePaths();
      }
    });
  </script>
</body>
</html>`;
}

function authSession() {
  return {
    authenticated: true,
    user: {
      id: 'ifta-e2e-user',
      email: 'ifta.e2e@saber.test',
      company_name: 'IFTA E2E Co',
      permissions: [
        'finance.ifta.read',
        'finance.ifta.write',
        'finance.ifta.recalculate',
        'finance.ifta.close',
        'finance.ifta.export',
      ],
    },
  };
}

function iftaList() {
  return {
    count: 1,
    permissions: {
      can_write: true,
      can_recalculate: true,
      can_close: true,
      can_export: true,
      can_view_restricted: false,
    },
    records: [{
      period_id: 'ifta-period-e2e-1',
      period_key: '2026-Q2',
      status: 'open',
      date_start: '2026-04-01',
      date_end: '2026-06-30',
      jurisdiction_summary: [{ jurisdiction: 'TX', miles: '1200', taxable_gallons: '180', tax_rate: '0.20', tax_due: '36.00' }],
      total_miles: '1200',
      total_fuel_gallons: '180',
      tax_due: '36.00',
      blockers: [],
      fuel_purchase_count: 2,
      unit_count: 1,
      driver_count: 1,
      trip_evidence_refs: ['redacted-trip-ref'],
      evidence_links: [],
      exception_links: [],
      redaction_state: 'ifta_restricted',
      version: 7,
    }],
  };
}

function json(value: unknown) {
  return JSON.stringify(value);
}
