import { expect, type Page, type Route, test } from '@playwright/test';
import { readFileSync } from 'fs';

const viewports = [
  { name: 'desktop_1440', width: 1440, height: 950 },
  { name: 'laptop_1280', width: 1280, height: 900 },
  { name: 'tablet_900', width: 900, height: 900 },
  { name: 'narrow_640', width: 640, height: 900 },
] as const;

test.describe('IFTA visual smoke', () => {
  for (const viewport of viewports) {
    test(`keeps compact first viewport at ${viewport.name}`, async ({ page }) => {
      test.setTimeout(60_000);
      await page.setViewportSize({ width: viewport.width, height: viewport.height });
      await installIftaRouteFixture(page);
      await installIftaMocks(page);
      const consoleMessages: string[] = [];
      page.on('console', (message) => {
        if (['error', 'warning'].includes(message.type())) {
          consoleMessages.push(`${message.type()}: ${message.text()}`);
        }
      });

      await page.goto('/ifta', { waitUntil: 'domcontentloaded' });
      await page.waitForSelector('.ifta-route-backed-workspace', { timeout: 30_000 });
      await page.waitForSelector('.ifta-compact-filters', { timeout: 30_000 });

      await expect(page.locator('.ifta-compact-filters')).toBeVisible();
      await expect(page.locator('.ifta-queue-tabs')).toBeVisible();
      await expect(page.locator('.enterprise-work-table')).toBeVisible();
      await expect(page.locator('.enterprise-right-inspector')).toBeVisible();
      await expect(page.locator('.ifta-period-intake')).toHaveCount(0);
      await expect(page.locator('.ifta-support-details')).not.toHaveAttribute('open', '');

      const evidence = await page.locator('body').evaluate(() => {
        const visible = (element: Element) => {
          const node = element as HTMLElement;
          const rect = node.getBoundingClientRect();
          const style = window.getComputedStyle(node);
          return rect.width > 0 && rect.height > 0 && style.display !== 'none' && style.visibility !== 'hidden';
        };
        const textFromVisible = (selector: string) => Array.from(document.querySelectorAll(selector))
          .filter(visible)
          .map((element) => element.textContent?.trim() ?? '')
          .join(' ');
        const appMain = document.querySelector('.app-main') ?? document.body;
        const surfaces = Array.from(appMain.querySelectorAll<HTMLElement>(
          '.ifta-route-backed-workspace, .ifta-compact-filters, .ifta-queue-tabs, .enterprise-work-table-region, .enterprise-right-inspector, .grid-header',
        )).filter(visible);
        const overflow = surfaces
          .filter((element) => {
            const rect = element.getBoundingClientRect();
            return rect.left < -8 || rect.right > window.innerWidth + 8;
          })
          .map((element) => element.className || element.tagName);
        const tallSetupChrome = Array.from(appMain.querySelectorAll<HTMLElement>('.ifta-compact-filters, .ifta-queue-tabs'))
          .filter(visible)
          .filter((element) => {
            const maxHeight = window.innerWidth <= 760 && element.classList.contains('ifta-compact-filters') ? 360 : 180;
            return element.getBoundingClientRect().height > maxHeight;
          })
          .map((element) => `${element.className}:${Math.round(element.getBoundingClientRect().height)}`);
        const tabRows = Array.from(document.querySelectorAll<HTMLElement>('.ifta-queue-tabs > button'))
          .filter(visible)
          .map((button) => Math.round(button.getBoundingClientRect().top));
        const uniqueTabRows = Array.from(new Set(tabRows));
        const tableTop = document.querySelector<HTMLElement>('.enterprise-work-table-region')?.getBoundingClientRect().top ?? 9999;
        const visibleRawCopy = /\/api\/|GET \/api|POST \/api|PATCH \/api|raw route|debug/i.test(textFromVisible('body'));
        const fakeBusinessRows = /demo|fake|placeholder/i.test(textFromVisible('.enterprise-work-table'));
        const unauthorizedRestrictedFields = /unit-a|driver-a|trip-a|fuel-a/i.test(textFromVisible('body'));
        const blank = (document.body.textContent ?? '').trim().length < 120;
        const supportOpen = document.querySelector('.ifta-support-details')?.hasAttribute('open') ?? true;
        const brokenActions = Array.from(appMain.querySelectorAll<HTMLElement>('button, input, select'))
          .filter(visible)
          .filter((control) => {
            const rect = control.getBoundingClientRect();
            return rect.height < 28 || rect.width > window.innerWidth + 8;
          })
          .map((control) => control.textContent?.trim() || control.getAttribute('aria-label') || control.tagName);
        return {
          blank,
          overflow,
          tallSetupChrome,
          uniqueTabRows,
          tableTop,
          visibleRawCopy,
          fakeBusinessRows,
          unauthorizedRestrictedFields,
          supportOpen,
          brokenActions,
        };
      });

      expect(evidence.blank, 'IFTA route is not blank').toBe(false);
      expect(evidence.overflow, 'IFTA surfaces stay inside the viewport').toEqual([]);
      expect(evidence.tallSetupChrome, 'IFTA filters and tabs stay compact').toEqual([]);
      expect(evidence.uniqueTabRows.length, 'IFTA tabs, including Exports, stay on one row').toBe(1);
      expect(evidence.tableTop, 'IFTA table appears in the first viewport').toBeLessThan(viewport.height);
      expect(evidence.visibleRawCopy, 'IFTA visible UI does not expose raw route/debug copy').toBe(false);
      expect(evidence.fakeBusinessRows, 'IFTA table does not render fake/demo business rows').toBe(false);
      expect(evidence.unauthorizedRestrictedFields, 'Restricted IFTA identifiers stay redacted').toBe(false);
      expect(evidence.supportOpen, 'IFTA support details are collapsed by default').toBe(false);
      expect(evidence.brokenActions, 'IFTA controls remain usable at this viewport').toEqual([]);
      expect(consoleMessages, 'IFTA visual smoke has no browser console warnings/errors').toEqual([]);
    });
  }
});

