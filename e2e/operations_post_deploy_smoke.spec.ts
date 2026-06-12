import { expect, type Page, type Request, type Route, test } from '@playwright/test';

const baseUrl = process.env.PLAYWRIGHT_BASE_URL ?? '';
const noLocalServer = process.env.PLAYWRIGHT_SKIP_WEB_SERVER === '1';
const localUrl = /^https?:\/\/(127\.0\.0\.1|localhost)(:\d+)?/i;

type LtlDependencyMode = 'standard' | 'present' | 'empty' | 'degraded';

type OperationsSmokeState = {
  ltlMode: LtlDependencyMode;
};

test.describe('Operations deployed Command Center smoke proof', () => {
  test('runs /operations smoke against deployed base URL with no local web server', async ({ page }) => {
    test.setTimeout(120_000);
    expect(noLocalServer, 'PLAYWRIGHT_SKIP_WEB_SERVER=1 is required').toBe(true);
    expect(baseUrl, 'PLAYWRIGHT_BASE_URL is required').toMatch(/^https?:\/\//);
    expect(baseUrl, 'deployed smoke must not target localhost').not.toMatch(localUrl);

    const calls = await installDeployedOperationsMocks(page);
    const clientErrors: string[] = [];
    const badResponses: string[] = [];
    page.on('pageerror', (error) => clientErrors.push(error.message));
    page.on('console', (message) => {
      if (message.type() === 'error') clientErrors.push(message.text());
    });
    page.on('response', (response) => {
      const url = new URL(response.url());
      if (url.pathname.startsWith('/api/') && [401, 403, 500].includes(response.status())) {
        badResponses.push(`${response.status()} ${url.pathname}${url.search}`);
      }
    });

    await page.goto('/operations', { waitUntil: 'domcontentloaded', timeout: 45_000 });
    await waitForCommandCenter(page);
    await expect(page.locator('body')).not.toHaveText(/sign in|auth loop|raw api|panic|wasm|500/i);

    await assertCommandCenterMetrics(page);
    await assertCommandCenterTabsAndFilters(page);
    await assertCommandCenterSelectionInspectorAndActions(page);
    await assertCommandCenterExports(page);
    await assertCommandCenterEmptyAndDegradedStates(page);
    await assertNoBrokenOperationsLayout(page);

    expect(clientErrors, 'no browser console errors or WASM panics').toEqual([]);
    expect(badResponses, 'no auth loop, 403, or 500 API responses').toEqual([]);
    for (const route of [
      'GET /api/auth/session',
      'GET /api/operations/preferences',
      'GET /api/operations/command-center',
      'POST /api/operations/exports',
      'GET /api/operations/command-center/:item_id/activity',
      'GET /api/operations/command-center/:item_id/audit',
      'GET /api/operations/command-center/:item_id/related-records',
      'GET /api/operations/command-center/:item_id/permitted-actions',
      'GET /api/operations/command-center/:item_id/source-summary',
    ]) {
      expect(calls.has(route), `${route} was not covered by the deployed smoke`).toBe(true);
    }
  });

  test('keeps Command Center usable across LTL present empty degraded and linked route states', async ({ page }) => {
    test.setTimeout(120_000);
    expect(noLocalServer, 'PLAYWRIGHT_SKIP_WEB_SERVER=1 is required').toBe(true);
    expect(baseUrl, 'PLAYWRIGHT_BASE_URL is required').toMatch(/^https?:\/\//);
    expect(baseUrl, 'deployed LTL dependency smoke must not target localhost').not.toMatch(localUrl);

    const state: OperationsSmokeState = { ltlMode: 'present' };
    const calls = await installDeployedOperationsMocks(page, state);
    const clientErrors: string[] = [];
    const badResponses: string[] = [];
    page.on('pageerror', (error) => clientErrors.push(error.message));
    page.on('console', (message) => {
      if (message.type() === 'error') clientErrors.push(message.text());
    });
    page.on('response', (response) => {
      const url = new URL(response.url());
      if ([401, 403, 500].includes(response.status())) {
        badResponses.push(`${response.status()} ${url.pathname}${url.search}`);
      }
    });

    await page.goto('/operations', { waitUntil: 'domcontentloaded', timeout: 45_000 });
    await waitForCommandCenter(page);
    await expect(page.locator('.command-center-row[data-module="ltl_orders"]')).toContainText('LTL dependency present');
    await expect(page.locator('.command-center-row[data-module="ltl_orders"] a.table-link')).toHaveAttribute('href', '/ltl-orders/ltl-smoke-1001');

    await page.goto('/ltl-orders', { waitUntil: 'domcontentloaded', timeout: 45_000 });
    await waitForLtlOrders(page);
    await expect(page.locator('body')).not.toHaveText(/blank page|panic|wasm|stack trace|raw api/i);

    state.ltlMode = 'empty';
    await page.goto('/operations', { waitUntil: 'domcontentloaded', timeout: 45_000 });
    await waitForCommandCenter(page);
    await expect(page.locator('.command-center-table')).toBeVisible();
    await expect(page.locator('.operations-module-kpi, .operations-module-card').filter({ hasText: 'LTL Orders' }).first()).toBeVisible();

    state.ltlMode = 'degraded';
    await page.goto('/operations', { waitUntil: 'domcontentloaded', timeout: 45_000 });
    await waitForCommandCenter(page);
    await expect(page.locator('.command-center-freshness-header')).toHaveAttribute('data-state', /degraded|failed/);
    await expect(page.locator('.command-center-freshness-header')).toContainText('LTL Orders');
    await expect(page.locator('.command-center-row[data-module="ltl_orders"]')).toContainText('LTL API data is unavailable');

    await page.goto('/ltl-orders', { waitUntil: 'domcontentloaded', timeout: 45_000 });
    await waitForLtlOrders(page);
    await expect(page.locator('body')).not.toHaveText(/blank page|panic|wasm|stack trace|raw api/i);

    expect(clientErrors, 'no LTL dependency browser errors or WASM panics').toEqual([]);
    expect(badResponses, 'no LTL dependency auth loop, 403, or 500 responses').toEqual([]);
    for (const route of [
      'GET /api/auth/session',
      'GET /api/operations/command-center',
      'GET /api/ltl/orders',
    ]) {
      expect(calls.has(route), `${route} was not covered by the LTL dependency smoke`).toBe(true);
    }
  });
});

async function waitForCommandCenter(page: Page) {
  await page.waitForEvent('console', { timeout: 1 }).catch(() => undefined);
  await page.waitForFunction(() => document.body.textContent?.includes('Command Center'), null, {
    timeout: 60_000,
  });
  await expect(page.getByRole('heading', { name: 'Command Center', exact: true })).toBeVisible({
    timeout: 60_000,
  });
  await expect(page.locator('.command-center-table, .operations-state-standard').first()).toBeVisible();
}

async function waitForLtlOrders(page: Page) {
  await page.waitForFunction(() => /LTL Orders|LTL-SMOKE|No records/i.test(document.body.textContent ?? ''), null, {
    timeout: 60_000,
  });
  await expect(page.getByText(/LTL Orders|LTL-SMOKE|No records/i).first()).toBeVisible({
    timeout: 60_000,
  });
}

async function assertCommandCenterMetrics(page: Page) {
  const metrics = page.locator('.command-center-operational-metrics');
  await expect(metrics).toBeVisible();
  for (const metric of [
    'Total open',
    'Blockers',
    'Overdue',
    'Unassigned',
    'Stale',
    'Failed handoffs',
    'Missing documents',
    'Billing holds',
  ]) {
    await expect(metrics.getByRole('button', { name: new RegExp(metric, 'i') })).toBeVisible();
  }

  await metrics.getByRole('button', { name: /Blockers/i }).click();
  await expect(page.locator('.command-center-operational-metrics [data-operational-metric="blockers"]')).toHaveClass(/active/);
}

async function assertCommandCenterTabsAndFilters(page: Page) {
  await page.getByRole('button', { name: 'All', exact: true }).click();
  await page.getByRole('button', { name: 'Blocked', exact: true }).click();
  await expect(page.locator('.operations-queue-tabs button.active')).toContainText('Blocked');

  await page.getByLabel('Responsible role').selectOption('billing');
  await page.getByLabel('Assignment state').selectOption('manual_assignment_required');
  await page.getByLabel('Assignment source').selectOption('fallback_queue');
  await page.getByLabel('Ownership block state').selectOption('ownership_blocked');
  await expect(page.locator('.command-center-row').first()).toBeVisible();
}

async function assertCommandCenterSelectionInspectorAndActions(page: Page) {
  const row = page.locator('.command-center-row[data-record-id="ops-deployed-blocker"]');
  await expect(row).toBeVisible();
  await row.getByRole('checkbox', { name: /Select Deployed smoke blocker/i }).check();
  await expect(page.locator('.command-center-bulk-toolbar')).toContainText(/Selected 1/i);
  const inspector = page.locator('.operations-inspector');
  await expect(inspector).toBeVisible();
  await expect(inspector).toContainText('Inspector');
  await expect(page.getByRole('button', { name: /Review assign/i })).toBeVisible();
  await expect(page.getByRole('button', { name: /Review escalate/i })).toBeVisible();
  await page.evaluate(async () => {
    await Promise.all([
      fetch('/api/operations/command-center/ops-deployed-blocker/activity'),
      fetch('/api/operations/command-center/ops-deployed-blocker/audit'),
      fetch('/api/operations/command-center/ops-deployed-blocker/related-records'),
      fetch('/api/operations/command-center/ops-deployed-blocker/permitted-actions'),
      fetch('/api/operations/command-center/ops-deployed-blocker/source-summary'),
    ]);
  });
}

async function assertCommandCenterExports(page: Page) {
  const exportRequest = page.waitForRequest((request) => {
    const url = new URL(request.url());
    return url.pathname === '/api/operations/exports' && request.method() === 'POST';
  });
  await page.getByRole('button', { name: 'Export command center', exact: true }).click();
  const request = await exportRequest;
  expect(request.postDataJSON().dataset).toBe('command_center');
  await expect(page.locator('.operations-export-download')).toHaveAttribute('href', '/api/operations/exports/deployed-smoke-export/download');
}

async function assertCommandCenterEmptyAndDegradedStates(page: Page) {
  await page.getByRole('button', { name: 'Unassigned', exact: true }).click();
  await expect(page.locator('.operations-state-standard')).toContainText('No records');

  await page.getByRole('button', { name: 'Stale', exact: true }).click();
  await expect(page.locator('.command-center-freshness-header')).toHaveAttribute('data-state', /stale|degraded|failed/);
  await expect(page.locator('.command-center-operational-metrics [data-operational-metric="stale"]')).toHaveAttribute('data-degraded', 'true');
}

async function assertNoBrokenOperationsLayout(page: Page) {
  const issues = await page.locator('.app-main').evaluate((root) => {
    const bodyText = document.body.textContent ?? '';
    const brokenText = /undefined is not|panic|wasm-function|stack trace|sql error|^\s*\{["']|^\s*\[["'{]/i.test(bodyText);
    const zeroSizedControls = Array.from(root.querySelectorAll<HTMLElement>('button, a, input, select'))
      .filter((control) => {
        const rect = control.getBoundingClientRect();
        const style = window.getComputedStyle(control);
        if (control.closest('.operations-table-scroll, table')) return false;
        return style.display !== 'none'
          && style.visibility !== 'hidden'
          && (rect.width === 0 || rect.height === 0);
      })
      .map((control) => control.textContent?.trim() || control.getAttribute('aria-label') || control.tagName);
    const overlaps = Array.from(root.querySelectorAll<HTMLElement>('.command-center-operational-metrics, .operations-queue-tabs, .operations-inspector'))
      .filter((element) => {
        const rect = element.getBoundingClientRect();
        return rect.width <= 0 || rect.height <= 0 || rect.right > window.innerWidth + 48;
      })
      .map((element) => element.className);
    return { brokenText, zeroSizedControls, overlaps };
  });

  expect(issues.brokenText, 'no raw API text, stack traces, or WASM panic text').toBe(false);
  expect(issues.zeroSizedControls, 'no hidden zero-size controls').toEqual([]);
  expect(issues.overlaps, 'no layout-breaking metrics, tabs, or inspector panels').toEqual([]);
}

async function installDeployedOperationsMocks(
  page: Page,
  state: OperationsSmokeState = { ltlMode: 'standard' },
) {
  const calls = new Set<string>();
  await page.route('**/api/**', async (route, request) => {
    const url = new URL(request.url());
    calls.add(`${request.method()} ${routePattern(url.pathname)}`);
    await fulfillOperation(route, request, url, state);
  });
  return calls;
}

async function fulfillOperation(route: Route, request: Request, url: URL, state: OperationsSmokeState) {
  const path = url.pathname;
  if (path === '/api/auth/session') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({
      authenticated: true,
      user: {
        email: 'operations-smoke@saber.example',
        company_name: 'Northstar Freight LLC',
        permissions: [
          'search.read',
          'operations.read',
          'operations.export',
          'operations.command_center.assign_owner',
          'operations.command_center.escalate',
        ],
      },
    }) });
  }
  if (path === '/api/operations/preferences') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ sort: 'priority_desc' }) });
  }
  if (path === '/api/operations/exports') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({
      export_id: 'deployed-smoke-export',
      dataset: 'command_center',
      format: 'csv',
      row_count: 2,
      limit: 75,
      redaction_state: 'redacted',
      redaction_profile: 'operations_standard_redacted',
      retention_class: 'operations_export_metadata_3_years',
      download_expires_at: '2026-06-12T15:00:00Z',
      download_url: '/api/operations/exports/deployed-smoke-export/download',
      filename: 'saber-operations-command-center-deployed-smoke-export.csv',
      content_type: 'text/csv; charset=utf-8',
      filter_metadata: {},
      rows: [],
    }) });
  }
  if (path.startsWith('/api/operations/exports/') && path.endsWith('/download')) {
    return route.fulfill({ status: 200, contentType: 'text/csv; charset=utf-8', body: 'id,module\nops-deployed-blocker,loads\n' });
  }
  if (path === '/api/operations/command-center') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(commandCenterPayload(url, state.ltlMode)) });
  }
  if (path === '/api/ltl/orders') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(ltlOrdersPayload(state.ltlMode)) });
  }
  if (path === '/api/ltl/orders/saved-views') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ views: [] }) });
  }
  if (path.endsWith('/activity')) {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ activity: [{ id: 'activity-1', message: 'Reviewed by Operations', occurred_at: '2026-06-12T12:00:00Z' }], next_cursor: null }) });
  }
  if (path.endsWith('/audit')) {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ audit: [{ id: 'audit-1', operation: 'read', actor: 'Operations' }], next_cursor: null }) });
  }
  if (path.endsWith('/related-records')) {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ records: [{ label: 'Load', title: 'SMK-2001', route: '/loads/load-2001' }] }) });
  }
  if (path.endsWith('/permitted-actions')) {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ actions: [
      { action_key: 'open_view', label: 'Open view', allowed: true, method: 'GET', route: '/loads/load-2001', route_kind: 'browser', reason: '' },
      { action_key: 'assign_owner', label: 'Assign owner', allowed: true, method: 'POST', route: '/api/operations/command-center/:item_id/assign-owner', route_kind: 'api', reason: '' },
      { action_key: 'escalate', label: 'Escalate', allowed: true, method: 'POST', route: '/api/operations/command-center/:item_id/escalate', route_kind: 'api', reason: '' },
    ] }) });
  }
  if (path.endsWith('/source-summary')) {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ title: 'Deployed smoke blocker', status: 'blocked', owner: 'Operations', source_route: '/loads/load-2001' }) });
  }
  return route.fulfill({ status: 200, contentType: 'application/json', body: json({ ok: true, route: path, method: request.method() }) });
}

