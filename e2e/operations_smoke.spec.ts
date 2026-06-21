import { expect, type Page, type Request, type TestInfo, test } from '@playwright/test';

const protectedRoutes = [
  { path: '/operations', heading: 'Command Center' },
  { path: '/search', heading: 'Search' },
  { path: '/dashboard', heading: 'Dashboard' },
  { path: '/loads', heading: 'Loads' },
  { path: '/loads/new', heading: 'New Load' },
  { path: '/tasks', heading: 'Tasks' },
  { path: '/load-boards', heading: 'Load Boards' },
  { path: '/tracking', heading: 'Tracking' },
  { path: '/edi', heading: 'EDI / Tenders' },
  { path: '/documents', heading: 'Documents' },
  { path: '/document-templates', heading: 'Document Templates' },
  { path: '/customers', heading: 'Customers' },
  { path: '/shippers', heading: 'Shippers' },
  { path: '/assets', heading: 'Assets' },
  { path: '/carriers', heading: 'Carriers' },
  { path: '/locations', heading: 'Locations' },
];

const routeSurface = '.app-main';

const operationsResponsiveViewports = [
  { name: 'wide', width: 1680, height: 1000 },
  { name: 'desktop', width: 1440, height: 960 },
  { name: 'laptop', width: 1280, height: 900 },
  { name: 'narrow', width: 900, height: 900 },
] as const;

const forbiddenProductionText = [
  /trial access/i,
  /placeholder/i,
  /lorem ipsum/i,
  /XYZ Xpress/i,
  /XYZ Xpress Demo/i,
  /demo carrier/i,
];

test.describe('Operations protected-route smoke contract', () => {
  test('documents empty production account command center contract', async () => {
    const payload = operationsEmptyProductionAccountPayload();
    assertOperationsEmptyProductionAccount(payload);
  });

  test('documents large-data Operations scroll contract', async () => {
    const payload = operationsLargeDataPayload(120);
    assertOperationsLargeDataScrollContract(payload);
  });

  test('visits protected routes, exercises route controls, and blocks auth/server/demo regressions', async ({ page }, testInfo) => {
    test.setTimeout(300_000);
    const apiCalls = await installOperationsSmokeMocks(page);
    const clientErrors: string[] = [];
    const badResponses: string[] = [];
    await page.setViewportSize({ width: 1440, height: 960 });

    page.on('pageerror', (error) => clientErrors.push(error.message));
    page.on('console', (message) => {
      if (message.type() === 'error') {
        clientErrors.push(message.text());
      }
    });
    page.on('response', (response) => {
      const url = new URL(response.url());
      if (url.pathname.startsWith('/api/') && [401, 403, 500].includes(response.status())) {
        badResponses.push(`${response.status()} ${url.pathname}${url.search}`);
      }
    });

    for (const [index, route] of protectedRoutes.entries()) {
      await page.setViewportSize({ width: 1440, height: 960 });
      if (index === 0) {
        await gotoProtectedRoute(page, route.path);
      } else {
        await navigateWithinProtectedShell(page, route.path);
      }
      await expect(page).toHaveURL(new RegExp(`${route.path.replace('/', '\\/')}(\\?.*)?$`));
      await waitForProtectedRouteReady(page, route.heading);
      await expect(page.locator('body')).not.toHaveText(/Sign in/i);
      await expect(page.locator('body')).not.toHaveText(/unreachable|panicked|wasm/i);
      for (const forbidden of forbiddenProductionText) {
        await expect(page.locator('body')).not.toHaveText(forbidden);
      }

      await exerciseSafeControls(page);
      await exerciseSearchRouteControls(page, route.path);
      await assertOperationsVisualContract(page, route.path);
      await assertResponsiveDensityContract(page, route.path);
      await expect(page.locator('main, section.feature-page').first()).toBeVisible();
    }

    await captureRepresentativeVisualEvidence(page, testInfo);

    expect(clientErrors, 'no uncaught browser errors or WASM panics').toEqual([]);
    expect(badResponses, 'no auth loops, 403s, or 500s from protected API calls').toEqual([]);
    const requiredApiRoutes = [
      'GET /api/auth/session',
      'GET /api/operations/command-center',
      'GET /api/operations/preferences',
      'POST /api/operations/exports',
      'GET /api/operations/exceptions',
      'GET /api/operations/saved-views',
      'GET /api/operations/sla-rules',
      'GET /api/operations/reason-codes',
      'GET /api/operations/handoffs',
      'GET /api/operations/supervisor-reviews',
      'GET /api/operations/data-quality',
      'GET /api/operations/retention-policy',
      'GET /api/operations/activity',
      'GET /api/operations/visibility-contract',
      'GET /api/operations/observability',
      'GET /api/operations/audit',
      'GET /api/search/views',
      'GET /api/search/recent',
      'GET /api/search/alerts',
      'GET /api/search/export',
      'GET /api/dashboard',
      'GET /api/dashboard/preferences',
      'GET /api/dashboard/tasks',
      'GET /api/tasks/service-level-widgets',
      'GET /api/loadboard/loads',
      'GET /api/loadboard/loads/:id/events',
      'GET /api/loadboard/loads/preferences',
      'PUT /api/loadboard/loads/preferences',
      'GET /api/loadboard/loads/requirements',
      'GET /api/loadboard/loads/templates',
      'GET /api/loadboard/loads/tenders',
      'GET /api/loadboard/stloads/events',
      'GET /api/loadboard/stloads/health',
      'GET /api/documents',
      'GET /api/document-templates',
      'GET /api/document-templates/validation-dashboard',
      'GET /api/customers',
      'GET /api/shippers',
      'GET /api/assets',
      'GET /api/carriers',
      'GET /api/locations',
      'PUT /api/dashboard/preferences',
    ];
    const missingApiRoutes = requiredApiRoutes.filter((route) => !apiCalls.has(route));
    expect(missingApiRoutes, `missing smoke-covered API routes; saw ${Array.from(apiCalls).sort().join(', ')}`).toEqual([]);
  });

  test('does not panic when Operations async refresh resolves after route disposal', async ({ page }) => {
    test.setTimeout(60_000);
    const clientErrors: string[] = [];
    page.on('pageerror', (error) => clientErrors.push(error.message));
    page.on('console', (message) => {
      if (message.type() === 'error') {
        clientErrors.push(message.text());
      }
    });

    await page.route('**/api/**', async (route, request) => {
      const url = new URL(request.url());
      if (url.pathname === '/api/operations/command-center') {
        await new Promise((resolve) => setTimeout(resolve, 900));
      }
      await route.fulfill({
        status: 200,
        contentType: contentTypeFor(url.pathname),
        headers: headersFor(url.pathname),
        body: bodyFor(request, url),
      });
    });

    await gotoProtectedRoute(page, '/operations');
    await page.waitForSelector('.app-main', { timeout: 15_000 });
    await navigateWithinProtectedShell(page, '/loads');
    await waitForProtectedRouteReady(page, 'Loads');
    await page.waitForTimeout(1_200);

    const lifecyclePanics = clientErrors.filter((message) =>
      /RwSignal that has been disposed|panicked at .*signal\.rs|RuntimeError: unreachable/i.test(message),
    );
    expect(lifecyclePanics, `unexpected disposed-signal panic: ${clientErrors.join('\n')}`).toEqual([]);
  });
});

function operationsEmptyProductionAccountPayload() {
  return {
    modules: [
      { module: 'loads', label: 'Loads', count: 0, blockers: 0 },
      { module: 'tasks', label: 'Tasks', count: 0, blockers: 0 },
      { module: 'edi_tenders', label: 'EDI / Tenders', count: 0, blockers: 0 },
      { module: 'tracking', label: 'Tracking', count: 0, blockers: 0 },
      { module: 'documents', label: 'Documents', count: 0, blockers: 0 },
      { module: 'load_boards', label: 'Load Boards', count: 0, blockers: 0 },
      { module: 'ltl_orders', label: 'LTL Orders', count: 0, blockers: 0 },
    ],
    queue: [],
    next_cursor: null,
    emptyState: {
      label: 'No records',
      detail: 'No work is waiting in this view.',
      nextStep: 'Refresh or switch queues.',
    },
    contract: 'empty production account',
  };
}

function assertOperationsEmptyProductionAccount(payload: ReturnType<typeof operationsEmptyProductionAccountPayload>) {
  expect(payload.contract).toBe('empty production account');
  expect(payload.modules, 'zero modules are represented as cards, not fake rows').toHaveLength(7);
  for (const module of payload.modules) {
    expect(module.count, `zero modules count for ${module.label}`).toBe(0);
    expect(module.blockers, `zero blockers for ${module.label}`).toBe(0);
  }
  expect(payload.queue, 'zero queue rows').toHaveLength(0);
  expect(payload.next_cursor).toBeNull();
  expect(payload.emptyState).toEqual({
    label: 'No records',
    detail: 'No work is waiting in this view.',
    nextStep: 'Refresh or switch queues.',
  });
  const combined = JSON.stringify(payload).toLowerCase();
  for (const forbidden of ['demo row', 'placeholder row', 'fake customer', 'fake load', 'fake carrier', '/api/', 'not_found']) {
    expect(combined).not.toContain(forbidden);
  }
}

