import { expect, type Locator, type Page, test } from '@playwright/test';

type ReportingMockOptions = {
  canRun?: boolean;
  canExport?: boolean;
  canViewRestricted?: boolean;
  recentRuns?: unknown[];
};

const viewportCases = [
  { name: 'desktop', width: 1440, height: 900 },
  { name: 'tablet', width: 900, height: 1100 },
  { name: 'mobile', width: 390, height: 844 },
];

test.describe('Reporting workspace smoke', () => {
  test('opens /reporting without blank page, raw debug text, or console panic', async ({ page }) => {
    const calls: string[] = [];
    const clientErrors = collectClientErrors(page);
    await installReportingMocks(page, calls);

    await page.goto('/reporting', { waitUntil: 'domcontentloaded' });

    await expect(page.getByRole('heading', { name: 'Reporting' })).toBeVisible();
    await expect(page.getByRole('combobox', { name: 'Report' })).toBeVisible();
    await expect(page.getByText('Margin Summary').first()).toBeVisible();
    await expect(page.locator('body')).not.toContainText(/\/api\/finance\/reports|stack trace|select \*|postgres:\/\//i);
    expect(calls).toContain('GET /api/finance/reports');
    expect(clientErrors).toEqual([]);
  });

  test('keeps required filters keyboard reachable and disables Run Report until complete', async ({ page }) => {
    await installReportingMocks(page, []);
    await page.goto('/reporting', { waitUntil: 'domcontentloaded' });

    const reportSelect = page.getByRole('combobox', { name: 'Report' });
    const dateFrom = page.getByLabel('Date from');
    const dateTo = page.getByLabel('Date to');
    const runButton = page.getByRole('button', { name: 'Run Report' });

    await expect(reportSelect).toBeVisible();
    await expect(dateFrom).toBeVisible();
    await expect(dateTo).toBeVisible();
    await expect(runButton).toBeDisabled();

    await reportSelect.focus();
    await expect(reportSelect).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(dateFrom).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(dateTo).toBeFocused();

    await dateFrom.fill('2026-06-01');
    await dateTo.fill('2026-06-30');
    await expect(runButton).toBeEnabled();
  });

  test('selects a report, runs it, inspects the run, and requests CSV export', async ({ page }) => {
    const calls: string[] = [];
    const clientErrors = collectClientErrors(page);
    await installReportingMocks(page, calls);

    await page.goto('/reporting', { waitUntil: 'domcontentloaded' });
    await page.getByRole('combobox', { name: 'Report' }).selectOption('margin_summary');
    await page.getByLabel('Date from').fill('2026-06-01');
    await page.getByLabel('Date to').fill('2026-06-30');
    await page.getByRole('button', { name: 'Run Report' }).click();

    await expect(page.getByText('Report run completed')).toBeVisible();
    await expect(page.getByText('Margin Summary').first()).toBeVisible();
    await expect(page.getByText('Generated from')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Export CSV' })).toBeEnabled();
    await page.getByRole('button', { name: 'Export CSV' }).click();

    expect(calls).toContain('GET /api/finance/reports');
    expect(calls).toContain('POST /api/finance/reports/margin_summary/run');
    expect(calls).toContain('GET /api/finance/reports/runs/reporting-run-1/export');
    expect(clientErrors).toEqual([]);
  });

  test('shows permission-limited state for restricted reports', async ({ page }) => {
    await installReportingMocks(page, [], {
      canRun: true,
      canExport: true,
      canViewRestricted: false,
    });

    await page.goto('/reporting', { waitUntil: 'domcontentloaded' });
    await page.getByRole('combobox', { name: 'Report' }).selectOption('margin_summary');
    await page.getByLabel('Date from').fill('2026-06-01');
    await page.getByLabel('Date to').fill('2026-06-30');

    await expect(page.getByRole('button', { name: 'Run Report' })).toBeDisabled();
    await expect(page.getByText('Restricted finance permission required')).toBeVisible();
  });

  test('disables CSV export when export permission is missing', async ({ page }) => {
    await installReportingMocks(page, [], {
      canRun: true,
      canExport: false,
      canViewRestricted: true,
      recentRuns: [reportingRunPayload()],
    });

    await page.goto('/reporting', { waitUntil: 'domcontentloaded' });

    await expect(page.getByRole('button', { name: 'Export CSV' })).toBeDisabled();
    await expect(page.getByText('Report export permission required')).toBeVisible();
  });

  for (const viewport of viewportCases) {
    test(`keeps reporting controls readable without overlap on ${viewport.name}`, async ({ page }) => {
      await page.setViewportSize({ width: viewport.width, height: viewport.height });
      await installReportingMocks(page, [], { recentRuns: [reportingRunPayload()] });

      await page.goto('/reporting', { waitUntil: 'domcontentloaded' });
      await expect(page.getByRole('heading', { name: 'Reporting' })).toBeVisible();
      await expect(page.getByRole('combobox', { name: 'Report' })).toBeVisible();
      await expect(page.getByRole('button', { name: 'Run Report' })).toBeVisible();

      await expectVisibleControlsDoNotOverlap([
        page.getByRole('combobox', { name: 'Report' }),
        page.getByLabel('Date from'),
        page.getByLabel('Date to'),
        page.getByLabel('Optional JSON filters'),
        page.getByRole('button', { name: 'Run Report' }),
      ]);
    });
  }
});

function collectClientErrors(page: Page) {
  const clientErrors: string[] = [];
  page.on('pageerror', (error) => clientErrors.push(error.message));
  page.on('console', (message) => {
    if (message.type() === 'error') {
      clientErrors.push(message.text());
    }
  });
  return clientErrors;
}

async function installReportingMocks(
  page: Page,
  calls: string[],
  options: ReportingMockOptions = {},
) {
  const canRun = options.canRun ?? true;
  const canExport = options.canExport ?? true;
  const canViewRestricted = options.canViewRestricted ?? true;

  await page.route('**/api/auth/session', async (route) => {
    calls.push('GET /api/auth/session');
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        authenticated: true,
        user: {
          id: 'user-1',
          email: 'finance@saber.test',
          company_name: 'Saber Test',
          permissions: reportingPermissions(canRun, canExport, canViewRestricted),
        },
      }),
    });
  });

  await page.route('**/api/finance/reports?include_runs=true', async (route) => {
    calls.push('GET /api/finance/reports');
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify(reportingCatalogPayload(options.recentRuns ?? [], {
        canRun,
        canExport,
        canViewRestricted,
      })),
    });
  });

  await page.route('**/api/finance/reports/margin_summary/run', async (route) => {
    calls.push('POST /api/finance/reports/margin_summary/run');
    const headers = route.request().headers();
    expect(headers['x-sabertms-csrf']).toBe('finance.v1');
    expect(headers['idempotency-key']).toMatch(/^reporting-run-margin_summary-2026-06-01-2026-06-30-/);
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({ run: reportingRunPayload(), replayed: false }),
    });
  });

  await page.route('**/api/finance/reports/runs/reporting-run-1', async (route) => {
    calls.push('GET /api/finance/reports/runs/reporting-run-1');
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({ run: reportingRunPayload(), replayed: false }),
    });
  });

  await page.route('**/api/finance/reports/runs/reporting-run-1/export?format=csv', async (route) => {
    calls.push('GET /api/finance/reports/runs/reporting-run-1/export');
    await route.fulfill({
      status: 200,
      contentType: 'text/csv',
      headers: {
        'Content-Disposition': 'attachment; filename="margin_summary.csv"',
        'X-SaberTMS-Redaction-State': canViewRestricted ? 'full' : 'financial_restricted',
      },
      body: 'Label,Loads,Documents,Audit Events,Revenue,Cost,Margin,Margin Percent,Redaction\nJune,2,1,3,2000,1500,500,25,full\n',
    });
  });
}

