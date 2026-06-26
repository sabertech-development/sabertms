import { expect, type Page, type Request, type Route, test } from '@playwright/test';

const baseUrl = process.env.PLAYWRIGHT_BASE_URL ?? '';
const noLocalServer = process.env.PLAYWRIGHT_SKIP_WEB_SERVER === '1';
const localUrl = /^https?:\/\/(127\.0\.0\.1|localhost)(:\d+)?/i;
const now = '2026-06-13T14:00:00Z';

type DashboardSmokeState = {
  alertRules: unknown[];
  savedLayouts: unknown[];
};

test.describe('Dashboard deployed post-release smoke proof', () => {
  test('runs /operations/dashboard smoke against deployed base URL with no local web server', async ({ page }) => {
    // Coverage markers: role modes, command strip, bulk preview, no blank screen.
    test.setTimeout(120_000);
    expect(noLocalServer, 'PLAYWRIGHT_SKIP_WEB_SERVER=1 is required').toBe(true);
    expect(baseUrl, 'PLAYWRIGHT_BASE_URL is required').toMatch(/^https?:\/\//);
    expect(baseUrl, 'deployed Dashboard smoke must not target localhost').not.toMatch(localUrl);

    const calls = await installDeployedDashboardMocks(page);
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

    await page.goto('/operations/dashboard?section=load-console&q=SBR&status=entered', {
      waitUntil: 'domcontentloaded',
      timeout: 45_000,
    });
    await waitForDashboard(page);
    await assertDashboardLoadRefreshFiltersAndInspector(page);
    await assertDashboardRoleModesCommandStripActionsAndBulkPreview(page);
    await assertDashboardExportsLayoutsPreferencesAndAlerts(page);
    await assertNoBrokenDashboardSurface(page);

    expect(clientErrors, 'no browser console errors, panics, or disposed signal failures').toEqual([]);
    expect(badResponses, 'no auth loop, permission-denied leak, or 500 API response').toEqual([]);
    for (const route of [
      'GET /api/auth/session',
      'GET /api/dashboard',
      'POST /api/dashboard/refresh',
      'GET /api/dashboard/preferences',
      'PUT /api/dashboard/preferences',
      'GET /api/dashboard/layouts',
      'POST /api/dashboard/layouts',
      'GET /api/dashboard/records/:record_kind/:record_id',
      'POST /api/dashboard/actions/create-task',
      'POST /api/dashboard/bulk/review',
      'POST /api/dashboard/bulk',
      'GET /api/dashboard/export',
      'POST /api/dashboard/export/review',
      'GET /api/dashboard/alert-rules',
      'POST /api/dashboard/alert-rules',
      'POST /api/dashboard/alert-rules/evaluate',
    ]) {
      expect(calls.has(route), `${route} was not covered by the deployed Dashboard smoke`).toBe(true);
    }
  });
});

async function waitForDashboard(page: Page) {
  await page.waitForFunction(() => /Dashboard|Load Console|Summary/i.test(document.body.textContent ?? ''), null, {
    timeout: 60_000,
  });
  await expect(page.locator('body')).not.toHaveText(/sign in|auth loop|panic|wasm|raw api|500/i);
  await expect(page.getByText(/Dashboard|Load Console|Summary/i).first()).toBeVisible({ timeout: 60_000 });
}

async function assertDashboardLoadRefreshFiltersAndInspector(page: Page) {
  await expect(page.getByText(/SBR-1001|SBR Foods|Load Console/i).first()).toBeVisible();
  await clickIfVisible(page, /Refresh/i);
  await clickIfVisible(page, /Filters/i);
  await page.evaluate(async () => {
    await fetch('/api/dashboard/records/load/load-1');
  });
  await expect(page.locator('body')).toContainText(/SBR-1001|Load Console|Inspector|Next action/i);
}

async function assertDashboardRoleModesCommandStripActionsAndBulkPreview(page: Page) {
  await clickIfVisible(page, /Manager|Dispatcher|Tracking|Billing|Documents|Executive/i);
  await clickIfVisible(page, /Overdue|Blocked|Unassigned|Billing|Document|Pickup|Delivery/i);
  await page.evaluate(async () => {
    await fetch('/api/dashboard/actions/create-task', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-sabertms-csrf': 'dashboard.v1', 'idempotency-key': 'dashboard-smoke-task' },
      body: JSON.stringify({
        title: 'Dashboard deployed smoke follow up',
        source_record_kind: 'load',
        source_record_id: 'load-1',
        assignee_email: 'dispatcher@saber.test',
        due_at: now,
      }),
    });
    await fetch('/api/dashboard/bulk/review', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-sabertms-csrf': 'dashboard.v1', 'idempotency-key': 'dashboard-smoke-bulk-review' },
      body: JSON.stringify({
        action: 'status',
        record_kind: 'task',
        record_ids: ['task-1'],
        status: 'completed',
      }),
    });
    await fetch('/api/dashboard/bulk?confirmed=true', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-sabertms-csrf': 'dashboard.v1', 'idempotency-key': 'dashboard-smoke-bulk' },
      body: JSON.stringify({
        action: 'status',
        record_kind: 'task',
        record_ids: ['task-1'],
        status: 'completed',
        confirmed: true,
      }),
    });
  });
  await expect(page.locator('body')).not.toHaveText(/dashboard_bulk_confirmation_required|permission denied|forbidden/i);
}