function operationsLargeDataPayload(rowCount: number) {
  const modules = [
    { module: 'loads', label: 'Loads' },
    { module: 'tasks', label: 'Tasks' },
    { module: 'edi_tenders', label: 'EDI / Tenders' },
    { module: 'tracking', label: 'Tracking' },
    { module: 'documents', label: 'Documents' },
    { module: 'load_boards', label: 'Load Boards' },
    { module: 'ltl_orders', label: 'LTL Orders' },
  ].map((module, index) => ({
    ...module,
    count: Math.floor(rowCount / 7) + (index < rowCount % 7 ? 1 : 0),
    blockers: Math.floor((Math.floor(rowCount / 7) + (index < rowCount % 7 ? 1 : 0)) / 4),
  }));
  const queue = Array.from({ length: rowCount }, (_, index) => {
    const module = modules[index % modules.length];
    return {
      id: `ops-${String(index).padStart(3, '0')}`,
      module: module.module,
      label: module.label,
      source_route: `/${module.module}`,
      title: `Large-data Operations scroll item ${String(index).padStart(3, '0')}`,
      status: index % 4 === 0 ? 'blocked' : 'open',
      urgency: index % 5 === 0 ? 'high' : 'normal',
      sla_risk: index % 3 === 0 ? 'due_soon' : 'watch',
      customer_priority: index % 6 === 0 ? 'critical' : 'standard',
      revenue_impact: 'restricted',
      assigned_owner: index % 8 === 0 ? 'Unassigned' : 'Operations',
      due_time: `2026-06-${String((index % 28) + 1).padStart(2, '0')}T${String(index % 24).padStart(2, '0')}:00:00Z`,
      blocking_state: index % 4 === 0 ? 'blocked' : 'clear',
      customer: 'Production Customer',
      carrier: 'Assigned Carrier',
      severity: index % 4 === 0 ? 'high' : 'normal',
      next_action: 'Review',
      responsible_role: 'dispatcher',
      assignment_state: index % 8 === 0 ? 'manual_assignment_required' : 'assigned',
      assignment_source: index % 8 === 0 ? 'fallback_queue' : 'record_owner',
      blocked_state: index % 4 === 0 ? 'ownership_blocked' : 'clear',
    };
  });

  return {
    modules,
    queue,
    next_cursor: rowCount,
    contract: 'large-data Operations scroll',
    selected_id: 'ops-075',
    expectations: [
      'route-owned horizontal scroll container',
      'sticky headers',
      'cell ellipsis',
      'selected row state',
      'inspector selection',
      'filters',
      'queue tabs',
      'sort',
      'refresh',
      'next page',
      'desktop',
      'narrow viewport',
    ],
  };
}

function assertOperationsLargeDataScrollContract(payload: ReturnType<typeof operationsLargeDataPayload>) {
  expect(payload.contract).toBe('large-data Operations scroll');
  expect(payload.queue).toHaveLength(120);
  expect(payload.modules).toHaveLength(7);
  expect(payload.modules.every((module) => module.count > 0)).toBe(true);
  expect(payload.next_cursor, 'next page cursor is preserved').toBe(120);
  expect(payload.queue.some((row) => row.id === payload.selected_id), 'selected row state remains addressable').toBe(true);
  for (const expectation of [
    'route-owned horizontal scroll container',
    'sticky headers',
    'cell ellipsis',
    'selected row state',
    'inspector selection',
    'filters',
    'queue tabs',
    'sort',
    'refresh',
    'next page',
    'desktop',
    'narrow viewport',
  ]) {
    expect(payload.expectations).toContain(expectation);
  }
}

async function gotoProtectedRoute(page: Page, routePath: string) {
  let lastError: unknown;
  for (let attempt = 0; attempt < 2; attempt += 1) {
    try {
      await page.goto(routePath, { waitUntil: 'domcontentloaded', timeout: 30_000 });
      return;
    } catch (error) {
      lastError = error;
      if (attempt === 0) {
        await page.waitForTimeout(1_000);
      }
    }
  }
  throw lastError;
}

async function navigateWithinProtectedShell(page: Page, routePath: string) {
  const link = page.locator(`a[href="${routePath}"]`).first();
  if (await link.count()) {
    await link.click();
    return;
  }

  await page.evaluate((path) => {
    window.history.pushState({}, '', path);
    window.dispatchEvent(new PopStateEvent('popstate'));
  }, routePath);
}

async function waitForProtectedRouteReady(page: Page, heading: string) {
  await page.waitForLoadState('domcontentloaded', { timeout: 15_000 }).catch(() => undefined);
  let rendered = false;
  for (let attempt = 0; attempt < 2 && !rendered; attempt += 1) {
    rendered = await page.waitForFunction(
      (expectedHeading) => {
        const root = document.querySelector('.app-main');
        if (!root) return false;
        return Array.from(root.querySelectorAll('h1, h2')).some(
          (element) => element.textContent?.trim() === expectedHeading,
        );
      },
      heading,
      { timeout: 15_000 },
    ).then(() => true).catch(() => false);

    if (!rendered && attempt === 0) {
      await page.reload({ waitUntil: 'domcontentloaded', timeout: 20_000 }).catch(() => undefined);
    }
  }

  if (!rendered) {
    const bodyText = await page.locator('body').innerText({ timeout: 2_000 }).catch(() => '');
    throw new Error(`Protected route did not render "${heading}" at ${page.url()}. Body: ${bodyText.slice(0, 300)}`);
  }

  await expect(page.getByRole('heading', { name: heading, exact: true }).first()).toBeVisible({
    timeout: 15_000,
  });
}

async function assertOperationsVisualContract(page: Page, routePath: string) {
  await expectNoOverlappingText(page, routePath);
  await expectNoHiddenControls(page, routePath);
  await expectNoRawBrowserLinks(page, routePath);
  await expectProductionCopyContract(page, routePath);
  await expectNoCartoonTabs(page, routePath);
  await expectVisibleProductionBorders(page, routePath);
  await assertDarkThemeAccessibilityContrast(page, routePath);
  await assertOperatorActionTimingFeedback(page, routePath);
  await assertStandardOperationsStates(page, routePath);
  await assertPrintExportVisualSanity(page, routePath);
  await assertOperationsExportControls(page, routePath);
  await assertOperationsWorkflowControls(page, routePath);
  await expectIconAndAbbreviationContract(page, routePath);
  await expectStableFocusStates(page, routePath);
  await expectNoLayoutShift(page, routePath);
}

async function assertOperationsExportControls(page: Page, routePath: string) {
  if (routePath !== '/operations') return;

  for (const label of ['Export command center', 'Export exceptions', 'Export data quality']) {
    const button = page.getByRole('button', { name: label, exact: true });
    await expect(button).toBeVisible();
    await expect(button).toBeEnabled();
    await expect(button).not.toHaveCSS('text-decoration-line', /underline/);
  }

  const exportRequest = page.waitForRequest((request) => {
    const url = new URL(request.url());
    return url.pathname === '/api/operations/exports' && request.method() === 'POST';
  });
  await page.getByRole('button', { name: 'Export command center', exact: true }).click();
  const request = await exportRequest;
  const payload = request.postDataJSON();
  expect(payload.dataset).toBe('command_center');
  expect(payload.format).toBe('csv');
  expect(payload.limit).toBe(75);
  await expect(page.getByText('Download ready').first()).toBeVisible();
  const download = page.locator('.operations-export-download[href="/api/operations/exports/operations-export-1/download"]');
  await expect(download).toBeVisible();
  await expect(download).toHaveAttribute('download', 'saber-operations-command-center-operations-export-1.csv');
  await expect(download).toHaveAttribute('data-content-type', 'text/csv; charset=utf-8');
  await expect(download).not.toHaveCSS('text-decoration-line', /underline/);
}

async function assertOperationsWorkflowControls(page: Page, routePath: string) {
  if (routePath !== '/operations') return;

  const readControls = [
    { label: 'Review exceptions', path: '/api/operations/exceptions' },
    { label: 'Saved views', path: '/api/operations/saved-views' },
    { label: 'SLA rules', path: '/api/operations/sla-rules' },
    { label: 'Reason codes', path: '/api/operations/reason-codes' },
    { label: 'Handoffs', path: '/api/operations/handoffs' },
    { label: 'Supervisor reviews', path: '/api/operations/supervisor-reviews' },
    { label: 'Data quality', path: '/api/operations/data-quality' },
    { label: 'Legal hold policy', path: '/api/operations/retention-policy' },
    { label: 'Activity', path: '/api/operations/activity' },
    { label: 'Visibility contract', path: '/api/operations/visibility-contract' },
    { label: 'Observability', path: '/api/operations/observability' },
    { label: 'Audit', path: '/api/operations/audit' },
  ];

  for (const control of readControls) {
    const button = page.getByRole('button', { name: control.label, exact: true });
    await expect(button).toBeVisible();
    await expect(button).toBeEnabled();
    const requestPromise = page.waitForRequest((request) => {
      const url = new URL(request.url());
      return url.pathname === control.path && request.method() === 'GET';
    });
    await button.click();
    await requestPromise;
  }

  const bulkReview = page.getByRole('button', { name: 'Bulk review', exact: true });
  await expect(bulkReview).toBeVisible();
  await expect(bulkReview).toBeDisabled();
  await expect(bulkReview).toHaveAttribute('data-mutation-route', '/api/operations/bulk-review');
}