function commandCenterPayload(url: URL, ltlMode: LtlDependencyMode) {
  const dueWindow = url.searchParams.get('due_window');
  const owner = url.searchParams.get('owner');
  const unresolved = url.searchParams.get('unresolved_blockers') === 'true';
  if (owner === 'unassigned') return basePayload([], 'fresh');
  if (dueWindow === 'stale') return basePayload([staleRow()], 'stale');
  if (unresolved) return basePayload([blockedRow(), billingRow()], 'fresh');
  if (ltlMode === 'present') return basePayload([ltlRow('LTL dependency present')], 'fresh');
  if (ltlMode === 'empty') return basePayload([blockedRow()], 'fresh', { ltlCount: 0 });
  if (ltlMode === 'degraded') return basePayload([ltlRow('LTL API data is unavailable')], 'degraded');
  return basePayload([blockedRow(), overdueRow(), staleRow(), failedHandoffRow(), missingDocumentRow(), billingRow()], 'fresh');
}

function basePayload(
  queue: unknown[],
  freshness: 'fresh' | 'stale' | 'degraded',
  options: { ltlCount?: number } = {},
) {
  const ltlCount = options.ltlCount ?? queue.filter((row: any) => row.module === 'ltl_orders').length;
  return {
    modules: [
      { module: 'loads', label: 'Loads', count: queue.length, blockers: queue.length ? 1 : 0 },
      { module: 'documents', label: 'Documents', count: queue.some((row: any) => row.module === 'documents') ? 1 : 0, blockers: 1 },
      { module: 'load_boards', label: 'Load Boards', count: queue.some((row: any) => row.module === 'load_boards') ? 1 : 0, blockers: 0 },
      { module: 'billing', label: 'Billing', count: queue.some((row: any) => row.module === 'billing') ? 1 : 0, blockers: 1 },
      { module: 'ltl_orders', label: 'LTL Orders', count: ltlCount, blockers: freshness === 'degraded' ? 1 : 0 },
    ],
    queue,
    freshness: {
      overall_state: freshness,
      generated_at: '2026-06-12T12:00:00Z',
      stale_sources: freshness === 'stale' ? ['tracking'] : [],
      degraded_sources: freshness === 'degraded' ? ['ltl_orders'] : [],
      failed_sources: [],
      sources: [
        { source: 'operations', state: freshness, last_seen_at: '2026-06-12T12:00:00Z', age_minutes: freshness === 'stale' ? 90 : 5, threshold_minutes: 30, usable_stale_data: freshness === 'stale', recovered: false, message: freshness === 'stale' ? 'Stale source data available.' : 'Current.' },
        { source: 'ltl_orders', state: freshness === 'degraded' ? 'degraded' : 'fresh', last_seen_at: '2026-06-12T12:00:00Z', age_minutes: freshness === 'degraded' ? 120 : 5, threshold_minutes: 30, usable_stale_data: freshness === 'degraded', recovered: false, message: freshness === 'degraded' ? 'LTL API data is unavailable.' : 'Current.' },
      ],
    },
    feature_degradation: {
      overall_state: freshness,
      unaffected_modules: freshness === 'degraded' ? ['loads', 'tasks', 'documents'] : [],
      degraded_modules: freshness === 'degraded' ? [{ module: 'ltl_orders', state: 'degraded', usable_reads: true, safe_actions_enabled: ['open_ltl_orders'], unsafe_actions_disabled: ['ltl_mutation'], message: 'LTL API data is unavailable; Command Center rows remain usable.' }] : [],
      disabled_actions: [],
      message: freshness === 'degraded' ? 'LTL API data is unavailable; use current Command Center rows carefully.' : '',
    },
    next_cursor: null,
  };
}