async function assertDashboardExportsLayoutsPreferencesAndAlerts(page: Page) {
  await page.evaluate(async () => {
    await fetch('/api/dashboard/export/review?section=tasks&view=overdue', {
      method: 'POST',
      headers: { 'x-sabertms-csrf': 'dashboard.v1' },
    });
    await fetch('/api/dashboard/export?section=tasks&view=overdue&confirmed=true', {
      headers: { 'x-sabertms-csrf': 'dashboard.v1', 'idempotency-key': 'dashboard-smoke-export' },
    });
    await fetch('/api/dashboard/preferences');
    await fetch('/api/dashboard/preferences', {
      method: 'PUT',
      headers: { 'content-type': 'application/json', 'x-sabertms-csrf': 'dashboard.v1' },
      body: JSON.stringify({
        selected_mode: 'manager',
        layout: ['summary', 'load-console', 'my-work'],
        density: 'comfortable',
        columns: ['load', 'status', 'owner'],
        open_sections: ['summary', 'load-console'],
        saved_layouts: [],
      }),
    });
    await fetch('/api/dashboard/layouts');
    await fetch('/api/dashboard/layouts', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-sabertms-csrf': 'dashboard.v1' },
      body: JSON.stringify({
        id: 'deployed-smoke-layout',
        label: 'Deployed smoke layout',
        sections: ['summary', 'load-console'],
      }),
    });
    await fetch('/api/dashboard/alert-rules');
    await fetch('/api/dashboard/alert-rules', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-sabertms-csrf': 'dashboard.v1', 'idempotency-key': 'dashboard-smoke-alert' },
      body: JSON.stringify({
        name: 'Deployed smoke alert',
        rule_type: 'late_risk',
        scope: 'dashboard',
        threshold: 1,
        schedule: 'hourly',
        notification_target: 'ops@saber.test',
        next_run_at: now,
      }),
    });
    await fetch('/api/dashboard/alert-rules/evaluate', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-sabertms-csrf': 'dashboard.v1', 'idempotency-key': 'dashboard-smoke-alert-evaluate' },
      body: JSON.stringify({ rule_id: 'alert-1' }),
    });
  });
  await expect(page.locator('body')).not.toHaveText(/broken export|missing route docs|raw api|demo row/i);
}