function reportingPermissions(canRun: boolean, canExport: boolean, canViewRestricted: boolean) {
  return [
    'finance.reporting.read',
    canRun ? 'finance.reporting.run' : '',
    canExport ? 'finance.reporting.export' : '',
    canViewRestricted ? 'finance.reporting.restricted' : '',
  ].filter(Boolean);
}

function reportingCatalogPayload(
  recentRuns: unknown[],
  permissions = { canRun: true, canExport: true, canViewRestricted: true },
) {
  return {
    reports: [
      {
        report_key: 'margin_summary',
        title: 'Margin Summary',
        description: 'Margin snapshot across finance evidence.',
        source_summary: 'loads, finance rates, accounting, and carrier payments',
        restricted: true,
        available: true,
        required_filters: ['date_from', 'date_to'],
        supported_formats: ['csv'],
        run_route: '/api/finance/reports/margin_summary/run',
      },
      {
        report_key: 'audit_activity',
        title: 'Audit Activity',
        description: 'Route-owned audit activity.',
        source_summary: 'search_audit_log',
        restricted: false,
        available: true,
        required_filters: ['date_from', 'date_to'],
        supported_formats: ['csv'],
        run_route: '/api/finance/reports/audit_activity/run',
      },
    ],
    recent_runs: recentRuns,
    permissions: {
      can_run: permissions.canRun,
      can_export: permissions.canExport,
      can_view_restricted: permissions.canViewRestricted,
    },
  };
}

function reportingRunPayload() {
  return {
    run_id: 'reporting-run-1',
    report_key: 'margin_summary',
    report_title: 'Margin Summary',
    status: 'completed',
    date_from: '2026-06-01',
    date_to: '2026-06-30',
    filters: {},
    result_snapshot: {
      generated_from: {
        loads: 2,
        documents: 1,
        audit_events: 3,
      },
      rows: [
        {
          label: 'June',
          load_count: 2,
          document_count: 1,
          audit_event_count: 3,
          revenue_amount: '2000',
          cost_amount: '1500',
          margin_amount: '500',
          margin_percent: '25',
          redaction_state: 'full',
        },
      ],
    },
    row_count: 1,
    redaction_state: 'full',
    export_formats: ['csv'],
    export_ready: true,
    error_code: null,
    created_at: '2026-06-24T12:00:00Z',
    completed_at: '2026-06-24T12:00:01Z',
  };
}

async function expectVisibleControlsDoNotOverlap(locators: Locator[]) {
  const boxes = [];
  for (const locator of locators) {
    const box = await locator.boundingBox();
    expect(box, `Expected ${await locator.evaluate((node) => node.getAttribute('aria-label') || node.textContent)} to have a box`).not.toBeNull();
    boxes.push(box!);
  }

  for (let index = 0; index < boxes.length; index += 1) {
    for (let next = index + 1; next < boxes.length; next += 1) {
      expect(boxesOverlap(boxes[index], boxes[next])).toBe(false);
    }
  }
}

function boxesOverlap(
  a: { x: number; y: number; width: number; height: number },
  b: { x: number; y: number; width: number; height: number },
) {
  return a.x < b.x + b.width
    && a.x + a.width > b.x
    && a.y < b.y + b.height
    && a.y + a.height > b.y;
}
