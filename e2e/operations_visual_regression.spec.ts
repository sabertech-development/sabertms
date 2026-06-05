import { expect, type Page, type Request, test } from '@playwright/test';

const visualRegressionRoutes = [
  { path: '/operations', heading: 'Command Center' },
  { path: '/loads', heading: 'Loads' },
  { path: '/tracking', heading: 'Tracking' },
  { path: '/edi', heading: 'EDI / Tenders' },
  { path: '/customers', heading: 'Customers' },
  { path: '/shippers', heading: 'Shippers' },
  { path: '/assets', heading: 'Assets' },
  { path: '/carriers', heading: 'Carriers' },
  { path: '/locations', heading: 'Locations' },
] as const;

const visualRegressionViewports = [
  { name: 'desktop', width: 1440, height: 960 },
  { name: 'narrow', width: 900, height: 900 },
] as const;

test.describe('operations visual regression baselines', () => {
  test('protected Operations and Network routes match approved baseline screenshots', async ({ page }) => {
    test.setTimeout(360_000);
    await installVisualRegressionMocks(page);

    for (const viewport of visualRegressionViewports) {
      await page.setViewportSize({ width: viewport.width, height: viewport.height });
      for (const route of visualRegressionRoutes) {
        await page.goto(route.path);
        await expect(page.locator('.app-main h1').filter({ hasText: route.heading }).first()).toBeVisible({
          timeout: 30_000,
        });
        await expectNoVisualRegressionDrift(page, route.path);
        await expect(page.locator('.app-main').first()).toHaveScreenshot(
          `operations-${safeRouteName(route.path)}-${viewport.name}.png`,
          {
            animations: 'disabled',
            maxDiffPixelRatio: 0.02,
          },
        );
      }
    }
  });
});

async function expectNoVisualRegressionDrift(page: Page, routePath: string) {
  await expect(page.locator('body')).not.toHaveText(/Sign in|unreachable|panicked|wasm|placeholder|demo carrier/i);

  const issues = await page.locator('.app-main').first().evaluate((root) => {
    const visible = (element: HTMLElement) => {
      const rect = element.getBoundingClientRect();
      const style = window.getComputedStyle(element);
      return rect.width > 0 && rect.height > 0 && style.display !== 'none' && style.visibility !== 'hidden';
    };
    const colorText = (value: string) => value.replace(/\s/g, '').toLowerCase();

    const weakPanels = Array.from(root.querySelectorAll<HTMLElement>('.work-area, .data-panel, .inspector-panel, .operations-inspector, .tracking-work-area, .tracking-inspector'))
      .filter(visible)
      .filter((panel) => {
        const style = window.getComputedStyle(panel);
        return Number.parseFloat(style.borderTopWidth || '0') < 1
          || ['transparent', 'rgba(0,0,0,0)'].includes(colorText(style.borderTopColor));
      })
      .map((panel) => `borders disappear: ${panel.className}`);

    const cartoonTabs = Array.from(root.querySelectorAll<HTMLElement>('.queue-tabs button, .queue-tabs a, .loadboards-tabs button, .tasks-saved-views button, .tracking-saved-views button'))
      .filter(visible)
      .filter((tab) => Number.parseFloat(window.getComputedStyle(tab).borderTopLeftRadius || '0') > 8 || tab.getBoundingClientRect().height > 58)
      .map((tab) => `tabs become cartoon-like: ${tab.textContent?.trim() || tab.className}`);

    const rawLinks = Array.from(root.querySelectorAll<HTMLAnchorElement>('a'))
      .filter(visible)
      .filter((link) => {
        const color = colorText(window.getComputedStyle(link).color);
        return color === 'rgb(0,0,238)' || color === 'rgb(85,26,139)' || /\/api\//i.test(link.textContent || '');
      })
      .map((link) => `raw links appear: ${link.textContent?.trim() || link.href}`);

    const tableCollisions = Array.from(root.querySelectorAll<HTMLElement>('th, td'))
      .filter(visible)
      .filter((cell) => cell.scrollWidth > cell.clientWidth + 24 && !cell.closest('.operations-table-scroll, .tracking-table-scroll, .loads-table-scroll'))
      .map((cell) => `tables collide: ${cell.textContent?.trim().slice(0, 80)}`);

    const overlappingPanels = Array.from(root.querySelectorAll<HTMLElement>('section, aside, nav, header, .data-panel, .inspector-panel, .work-area'))
      .filter(visible)
      .filter((panel) => {
        const rect = panel.getBoundingClientRect();
        return rect.left < -16 || rect.right > window.innerWidth + 16 || rect.height > window.innerHeight * 2.5;
      })
      .map((panel) => `panels overlap: ${panel.className || panel.tagName}`);

    const densityDrift = Array.from(root.querySelectorAll<HTMLElement>('button, a, input, select'))
      .filter(visible)
      .filter((control) => {
        const rect = control.getBoundingClientRect();
        if (control.closest('.operations-module-card, .operations-summary-card, .operations-command-card')) {
          return false;
        }
        return rect.height > 68 || rect.width > window.innerWidth;
      })
      .map((control) => `visual density drifts: ${control.textContent?.trim() || control.getAttribute('aria-label') || control.tagName}`);

    return [...weakPanels, ...cartoonTabs, ...rawLinks, ...tableCollisions, ...overlappingPanels, ...densityDrift];
  });

  expect(issues, `${routePath} visual regression precheck failed`).toEqual([]);
}

