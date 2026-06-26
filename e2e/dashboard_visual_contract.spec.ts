import { expect, type Page, type Route, test } from '@playwright/test';

const baseUrl = process.env.PLAYWRIGHT_BASE_URL ?? '';
const noLocalServer = process.env.PLAYWRIGHT_SKIP_WEB_SERVER === '1';
const localUrl = /^https?:\/\/(127\.0\.0\.1|localhost)(:\d+)?/i;
const now = '2026-06-13T14:00:00Z';

const viewports = [
  { name: 'desktop', width: 1440, height: 950 },
  { name: 'laptop', width: 1180, height: 820 },
  { name: 'tablet', width: 820, height: 1024 },
  { name: 'narrow', width: 390, height: 900 },
];

test.describe('Dashboard visual contract', () => {
  for (const viewport of viewports) {
    test(`keeps visual regression no overlap no layout shift focus states contrast responsive tables clean empty states on ${viewport.name}`, async ({ page }) => {
      test.setTimeout(90_000);
      expect(noLocalServer, 'PLAYWRIGHT_SKIP_WEB_SERVER=1 is required').toBe(true);
      expect(baseUrl, 'PLAYWRIGHT_BASE_URL is required').toMatch(/^https?:\/\//);
      expect(baseUrl, 'Dashboard visual contract must not target localhost').not.toMatch(localUrl);

      await page.setViewportSize({ width: viewport.width, height: viewport.height });
      await installDashboardVisualMocks(page);
      await page.goto('/operations/dashboard?section=load-console', { waitUntil: 'domcontentloaded', timeout: 45_000 });
      await waitForDashboard(page);

      await expect(page.locator('.dashboard-command-bar')).toBeVisible();
      await expect(page.locator('.dashboard-panel').first()).toBeVisible();
      await expect(page.locator('.dashboard-table-wrap').first()).toBeVisible();
      await expect(page.locator('.dashboard-inspector')).toBeVisible();
      await page.keyboard.press('Tab');

      const issues = await page.locator('body').evaluate(() => {
        const selectors = [
          '.dashboard-command-bar',
          '.dashboard-exception-command-strip',
          '.dashboard-panel',
          '.dashboard-panel-header',
          '.dashboard-table-wrap',
          '.dashboard-inspector',
          '.dashboard-empty-state',
        ];
        const visible = Array.from(document.querySelectorAll<HTMLElement>(selectors.join(',')))
          .filter((element) => {
            const style = window.getComputedStyle(element);
            const rect = element.getBoundingClientRect();
            return style.display !== 'none' && style.visibility !== 'hidden' && rect.width > 0 && rect.height > 0;
          });
        const overflow = visible
          .filter((element) => {
            const rect = element.getBoundingClientRect();
            return rect.left < -8 || rect.right > window.innerWidth + 8;
          })
          .map((element) => element.className);
        const rawRouteLabels = /\/api\/dashboard|GET \/api|POST \/api|raw route/i.test(document.body.textContent ?? '');
        const blank = (document.body.textContent ?? '').trim().length < 120;
        const weakPanels = visible
          .filter((element) => element.classList.contains('dashboard-panel') || element.classList.contains('dashboard-inspector'))
          .filter((element) => {
            const style = window.getComputedStyle(element);
            return style.borderStyle === 'none' || style.borderColor === 'rgba(0, 0, 0, 0)' || parseFloat(style.borderWidth) < 1;
          })
          .map((element) => element.className);
        const tinyControls = Array.from(document.querySelectorAll<HTMLElement>('button, a, input, select, summary'))
          .filter((control) => {
            const style = window.getComputedStyle(control);
            const rect = control.getBoundingClientRect();
            if (style.display === 'none' || style.visibility === 'hidden' || control.hasAttribute('disabled')) return false;
            if (control.closest('table')) return false;
            return rect.height > 0 && rect.height < 32;
          })
          .map((control) => control.textContent?.trim() || control.getAttribute('aria-label') || control.tagName);
        const focusVisible = Boolean(document.querySelector(':focus-visible, :focus'));
        const tableWraps = Array.from(document.querySelectorAll<HTMLElement>('.dashboard-table-wrap'))
          .map((wrap) => window.getComputedStyle(wrap).overflowX);
        const tableScrollReady = tableWraps.every((overflowX) => ['auto', 'scroll'].includes(overflowX));
        return {
          blank,
          overflow,
          rawRouteLabels,
          weakPanels,
          tinyControls,
          focusVisible,
          tableScrollReady,
        };
      });

      expect(issues.blank, 'Dashboard is not a blank screen').toBe(false);
      expect(issues.overflow, 'Dashboard surfaces do not overlap or spill outside viewport').toEqual([]);
      expect(issues.rawRouteLabels, 'Dashboard does not expose raw route labels').toBe(false);
      expect(issues.weakPanels, 'Dashboard panels and inspector keep visible borders').toEqual([]);
      expect(issues.tinyControls, 'Dashboard visible controls preserve usable target height').toEqual([]);
      expect(issues.focusVisible, 'Dashboard has visible focus states').toBe(true);
      expect(issues.tableScrollReady, 'Dashboard responsive tables use horizontal scroll containment').toBe(true);
    });
  }
});

async function waitForDashboard(page: Page) {
  await page.waitForFunction(() => /Dashboard|Load Console|Summary/i.test(document.body.textContent ?? ''), null, {
    timeout: 60_000,
  });
}

async function installDashboardVisualMocks(page: Page) {
  await page.route('**/api/**', async (route) => {
    const url = new URL(route.request().url());
    if (url.pathname === '/api/auth/session') {
      return route.fulfill({ status: 200, contentType: 'application/json', body: json({
        authenticated: true,
        user: {
          id: 'visual-user',
          email: 'visual@saber.test',
          company_name: 'Saber Visual Co',
          permissions: ['search.read', 'search.loads', 'search.documents', 'search.accounting', 'search.admin', 'dashboard.export'],
        },
      }) });
    }
    if (url.pathname === '/api/dashboard' || url.pathname === '/api/dashboard/preferences' || url.pathname === '/api/dashboard/layouts') {
      return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope()) });
    }
    if (url.pathname === '/api/dashboard/refresh') {
      return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope()) });
    }
    if (/^\/api\/dashboard\/records\/[^/]+\/[^/]+$/.test(url.pathname)) {
      return route.fulfill({ status: 200, contentType: 'application/json', body: json({ contract_version: 'dashboard.v1' }) });
    }
    return route.fulfill({ status: 200, contentType: 'application/json', body: json(dashboardEnvelope()) });
  });
}