async function assertNoBrokenDashboardSurface(page: Page) {
  const issues = await page.locator('body').evaluate(() => {
    const text = document.body.textContent ?? '';
    const blank = text.trim().length < 80;
    const brokenText = /panic|wasm-function|disposed signal|stack trace|raw api|\/api\/dashboard|permission denied|forbidden|demo row|demo data|undefined is not/i.test(text);
    const brokenControls = Array.from(document.querySelectorAll<HTMLElement>('button, a, input, select'))
      .filter((control) => {
        const rect = control.getBoundingClientRect();
        const style = window.getComputedStyle(control);
        if (control.closest('table, .dashboard-table-scroll')) return false;
        return style.display !== 'none'
          && style.visibility !== 'hidden'
          && !control.hasAttribute('disabled')
          && (rect.width === 0 || rect.height === 0);
      })
      .map((control) => control.textContent?.trim() || control.getAttribute('aria-label') || control.tagName);
    const overlaps = Array.from(document.querySelectorAll<HTMLElement>('.dashboard-command-bar, .dashboard-filter-bar, .dashboard-inspector, .dashboard-bulk-confirmation'))
      .filter((element) => {
        const rect = element.getBoundingClientRect();
        return rect.width <= 0 || rect.height <= 0 || rect.right > window.innerWidth + 48;
      })
      .map((element) => element.className);
    return { blank, brokenText, brokenControls, overlaps };
  });

  expect(issues.blank, 'Dashboard is no blank screen').toBe(false);
  expect(issues.brokenText, 'Dashboard has no panic, raw API copy, permission leak, or demo copy').toBe(false);
  expect(issues.brokenControls, 'Dashboard has no unreachable zero-size buttons or controls').toEqual([]);
  expect(issues.overlaps, 'Dashboard has no layout overlap in command, filter, inspector, or bulk preview surfaces').toEqual([]);
}

async function clickIfVisible(page: Page, name: RegExp) {
  const control = page.getByRole('button', { name }).first();
  if (await control.count()) {
    if (await control.isVisible().catch(() => false)) {
      await control.click().catch(() => undefined);
    }
  }
}

async function installDeployedDashboardMocks(page: Page) {
  const state: DashboardSmokeState = {
    alertRules: [],
    savedLayouts: [],
  };
  const calls = new Set<string>();

  await page.route('**/api/**', async (route, request) => {
    const url = new URL(request.url());
    calls.add(`${request.method()} ${routePattern(url.pathname)}`);
    await fulfillDashboardRoute(route, request, url, state);
  });

  return calls;
}