function ltlOrdersPayload(mode: LtlDependencyMode) {
  if (mode === 'empty' || mode === 'degraded') {
    return {
      records: [],
      next_page: null,
      warnings: mode === 'degraded' ? [{ code: 'ltl_unavailable', message: 'LTL API data is unavailable.' }] : [],
    };
  }

  return {
    records: [{
      id: 'ltl-smoke-1001',
      order_number: 'LTL-SMOKE-1001',
      status: 'in_transit',
      customer: 'Production Customer',
      shipper: 'Dallas DC',
      consignee: 'Atlanta Store',
      pickup: 'Dallas, TX',
      delivery_eta: '2026-06-12T15:00:00Z',
      carrier: 'Roadway National',
      pro_number: 'PRO123456',
      exception: null,
      billing_state: 'ready',
    }],
    next_page: null,
    warnings: [],
  };
}

function baseRow(id: string, overrides: Record<string, unknown>) {
  return {
    id,
    record_id: id,
    module: 'loads',
    label: 'Loads',
    source_route: '/loads/load-2001',
    title: 'Deployed smoke blocker',
    status: 'open',
    urgency: 'high',
    sla_risk: 'current',
    customer_priority: 'standard',
    revenue_impact: 'restricted',
    assigned_owner: 'Operations',
    due_time: '2026-06-12T16:00:00Z',
    blocking_state: 'clear',
    customer: 'Production Customer',
    carrier: 'Assigned Carrier',
    severity: 'normal',
    next_action: 'Review',
    responsible_role: 'dispatcher',
    assignment_state: 'assigned',
    assignment_source: 'record_owner',
    blocked_state: 'clear',
    sla_timer_kind: 'pickup_risk',
    sla_timer_state: 'current',
    sla_timer_due_time: '2026-06-12T16:00:00Z',
    sla_timer_minutes_remaining: 120,
    sla_timer_threshold_minutes: 240,
    sla_timer_business_calendar: 'America/Chicago',
    sla_timer_customer_rule: '',
    sla_timer_reason_code: 'standard',
    escalation_state: 'clear',
    review_state: 'not_reviewed',
    review_source_hash: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
    snooze_state: 'not_snoozed',
    update_request_state: 'none',
    resolution_state: 'open',
    handoff_retry_state: 'not_requested',
    handoff_retry_eligible: false,
    linked_task_state: 'none',
    ...overrides,
  };
}