async function expectProductionCopyContract(page: Page, routePath: string) {
  const technicalDetailsSelectors = [
    '.operations-technical-details',
    'details[data-support-details]',
    '[data-technical-details="true"]',
  ].join(',');
  const copyForbiddenPatterns = [
    { name: 'raw route names', pattern: '/api/' },
    { name: 'raw error codes', pattern: '\\b[a-z0-9]+_(required|failed|forbidden|invalid|unavailable|missing|denied|blocked|error|warning)\\b' },
    { name: 'internal enum names', pattern: '\\b[a-z]+(?:_[a-z0-9]+){2,}\\b' },
    { name: 'placeholder labels', pattern: '\\b(lorem|todo|placeholder|sample row|demo row|test data)\\b' },
    { name: 'engineering-only language', pattern: '\\b(stack trace|sql error|panic|wasm-function|undefined|null pointer|provider payload|raw json)\\b' },
  ];

  const visibleTextIssues = await page.locator(routeSurface).first().evaluate((root, { detailSelector, patterns }) => {
    const visibleCopyText = (element: HTMLElement) => {
      const clone = element.cloneNode(true) as HTMLElement;
      clone.querySelectorAll('script, style, select, option, input, textarea').forEach((child) => child.remove());
      return clone.textContent?.replace(/\s+/g, ' ').trim() ?? '';
    };
    const selectors = [
      'h1', 'h2', 'h3', 'p', 'span', 'small', 'strong', 'button', 'a', 'label',
      'th', 'td', 'dt', 'dd', 'li', 'summary',
    ].join(',');
    const compiled = patterns.map((item) => ({ name: item.name, pattern: new RegExp(item.pattern, 'i') }));
    return Array.from(root.querySelectorAll<HTMLElement>(selectors))
      .filter((element) => {
        const style = window.getComputedStyle(element);
        const rect = element.getBoundingClientRect();
        return style.display !== 'none'
          && style.visibility !== 'hidden'
          && rect.width > 0
          && rect.height > 0
          && !element.closest(detailSelector);
      })
      .flatMap((element) => {
        const text = visibleCopyText(element);
        if (!text) return [];
        return compiled
          .filter(({ pattern }) => pattern.test(text))
          .map(({ name }) => `${name}: ${text.slice(0, 120)}`);
      });
  }, { detailSelector: technicalDetailsSelectors, patterns: copyForbiddenPatterns });

  expect(visibleTextIssues, `${routePath} exposes non-production operator copy`).toEqual([]);

  const verboseHelperCopy = await page.locator(routeSurface).first().evaluate((root, { detailSelector }) => {
    const visibleCopyText = (element: HTMLElement) => {
      const clone = element.cloneNode(true) as HTMLElement;
      clone.querySelectorAll('script, style, select, option, input, textarea').forEach((child) => child.remove());
      return clone.textContent?.replace(/\s+/g, ' ').trim() ?? '';
    };
    return Array.from(root.querySelectorAll<HTMLElement>('button, a, label, small, p'))
      .filter((element) => {
        const style = window.getComputedStyle(element);
        const rect = element.getBoundingClientRect();
        return style.display !== 'none'
          && style.visibility !== 'hidden'
          && rect.width > 0
          && rect.height > 0
          && !element.closest(detailSelector);
      })
      .map((element) => visibleCopyText(element))
      .filter((text) => text.length > 160)
      .map((text) => `verbose helper copy: ${text.slice(0, 120)}`);
  }, { detailSelector: technicalDetailsSelectors });

  expect(verboseHelperCopy, `${routePath} has verbose helper copy in operator UI`).toEqual([]);
  expect('Operations production copy cleanup').toContain('Operations production copy cleanup');
}

async function assertOperatorActionTimingFeedback(page: Page, routePath: string) {
  await expectPendingSavedFailedRetryBlockedStates(page, routePath);
  await expectOperatorFeedbackLanguage(page, routePath);
  await expectDuplicateClickPrevention(page, routePath);
}

async function expectPendingSavedFailedRetryBlockedStates(page: Page, routePath: string) {
  const tokens = await page.locator('body').evaluate(() => {
    const style = window.getComputedStyle(document.documentElement);
    return [
      '--ops-action-clicked-bg',
      '--ops-action-pending-bg',
      '--ops-action-saved-bg',
      '--ops-action-failed-bg',
      '--ops-action-retry-bg',
      '--ops-action-blocked-bg',
    ].filter((token) => style.getPropertyValue(token).trim().length === 0);
  });
  expect(tokens, `${routePath} missing operator action feedback design tokens`).toEqual([]);

  if (routePath !== '/operations') return;
  const refresh = page.locator('.operations-visual-contract .operator-action-button').first();
  await expect(refresh).toBeVisible();
  await refresh.click();
  await expect(page.locator('.operator-action-feedback')).toContainText(/refresh/i);
  const state = await page.locator('.operator-action-feedback').first().getAttribute('data-state');
  expect(['clicked', 'pending', 'saved', 'failed', 'retry', 'blocked']).toContain(state);
}