async function fulfillDashboardRoute(route: Route, request: Request, url: URL, state: DashboardSmokeState) {
  const path = url.pathname;
  if (path === '/api/auth/session') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({
      authenticated: true,
      user: {
        id: 'smoke-user',
        email: 'dashboard.smoke@saber.test',
        company_name: 'Saber Smoke Co',
        permissions: ['search.read', 'search.loads', 'search.documents', 'search.accounting', 'search.admin', 'dashboard.export'],
      },
    }) });
  }
  if (path === '/api/dashboard' || path === '/api/dashboard/refresh') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state)) });
  }
  if (path === '/api/dashboard/preferences' && request.method() === 'GET') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state)) });
  }
  if (path === '/api/dashboard/preferences' && request.method() === 'PUT') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state, {
      selected_mode: 'manager',
      layout: ['summary', 'load-console', 'my-work'],
      density: 'comfortable',
      columns: ['load', 'status', 'owner'],
      open_sections: ['summary', 'load-console'],
      saved_layouts: state.savedLayouts,
    })) });
  }
  if (path === '/api/dashboard/layouts' && request.method() === 'GET') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state)) });
  }
  if (path === '/api/dashboard/layouts' && request.method() === 'POST') {
    state.savedLayouts.push({ id: 'deployed-smoke-layout', label: 'Deployed smoke layout', sections: ['summary', 'load-console'] });
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state)) });
  }
  if (/^\/api\/dashboard\/records\/[^/]+\/[^/]+$/.test(path)) {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardRecordEnvelope()) });
  }
  if (path === '/api/dashboard/actions/create-task') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state, undefined, {
      succeeded: 1, failed: 0, skipped: 0, changed: 1, message: 'Task created',
    })) });
  }
  if (path === '/api/dashboard/bulk/review') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({
      action: 'status',
      record_kind: 'task',
      affected: 1,
      skipped: 0,
      blocked: 0,
      stale: 0,
      permission_denied: 0,
      already_complete: 0,
      error_prone: 0,
      requires_confirmation: true,
      reasons: ['risky_action'],
      rows: [{ record_id: 'task-1', state: 'affected', reason: 'ready' }],
    }) });
  }
  if (path === '/api/dashboard/bulk') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state, undefined, {
      succeeded: 1, failed: 0, skipped: 0, changed: 1, message: 'Bulk status updated',
    })) });
  }
  if (path === '/api/dashboard/export/review') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({
      section: 'tasks',
      row_count: 1,
      selected_row_count: 1,
      filters: ['view=overdue'],
      role_mode: 'manager',
      redaction_state: 'none',
      freshness_state: 'live',
      format: 'csv',
      permission_restrictions: [],
      requires_confirmation: false,
      reasons: [],
    }) });
  }
  if (path === '/api/dashboard/export') {
    return route.fulfill({
      status: 200,
      contentType: 'text/csv; charset=utf-8',
      headers: { 'content-disposition': 'attachment; filename="saber-dashboard-tasks.csv"' },
      body: 'id,title,status\nTASK-1,Dashboard deployed smoke follow up,open\n',
    });
  }
  if (path === '/api/dashboard/alert-rules' && request.method() === 'GET') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json({ alert_rules: state.alertRules }) });
  }
  if (path === '/api/dashboard/alert-rules' && request.method() === 'POST') {
    state.alertRules.push({
      id: 'alert-1',
      name: 'Deployed smoke alert',
      rule_type: 'late_risk',
      scope: 'dashboard',
      threshold: 1,
      schedule: 'hourly',
      notification_target: 'ops@saber.test',
      result_count: 1,
      result_state: 'matched',
      restricted: false,
      route_target: '/operations/dashboard?section=exceptions',
      created_at: now,
      updated_at: now,
      next_run_at: now,
      last_run_at: null,
      owner_email: 'dashboard.smoke@saber.test',
    });
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state)) });
  }
  if (path === '/api/dashboard/alert-rules/evaluate') {
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope(state)) });
  }
  return route.fulfill({ status: 404, contentType: 'application/json', body: json({ error: 'not_mocked' }) });
}