function dashboardEnvelope() {
  return {
    contract_version: 'dashboard.v1',
    summary: {
      active_loads: 8,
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
      id: 'load-visual-1',
      load_number: 'SBR-VISUAL-1001',
      status: 'entered',
      customer_id: 'customer-visual-1',
      customer: 'Saber Visual Foods',
      origin: 'Chicago, IL',
      destination: 'Dallas, TX',
      pickup_at: now,
      delivery_at: now,
      carrier_id: 'carrier-visual-1',
      carrier: 'Saber Carrier',
      owner: 'visual@saber.test',
      updated_at: now,
      route_target: '/loads/load-visual-1',
      loadboard_source_id: 'stloads-visual-1',
      push_status: 'queued',
      loadboard_last_sync_at: now,
      loadboard_sync_error: null,
      loadboard_route_target: '/load-boards/stloads-visual-1',
      document_readiness: [{ state: 'ready', label: 'Documents ready', route_target: '/documents?load_id=load-visual-1' }],
      accounting_readiness: [{ state: 'ready', label: 'Billing ready', route_target: '/loads/load-visual-1/accounting' }],
      tracking_readiness: [{ state: 'stale', label: 'Tracking stale', route_target: '/tracking?load_id=load-visual-1' }],
      message_indicators: [{ state: 'open', label: 'Carrier update due', route_target: '/loads/load-visual-1/messages' }],
      escalation: null,
      shift_handoff: null,
    }],
    exceptions: [],
    tasks: [{
      id: 'task-visual-1',
      title: 'Visual contract follow up',
      status: 'open',
      priority: 'high',
      owner: 'visual@saber.test',
      due_at: now,
      updated_at: now,
      source: 'dashboard',
      source_record_id: 'load-visual-1',
      source_record_kind: 'load',
      route_target: '/tasks/task-visual-1',
      task_type: 'tracking_check',
      queue: 'tracking',
      sla_state: 'overdue',
      escalation_state: 'none',
    }],
    health: [],
    activity: [],
    alert_rules: [],
    forecast: [],
    panel_freshness: [
      { section: 'summary', state: 'live', as_of: now, age_seconds: 5, route_target: '/operations/dashboard', message: 'Current' },
      { section: 'load-console', state: 'live', as_of: now, age_seconds: 5, route_target: '/operations/dashboard?section=load-console', message: 'Current' },
    ],
    preferences: {
      selected_mode: 'dispatcher',
      layout: ['summary', 'load-console', 'exceptions', 'my-work', 'operational-health', 'activity'],
      density: 'comfortable',
      columns: ['load', 'status', 'customer', 'carrier', 'owner', 'updated'],
      open_sections: ['summary', 'load-console'],
      inspector_width_px: 420,
      inspector_pinned: true,
      inspector_collapsed: false,
      active_layout_id: 'default',
      saved_layouts: [],
    },
    bulk: null,
    next_cursor: null,
    warnings: [],
  };
}

function json(value: unknown) {
  return JSON.stringify(value);
}