async function installVisualRegressionMocks(page: Page) {
  await page.route('**/api/**', async (route, request) => {
    const url = new URL(request.url());
    await route.fulfill({
      status: 200,
      contentType: url.pathname.includes('/export') ? 'text/csv; charset=utf-8' : 'application/json',
      body: bodyFor(request, url),
    });
  });
}

function bodyFor(request: Request, url: URL): string {
  const path = url.pathname;
  if (path === '/api/auth/session') return json(sessionResponse());
  if (path === '/api/operations/command-center') return json(operationsResponse());
  if (path === '/api/operations/preferences') return json({ sort: 'priority_desc' });
  if (path === '/api/loadboard/loads/preferences') return json({ preferences: { columns: '', filters: '', saved_filters: '', inspector_width: 380, density: 'dense' } });
  if (path === '/api/loadboard/loads/requirements') return json({ requirements: [] });
  if (path === '/api/loadboard/loads/templates') return json({ templates: [] });
  if (path === '/api/loadboard/loads/tenders') return json({ tenders: [], next_cursor: null, limit: 25, cursor: 0 });
  if (path === '/api/loadboard/loads') return request.method() === 'POST' ? json({ id: 'load-1', load_number: 'SMK-1001', status: 'created' }) : json({ loads: [loadRecord()], next_cursor: null });
  if (path === '/api/loadboard/stloads/events') return json({ events: [], next_cursor: null });
  if (path === '/api/loadboard/stloads/health') return json({ emergency_stop_enabled: false, emergency_stop_message: null, route: '/api/loadboard/stloads/health' });
  if (path === '/api/dashboard') return json(dashboardResponse());
  if (path === '/api/dashboard/preferences') return json({ preferences: {} });
  if (path === '/api/dashboard/tasks') return json({ tasks: [], next_cursor: null, limit: 50, cursor: 0 });
  if (path === '/api/tasks/service-level-widgets') return json({ widgets: [] });
  if (path === '/api/documents') return json([]);
  if (path === '/api/document-templates') return json({ templates: [] });
  if (path === '/api/document-templates/validation-dashboard') return json({ checks: [], blockers: [], warnings: [] });
  if (path === '/api/customers') return json({ customers: [customerRecord()] });
  if (path === '/api/shippers') return json({ shippers: [shipperRecord()] });
  if (path === '/api/assets') return json({ assets: [assetRecord()] });
  if (path === '/api/carriers') return json({ carriers: [carrierRecord()] });
  if (path === '/api/locations') return json({ locations: [locationRecord()] });
  return json({ ok: true });
}

function sessionResponse() {
  return {
    authenticated: true,
    user: {
      email: 'operator@northstarfreight.example',
      company_name: 'Northstar Freight LLC',
      permissions: [
        'search.read', 'search.loads', 'search.network', 'search.documents', 'search.admin',
        'loads.read', 'loads.create', 'loads.export', 'loads.documents',
        'tasks.read', 'tasks.write', 'dashboard.read', 'dashboard.write',
        'documents.view', 'document_templates.view', 'carriers.read', 'customers.read',
        'assets.read', 'locations.read', 'shippers.read', 'edi.read', 'tracking.read',
      ],
    },
  };
}

function operationsResponse() {
  return {
    modules: [
      { module: 'loads', label: 'Loads', count: 1, blockers: 0 },
      { module: 'tracking', label: 'Tracking', count: 1, blockers: 0 },
      { module: 'documents', label: 'Documents', count: 0, blockers: 0 },
    ],
    queue: [{
      id: 'ops-1',
      module: 'Loads',
      label: 'Load review',
      source_route: '/loads',
      title: 'Review open load',
      status: 'open',
      urgency: 'normal',
      sla_risk: 'watch',
      customer_priority: 'standard',
      revenue_impact: 'standard',
      assigned_owner: 'Operations',
      due_time: '2026-06-02T18:00:00Z',
      blocking_state: 'clear',
      customer: 'Northstar Freight LLC',
      carrier: 'Roadline Logistics',
      severity: 'normal',
      next_action: 'Review',
      responsible_role: 'dispatcher',
      assignment_state: 'assigned',
      assignment_source: 'system',
      blocked_state: 'clear',
    }],
    next_cursor: null,
  };
}

function dashboardResponse() {
  return {
    summary: { active_loads: 1, uncovered_loads: 0, late_pickups: 0, late_deliveries: 0, open_exceptions: 0, overdue_tasks: 0, last_refreshed_at: '2026-06-02T15:00:00Z' },
    loads: [loadRecord()],
    exceptions: [],
    tasks: [],
    health: [],
    activity: [],
    preferences: {},
    warnings: [],
    next_cursor: null,
  };
}

function loadRecord() {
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
    company_name: 'Northstar Freight LLC',
    documents: 'Ready',
    tracking: 'On track',
    stloads_state: 'not posted',
  };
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

function safeRouteName(path: string): string {
  return path.replace(/^\/$/, 'root').replace(/^\//, '').replace(/\//g, '-');
}

function json(value: unknown): string {
  return JSON.stringify(value);
}