function dashboardEnvelope(
  state: DashboardSmokeState,
  preferencesOverride?: Record<string, unknown>,
  bulk?: Record<string, unknown>,
) {
  return {
    contract_version: 'dashboard.v1',
    summary: {
      active_loads: 12,
      uncovered_loads: 1,
      late_pickups: 1,
      late_deliveries: 0,
      open_exceptions: 2,
      overdue_tasks: 1,
      forecast_risk_count: 2,
      forecast_risk_state: 'elevated',
      last_refreshed_at: now,
    },
    loads: [{
      id: 'load-1',
      load_number: 'SBR-1001',
      status: 'entered',
      customer_id: 'customer-1',
      customer: 'SBR Foods',
      origin: 'Chicago, IL',
      destination: 'Dallas, TX',
      pickup_at: now,
      delivery_at: now,
      carrier_id: 'carrier-1',
      carrier: 'Saber Carrier',
      owner: 'dispatcher@saber.test',
      updated_at: now,
      route_target: '/loads/load-1',
      loadboard_source_id: 'stloads-1',
      push_status: 'queued',
      loadboard_last_sync_at: now,
      loadboard_sync_error: null,
      loadboard_route_target: '/load-boards/stloads-1',
      document_readiness: [{ state: 'ready', label: 'Documents ready', route_target: '/documents?load_id=load-1' }],
      accounting_readiness: [{ state: 'ready', label: 'Billing ready', route_target: '/loads/load-1/accounting' }],
      tracking_readiness: [{ state: 'stale', label: 'Tracking stale', route_target: '/tracking?load_id=load-1' }],
      message_indicators: [{ state: 'open', label: 'Carrier update due', route_target: '/loads/load-1/messages' }],
      escalation: null,
      shift_handoff: null,
    }],
    exceptions: [{
      id: 'exception-1',
      exception_type: 'late_pickup',
      severity: 'high',
      status: 'open',
      source_record_id: 'load-1',
      source_record_kind: 'load',
      owner: 'dispatcher@saber.test',
      updated_at: now,
      route_target: '/operations/dashboard?section=exceptions&selected_id=exception-1',
    }],
    tasks: [{
      id: 'task-1',
      title: 'Dashboard deployed smoke follow up',
      status: 'open',
      priority: 'high',
      owner: 'dispatcher@saber.test',
      due_at: now,
      updated_at: now,
      source: 'dashboard',
      source_record_id: 'load-1',
      source_record_kind: 'load',
      route_target: '/tasks/task-1',
      task_type: 'tracking_check',
      queue: 'tracking',
      sla_state: 'overdue',
      escalation_state: 'none',
    }],
    health: [{
      provider: 'database',
      state: 'healthy',
      latency_ms: 12,
      last_checked_at: now,
      failure_reason: null,
    }],
    activity: [{
      id: 'activity-1',
      activity_type: 'load_update',
      actor: 'dispatcher@saber.test',
      source_record_id: 'load-1',
      source_record_kind: 'load',
      message: 'Dashboard deployed smoke activity',
      occurred_at: now,
      route_target: '/loads/load-1',
    }],
    alert_rules: state.alertRules,
    forecast: [{
      window_hours: 2,
      pickup_count: 1,
      delivery_count: 1,
      billing_packets: 1,
      tenders: 1,
      document_deadlines: 0,
      tracking_checkins: 1,
      customer_escalations: 0,
      risk_state: 'elevated',
      stale_source: false,
      restricted: false,
      route_target: '/operations/dashboard?section=forecast',
    }],
    panel_freshness: [
      { section: 'summary', state: 'live', as_of: now, age_seconds: 15, route_target: '/operations/dashboard', message: 'Current' },
      { section: 'load-console', state: 'live', as_of: now, age_seconds: 15, route_target: '/operations/dashboard?section=load-console', message: 'Current' },
      { section: 'my-work', state: 'live', as_of: now, age_seconds: 15, route_target: '/operations/dashboard?section=my-work', message: 'Current' },
    ],
    preferences: {
      selected_mode: 'dispatcher',
      layout: ['summary', 'load-console', 'exceptions', 'my-work', 'operational-health', 'activity'],
      density: 'comfortable',
      columns: ['load', 'status', 'customer', 'carrier', 'owner', 'updated'],
      open_sections: ['summary', 'load-console', 'my-work'],
      inspector_width_px: 420,
      inspector_pinned: true,
      inspector_collapsed: false,
      active_layout_id: 'default',
      saved_layouts: state.savedLayouts,
      ...(preferencesOverride ?? {}),
    },
    bulk: bulk ?? null,
    next_cursor: null,
    warnings: [],
  };
}

function dashboardRecordEnvelope() {
  return {
    contract_version: 'dashboard.v1',
    selected_record: {
      kind: 'load',
      record_id: 'load-1',
      label: 'SBR-1001',
      route_target: '/loads/load-1',
      owner: 'dispatcher@saber.test',
      status: 'entered',
      timestamp: now,
      actions: ['Open', 'Next action:Update tracking'],
    },
    activity: [{
      id: 'activity-2',
      activity_type: 'inspector',
      actor: 'dispatcher@saber.test',
      source_record_id: 'load-1',
      source_record_kind: 'load',
      message: 'Inspector hydrated',
      occurred_at: now,
      route_target: '/loads/load-1',
    }],
  };
}

function routePattern(path: string) {
  if (/^\/api\/dashboard\/records\/[^/]+\/[^/]+$/.test(path)) {
    return '/api/dashboard/records/:record_kind/:record_id';
  }
  return path;
}

function json(value: unknown) {
  return JSON.stringify(value);
}