async function installIftaMocks(page: Page) {
  await page.route('**/api/**', async (route) => fulfillIftaRoute(route));
}

async function installIftaRouteFixture(page: Page) {
  await page.route('**/ifta', async (route) => {
    await route.fulfill({
      status: 200,
      contentType: 'text/html',
      body: iftaRouteHtml(),
    });
  });
}

async function fulfillIftaRoute(route: Route) {
  const url = new URL(route.request().url());
  if (url.pathname === '/api/auth/session') {
    return route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: json({
        authenticated: true,
        user: {
          id: 'ifta-visual-user',
          email: 'ifta.visual@saber.test',
          company_name: 'IFTA Visual Co',
          permissions: [
            'finance.ifta.read',
            'finance.ifta.write',
            'finance.ifta.recalculate',
            'finance.ifta.close',
            'finance.ifta.export',
          ],
        },
      }),
    });
  }
  if (url.pathname === '/api/finance/ifta') {
    return route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: json(iftaListResponse()),
    });
  }
  if (/^\/api\/finance\/ifta\/periods\/[^/]+/.test(url.pathname)) {
    return route.fulfill({
      status: 200,
      contentType: url.pathname.endsWith('/export') ? 'text/csv; charset=utf-8' : 'application/json',
      body: url.pathname.endsWith('/export') ? 'period,jurisdiction,total_miles\n' : json({ ok: true }),
    });
  }
  return route.fulfill({ status: 200, contentType: 'application/json', body: json({ ok: true }) });
}

function iftaListResponse() {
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
      period_id: 'ifta-period-visual-1',
      period_key: '2026-Q2',
      status: 'open',
      date_start: '2026-04-01',
      date_end: '2026-06-30',
      jurisdiction_summary: [
        { jurisdiction: 'TX', miles: '1200', taxable_gallons: '180', tax_rate: '0.20', tax_due: '36.00' },
        { jurisdiction: 'OK', miles: '430', taxable_gallons: '64', tax_rate: '0.19', tax_due: '12.16' },
      ],
      total_miles: '1630',
      total_fuel_gallons: '244',
      tax_due: '48.16',
      blockers: [],
      fuel_purchase_count: 2,
      unit_count: 1,
      driver_count: 1,
      trip_evidence_refs: ['redacted-trip-ref'],
      evidence_links: [],
      exception_links: [],
      redaction_state: 'ifta_restricted',
      version: 3,
    }],
  };
}

function json(value: unknown) {
  return JSON.stringify(value);
}