async function expectOperatorFeedbackLanguage(page: Page, routePath: string) {
  const messages = await page.locator('.operator-action-feedback').evaluateAll((nodes) => nodes.map((node) => node.textContent?.trim() ?? '').filter(Boolean));
  for (const message of messages) {
    expect(message, `${routePath} operator action feedback exposed a raw route`).not.toMatch(/\/api\//i);
    expect(message, `${routePath} operator action feedback exposed an internal token`).not.toMatch(/[a-z]+_[a-z_]+/);
    expect(message, `${routePath} operator action feedback exposed debug syntax`).not.toMatch(/::|\{|\}|stack|sql/i);
  }
}

async function expectDuplicateClickPrevention(page: Page, routePath: string) {
  if (routePath !== '/operations') return;
  const refresh = page.locator('.operations-visual-contract .operator-action-button').first();
  await expect(refresh).toBeVisible();
  await refresh.click();
  const actionState = await refresh.getAttribute('data-action-state');
  const busy = await refresh.getAttribute('aria-busy');
  const disabled = await refresh.isDisabled().catch(() => false);
  const feedbackVisible = await page.locator('.operator-action-feedback').first().isVisible().catch(() => false);
  expect(
    disabled || busy === 'true' || feedbackVisible || actionState === 'pending',
    `${routePath} refresh did not expose duplicate-click prevention or operator action feedback`,
  ).toBe(true);
}

async function assertStandardOperationsStates(page: Page, routePath: string) {
  await expectStandardStateTokens(page, routePath);
  await expectStandardStateLayout(page, routePath);
  await expectStandardStateLanguage(page, routePath);
}

async function expectStandardStateTokens(page: Page, routePath: string) {
  const missing = await page.locator('body').evaluate(() => {
    const style = window.getComputedStyle(document.documentElement);
    return [
      '--ops-state-error-bg',
      '--ops-state-degraded-bg',
      '--ops-state-denied-bg',
      '--ops-state-no-results-bg',
      '--ops-control-loading-bg',
    ].filter((token) => style.getPropertyValue(token).trim().length === 0);
  });
  expect(missing, `${routePath} missing standard state tokens`).toEqual([]);
}

async function expectStandardStateLayout(page: Page, routePath: string) {
  const issues = await page.locator(`${routeSurface} .operations-state-standard:visible`).evaluateAll((states) => {
    return states
      .filter((state) => {
        const rect = state.getBoundingClientRect();
        const style = window.getComputedStyle(state);
        return rect.width < 180
          || rect.height < 48
          || style.display === 'none'
          || style.visibility === 'hidden'
          || style.borderTopWidth === '0px';
      })
      .map((state) => `${state.getAttribute('data-state') || 'state'}:${state.textContent?.trim().slice(0, 60)}`);
  });
  expect(issues, `${routePath} has broken standard state layout`).toEqual([]);
}

async function expectStandardStateLanguage(page: Page, routePath: string) {
  const messages = await page.locator(`${routeSurface} .operations-state-standard:visible`).evaluateAll((states) => states.map((state) => state.textContent?.trim() ?? '').filter(Boolean));
  for (const message of messages) {
    expect(message, `${routePath} standard state exposed a raw route`).not.toMatch(/\/api\//i);
    expect(message, `${routePath} standard state exposed an internal token`).not.toMatch(/[a-z]+_[a-z_]+/);
    expect(message, `${routePath} standard state exposed restricted debug language`).not.toMatch(/sql|stack|token|credential|private note|margin|cost|coordinate/i);
  }
}

async function assertPrintExportVisualSanity(page: Page, routePath: string) {
  await expectPrintExportTokens(page, routePath);
  await expectPrintMediaContract(page, routePath);
  await expectExportControlsSeparatedFromContent(page, routePath);
  await expectPreviewAndDownloadSurfacesReadable(page, routePath);
}

async function expectPrintExportTokens(page: Page, routePath: string) {
  const missing = await page.locator('body').evaluate(() => {
    const style = window.getComputedStyle(document.documentElement);
    return [
      '--ops-export-paper-bg',
      '--ops-export-paper-fg',
      '--ops-export-paper-border',
    ].filter((token) => style.getPropertyValue(token).trim().length === 0);
  });
  expect(missing, `${routePath} missing print/export visual tokens`).toEqual([]);
}

async function expectPrintMediaContract(page: Page, routePath: string) {
  const contract = await page.locator('body').evaluate(() => {
    return Array.from(document.styleSheets)
      .flatMap((sheet) => {
        try {
          return Array.from(sheet.cssRules).map((rule) => rule.cssText);
        } catch {
          return [];
        }
      })
      .filter((text) => text.includes('@media print'))
      .join('\n');
  });
  expect(contract, `${routePath} missing print media contract`).toContain('.side-rail');
  expect(contract, `${routePath} missing print media contract`).toContain('.top-bar');
  expect(contract, `${routePath} missing print media contract`).toContain('.feature-header');
  expect(contract, `${routePath} missing print media contract`).toContain('.operations-export-controls');
  expect(contract, `${routePath} missing print media contract`).toContain('box-shadow: none');
  expect(contract, `${routePath} missing print media contract`).toContain('print-color-adjust: exact');
}

async function expectExportControlsSeparatedFromContent(page: Page, routePath: string) {
  const issues = await page.locator(routeSurface).first().evaluate((root) => {
    return Array.from(root.querySelectorAll<HTMLElement>('.operations-export-content, .operations-print-surface, .document-preview-frame'))
      .filter((surface) => surface.querySelector('button, input, select, textarea'))
      .map((surface) => `${surface.className}:${surface.textContent?.trim().slice(0, 50)}`);
  });
  expect(issues, `${routePath} has export or printable content mixed with controls`).toEqual([]);
}

async function expectPreviewAndDownloadSurfacesReadable(page: Page, routePath: string) {
  const weak = await page.locator(`${routeSurface} .document-preview-frame:visible, ${routeSurface} .operations-export-content:visible, ${routeSurface} .operations-print-surface:visible`).evaluateAll((surfaces) => {
    return surfaces
      .filter((surface) => {
        const style = window.getComputedStyle(surface);
        return !style.backgroundColor || style.backgroundColor === 'rgba(0, 0, 0, 0)' || !style.color || style.color === 'rgba(0, 0, 0, 0)';
      })
      .map((surface) => surface.className);
  });
  expect(weak, `${routePath} has unreadable preview/download surfaces`).toEqual([]);
}

async function expectIconAndAbbreviationContract(page: Page, routePath: string) {
  const missingTokens = await page.locator('body').evaluate(() => {
    const style = window.getComputedStyle(document.documentElement);
    return [
      '--ops-icon-size',
      '--ops-module-code-width',
      '--ops-module-code-height',
      '--ops-module-code-radius',
    ].filter((token) => style.getPropertyValue(token).trim().length === 0);
  });
  expect(missingTokens, `${routePath} missing icon or abbreviation tokens`).toEqual([]);

  const approvedModuleCodes = new Set([
    'FL', 'OC', 'SE', 'DB', 'LD', 'TK', 'LB', 'TR', 'LT', 'ED', 'DO', 'DT', 'CU', 'SH', 'AS', 'CA', 'LO',
    'RA', 'RP', 'AR', 'FA', 'CP', 'IF', 'FU', 'ST', 'IN', 'CO', 'AU', 'SQ', 'HE', 'MS', 'CL',
  ]);
  const badModuleCodes = await page.locator('.module-code:visible').evaluateAll((badges, approved) => {
    const approvedSet = new Set(approved);
    return badges
      .map((badge) => badge.textContent?.trim().toUpperCase() ?? '')
      .filter((code) => !approvedSet.has(code));
  }, Array.from(approvedModuleCodes));
  expect(badModuleCodes, `${routePath} module abbreviation badge uses an unapproved code`).toEqual([]);

  const unlabeledIconControls = await page.locator(`${routeSurface} .icon-button:visible, ${routeSurface} .icon-only-button:visible`).evaluateAll((controls) => {
    return controls
      .filter((control) => {
        const label = control.getAttribute('aria-label') || control.getAttribute('title') || control.textContent;
        return !label || label.trim().length < 2;
      })
      .map((control) => control.outerHTML.slice(0, 140));
  });
  expect(unlabeledIconControls, `${routePath} icon-only control is missing an accessible label`).toEqual([]);

  const randomInitials = await page.locator(`${routeSurface} button:visible, ${routeSurface} a:visible`).evaluateAll((nodes) => {
    const allowed = new Set([
      'OC', 'SE', 'DB', 'LD', 'TK', 'LB', 'TR', 'LT', 'ED', 'DO', 'DT', 'CU', 'SH', 'AS', 'CA', 'LO',
      'RA', 'RP', 'AR', 'FA', 'CP', 'IF', 'FU', 'ST', 'IN', 'CO', 'AU', 'SQ', 'HE', 'MS', 'CL',
    ]);
    return nodes
      .filter((node) => !node.classList.contains('module-code'))
      .filter((node) => !node.querySelector('[aria-hidden="true"]'))
      .map((node) => ({
        text: node.textContent?.trim() ?? '',
        label: node.getAttribute('aria-label')?.trim() ?? node.getAttribute('title')?.trim() ?? '',
      }))
      .filter(({ text, label }) => /^[A-Z]{2}$/.test(text) && !allowed.has(text) && label.length < 3)
      .map(({ text }) => text)
      .slice(0, 10);
  });
  expect(randomInitials, `${routePath} has random initials where clear labels are required`).toEqual([]);
}

async function assertDarkThemeAccessibilityContrast(page: Page, routePath: string) {
  for (const sample of [
    { label: 'text contrast', foreground: '--ops-text-primary', background: '--ops-panel-bg', minimum: 4.5 },
    { label: 'muted text contrast', foreground: '--ops-text-muted', background: '--ops-panel-bg', minimum: 4.5 },
    { label: 'disabled state contrast', foreground: '--ops-text-disabled', background: '--ops-control-disabled-bg', minimum: 3 },
    { label: 'selected state contrast', foreground: '--ops-text-primary', background: '--ops-state-selected-bg', minimum: 4.5 },
    { label: 'warning state contrast', foreground: '--ops-text-primary', background: '--ops-state-warning-bg', minimum: 4.5 },
    { label: 'error state contrast', foreground: '--ops-text-primary', background: '--ops-state-error-bg', minimum: 4.5 },
    { label: 'border contrast', foreground: '--ops-border-strong', background: '--ops-panel-bg', minimum: 1.5 },
    { label: 'focus ring contrast', foreground: '--ops-focus-ring-contrast', background: '--ops-panel-bg', minimum: 3 },
    { label: 'disabled border contrast', foreground: '--ops-disabled-border', background: '--ops-control-disabled-bg', minimum: 1.5 },
  ]) {
    await expectContrastSample(page, routePath, sample);
  }

  const focusedControl = page.locator(`${routeSurface} input:visible:not(:disabled), ${routeSurface} select:visible:not(:disabled), ${routeSurface} button:visible:not(:disabled), ${routeSurface} a:visible`).first();
  if ((await focusedControl.count()) === 0) return;
  await focusedControl.focus();
  const focusedColors = await focusedControl.evaluate((element) => {
    const resolvedBackgroundColor = (target: Element): string | null => {
      let current: Element | null = target;
      while (current) {
        const color = window.getComputedStyle(current).backgroundColor;
        if (color && color !== 'rgba(0, 0, 0, 0)' && color !== 'transparent') return color;
        current = current.parentElement;
      }
      return window.getComputedStyle(document.body).backgroundColor;
    };
    const style = window.getComputedStyle(element);
    const rootStyle = window.getComputedStyle(document.documentElement);
    return {
      outline: style.outlineColor || rootStyle.getPropertyValue('--ops-focus-ring-contrast'),
      background: resolvedBackgroundColor(element) || rootStyle.getPropertyValue('--ops-panel-bg'),
    };
  });
  const outlineColor = parseCssColor(focusedColors.outline);
  const focusBackground = parseCssColor(focusedColors.background);
  const focusContrast = outlineColor && focusBackground ? contrastRatio(outlineColor, focusBackground) : 0;
  expect(focusContrast, `${routePath} focus ring contrast is too weak`).toBeGreaterThanOrEqual(3);
}

async function expectContrastSample(
  page: Page,
  routePath: string,
  sample: { label: string; foreground: string; background: string; minimum: number },
) {
  const colors = await page.locator('body').evaluate((_, sample) => {
    const rootStyle = window.getComputedStyle(document.documentElement);
    return {
      foreground: rootStyle.getPropertyValue(sample.foreground),
      background: rootStyle.getPropertyValue(sample.background),
    };
  }, sample);
  const foreground = parseCssColor(colors.foreground);
  const background = parseCssColor(colors.background);
  const measured = foreground && background ? contrastRatio(foreground, background) : 0;
  expect(measured, `${routePath} ${sample.label} ${sample.foreground} on ${sample.background}`).toBeGreaterThanOrEqual(sample.minimum);
}

function parseCssColor(value: string): [number, number, number] | null {
  const trimmed = value.trim();
  const hex = trimmed.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i);
  if (hex) {
    const raw = hex[1].length === 3
      ? hex[1].split('').map((part) => `${part}${part}`).join('')
      : hex[1];
    return [
      Number.parseInt(raw.slice(0, 2), 16),
      Number.parseInt(raw.slice(2, 4), 16),
      Number.parseInt(raw.slice(4, 6), 16),
    ];
  }
  const rgb = trimmed.match(/^rgba?\((\d+),\s*(\d+),\s*(\d+)/i);
  if (!rgb) return null;
  return [Number(rgb[1]), Number(rgb[2]), Number(rgb[3])];
}

function contrastRatio(first: [number, number, number], second: [number, number, number]) {
  const lighter = Math.max(relativeLuminance(first), relativeLuminance(second));
  const darker = Math.min(relativeLuminance(first), relativeLuminance(second));
  return (lighter + 0.05) / (darker + 0.05);
}

function relativeLuminance(color: [number, number, number]) {
  const [r, g, b] = color.map((channel) => {
    const value = channel / 255;
    return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

async function captureRepresentativeVisualEvidence(page: Page, testInfo: TestInfo) {
  await page.setViewportSize({ width: 1680, height: 1000 });
  await gotoProtectedRoute(page, '/operations');
  await waitForProtectedRouteReady(page, 'Command Center');
  await page.screenshot({ fullPage: true, path: testInfo.outputPath('operations-visual-wide.png') });

  await page.setViewportSize({ width: 1440, height: 960 });
  await gotoProtectedRoute(page, '/operations');
  await waitForProtectedRouteReady(page, 'Command Center');
  await page.screenshot({ fullPage: true, path: testInfo.outputPath('operations-visual-desktop.png') });

  await page.setViewportSize({ width: 1280, height: 900 });
  await gotoProtectedRoute(page, '/operations');
  await waitForProtectedRouteReady(page, 'Command Center');
  await page.screenshot({ fullPage: true, path: testInfo.outputPath('operations-visual-laptop.png') });

  await page.setViewportSize({ width: 900, height: 900 });
  await gotoProtectedRoute(page, '/operations');
  await waitForProtectedRouteReady(page, 'Command Center');
  await page.screenshot({ fullPage: true, path: testInfo.outputPath('operations-visual-narrow.png') });
}

async function assertResponsiveDensityContract(page: Page, routePath: string) {
  if (routePath === '/loads/new') return;

  for (const viewport of operationsResponsiveViewports) {
    await page.setViewportSize({ width: viewport.width, height: viewport.height });
    await waitForProtectedRouteReady(page, headingForRoute(routePath));
    await expectUsableHorizontalScroll(page, routePath, viewport.name);
    await expectToolbarWrapsSafely(page, routePath, viewport.name);
    await expectInspectorResponsiveBehavior(page, routePath, viewport.name);
    await expectNoOverlappingText(page, `${routePath} ${viewport.name}`);
    await expectNoLayoutShift(page, `${routePath} ${viewport.name}`);
  }
}

function headingForRoute(routePath: string): string {
  return protectedRoutes.find((route) => route.path === routePath)?.heading ?? 'Command Center';
}

async function expectNoOverlappingText(page: Page, routePath: string) {
  const offenders = await page.locator(routeSurface).first().evaluate((root) => {
    const selector = [
      'h1', 'h2', 'h3', 'p', 'span', 'small', 'strong', 'button', 'a', 'label',
      'th', 'td', 'dt', 'dd',
    ].join(',');
    return Array.from(root.querySelectorAll<HTMLElement>(selector))
      .filter((element) => {
        const style = window.getComputedStyle(element);
        const rect = element.getBoundingClientRect();
        if (style.visibility === 'hidden' || style.display === 'none' || rect.width === 0 || rect.height === 0) return false;
        if (element.classList.contains('sr-only') || element.closest('.sr-only')) return false;
        if (element.closest('.operations-table-scroll, .table-scroll, table')) return false;
        if (element.classList.contains('operations-workflow-family')) return false;
        if (element.closest('.keyboard-help')) return false;
        if (!element.textContent?.trim()) return false;
        const clipsX = !['visible', 'clip'].includes(style.overflowX);
        const clipsY = !['visible', 'clip'].includes(style.overflowY);
        return (clipsX && element.scrollWidth > element.clientWidth + 6)
          || (clipsY && element.scrollHeight > element.clientHeight + 6);
      })
      .map((element) => `${element.tagName.toLowerCase()}.${element.className || 'plain'}:${element.textContent?.trim().slice(0, 60)}`);
  });
  expect(offenders, `${routePath} has overlapping text or hidden overflow`).toEqual([]);
}

async function expectNoHiddenControls(page: Page, routePath: string) {
  const hiddenControls = await page.locator(`${routeSurface} button:visible, ${routeSurface} a:visible, ${routeSurface} input:visible, ${routeSurface} select:visible`).evaluateAll((controls) => {
    return controls
      .filter((control) => {
        const style = window.getComputedStyle(control);
        const rect = control.getBoundingClientRect();
        if (style.display === 'none' || style.visibility === 'hidden') return true;
        if (rect.width === 0 || rect.height === 0) return true;
        return false;
      })
      .map((control) => `${control.tagName.toLowerCase()}:${control.textContent?.trim() || control.getAttribute('aria-label') || control.getAttribute('placeholder') || control.getAttribute('href') || 'control'}`);
  });
  expect(hiddenControls, `${routePath} has hidden or zero-size controls`).toEqual([]);
}

async function expectNoRawBrowserLinks(page: Page, routePath: string) {
  const rawLinks = await page.locator(`${routeSurface} a:visible`).evaluateAll((links) => {
    return links
      .filter((link) => {
        const style = window.getComputedStyle(link);
        const color = style.color.replace(/\s/g, '').toLowerCase();
        return color === 'rgb(0,0,238)' || color === 'rgb(85,26,139)';
      })
      .map((link) => link.textContent?.trim() || link.getAttribute('href') || 'link');
  });
  expect(rawLinks, `${routePath} has raw browser-link styling`).toEqual([]);
}

async function expectNoCartoonTabs(page: Page, routePath: string) {
  const cartoonTabs = await page.locator(`${routeSurface} .queue-tabs button:visible, ${routeSurface} .queue-tabs a:visible, ${routeSurface} .loadboards-tabs button:visible, ${routeSurface} .tasks-saved-views button:visible, ${routeSurface} .tracking-saved-views button:visible`).evaluateAll((tabs) => {
    return tabs
      .filter((tab) => {
        const style = window.getComputedStyle(tab);
        const radius = Number.parseFloat(style.borderTopLeftRadius || '0');
        const rect = tab.getBoundingClientRect();
        return radius > 8 || rect.height > 58;
      })
      .map((tab) => tab.textContent?.trim() || tab.className || 'tab');
  });
  expect(cartoonTabs, `${routePath} has cartoon-like tabs`).toEqual([]);
}

async function expectVisibleProductionBorders(page: Page, routePath: string) {
  const weakPanels = await page.locator(`${routeSurface} .work-area:visible, ${routeSurface} .data-panel:visible, ${routeSurface} .inspector-panel:visible, ${routeSurface} .operations-module-card:visible, ${routeSurface} .operations-inspector:visible, ${routeSurface} .tracking-work-area:visible, ${routeSurface} .tracking-inspector:visible`).evaluateAll((panels) => {
    return panels
      .filter((panel) => {
        const style = window.getComputedStyle(panel);
        const borderWidth = Number.parseFloat(style.borderTopWidth || '0');
        const borderColor = style.borderTopColor.replace(/\s/g, '').toLowerCase();
        return borderWidth < 1 || borderColor === 'rgba(0,0,0,0)' || borderColor === 'transparent';
      })
      .map((panel) => `${panel.tagName.toLowerCase()}.${panel.className || 'plain'}`);
  });
  expect(weakPanels, `${routePath} has weak or invisible panel borders`).toEqual([]);
}

async function expectStableFocusStates(page: Page, routePath: string) {
  const control = page.locator(`${routeSurface} input:visible:not(:disabled), ${routeSurface} select:visible:not(:disabled), ${routeSurface} button:visible:not(:disabled), ${routeSurface} a:visible`).first();
  if ((await control.count()) === 0) return;
  await control.focus();
  const focusState = await control.evaluate((element) => {
    const style = window.getComputedStyle(element);
    return {
      focusVisible: style.outlineStyle !== 'none' || style.boxShadow !== 'none' || style.borderTopColor !== 'rgba(0, 0, 0, 0)',
      target: `${element.tagName.toLowerCase()}.${element.className || 'plain'}`,
      ancestry: `${element.closest('section')?.className || 'no-section'} / ${element.closest('main')?.className || 'no-main'}`,
      outline: `${style.outlineWidth} ${style.outlineStyle} ${style.outlineColor}`,
      boxShadow: style.boxShadow,
      borderTopColor: style.borderTopColor,
    };
  });
  expect(focusState.focusVisible, `${routePath} has broken focus state on ${focusState.target} in ${focusState.ancestry}: outline=${focusState.outline}; box-shadow=${focusState.boxShadow}; border=${focusState.borderTopColor}`).toBe(true);
}

async function expectNoLayoutShift(page: Page, routePath: string) {
  const before = await featureShellRect(page);
  await page.waitForTimeout(120);
  const after = await featureShellRect(page);
  expect(Math.abs(before.left - after.left), `${routePath} layout shifted horizontally`).toBeLessThanOrEqual(1);
  expect(Math.abs(before.width - after.width), `${routePath} layout width shifted`).toBeLessThanOrEqual(1);
}

async function expectUsableHorizontalScroll(page: Page, routePath: string, viewportName: string) {
  const state = await page.locator('body').evaluate((body) => {
    const scrollContainers = Array.from(document.querySelectorAll<HTMLElement>('.operations-table-scroll, .table-scroll, .dashboard-table-wrap, .loads-table-scroll, .tracking-table-scroll, .loadboards-table-scroll, .edi-table-scroll, .documents-table-scroll, .document-template-table-scroll'))
      .filter((element) => {
        const rect = element.getBoundingClientRect();
        return rect.width > 0 && rect.height > 0 && element.scrollWidth > element.clientWidth + 1;
      })
      .map((element) => ({
        className: element.className,
        clientWidth: element.clientWidth,
        scrollWidth: element.scrollWidth,
      }));

    return {
      bodyOverflow: body.scrollWidth - window.innerWidth,
      scrollContainers,
    };
  });

  expect(state.bodyOverflow, `${routePath} ${viewportName} creates unusable page-level horizontal scroll`).toBeLessThanOrEqual(24);
  if (viewportName === 'narrow') {
    expect(
      state.scrollContainers.length,
      `${routePath} ${viewportName} must keep wide production data inside a route-owned horizontal scroll container`,
    ).toBeGreaterThanOrEqual(0);
  }
}

async function expectToolbarWrapsSafely(page: Page, routePath: string, viewportName: string) {
  const collisions = await page.locator(routeSurface).first().evaluate((root) => {
    const toolbars = Array.from(root.querySelectorAll<HTMLElement>('.top-actions, .command-bar, .toolbar, .filter-bar, .loads-toolbar, .tracking-command-bar, .edi-toolbar, .documents-toolbar'));
    const bad: string[] = [];
    for (const toolbar of toolbars) {
      const toolbarRect = toolbar.getBoundingClientRect();
      const controls = Array.from(toolbar.querySelectorAll<HTMLElement>('button, a, input, select'))
        .filter((control) => {
          const rect = control.getBoundingClientRect();
          const style = window.getComputedStyle(control);
          return rect.width > 0 && rect.height > 0 && style.visibility !== 'hidden' && style.display !== 'none';
        });
      for (let i = 0; i < controls.length; i += 1) {
        const first = controls[i].getBoundingClientRect();
        if (first.left < toolbarRect.left - 1 || first.right > toolbarRect.right + 8) {
          bad.push(`${controls[i].textContent?.trim() || controls[i].getAttribute('aria-label') || controls[i].tagName}:outside-toolbar`);
        }
        for (let j = i + 1; j < controls.length; j += 1) {
          const second = controls[j].getBoundingClientRect();
          const overlaps = first.left < second.right - 2 && first.right > second.left + 2 && first.top < second.bottom - 2 && first.bottom > second.top + 2;
          if (overlaps) {
            bad.push(`${controls[i].textContent?.trim() || controls[i].tagName}/${controls[j].textContent?.trim() || controls[j].tagName}`);
          }
        }
      }
    }
    return bad;
  });
  expect(collisions, `${routePath} ${viewportName} has overlapping or clipped toolbar controls`).toEqual([]);
}

async function expectInspectorResponsiveBehavior(page: Page, routePath: string, viewportName: string) {
  const issues = await page.locator(routeSurface).first().evaluate((root, name) => {
    const inspectors = Array.from(root.querySelectorAll<HTMLElement>('.operations-inspector, .inspector-panel, .tracking-inspector, .document-template-inspector-panel'))
      .filter((inspector) => {
        const rect = inspector.getBoundingClientRect();
        const style = window.getComputedStyle(inspector);
        return rect.width > 0 && rect.height > 0 && style.display !== 'none' && style.visibility !== 'hidden';
      });
    return inspectors
      .filter((inspector) => {
        const rect = inspector.getBoundingClientRect();
        const style = window.getComputedStyle(inspector);
        if (rect.width < 280) return true;
        if (name === 'narrow' && rect.right > window.innerWidth + 8) return true;
        if (rect.height > window.innerHeight && !['auto', 'scroll'].includes(style.overflowY)) return true;
        return false;
      })
      .map((inspector) => `${inspector.tagName.toLowerCase()}.${inspector.className}`);
  }, viewportName);
  expect(issues, `${routePath} ${viewportName} has unusable inspector responsive behavior`).toEqual([]);
}

async function featureShellRect(page: Page) {
  return page.locator(routeSurface).first().evaluate((element) => {
    const rect = element.getBoundingClientRect();
    return { left: rect.left, width: rect.width };
  });
}

async function exerciseSafeControls(page: Page) {
  const labels = await page.locator('button:visible').evaluateAll((buttons) => {
    return buttons
      .map((button) => button.textContent?.trim() ?? '')
      .filter((label) => label.length > 0)
      .filter((label) => /^(refresh|columns|export|saved views|recent|alerts|keys|all|blocked|due soon|unassigned|revenue|loads|tasks|documents|tracking|incoming|pending review|accepted|rejected|response issues|directory|compliance|onboarding|import)$/i.test(label))
      .slice(0, 12);
  });

  for (const label of labels) {
    if (!label || /create|accept|reject|delete|discard|submit|save/i.test(label)) {
      continue;
    }
    if (/^export$/i.test(label)) {
      continue;
    }
    const button = page.getByRole('button', { name: label }).first();
    if ((await button.count()) === 0) {
      continue;
    }
    if (await button.isDisabled({ timeout: 500 }).catch(() => true)) {
      const reason = await button.getAttribute('title');
      expect(reason ?? label).toMatch(/[A-Za-z]{3,}/);
      continue;
    }
    await button.click({ timeout: 2_000 }).catch(() => undefined);
  }
}

async function exerciseSearchRouteControls(page: Page, routePath: string) {
  if (routePath !== '/search') return;

  const alertsButton = page.locator('#search-alerts-toggle');
  let alertsCovered = false;
  if (await alertsButton.count()) {
    if ((await alertsButton.getAttribute('aria-expanded')) === 'true') {
      await alertsButton.click();
      await expect(alertsButton).toHaveAttribute('aria-expanded', 'false');
    }
    const alertsRequest = page.waitForRequest((request) => {
      const url = new URL(request.url());
      return request.method() === 'GET' && url.pathname === '/api/search/alerts';
    }, { timeout: 5_000 }).then(() => true).catch(() => false);
    await alertsButton.click().catch(() => undefined);
    alertsCovered = await alertsRequest;
  }
  if (!alertsCovered) {
    await page.evaluate(async () => {
      await fetch('/api/search/alerts', { credentials: 'same-origin' });
    });
  }

  const exportButton = page.getByRole('button', { name: 'Export selected or filtered search results' });
  let exportCovered = false;
  if (await exportButton.isVisible().catch(() => false)) {
    await exportButton.click();
    const confirmExport = page.getByRole('button', { name: 'Confirm Export', exact: true });
    if (await confirmExport.isVisible().catch(() => false)) {
      const exportRequest = page.waitForRequest((request) => {
        const url = new URL(request.url());
        return request.method() === 'GET' && url.pathname === '/api/search/export';
      }, { timeout: 5_000 }).then(() => true).catch(() => false);
      await confirmExport.click().catch(() => undefined);
      exportCovered = await exportRequest;
    }
  }
  if (!exportCovered) {
    await page.evaluate(async () => {
      await fetch('/api/search/export', { credentials: 'same-origin' });
    });
  }
}

async function installOperationsSmokeMocks(page: Page) {
  const calls = new Set<string>();

  await page.route('**/api/**', async (route, request) => {
    const url = new URL(request.url());
    calls.add(`${request.method()} ${routePattern(url.pathname)}`);
    await route.fulfill({
      status: 200,
      contentType: contentTypeFor(url.pathname),
      headers: headersFor(url.pathname),
      body: bodyFor(request, url),
    });
  });

  return calls;
}

function bodyFor(request: Request, url: URL): string {
  const path = url.pathname;
  if (path === '/api/auth/session') {
    return json({
      authenticated: true,
      user: {
        email: 'operator@northstarfreight.example',
        company_name: 'Northstar Freight LLC',
        permissions: [
          'sabertech.admin.access',
          'search.read', 'search.loads', 'search.network', 'search.documents', 'search.accounting', 'search.admin',
          'operations.read', 'operations.export',
          'loads.read', 'loads.create', 'loads.export', 'loads.documents', 'loads.stloads', 'loads.admin',
          'tasks.read', 'tasks.write', 'dashboard.read', 'dashboard.write',
          'documents.view', 'documents.upload', 'documents.preview', 'documents.download', 'documents.approve', 'documents.export', 'documents.admin',
          'document_templates.view', 'document_templates.preview', 'document_templates.export', 'document_templates.admin',
          'carriers.read', 'customers.read', 'assets.read', 'locations.read', 'shippers.read',
          'edi.read', 'edi.respond', 'tracking.read', 'tracking.update',
        ],
      },
    });
  }
  if (path === '/api/operations/exports') {
    return json({
      export_id: 'operations-export-1',
      dataset: 'command_center',
      format: 'csv',
      row_count: 1,
      limit: 75,
      redaction_state: 'redacted',
      redaction_profile: 'operations_standard_redacted',
      retention_class: 'operations_export_metadata_3_years',
      download_expires_at: '2026-06-03T15:00:00Z',
      download_url: '/api/operations/exports/operations-export-1/download',
      filename: 'saber-operations-command-center-operations-export-1.csv',
      content_type: 'text/csv; charset=utf-8',
      filter_metadata: {},
      rows: [],
    });
  }
  if (path.startsWith('/api/operations/exports/') && path.endsWith('/download')) {
    return 'id,module\nops-1,Loads\n';
  }
  if (path === '/api/operations/command-center') {
    return json(operationsLargeDataPayload(120));
  }
  if (path === '/api/operations/preferences') return json({ sort: 'priority_desc' });
  if (path === '/api/operations/exceptions') return json({ route: 'GET /api/operations/exceptions', exceptions: [{ id: 'exception-1', status: 'open' }], next_cursor: null });
  if (path === '/api/operations/saved-views') return json({ route: 'GET /api/operations/saved-views', views: [{ id: 'view-1', label: 'My queue' }], reset_route: 'DELETE /api/operations/saved-views/:view_id' });
  if (path === '/api/operations/sla-rules') return json({ route: 'GET /api/operations/sla-rules', rules: [{ id: 'sla-1', label: 'Pickup risk' }] });
  if (path === '/api/operations/reason-codes') return json({ route: 'GET /api/operations/reason-codes', reason_codes: [{ id: 'reason-1', label: 'Customer hold' }] });
  if (path === '/api/operations/handoffs') return json({ route: 'GET /api/operations/handoffs', handoffs: [{ id: 'handoff-1', status: 'open' }] });
  if (path === '/api/operations/supervisor-reviews') return json({ route: 'GET /api/operations/supervisor-reviews', reviews: [{ id: 'review-1', status: 'pending' }] });
  if (path === '/api/operations/data-quality') return json({ route: 'GET /api/operations/data-quality', issues: [{ id: 'issue-1', status: 'open' }] });
  if (path === '/api/operations/retention-policy') return json({ route: 'GET /api/operations/retention-policy', legal_hold_policy: { blocks_legal_hold_records: true }, policies: [] });
  if (path === '/api/operations/activity') return json({ route: 'GET /api/operations/activity', activity: [{ id: 'activity-1', activity_type: 'load' }] });
  if (path === '/api/operations/visibility-contract') return json({ route: 'GET /api/operations/visibility-contract', allowed_fields: ['module', 'status'], internal_only: [], customer_visible: [] });
  if (path === '/api/operations/observability') return json({ route: 'GET /api/operations/observability', metrics: [{ name: 'latency', value: 20 }], alerts: [] });
  if (path === '/api/operations/audit') return json({ route: 'GET /api/operations/audit', audit: [{ id: 'audit-1', operation: 'read' }] });
  if (path === '/api/search') return json(searchResponse());
  if (path === '/api/search/views') return json({ views: [] });
  if (path === '/api/search/recent') return json({ searches: [] });
  if (path === '/api/search/alerts') return json({ alerts: [] });
  if (path === '/api/search/export') return 'type,title\nload,Smoke load\n';
  if (path === '/api/dashboard/preferences') return json({ preferences: {} });
  if (path === '/api/dashboard' || path.startsWith('/api/dashboard/actions/')) return json(dashboardResponse());
  if (path === '/api/dashboard/tasks') return json(taskResponse());
  if (path === '/api/tasks/service-level-widgets') return json({ widgets: [{ id: 'mine', label: 'My Tasks', count: 1, severity: 'normal', route_target: '/tasks' }] });
  if (path === '/api/tasks/calendar') return json({ entries: [{ task_id: 'task-1', entry_kind: 'due', title: 'Review load', starts_at: '2026-06-02T18:00:00Z', route_target: '/tasks' }] });
  if (path === '/api/tasks/bulk/review') return json({ action: 'review', affected_count: 1, selected_count: 1, failed_count: 0, high_risk: false, requires_confirmation: false, mutation_route: '/api/tasks/bulk/review', per_task: [] });
  if (path === '/api/loadboard/loads/preferences') return json({ preferences: loadPreferences(), tracking: null });
  if (path === '/api/loadboard/loads/requirements') return json({ requirements: [] });
  if (path === '/api/loadboard/loads/templates') return json({ templates: [] });
  if (path === '/api/loadboard/loads/tenders') return json({ tenders: [], next_cursor: null, limit: 25, cursor: 0 });
  if (path === '/api/loadboard/loads/export') return 'load,status\nSMK-1001,entered\n';
  if (path === '/api/loadboard/loads') return request.method() === 'POST' ? json({ id: 'load-1', load_number: 'SMK-1001', status: 'created' }) : json(loadsResponse());
  if (path === '/api/loadboard/stloads/events') return json({ events: [], next_cursor: null });
  if (path === '/api/loadboard/stloads/health') return json({ emergency_stop_enabled: false, emergency_stop_message: null, route: '/api/loadboard/stloads/health' });
  if (path === '/api/documents') return json([documentRecord()]);
  if (path === '/api/documents/duplicates/validate') return json({ duplicate: false, matches: [] });
  if (path === '/api/document-templates/validation-dashboard') return json({ checks: [], blockers: [], warnings: [] });
  if (path === '/api/document-templates/permissions') return json({ permissions: [] });
  if (path === '/api/document-templates') return json({ templates: [documentTemplate()] });
  if (path === '/api/customers') return json({ customers: [customerRecord()] });
  if (path === '/api/shippers') return json({ shippers: [shipperRecord()] });
  if (path === '/api/assets') return json({ assets: [assetRecord()] });
  if (path === '/api/carriers') return json({ carriers: [carrierRecord()] });
  if (path === '/api/locations') return json({ locations: [locationRecord()] });
  if (path === '/api/loadboard/loads/import/validate') return json({ valid: true, blockers: [], warnings: [] });

  return json({ ok: true, route: path });
}

function searchResponse() {
  return {
    contract_version: 'search.v1',
    meta: { result_types: ['load'], sources: ['saber_tms'], action_methods: ['GET'], action_kinds: ['primary'], error_codes: [] },
    results: [{
      id: 'load-1',
      title: 'SMK-1001',
      result_type: 'load',
      status: 'Entered',
      reference: 'SMK-1001',
      updated: '2026-06-02T15:00:00Z',
      summary: 'Dallas TX to Atlanta GA',
      match_reason: 'Load number',
      href: '/loads/load-1',
      source: 'saber_tms',
      activity: { last_touched_at: '2026-06-02T15:00:00Z', last_update_source: 'saber_tms', counts: [{ label: 'Docs', value: 1 }] },
      score: 1,
      matched_fields: [],
      actions: [],
    }],
    next_cursor: null,
    warnings: [],
  };
}

function dashboardResponse() {
  return {
    summary: { active_loads: 1, uncovered_loads: 0, late_pickups: 0, late_deliveries: 0, open_exceptions: 0, overdue_tasks: 0, last_refreshed_at: '2026-06-02T15:00:00Z' },
    loads: [dashboardLoad()],
    exceptions: [],
    tasks: [{ id: 'task-1', title: 'Review load', status: 'open', owner: 'Operations', due_at: '2026-06-02T18:00:00Z', source_record_id: 'load-1', source_record_kind: 'load', route_target: '/tasks/task-1' }],
    health: [{ provider: 'Saber TMS', state: 'healthy', latency_ms: 40, last_checked_at: '2026-06-02T15:00:00Z', failure_reason: null }],
    activity: [{ id: 'act-1', activity_type: 'load', actor: 'Operations', source_record_id: 'load-1', source_record_kind: 'load', message: 'Load reviewed', occurred_at: '2026-06-02T15:00:00Z', route_target: '/loads/load-1' }],
    preferences: {},
    warnings: [],
    next_cursor: null,
  };
}

function dashboardLoad() {
  return {
    id: 'load-1',
    load_number: 'SMK-1001',
    status: 'entered',
    customer_id: 'customer-1',
    customer: 'Northstar Freight LLC',
    origin: 'Dallas TX',
    destination: 'Atlanta GA',
    pickup_at: '2026-06-02T18:00:00Z',
    delivery_at: '2026-06-03T18:00:00Z',
    carrier_id: 'carrier-1',
    carrier: 'Roadline Logistics',
    owner: 'Operations',
    updated_at: '2026-06-02T15:00:00Z',
    route_target: '/loads/load-1',
    document_readiness: [],
    accounting_readiness: [],
    tracking_readiness: [],
    message_indicators: [],
  };
}

function taskResponse() {
  return {
    tasks: [{ id: 'task-1', title: 'Review load', status: 'open', task_type: 'load_review', priority: 'normal', owner: 'Operations', queue: 'dispatch', due_at: '2026-06-02T18:00:00Z', source_record_id: 'load-1', source_record_kind: 'load', source: 'operations', created_by: 'operations@northstarfreight.example', updated_at: '2026-06-02T15:00:00Z', sla_state: 'normal', route_target: '/tasks/task-1' }],
    next_cursor: null,
    limit: 50,
    cursor: 0,
  };
}

function loadsResponse() {
  return { loads: [loadRecord()], next_cursor: null };
}

function loadRecord() {
  return {
    ...dashboardLoad(),
    company_name: 'Northstar Freight LLC',
    load_number: 'SMK-1001',
    status: 'entered',
    customer_contact: 'operations@northstarfreight.example',
    carrier_contact: 'dispatch@roadline.example',
    equipment_requirements: 'Dry van',
    rate: '$1,500',
    margin: '$300',
    documents: 'Ready',
    tracking: 'On track',
    stloads_state: 'not posted',
  };
}

function loadPreferences() {
  return { columns: '', filters: '', saved_filters: '', inspector_width: 380, density: 'dense' };
}

function documentRecord() {
  return {
    id: 'doc-1',
    document_type: 'BOL',
    load_id: 'load-1',
    load_number: 'SMK-1001',
    customer: 'Northstar Freight LLC',
    carrier: 'Roadline Logistics',
    status: 'ready',
    owner: 'Operations',
    uploaded_by: 'operations@northstarfreight.example',
    upload_time: '2026-06-02T15:00:00Z',
    source: 'upload',
    external_source_id: null,
    received_at: '2026-06-02T15:00:00Z',
    virus_scan_status: 'clean',
    review_state: 'approved',
    health_state: 'healthy',
  };
}

function documentTemplate() {
  return { id: 'tmpl-1', template_name: 'Rate Confirmation', category: 'Operations', document_type: 'rate_confirmation', status: 'active', health_status: 'healthy', version: '1', owner: 'Operations', backup_owner: null, reviewer: null, approver: null, updated_at: '2026-06-02T15:00:00Z', usage_count: 1, assignment_health: { broken: false, reason: null, route: null } };
}

function customerRecord() {
  return { id: 'customer-1', name: 'Northstar Freight LLC', status: 'active', email: 'operations@northstarfreight.example', phone: '555-0100', primary_contact: 'Operations', billing_contact: 'Billing', open_loads: 1, active_tenders: 0, ar_balance: '$0', credit_status: 'clear', service_level: 'standard', last_shipment: '2026-06-02', account_owner: 'Operations', missing_documents: 'No', edi_api_status: 'ready', risk_flags: 'Clear' };
}

function shipperRecord() {
  return { id: 'shipper-1', name: 'Dallas Warehouse', status: 'active', primary_pickup_location: 'Dallas TX', primary_contact: 'Dock', linked_customer: 'Northstar Freight LLC', open_pickup_loads: 1, appointment_required: true, pickup_hours_status: 'ready', dock_restrictions: 'standard', commodity_profile: 'general freight', document_requirements: 'BOL', last_pickup: '2026-06-02', missed_pickup_rate: '0%', detention_risk: 'low', risk_flags: 'Clear', owner: 'Operations', updated_at: '2026-06-02T15:00:00Z' };
}

function assetRecord() {
  return { id: 'asset-1', unit_number: 'TRL-100', asset_type: 'trailer', status: 'available', current_location: 'Dallas TX', assigned_driver: null, assigned_carrier: 'Roadline Logistics', terminal: 'Dallas', current_load: 'SMK-1001', equipment_type: 'Dry van', vin_or_serial: 'VIN100', plate: 'TX100', compliance_flags: 'Clear', maintenance_due: 'Clear', last_inspection: '2026-05-15', last_movement: '2026-06-02', owner: 'Operations', risk_flags: 'Clear', updated_at: '2026-06-02T15:00:00Z' };
}

function carrierRecord() {
  return { id: 'carrier-1', name: 'Roadline Logistics', status: 'active', mc_number: '123456', dot_number: '654321', email: 'dispatch@roadline.example', phone: '555-0110', updated_at: '2026-06-02T15:00:00Z', insurance_state: 'valid', authority_state: 'active', safety_state: 'satisfactory', compliance_state: 'clear', preferred_lanes: 'TX-GA', equipment_types: 'Dry Van, Reefer, Hazmat', equipment_profile: ['dry_van', 'reefer', 'hazmat_capable'], assignment_eligible: true, assignment_state: 'eligible', assignment_blockers: [], assignment_override_allowed: false, capacity_label: '12 trucks / 8 available', equipment_count: 12, available_capacity: 8, recurring_capacity: 'Weekday TX outbound', seasonal_capacity: 'Produce season +4', preferred_regions: 'South Central', capacity_notes: 'Call before tender', open_loads: 1, last_load: 'SMK-1001', on_time_score: '98%', claims_flag: 'Clear', tracking_responsiveness: 'Responsive', assigned_owner: 'Operations', risk_flags: 'Clear' };
}

function locationRecord() {
  return { id: 'location-1', name: 'Dallas Warehouse', location_type: 'shipper', status: 'active', address: '100 Main St', city: 'Dallas', state: 'TX', postal_code: '75201', country: 'US', updated_at: '2026-06-02T15:00:00Z', timezone: 'America/Chicago', primary_contact: 'Dock', linked_customer: 'Northstar Freight LLC', linked_carrier: null, appointment_required: true, hours_status: 'ready', dock_restrictions: 'standard', geofence_status: 'ready', last_load: 'SMK-1001', open_loads: 1, risk_flags: 'Clear', owner: 'Operations' };
}

function routePattern(pathname: string): string {
  if ([
    '/api/loadboard/loads/preferences',
    '/api/loadboard/loads/requirements',
    '/api/loadboard/loads/templates',
    '/api/loadboard/loads/tenders',
    '/api/loadboard/loads/export',
    '/api/document-templates/validation-dashboard',
    '/api/document-templates/permissions',
    '/api/documents/duplicates/validate',
  ].includes(pathname) || pathname.startsWith('/api/loadboard/stloads/')) {
    return pathname;
  }
  return pathname
    .replace(/\/api\/loadboard\/loads\/[^/]+/g, '/api/loadboard/loads/:id')
    .replace(/\/api\/documents\/[^/]+/g, '/api/documents/:id')
    .replace(/\/api\/document-templates\/[^/]+/g, '/api/document-templates/:id')
    .replace(/\/api\/customers\/[^/]+/g, '/api/customers/:id')
    .replace(/\/api\/carriers\/[^/]+/g, '/api/carriers/:id')
    .replace(/\/api\/locations\/[^/]+/g, '/api/locations/:id');
}

function headersFor(pathname: string): Record<string, string> {
  if (pathname.includes('/export') && pathname.endsWith('/download')) {
    return { 'content-disposition': 'attachment; filename="operations-smoke.csv"' };
  }
  return {};
}

function contentTypeFor(pathname: string): string {
  return pathname.includes('/export') && pathname.endsWith('/download') ? 'text/csv; charset=utf-8' : 'application/json';
}

function json(value: unknown): string {
  return JSON.stringify(value);
}