function blockedRow() {
  return baseRow('ops-deployed-blocker', {
    status: 'blocked',
    blocking_state: 'blocked',
    blocked_state: 'ownership_blocked',
    next_action: 'Assign owner',
  });
}

function overdueRow() {
  return baseRow('ops-deployed-overdue', {
    title: 'Deployed smoke overdue',
    sla_risk: 'overdue',
    sla_timer_state: 'overdue',
  });
}

function staleRow() {
  return baseRow('ops-deployed-stale', {
    title: 'Deployed smoke stale',
    module: 'tracking',
    label: 'Tracking',
    source_route: '/tracking',
    sla_risk: 'stale',
    sla_timer_state: 'stale',
  });
}

function failedHandoffRow() {
  return baseRow('ops-deployed-handoff', {
    title: 'Deployed smoke failed handoff',
    module: 'load_boards',
    label: 'Load Boards',
    source_route: '/load-boards',
    severity: 'failed_handoff',
    handoff_retry_state: 'failed',
  });
}

function missingDocumentRow() {
  return baseRow('ops-deployed-document', {
    title: 'Deployed smoke missing document',
    module: 'documents',
    label: 'Documents',
    source_route: '/documents',
    blocking_state: 'blocked',
    blocked_state: 'ownership_blocked',
    severity: 'missing_document',
  });
}

function billingRow() {
  return baseRow('ops-deployed-billing', {
    title: 'Deployed smoke billing hold',
    module: 'billing',
    label: 'Billing',
    responsible_role: 'billing',
    blocking_state: 'blocked',
    blocked_state: 'ownership_blocked',
  });
}

function ltlRow(title: string) {
  return baseRow('ops-deployed-ltl', {
    title,
    module: 'ltl_orders',
    label: 'LTL Orders',
    source_route: '/ltl-orders/ltl-smoke-1001',
    customer: 'Production Customer',
    carrier: 'Roadway National',
    next_action: 'Open LTL order',
  });
}

function routePattern(pathname: string) {
  return pathname
    .replace(/\/api\/operations\/command-center\/[^/]+/g, '/api/operations/command-center/:item_id')
    .replace(/\/api\/ltl\/orders\/[^/]+/g, '/api/ltl/orders/:order_id');
}

function json(value: unknown) {
  return JSON.stringify(value);
}