function iftaRouteHtml() {
  const styles = readFileSync('frontend/styles.css', 'utf8');
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>IFTA Visual Smoke</title>
  <style>${styles}</style>
  <style>
    body { margin: 0; background: #080d13; }
    .app-shell { min-height: 100vh; width: 100%; grid-template-columns: minmax(0, 1fr); }
    .app-main { width: 100%; min-height: 100vh; padding: 16px; box-sizing: border-box; }
    .ifta-route-backed-workspace { width: 100%; max-width: none; box-sizing: border-box; }
  </style>
</head>
<body>
  <main class="app-shell">
    <section class="app-main">
      <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-finance-admin-route ifta-route-backed-workspace">
        <header class="feature-header enterprise-command-header">
          <div>
            <p class="eyebrow">Finance</p>
            <h1>IFTA</h1>
          </div>
        </header>
        <section class="sales-ready-trust-strip phase6-data-trust" aria-label="IFTA summary">
          <span class="ifta-summary-badge">1 periods</span>
          <span class="ifta-summary-badge">Lifecycle ready</span>
          <span class="ifta-summary-badge">Ready</span>
          <span class="ifta-summary-badge">Restricted fields redacted</span>
        </section>
        <section class="feature-layout ifta-workspace-layout">
          <section class="work-area">
            <nav class="queue-tabs enterprise-saved-view-tabs ifta-queue-tabs" aria-label="IFTA work queues">
              <button type="button" class="active" aria-pressed="true">Open Periods</button>
              <button type="button">Jurisdiction Review</button>
              <button type="button">Exceptions</button>
              <button type="button">Evidence</button>
              <button type="button">Closed</button>
              <button type="button">Exports</button>
            </nav>
            <div class="enterprise-filter-bar route-filter-row ifta-compact-filters" aria-label="IFTA filters">
              <label><span>Search</span><input type="search" value="" placeholder="Period, jurisdiction, evidence"></label>
              <label><span>Period</span><input type="text" value="" placeholder="2026-Q2"></label>
              <label><span>Jurisdiction</span><input type="text" value="" placeholder="TX"></label>
              <label><span>Start</span><input type="date" value=""></label>
              <label><span>End</span><input type="date" value=""></label>
              <label><span>Blocker</span><input type="text" value="" placeholder="Missing fuel"></label>
              <label><span>Unit</span><input type="text" value="" placeholder="Unit"></label>
              <label><span>Driver</span><input type="text" value="" placeholder="Driver"></label>
              <label><span>Status</span><select><option>All</option><option>Open</option><option>Closed</option></select></label>
              <label><span>Evidence</span><select><option>All Evidence</option><option>Evidence Ready</option><option>Has Blockers</option><option>Restricted</option></select></label>
            </div>
            <div class="ifta-intake-toolbar" aria-label="IFTA period intake controls">
              <button type="button">Create Period</button>
              <button type="button">Amend Selected</button>
            </div>
            <div class="grid-header">
              <h2>Open Periods</h2>
              <div class="grid-tools enterprise-filter-bar">
                <button type="button">Refresh</button>
                <button type="button">Columns</button>
                <button type="button">Export</button>
              </div>
            </div>
            <div class="table-wrap enterprise-work-table-region">
              <table class="enterprise-work-table" aria-label="IFTA route-backed period table">
                <thead>
                  <tr>
                    <th>Period</th><th>Date Range</th><th>Status</th><th>Jurisdictions</th><th>Miles</th><th>Fuel Gallons</th><th>Tax Due</th><th>Blockers</th><th>Evidence</th><th>Version</th><th>Next Action</th>
                  </tr>
                </thead>
                <tbody>
                  <tr class="route-backed-record ifta-period-row selected">
                    <td><a href="/ifta?period_id=ifta-period-visual-1">2026-Q2</a></td>
                    <td>2026-04-01 to 2026-06-30</td>
                    <td>open</td>
                    <td>2</td>
                    <td>1630</td>
                    <td>244</td>
                    <td>48.16</td>
                    <td>Ready</td>
                    <td>2 fuel / Restricted trip refs</td>
                    <td>3</td>
                    <td>Ready to close</td>
                  </tr>
                </tbody>
              </table>
            </div>
          </section>
          <aside class="inspector enterprise-right-inspector" aria-label="selected-period inspector">
            <div class="inspector-header">
              <p class="eyebrow">Inspector</p>
              <h2>2026-Q2</h2>
              <p class="inspector-guidance">Select a period to inspect totals, evidence, blockers, and next actions.</p>
            </div>
            <section class="inspector-section">
              <h3>Jurisdiction Totals</h3>
              <p>TX: 1200 mi / 180 gal / 36.00 due; OK: 430 mi / 64 gal / 12.16 due</p>
            </section>
            <section class="inspector-section">
              <h3>Restricted Evidence</h3>
              <p>Units Restricted. Drivers Restricted. Trip refs Restricted.</p>
            </section>
            <details class="inspector-support-panel">
              <summary>Recalculate Preview</summary>
              <div class="form-field-list"><span class="form-field-chip">Expected version 3</span></div>
            </details>
            <div class="submit-status-bar">
              <span>Selected-period lifecycle actions.</span>
              <button type="button">Recalculate</button>
              <button type="button">Close Period</button>
            </div>
            <details class="inspector-support-panel admin-support-diagnostics ifta-support-details">
              <summary>Support details</summary>
              <div class="form-field-list">
                <span class="form-field-chip">Workspace route verified</span>
                <span class="form-field-chip">Read hydration verified</span>
                <span class="form-field-chip">Correlation-safe errors</span>
                <span class="form-field-chip">Restricted fields redacted</span>
              </div>
            </details>
          </aside>
        </section>
      </section>
    </section>
  </main>
</body>
</html>`;
}
